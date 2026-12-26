use bevy::prelude::*;
use idlecore_core::corruption as co;
use idlecore_core::depths as dp;
use idlecore_core::works::{self as wk, Work};

use super::{go, Go, Themes};
use crate::net::gen::*;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};
use crate::inventory::ItemIcons;
use crate::ui::kit;
use crate::ui::theme::{self, spawn_button, ButtonKind};

#[derive(Component)]
pub struct Body;

#[derive(Component, Clone, Copy)]
pub enum Click {
    Go(Go),
    Donate(u8, &'static str, u64),
    Pray,
}

pub fn spawn_tab(mut commands: Commands) {
    commands.spawn((Name::new("world_tab"), TabContent(Tab::World), kit::tab_root())).with_child((Body, kit::fill_column(theme::SPACE_3)));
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

fn half(share: f32) -> Node {
    Node { flex_shrink: 0.0, ..kit::pane_node(share) }
}

fn facts() -> Node {
    Node { column_gap: Val::Px(theme::SPACE_3 - 2.0), flex_grow: 1.0, min_height: Val::Px(46.0), ..default() }
}

fn land(col: &mut ChildSpawnerCommands, t: &Themes, now: u64) {
    let pct = co::percent(t.level);
    let color = if t.level > 0 { theme::ARCANE } else { theme::GOOD };
    col.spawn(kit::title("Corrupção daqui"));
    col.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|r| {
        r.spawn(theme::text(co::mood(t.level), theme::FONT_TITLE, color));
        r.spawn(kit::pill(format!("{pct}%"), color));
    });
    meter(col, pct as f32 / 100.0, Color::srgb(0.82, 0.45, 1.0), Color::srgb(0.42, 0.14, 0.62));
    let line = if t.level > 0 {
        format!("Os monstros dão +{}% de ouro e XP, e há mais elites. Aos 100% surge um chefe.", co::reward_pct(t.level) - 100)
    } else {
        "Nada a purificar. Áreas roxas no mapa valem mais ouro e XP.".to_string()
    };
    col.spawn(theme::text(line, theme::FONT_LABEL, theme::TEXT_BODY));
    col.spawn(facts()).with_children(|r| {
        kit::fact(r, "Seu título", co::RANKS[co::rank(t.purity)].1, theme::TEXT_GOLD);
        kit::fact(r, "Purificação", co::next_rank(t.purity).map_or(t.purity.to_string(), |(at, _)| format!("{} de {at}", t.purity)), theme::TEXT_TITLE);
        if t.blessed_until > now {
            kit::fact(r, "Bênção", format!("+{}% XP · {} min", co::BLESSING_XP_PCT, (t.blessed_until - now).div_ceil(60)), theme::GOOD);
        } else {
            kit::fact(r, "Bênção", "Nenhuma", theme::TEXT_MUTED);
        }
    });
    let next = co::next_rank(t.purity).map_or("Você chegou ao título mais alto.".to_string(), |(_, name)| format!("Feche fendas e derrote monstros corrompidos para virar {name}."));
    col.spawn(theme::text(next, theme::FONT_CAPTION, theme::TEXT_MUTED));
}

fn depths(col: &mut ChildSpawnerCommands, t: &Themes) {
    col.spawn(kit::title("Profundezas"));
    let ways = floors(t.cave, t.player_level, t.best.1);
    let (state, line) = match &t.dive {
        Some(d) => (format!("Andar {}", d.floor), if d.cleared { "Andar limpo: a escadaria no fundo leva ao próximo.".to_string() } else { format!("Faltam {} monstros · {} no grupo", d.left, d.team) }),
        None if ways.is_empty() => ("Descida fechada".to_string(), "Entre em uma caverna e derrote os guardiões para abrir a descida.".to_string()),
        None => ("Descida aberta".to_string(), "Escolha de onde começar. O grupo desce junto.".to_string()),
    };
    let floor = t.dive.as_ref().map_or(t.best.0 + 1, |d| d.floor);
    let boss = floor.div_ceil(dp::BOSS_EVERY) * dp::BOSS_EVERY;
    col.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|r| {
        r.spawn(theme::text(state, theme::FONT_TITLE, if t.dive.is_some() || !ways.is_empty() { theme::GOOD } else { theme::TEXT_TITLE }));
        r.spawn(kit::pill(match boss - floor {
            0 => "Chefe neste andar".to_string(),
            n => format!("Chefe em {n} andar{}", if n == 1 { "" } else { "es" }),
        }, theme::GOLD_BRIGHT));
    });
    meter(col, (floor - 1) as f32 % dp::BOSS_EVERY as f32 / dp::BOSS_EVERY as f32, theme::GOLD_BRIGHT, theme::GOLD);
    col.spawn(theme::text(line, theme::FONT_LABEL, theme::TEXT_BODY));
    if t.dive.is_some() || !ways.is_empty() {
        col.spawn(row()).with_children(|r| {
            if t.dive.is_some() {
                spawn_button(r, "Sair das profundezas", ButtonKind::Secondary, true, Click::Go(Go::Leave));
                return;
            }
            for (label, to) in ways {
                spawn_button(r, &label, ButtonKind::Primary, true, Click::Go(to));
            }
        });
    }
    col.spawn(facts()).with_children(|r| {
        kit::fact(r, "Seu recorde", if t.best.0 > 0 { format!("Andar {}", t.best.0) } else { "Nenhum".to_string() }, theme::TEXT_GOLD);
        kit::fact(r, "Próximo chefe", format!("Andar {boss}"), theme::TEXT_TITLE);
        kit::fact(r, "Prêmio do chefe", format!("{} ouro", dp::reward(boss).gold), theme::TEXT_TITLE);
    });
    let list: Vec<String> = t.records.iter().take(3).enumerate().map(|(i, (who, f))| format!("{}. {who} ({f})", i + 1)).collect();
    col.spawn(theme::text(if list.is_empty() { "Ninguém desceu esta semana. Seja quem abre a lista.".to_string() } else { format!("Mais fundo esta semana: {}", list.join("  ")) }, theme::FONT_CAPTION, theme::TEXT_MUTED));
}

