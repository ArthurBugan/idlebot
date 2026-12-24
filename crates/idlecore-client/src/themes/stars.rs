use bevy::prelude::*;
use idlecore_core::constellation::{self as cs, Branch};

use super::Themes;
use crate::net::gen::*;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::{Net, NetEvent};
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};
use crate::ui::kit;
use crate::ui::theme::{self, ButtonKind};

const CONFIRM_SECS: f64 = 4.0;

#[derive(Component)]
pub struct Body;

#[derive(Component, Clone, Copy)]
pub enum Click {
    Light(u8),
    Reset(u64),
}

pub fn spawn_tab(mut commands: Commands) {
    commands.spawn((Name::new("stars_tab"), TabContent(Tab::Stars), kit::tab_root())).with_children(|tab| {
        super::talents::spawn_switch(tab);
        tab.spawn((super::talents::Side(false), super::talents::Body, kit::fill_column(theme::SPACE_3)));
        tab.spawn((super::talents::Side(true), Body, Node { display: Display::None, ..kit::fill_column(theme::SPACE_3) }));
    });
}

pub fn button(parent: &mut ChildSpawnerCommands, label: &str, kind: ButtonKind, enabled: bool, click: impl Bundle) {
    let mut b = parent.spawn((theme::button_node(), theme::button_paint(kind, enabled), children![theme::button_label(label, kind, enabled)]));
    if enabled {
        b.insert((Interaction::default(), click));
    }
}

pub fn branch_color(b: Branch) -> Color {
    match b {
        Branch::Blade => Color::srgb(1.0, 0.52, 0.42),
        Branch::Shield => Color::srgb(0.50, 0.74, 1.0),
        Branch::Wind => Color::srgb(0.56, 0.95, 0.80),
        Branch::Harvest => Color::srgb(1.0, 0.84, 0.38),
    }
}

pub fn headline(total_xp: u64, chart: &[u8]) -> String {
    let (stars, into, needed) = cs::progress(total_xp);
    if total_xp < cs::cap_xp() {
        return format!("As estrelas começam no nível {}. Depois dele, toda a XP vira estrelas.", idlecore_core::zones::LEVEL_CAP);
    }
    let free = cs::free(total_xp, chart);
    let mine = if free == 1 { "1 estrela livre".to_string() } else { format!("{free} estrelas livres") };
    if needed == 0 { format!("{mine} · {stars}/{} conquistadas", cs::MAX_STARS) } else { format!("{mine} · próxima em {} XP", needed - into) }
}

