use bevy::prelude::*;
use idlecore_core::constellation::{self as cs, Branch};

use super::Themes;
use crate::net::gen::*;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::{Net, NetEvent};
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};
use crate::ui::theme::{self, ButtonKind};

const COLUMN_W: f32 = 186.0;
const CONFIRM_SECS: f64 = 4.0;

#[derive(Component)]
pub struct Body;

#[derive(Component, Clone, Copy)]
pub enum Click {
    Light(u8),
    Reset(u64),
}

pub fn spawn_tab(mut commands: Commands) {
    commands.spawn((
        Name::new("stars_tab"),
        TabContent(Tab::Stars),
        Node { flex_direction: FlexDirection::Column, display: Display::None, ..default() },
        children![(Body, Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_3), ..default() })],
    ));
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

pub fn rebuild(mut commands: Commands, p: Res<CommandPanel>, t: Res<Themes>, body: Query<Entity, With<Body>>, mut shown: Local<Option<(Vec<u8>, u64, bool)>>) {
    if !p.is_open(Tab::Stars) {
        *shown = None;
        return;
    }
    let key = (t.chart.clone(), t.total_xp, t.gold >= cs::reset_cost(&t.chart));
    if shown.as_ref() == Some(&key) {
        return;
    }
    *shown = Some(key);
    let Ok(body) = body.single() else { return };
    commands.entity(body).despawn_children().with_children(|col| {
        col.spawn(theme::text("Constelação", theme::FONT_TITLE, panel::HEAD_TEXT));
        col.spawn(theme::text(headline(t.total_xp, &t.chart), theme::FONT_LABEL, panel::GOLD_TEXT));
        let (_, into, needed) = cs::progress(t.total_xp);
        if needed > 0 {
            col.spawn(theme::bar_track(6.0)).with_child(theme::bar_fill(theme::GOLD_BRIGHT, theme::GOLD, into as f32 / needed as f32));
        }
        col.spawn(Node { column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|row| {
            for b in cs::BRANCHES {
                row.spawn(Node { width: Val::Px(COLUMN_W), flex_grow: 1.0, flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2 + 1.0), ..default() }).with_children(|c| {
                    c.spawn(theme::text(b.label(), theme::FONT_HEADING, branch_color(b)));
                    for (n, node) in cs::NODES.iter().enumerate().filter(|(_, x)| x.branch == b) {
                        let rank = cs::rank(&t.chart, n);
                        let blocked = cs::blocked(t.total_xp, &t.chart, n);
                        c.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(3.0), align_items: AlignItems::FlexStart, ..theme::card_node() }, theme::card_paint())).with_children(|k| {
                            k.spawn(theme::text(format!("{}  {rank}/{}", node.name, node.ranks), theme::FONT_BODY, if rank > 0 { branch_color(b) } else { panel::HEAD_TEXT }));
                            k.spawn(theme::text(cs::effect(&t.chart, n), theme::FONT_CAPTION, if rank > 0 { panel::GOOD } else { panel::MUTED_TEXT }));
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
        if cs::spent(&t.chart) > 0 {
            let cost = cs::reset_cost(&t.chart);
            col.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|r| {
                button(r, &format!("Apagar tudo · {cost} ouro"), ButtonKind::Danger, t.gold >= cost, Click::Reset(cost));
                r.spawn(theme::text("Devolve todas as estrelas para escolher de novo.", theme::FONT_CAPTION, panel::MUTED_TEXT));
            });
        }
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
                net.push(NetEvent::ServerMessage(format!("Clique de novo para apagar as estrelas por {cost} ouro")));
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