fn works_guide(col: &mut ChildSpawnerCommands, icons: Option<&ItemIcons>) {
    col.spawn(kit::title("Obras das vilas"));
    col.spawn(theme::text("Visite uma vila e doe materiais ou ouro. Cada obra tem três estágios e ajuda todos os jogadores.", theme::FONT_LABEL, theme::TEXT_BODY));
    col.spawn(kit::pane_row()).with_children(|r| {
        for w in wk::ALL {
            r.spawn((Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), justify_content: JustifyContent::SpaceBetween, padding: UiRect::axes(Val::Px(theme::SPACE_4 - 2.0), Val::Px(theme::SPACE_3)), ..theme::card_node() }, theme::card_paint())).with_children(|c| {
                c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|h| {
                    h.spawn(kit::well(34.0)).with_children(|b| kit::icon(b, icons, work_icon(w), 24.0, true));
                    h.spawn((theme::text(w.name(), theme::FONT_HEADING, theme::TEXT_TITLE), Node { flex_shrink: 1.0, min_width: Val::Px(0.0), ..default() }));
                });
                for s in 1..=wk::MAX_STAGE {
                    c.spawn((
                        Node { flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, flex_grow: 1.0, padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_1)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM)), ..default() },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.22)),
                    ))
                    .with_children(|l| {
                        l.spawn(theme::text(format!("Estágio {s}"), 10.0, theme::TEXT_GOLD));
                        l.spawn(theme::text(short_perk(w, s), theme::FONT_CAPTION, theme::TEXT_BODY));
                    });
                }
            });
        }
    });
}

pub fn short_perk(w: Work, s: u8) -> String {
    match (w, s) {
        (Work::Forge, 1) => "Fornalha".to_string(),
        (Work::Forge, 2) => "Fornalha e bigorna".to_string(),
        (Work::Forge, _) => format!("Aprimorar −{}% de ouro", wk::UPGRADE_CUT_PCT),
        (Work::Market, s) => format!("Taxa de venda: {}%", wk::market_fee_pct(s)),
        (Work::Greenhouse, s) => format!("Plantas {}% mais rápidas", wk::growth_cut_pct(s)),
        (Work::Wall, s) => format!("Corrupção {}% mais lenta", wk::wall_slow_pct(s)),
        (Work::Monument, s) => format!("+{}% XP por {} min", co::BLESSING_XP_PCT, wk::prayer_minutes(s)),
    }
}

fn work_icon(w: Work) -> &'static str {
    use idlecore_core::crafting as cr;
    match w {
        Work::Forge => cr::ANVIL,
        Work::Market => cr::GOLD_INGOT,
        Work::Greenhouse => "Wheat",
        Work::Wall => cr::STONE,
        Work::Monument => crate::food_art::ARCANE_ICON,
    }
}