pub fn rebuild(mut commands: Commands, p: Res<CommandPanel>, t: Res<Themes>, body: Query<Entity, With<Body>>, icons: Option<Res<crate::inventory::ItemIcons>>, mut shown: Local<Option<(Vec<u8>, u64, bool, bool)>>) {
    if !p.is_open(Tab::Stars) {
        *shown = None;
        return;
    }
    let key = (t.chart.clone(), t.total_xp, t.gold >= cs::reset_cost(&t.chart), icons.is_some());
    if shown.as_ref() == Some(&key) {
        return;
    }
    *shown = Some(key);
    let Ok(body) = body.single() else { return };
    let icons = icons.as_deref();
    commands.entity(body).despawn_children().with_children(|col| {
        let (stars, into, needed) = cs::progress(t.total_xp);
        let level = if t.total_xp < cs::cap_xp() { t.total_xp as f32 / cs::cap_xp() as f32 } else if needed > 0 { into as f32 / needed as f32 } else { 1.0 };
        col.spawn((Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_4), padding: UiRect::all(Val::Px(theme::SPACE_4 - 2.0)), flex_shrink: 0.0, ..theme::card_node() }, theme::vgrad(Color::srgba(0.20, 0.14, 0.32, 0.55), Color::srgba(0.10, 0.07, 0.18, 0.55)), BorderColor::all(theme::ARCANE.with_alpha(0.45)))).with_children(|h| {
            h.spawn(kit::well(56.0)).with_children(|w| kit::icon(w, icons, crate::food_art::ARCANE_ICON, 40.0, true));
            h.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), row_gap: Val::Px(theme::SPACE_2), ..default() }).with_children(|c| {
                c.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|r| {
                    r.spawn(theme::text("Constelação", theme::FONT_TITLE, panel::HEAD_TEXT));
                    r.spawn(kit::pill(if stars == 0 { format!("Nível {} de {}", t.player_level, idlecore_core::zones::LEVEL_CAP) } else { format!("{} de {stars} estrelas acesas", cs::spent(&t.chart)) }, theme::ARCANE));
                });
                c.spawn(theme::bar_track(9.0)).with_child(theme::bar_fill(Color::srgb(0.86, 0.70, 1.0), Color::srgb(0.46, 0.26, 0.78), level));
                c.spawn(theme::text(headline(t.total_xp, &t.chart), theme::FONT_LABEL, panel::GOLD_TEXT));
            });
            if cs::spent(&t.chart) > 0 {
                let cost = cs::reset_cost(&t.chart);
                h.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(theme::SPACE_2), ..default() }).with_children(|r| {
                    button(r, &format!("Apagar tudo · {cost} ouro"), ButtonKind::Danger, t.gold >= cost, Click::Reset(cost));
                    r.spawn(theme::text("Devolve todas as estrelas", theme::FONT_CAPTION, panel::MUTED_TEXT));
                });
            }
        });
        col.spawn(kit::pane_row()).with_children(|row| {
            for b in cs::BRANCHES {
                let color = branch_color(b);
                let lit: u32 = cs::NODES.iter().enumerate().filter(|(_, x)| x.branch == b).map(|(n, _)| cs::rank(&t.chart, n)).sum();
                row.spawn((kit::pane_node(1.0), theme::vgrad(color.with_alpha(0.10), Color::srgba(0.0, 0.0, 0.0, 0.18)), BorderColor::all(color.with_alpha(0.35)))).with_children(|c| {
                    c.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|h| {
                        h.spawn(theme::text(b.label(), theme::FONT_TITLE, color));
                        h.spawn(theme::text(lit.to_string(), theme::FONT_HEADING, color));
                    });
                    for (n, node) in cs::NODES.iter().enumerate().filter(|(_, x)| x.branch == b) {
                        let rank = cs::rank(&t.chart, n);
                        let blocked = cs::blocked(t.total_xp, &t.chart, n);
                        c.spawn((Node { row_gap: Val::Px(theme::SPACE_2 + 1.0), justify_content: JustifyContent::Center, align_items: AlignItems::FlexStart, flex_grow: 1.0, flex_basis: Val::Px(0.0), ..theme::card_node() }, theme::vgrad(theme::CARD_TOP, theme::CARD_BOTTOM), BorderColor::all(if rank > 0 { color.with_alpha(0.7) } else { theme::CARD_BORDER }))).with_children(|k| {
                            k.spawn(Node { width: Val::Percent(100.0), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|r| {
                                r.spawn(theme::text(node.name, theme::FONT_HEADING, if rank > 0 { color } else { panel::HEAD_TEXT }));
                                kit::pips(r, rank, u32::from(node.ranks), color);
                            });
                            k.spawn(theme::text(cs::effect(&t.chart, n), theme::FONT_LABEL, if rank > 0 { panel::GOOD } else { panel::BODY_TEXT }));
                            match &blocked {
                                None => button(k, "Acender", ButtonKind::Primary, true, Click::Light(n as u8)),
                                Some(why) => {
                                    k.spawn(theme::text(why.clone(), theme::FONT_CAPTION, panel::MUTED_TEXT));
                                }
                            }
                        });
                    }
                });
            }
        });
    });
}

pub fn clicks(time: Res<Time>, q: Query<(&Interaction, &Click), Changed<Interaction>>, mut net: ResMut<Net>, mut asked: Local<f64>) {
    let now = time.elapsed_secs_f64();
    for (_, click) in q.iter().filter(|(i, _)| **i == Interaction::Pressed) {
        let tx = net.sender();
        match *click {
            Click::Light(n) => send_reducer(&mut net, |r| r.light_star_then(n, reducer_report("star", tx, 0))),
            Click::Reset(cost) if now - *asked > CONFIRM_SECS || *asked == 0.0 => {
                *asked = now;
                net.push(NetEvent::Notice(format!("Clique de novo para apagar as estrelas por {cost} ouro")));
            }
            Click::Reset(_) => {
                *asked = 0.0;
                send_reducer(&mut net, |r| r.reset_stars_then(reducer_report("star_reset", tx, 0)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_headline_follows_the_journey() {
        assert!(headline(0, &[]).contains("nível 60"));
        let one = cs::cap_xp() + cs::star_cost(0);
        assert!(headline(one, &[]).starts_with("1 estrela livre · próxima em"));
        assert!(headline(one, &[1]).starts_with("0 estrelas livres"));
        assert!(headline(u64::MAX / 2, &[]).contains("60/60"));
    }
}
