use bevy::prelude::*;
use idlecore_core::corruption as co;
use idlecore_core::depths as dp;
use idlecore_core::works::{self as wk, Work};

use super::stars::button;
use super::{go, Go, Themes};
use crate::net::gen::*;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};
use crate::ui::theme::{self, ButtonKind};

#[derive(Component)]
pub struct Body;

#[derive(Component, Clone, Copy)]
pub enum Click {
    Go(Go),
    Donate(u8, &'static str, u64),
    Pray,
}

pub fn spawn_tab(mut commands: Commands) {
    commands.spawn((
        Name::new("world_tab"),
        TabContent(Tab::World),
        Node { flex_direction: FlexDirection::Column, display: Display::None, ..default() },
        children![(Body, Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_3), min_width: Val::Px(620.0), ..default() })],
    ));
}

pub fn rank_line(points: u32) -> String {
    let name = co::RANKS[co::rank(points)].1;
    match co::next_rank(points) {
        Some((at, next)) => format!("{name} · {points} pontos de purificação · {next} em {at}"),
        None => format!("{name} · {points} pontos de purificação"),
    }
}

pub fn floors(cave: Option<(u32, bool)>, level: u32, checkpoint: u32) -> Vec<(String, Go)> {
    let Some((site, true)) = cave else { return Vec::new() };
    let start = dp::start_floor(site, level);
    let mut out = vec![(format!("Descer do andar {start}"), Go::Enter(false))];
    if checkpoint > start {
        out.push((format!("Continuar do andar {checkpoint}"), Go::Enter(true)));
    }
    out
}

fn item_label(item: &str) -> String {
    if item == wk::GOLD { "Ouro".to_string() } else { crate::net::forge::display_label(item) }
}

fn meter(parent: &mut ChildSpawnerCommands, frac: f32, top: Color, bottom: Color) {
    parent.spawn(theme::bar_track(6.0)).with_child(theme::bar_fill(top, bottom, frac));
}

fn row() -> Node {
    Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), row_gap: Val::Px(theme::SPACE_2), flex_wrap: FlexWrap::Wrap, ..default() }
}

fn land(col: &mut ChildSpawnerCommands, t: &Themes, now: u64) {
    col.spawn(theme::section_header("Corrupção"));
    let pct = co::percent(t.level);
    col.spawn(theme::text(if t.level > 0 { format!("{} · {pct}%", co::mood(t.level)) } else { co::mood(0).to_string() }, theme::FONT_BODY, if t.level > 0 { theme::ARCANE } else { panel::GOOD }));
    if t.level > 0 {
        meter(col, pct as f32 / 100.0, Color::srgb(0.82, 0.45, 1.0), Color::srgb(0.42, 0.14, 0.62));
        col.spawn(theme::text(format!("Aqui os monstros dão +{}% de ouro e XP, e há mais elites.", co::reward_pct(t.level) - 100), theme::FONT_LABEL, panel::BODY_TEXT));
        col.spawn(theme::text("Derrote monstros, feche fendas e limpe locais para purificar. Aos 100% surge um chefe.", theme::FONT_LABEL, panel::MUTED_TEXT));
    }
    col.spawn(theme::text(rank_line(t.purity), theme::FONT_LABEL, panel::GOLD_TEXT));
    if t.blessed_until > now {
        col.spawn(theme::text(format!("Bênção: +{}% XP por mais {} min", co::BLESSING_XP_PCT, (t.blessed_until - now).div_ceil(60)), theme::FONT_LABEL, panel::GOOD));
    }
}

fn depths(col: &mut ChildSpawnerCommands, t: &Themes) {
    col.spawn(theme::section_header("Profundezas"));
    if let Some(d) = &t.dive {
        let state = if d.cleared { "limpo".to_string() } else { format!("{} monstros", d.left) };
        col.spawn(theme::text(format!("Andar {} · {state} · {} no grupo", d.floor, d.team), theme::FONT_BODY, panel::HEAD_TEXT));
        col.spawn(row()).with_children(|r| {
            button(r, "Sair das profundezas", ButtonKind::Secondary, true, Click::Go(Go::Leave));
            r.spawn(theme::text("A escadaria no fundo leva ao próximo andar.", theme::FONT_CAPTION, panel::MUTED_TEXT));
        });
    } else {
        let ways = floors(t.cave, t.player_level, t.best.1);
        if ways.is_empty() {
            col.spawn(theme::text("Entre em uma caverna e derrote os guardiões para abrir a descida.", theme::FONT_LABEL, panel::BODY_TEXT));
        }
        col.spawn(row()).with_children(|r| {
            for (label, to) in ways {
                button(r, &label, ButtonKind::Primary, true, Click::Go(to));
            }
        });
    }
    if t.best.0 > 0 {
        col.spawn(theme::text(format!("Seu recorde: andar {}", t.best.0), theme::FONT_LABEL, panel::GOLD_TEXT));
    }
    if !t.records.is_empty() {
        let list: Vec<String> = t.records.iter().enumerate().map(|(i, (who, f))| format!("{}. {who} ({f})", i + 1)).collect();
        col.spawn(theme::text(format!("Mais fundo esta semana: {}", list.join("  ")), theme::FONT_LABEL, panel::MUTED_TEXT));
    }
}