fn village(col: &mut ChildSpawnerCommands, t: &Themes, have: &impl Fn(&str) -> u64, now: u64, icons: Option<&ItemIcons>) {
    let Some(v) = t.village else {
        works_guide(col, icons);
        return;
    };
    col.spawn(kit::title(format!("Obras de {}", v.name)));
    col.spawn((panel::scroll_area(), Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, align_content: AlignContent::FlexStart, column_gap: Val::Px(theme::SPACE_3), row_gap: Val::Px(theme::SPACE_3), ..kit::fill_list() })).with_children(|col| {
        for w in wk::ALL {
            let (stage, given) = t.works.get(&wk::key(v.id, w)).cloned().unwrap_or_default();
            col.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2), flex_grow: 1.0, flex_shrink: 1.0, flex_basis: Val::Px(440.0), ..theme::card_node() }, theme::card_paint())).with_children(|c| {
                c.spawn(theme::text(format!("{} · estágio {stage}/{}", w.name(), wk::MAX_STAGE), theme::FONT_BODY, theme::TEXT_TITLE));
                c.spawn(theme::text(w.perk(stage), theme::FONT_LABEL, if stage > 0 { theme::GOOD } else { theme::TEXT_MUTED }));
                if stage < wk::MAX_STAGE {
                    c.spawn(theme::text(format!("Próximo: {}", w.perk(stage + 1)), theme::FONT_LABEL, theme::TEXT_GOLD));
                    meter(c, wk::progress(w, stage, &given), theme::GOLD_BRIGHT, theme::GOLD);
                    for (item, need) in w.needs(stage) {
                        let left = wk::left(w, stage, &given, item);
                        let mine = have(item);
                        c.spawn(row()).with_children(|r| {
                            r.spawn(Node { width: Val::Px(230.0), ..default() }).with_child(theme::text(format!("{} {}/{need} · você tem {mine}", item_label(item), need - left), theme::FONT_LABEL, if left == 0 { theme::GOOD } else { theme::TEXT_BODY }));
                            if left > 0 {
                                for n in wk::steps(item) {
                                    spawn_button(r, &format!("Doar {n}"), ButtonKind::Secondary, mine > 0, Click::Donate(w as u8, item, n));
                                }
                            }
                        });
                    }
                }
                if w == Work::Monument && stage > 0 {
                    c.spawn(row()).with_children(|r| {
                        let ready = wk::can_pray(t.prayed_at, now);
                        let label = if ready { "Receber a bênção".to_string() } else { format!("Bênção em {}", crate::housing::sites::wait_text(t.prayed_at + wk::PRAYER_SECS - now)) };
                        spawn_button(r, &label, ButtonKind::Arcane, ready, Click::Pray);
                    });
                }
            });
        }
    });
    if !t.donors.is_empty() {
        let list: Vec<String> = t.donors.iter().enumerate().map(|(i, (who, p))| format!("{}. {who} ({p})", i + 1)).collect();
        col.spawn(theme::text(format!("Quem mais ajudou: {}", list.join("  ")), theme::FONT_LABEL, theme::TEXT_MUTED));
    }
}

pub fn rebuild(mut commands: Commands, p: Res<CommandPanel>, t: Res<Themes>, inv: Res<crate::inventory::Inventory>, icons: Option<Res<ItemIcons>>, body: Query<Entity, With<Body>>, mut shown: Local<Option<String>>) {
    if !p.is_open(Tab::World) {
        *shown = None;
        return;
    }
    let now = crate::time_ext::now_unix_secs();
    let have = |item: &str| if item == wk::GOLD { t.gold } else { inv.counts.get(item).copied().unwrap_or(0) };
    let stock: Vec<u64> = t.village.iter().flat_map(|v| wk::ALL.map(|w| (w, t.stage(v.id, w)))).flat_map(|(w, s)| w.needs(s).iter().map(|n| have(n.0))).collect();
    let mut works: Vec<_> = t.works.iter().collect();
    works.sort();
    let key = format!("{:?}", (co::percent(t.level), t.purity, t.blessed_until.saturating_sub(now).div_ceil(60), &t.dive, t.cave, t.best, &t.records, t.village.map(|v| v.id), works, &t.donors, stock, (t.prayed_at, now / 60, icons.is_some())));
    if shown.as_ref() == Some(&key) {
        return;
    }
    *shown = Some(key);
    let Ok(body) = body.single() else { return };
    commands.entity(body).despawn_children().with_children(|col| {
        let icons = icons.as_deref();
        col.spawn(Node { column_gap: Val::Px(theme::SPACE_3), flex_shrink: 0.0, min_height: Val::Px(if t.village.is_some() { 0.0 } else { 204.0 }), ..default() }).with_children(|top| {
            top.spawn((half(1.0), kit::pane_paint())).with_children(|c| land(c, &t, now));
            top.spawn((half(1.0), kit::pane_paint())).with_children(|c| depths(c, &t));
        });
        col.spawn((kit::pane_node(1.0), kit::pane_paint())).with_children(|c| village(c, &t, &have, now, icons));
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
    fn every_stage_of_every_work_has_a_short_perk() {
        for w in wk::ALL {
            let lines: Vec<String> = (1..=wk::MAX_STAGE).map(|s| short_perk(w, s)).collect();
            assert!(lines.iter().all(|l| !l.is_empty() && l.chars().count() <= 26), "{lines:?}");
            assert!(lines.windows(2).all(|p| p[0] != p[1]));
        }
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
