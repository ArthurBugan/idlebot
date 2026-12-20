use std::collections::HashSet;

use bevy::prelude::*;
use spacetimedb_sdk::Table;

use crate::net::gen::{BossHitTableAccess, MobTableAccess, WorldBossTableAccess};
use crate::net::plugin::{Net, NetEvent};
use crate::ui::panel;

pub const BAR_RANGE: f32 = 90.0;

#[derive(Component)]
struct BossBar;

#[derive(Component)]
struct BossTitle;

#[derive(Component)]
struct BossFill;

#[derive(Component)]
struct BossInfo;

#[derive(Clone, Debug, PartialEq)]
pub struct BossView {
    pub mob_id: u64,
    pub name: String,
    pub level: u32,
    pub hp: u32,
    pub max_hp: u32,
    pub pos: Vec2,
    pub server_pos: (f64, f64),
    pub left_secs: u64,
    pub my_share_pct: u64,
}

pub struct BossHudPlugin;

impl Plugin for BossHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_boss_bar).add_systems(Update, (announce_bosses, update_boss_bar));
    }
}

pub fn share_pct(mine: u64, total: u64) -> u64 {
    if total == 0 {
        0
    } else {
        mine * 100 / total
    }
}

pub fn fmt_left(secs: u64) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

pub fn bosses(net: &Net) -> Vec<BossView> {
    let me = net.address.clone().unwrap_or_default();
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return Vec::new() };
    let now = crate::time_ext::now_unix_secs();
    conn.db
        .world_boss()
        .iter()
        .map(|b| {
            let m = conn.db.mob().mob_id().find(&b.mob_id);
            let (hp, max_hp, sx, sy) = m.map(|m| (m.hp, m.max_hp.max(1), m.position_x, m.position_y)).unwrap_or((0, 1, b.x, b.y));
            let hits: Vec<(String, u64)> = conn.db.boss_hit().iter().filter(|h| h.mob_id == b.mob_id).map(|h| (h.player, h.dmg)).collect();
            let total = hits.iter().map(|h| h.1).sum();
            let mine = hits.iter().filter(|h| h.0 == me).map(|h| h.1).sum();
            BossView {
                mob_id: b.mob_id,
                name: b.name,
                level: b.level,
                hp,
                max_hp,
                pos: crate::floating_origin::server_to_local(sx, sy),
                server_pos: (sx, sy),
                left_secs: b.expires_at.saturating_sub(now),
                my_share_pct: share_pct(mine, total),
            }
        })
        .collect()
}

fn announce_bosses(mut seen: Local<HashSet<u64>>, mut events: Local<Vec<String>>, time: Res<Time>, mut t: Local<f32>, mut net_mut: ResMut<Net>) {
    *t += time.delta_secs();
    if *t < 1.0 {
        return;
    }
    *t = 0.0;
    events.clear();
    for b in bosses(&net_mut) {
        if seen.insert(b.mob_id) {
            events.push(format!("Chefe de mundo: {} (Nv {}) apareceu! Procure o ponto roxo no minimapa", b.name, b.level));
        }
    }
    for e in events.drain(..) {
        net_mut.push(NetEvent::ServerMessage(e));
    }
}

fn spawn_boss_bar(mut commands: Commands) {
    let font = panel::ui_font();
    commands
        .spawn((
            Name::new("boss-bar"),
            BossBar,
            crate::status_hud::GameHud,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(72.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-220.0)),
                width: Val::Px(440.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(4.0),
                display: Display::None,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|c| {
            c.spawn((
                BossTitle,
                Text::new(""),
                TextFont { font: font.clone().into(), font_size: 17.0.into(), ..default() },
                TextColor(Color::srgb(0.95, 0.75, 1.0)),
                TextShadow { color: Color::BLACK, offset: Vec2::new(2.0, 2.0) },
            ));
            c.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(12.0),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.02, 0.06, 0.85)),
                BorderColor::all(Color::srgb(0.45, 0.25, 0.5)),
            ))
            .with_child((
                BossFill,
                Node { width: Val::Percent(100.0), height: Val::Percent(100.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() },
                BackgroundColor(Color::srgb(0.72, 0.22, 0.75)),
            ));
            c.spawn((
                BossInfo,
                Text::new(""),
                TextFont { font: font.into(), font_size: 12.0.into(), ..default() },
                TextColor(panel::BODY_TEXT),
                panel::text_shadow(),
            ));
        });
}

#[allow(clippy::type_complexity)]
fn update_boss_bar(
    net: Res<Net>,
    time: Res<Time>,
    mut t: Local<f32>,
    player: Query<&crate::player::ClientPlayer>,
    mut bar: Query<&mut Node, (With<BossBar>, Without<BossFill>)>,
    mut fill: Query<&mut Node, (With<BossFill>, Without<BossBar>)>,
    mut title: Query<&mut Text, (With<BossTitle>, Without<BossInfo>)>,
    mut info: Query<&mut Text, (With<BossInfo>, Without<BossTitle>)>,
) {
    *t += time.delta_secs();
    if *t < 0.2 {
        return;
    }
    *t = 0.0;
    let Ok(me) = player.single() else { return };
    let here = me.position.truncate();
    let near = bosses(&net).into_iter().filter(|b| b.hp > 0 && b.pos.distance(here) <= BAR_RANGE).min_by(|a, b| a.pos.distance(here).total_cmp(&b.pos.distance(here)));
    let Ok(mut node) = bar.single_mut() else { return };
    let want = if near.is_some() { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
    let Some(b) = near else { return };
    if let Ok(mut f) = fill.single_mut() {
        let w = Val::Percent(b.hp as f32 * 100.0 / b.max_hp as f32);
        if f.width != w {
            f.width = w;
        }
    }
    if let Ok(mut tx) = title.single_mut() {
        let want = format!("{} · Nv {}", b.name, b.level);
        if tx.0 != want {
            tx.0 = want;
        }
    }
    if let Ok(mut tx) = info.single_mut() {
        let want = format!("Sua contribuição: {}% · some em {}", b.my_share_pct, fmt_left(b.left_secs));
        if tx.0 != want {
            tx.0 = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_and_time_format() {
        assert_eq!(share_pct(0, 0), 0);
        assert_eq!(share_pct(25, 100), 25);
        assert_eq!(share_pct(1, 3), 33);
        assert_eq!(fmt_left(125), "2:05");
        assert_eq!(fmt_left(0), "0:00");
    }
}