fn village(col: &mut ChildSpawnerCommands, t: &Themes, have: &impl Fn(&str) -> u64, now: u64) {
    let Some(v) = t.village else {
        col.spawn(theme::section_header("Obras da vila"));
        col.spawn(theme::text("Visite uma vila para ajudar nas obras.", theme::FONT_LABEL, panel::BODY_TEXT));
        return;
    };
    col.spawn(theme::section_header(format!("Obras de {}", v.name)));
    col.spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(theme::SPACE_3), row_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|col| {
        for w in wk::ALL {
            let (stage, given) = t.works.get(&wk::key(v.id, w)).cloned().unwrap_or_default();
            col.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2), flex_grow: 1.0, flex_basis: Val::Px(460.0), ..theme::card_node() }, theme::card_paint())).with_children(|c| {
                c.spawn(theme::text(format!("{} · estágio {stage}/{}", w.name(), wk::MAX_STAGE), theme::FONT_BODY, panel::HEAD_TEXT));
                c.spawn(theme::text(w.perk(stage), theme::FONT_LABEL, if stage > 0 { panel::GOOD } else { panel::MUTED_TEXT }));
                if stage < wk::MAX_STAGE {
                    c.spawn(theme::text(format!("Próximo: {}", w.perk(stage + 1)), theme::FONT_LABEL, panel::GOLD_TEXT));
                    meter(c, wk::progress(w, stage, &given), theme::GOLD_BRIGHT, theme::GOLD);
                    for (item, need) in w.needs(stage) {
                        let left = wk::left(w, stage, &given, item);
                        let mine = have(item);
                        c.spawn(row()).with_children(|r| {
                            r.spawn(Node { width: Val::Px(230.0), ..default() }).with_child(theme::text(format!("{} {}/{need} · você tem {mine}", item_label(item), need - left), theme::FONT_LABEL, if left == 0 { panel::GOOD } else { panel::BODY_TEXT }));
                            if left > 0 {
                                for n in wk::steps(item) {
                                    button(r, &format!("Doar {n}"), ButtonKind::Secondary, mine > 0, Click::Donate(w as u8, item, n));
                                }
                            }
                        });
                    }
                }
                if w == Work::Monument && stage > 0 {
                    c.spawn(row()).with_children(|r| {
                        let ready = wk::can_pray(t.prayed_at, now);
                        let label = if ready { "Receber a bênção".to_string() } else { format!("Bênção em {}", crate::housing::sites::wait_text(t.prayed_at + wk::PRAYER_SECS - now)) };
                        button(r, &label, ButtonKind::Arcane, ready, Click::Pray);
                    });
                }
            });
        }
    });
    if !t.donors.is_empty() {
        let list: Vec<String> = t.donors.iter().enumerate().map(|(i, (who, p))| format!("{}. {who} ({p})", i + 1)).collect();
        col.spawn(theme::text(format!("Quem mais ajudou: {}", list.join("  ")), theme::FONT_LABEL, panel::MUTED_TEXT));
    }
}

pub fn rebuild(mut commands: Commands, p: Res<CommandPanel>, t: Res<Themes>, inv: Res<crate::inventory::Inventory>, body: Query<Entity, With<Body>>, mut shown: Local<Option<String>>) {
    if !p.is_open(Tab::World) {
        *shown = None;
        return;
    }
    let now = crate::time_ext::now_unix_secs();
    let have = |item: &str| if item == wk::GOLD { t.gold } else { inv.counts.get(item).copied().unwrap_or(0) };
    let stock: Vec<u64> = t.village.iter().flat_map(|v| wk::ALL.map(|w| (w, t.stage(v.id, w)))).flat_map(|(w, s)| w.needs(s).iter().map(|n| have(n.0))).collect();
    let mut works: Vec<_> = t.works.iter().collect();
    works.sort();
    let key = format!("{:?}", (co::percent(t.level), t.purity, t.blessed_until.saturating_sub(now).div_ceil(60), &t.dive, t.cave, t.best, &t.records, t.village.map(|v| v.id), works, &t.donors, stock, (t.prayed_at, now / 60)));
    if shown.as_ref() == Some(&key) {
        return;
    }
    *shown = Some(key);
    let Ok(body) = body.single() else { return };
    commands.entity(body).despawn_children().with_children(|col| {
        land(col, &t, now);
        depths(col, &t);
        village(col, &t, &have, now);
    });
}

pub fn clicks(q: Query<(&Interaction, &Click), Changed<Interaction>>, mut net: ResMut<Net>, mut p: ResMut<CommandPanel>) {
    for (_, click) in q.iter().filter(|(i, _)| **i == Interaction::Pressed) {
        let tx = net.sender();
        match *click {
            Click::Go(to) => {
                p.close();
                go(&mut net, to);
            }
            Click::Donate(work, item, n) => send_reducer(&mut net, |r| r.donate_then(work, item.to_string(), n, reducer_report("donate", tx, 0))),
            Click::Pray => send_reducer(&mut net, |r| r.pray_then(reducer_report("pray", tx, 0))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_cleared_cave_opens_the_way_down() {
        assert!(floors(None, 30, 1).is_empty() && floors(Some((10, false)), 30, 1).is_empty());
        assert_eq!(floors(Some((10, true)), 30, 1).len(), 1);
        let two = floors(Some((10, true)), 30, 16);
        assert_eq!(two[1], ("Continuar do andar 16".to_string(), Go::Enter(true)));
    }

    #[test]
    fn ranks_name_the_next_step() {
        assert!(rank_line(0).contains("Purificador em 100"));
        assert!(rank_line(2_000).starts_with("Farol do Mundo") && !rank_line(2_000).contains(" em "));
    }

    #[test]
    fn every_material_the_works_ask_for_has_a_name() {
        for w in wk::ALL {
            for s in 0..wk::MAX_STAGE {
                for (item, _) in w.needs(s) {
                    assert!(!item_label(item).is_empty(), "{item}");
                }
            }
        }
    }
}
