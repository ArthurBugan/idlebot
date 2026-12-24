use std::collections::HashSet;

use bevy::prelude::*;
use idlecore_core::boss_kit as bk;
use spacetimedb_sdk::Table;

use crate::net::gen::{BossHitTableAccess, MobTableAccess, SiteBossTableAccess, WorldBossTableAccess};
use crate::net::plugin::{Net, NetEvent};
use crate::ui::panel;
use crate::ui::theme;

pub const BAR_RANGE: f32 = 90.0;
const PHASE_COLOR: Color = Color::srgb(1.0, 0.82, 0.4);
const PHASE_FLASH_SECS: f32 = 1.8;

#[derive(Component)]
pub struct BossBar;

#[derive(Component)]
struct BossTitle;

#[derive(Component)]
struct BossFill;

#[derive(Component)]
struct BossInfo;

#[derive(Component)]
struct BossPhase;

#[derive(Component)]
struct BossNotch(usize);

#[derive(Clone, Debug, PartialEq)]
pub struct BossView {
    pub mob_id: u64,
    pub name: String,
    pub level: u32,
    pub hp: u32,
    pub max_hp: u32,
    pub pos: Vec2,
    pub server_pos: (f64, f64),
    pub left_secs: Option<u64>,
    pub my_share_pct: u64,
}

pub struct BossHudPlugin;

impl Plugin for BossHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_boss_bar).add_systems(Update, (announce_bosses, update_boss_bar, update_boss_phase));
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
    let view = |mob_id: u64, name: String, level: u32, spot: (f64, f64), left_secs: Option<u64>| {
        let m = conn.db.mob().mob_id().find(&mob_id);
        let (hp, max_hp, sx, sy) = m.map(|m| (m.hp, m.max_hp.max(1), m.position_x, m.position_y)).unwrap_or((0, 1, spot.0, spot.1));
        let hits: Vec<(String, u64)> = conn.db.boss_hit().iter().filter(|h| h.mob_id == mob_id).map(|h| (h.player, h.dmg)).collect();
        let total = hits.iter().map(|h| h.1).sum();
        let mine = hits.iter().filter(|h| h.0 == me).map(|h| h.1).sum();
        BossView {
            mob_id,
            name,
            level,
            hp,
            max_hp,
            pos: crate::floating_origin::server_to_local(sx, sy),
            server_pos: (sx, sy),
            left_secs,
            my_share_pct: share_pct(mine, total),
        }
    };
    let mut all: Vec<BossView> = conn.db.world_boss().iter().map(|b| view(b.mob_id, b.name, b.level, (b.x, b.y), Some(b.expires_at.saturating_sub(now)))).collect();
    all.extend(conn.db.site_boss().iter().map(|b| view(b.mob_id, b.name, b.level, (b.x, b.y), None)));
    all
}

fn announce_bosses(mut seen: Local<HashSet<u64>>, mut events: Local<Vec<String>>, time: Res<Time>, mut t: Local<f32>, mut net_mut: ResMut<Net>) {
    *t += time.delta_secs();
    if *t < 1.0 {
        return;
    }
    *t = 0.0;
    events.clear();
    for b in bosses(&net_mut) {
        if b.left_secs.is_some() && seen.insert(b.mob_id) {
            events.push(format!("Chefe de mundo: {} (Nv {}) apareceu! Procure o ponto roxo no minimapa", b.name, b.level));
        }
    }
    for e in events.drain(..) {
        net_mut.push(NetEvent::Notice(e));
    }
}

#[derive(Component)]
struct BossTrail;

fn spawn_boss_bar(mut commands: Commands) {
    let phone = crate::touch::is_touch_device();
    let font = panel::ui_font();
    commands
        .spawn((
            Name::new("boss-bar"),
            BossBar,
            crate::status_hud::GameHud,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(64.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(if phone { -218.0 } else { -240.0 })),
                width: Val::Px(if phone { 436.0 } else { 480.0 }),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: Val::Px(theme::SPACE_2 + 1.0),
                padding: UiRect::new(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_3)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_LG)),
                display: Display::None,
                ..default()
            },
            theme::vgrad(Color::srgba(0.14, 0.07, 0.14, 0.86), Color::srgba(0.06, 0.03, 0.06, 0.86)),
            BorderColor::all(Color::srgba(0.78, 0.48, 0.86, 0.55)),
            Outline::new(Val::Px(1.0), Val::ZERO, theme::INK),
            theme::drop_shadow(),
            Pickable::IGNORE,
        ))
        .with_children(|c| {
            c.spawn(Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), ..default() })
                .with_children(|h| {
                    h.spawn((
                        Node { width: Val::Px(7.0), height: Val::Px(7.0), ..default() },
                        BackgroundColor(Color::srgb(0.95, 0.62, 1.0)),
                        UiTransform::from_rotation(Rot2::degrees(45.0)),
                    ));
                    h.spawn((
                        BossTitle,
                        Text::new(""),
                        TextFont { font: font.clone().into(), font_size: theme::FONT_TITLE.into(), ..default() },
                        TextColor(Color::srgb(1.0, 0.86, 1.0)),
                        theme::deep_shadow(),
                    ));
                    h.spawn((
                        Node { width: Val::Px(7.0), height: Val::Px(7.0), ..default() },
                        BackgroundColor(Color::srgb(0.95, 0.62, 1.0)),
                        UiTransform::from_rotation(Rot2::degrees(45.0)),
                    ));
                });
            c.spawn(theme::bar_track(14.0)).with_children(|track| {
                track.spawn(theme::bar_trail(Color::srgb(1.0, 0.92, 0.75))).insert(BossTrail);
                track.spawn((BossFill, theme::bar_fill(Color::srgb(0.88, 0.36, 0.92), Color::srgb(0.48, 0.12, 0.56), 1.0)));
                for i in 1..3 {
                    track.spawn((
                        BossNotch(i),
                        Node { position_type: PositionType::Absolute, top: Val::Px(0.0), bottom: Val::Px(0.0), width: Val::Px(2.0), ..default() },
                        BackgroundColor(Color::srgba(1.0, 0.92, 0.7, 0.85)),
                    ));
                }
            });
            c.spawn((
                BossPhase,
                Text::new(""),
                TextFont { font: font.clone().into(), font_size: theme::FONT_LABEL.into(), ..default() },
                TextColor(PHASE_COLOR),
                TextLayout::justify(Justify::Center),
                panel::text_shadow(),
            ));
            c.spawn((
                BossInfo,
                Text::new(""),
                TextFont { font: font.into(), font_size: theme::FONT_LABEL.into(), ..default() },
                TextColor(panel::BODY_TEXT),
                TextLayout::justify(Justify::Center),
                panel::text_shadow(),
            ));
        });
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn update_boss_bar(
    net: Res<Net>,
    time: Res<Time>,
    mut t: Local<f32>,
    mut last_boss: Local<Option<u64>>,
    panel_state: Res<panel::CommandPanel>,
    player: Query<&crate::player::ClientPlayer>,
    mut bar: Query<&mut Node, With<BossBar>>,
    mut fill: Query<&mut theme::SmoothFill, With<BossFill>>,
    mut trail: Query<&mut theme::TrailFill, With<BossTrail>>,
    mut title: Query<&mut Text, (With<BossTitle>, Without<BossInfo>)>,
    mut info: Query<&mut Text, (With<BossInfo>, Without<BossTitle>)>,
    party: Query<(), (With<crate::party_hud::PartyFrame>, With<Children>)>,
) {
    *t += time.delta_secs();
    if *t < 0.1 {
        return;
    }
    *t = 0.0;
    let Ok(me) = player.single() else { return };
    let here = me.position.truncate();
    let near = bosses(&net).into_iter().filter(|b| b.hp > 0 && b.pos.distance(here) <= BAR_RANGE).min_by(|a, b| a.pos.distance(here).total_cmp(&b.pos.distance(here)));
    let Ok(mut node) = bar.single_mut() else { return };
    let want = if near.is_some() && !panel_state.open { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
    let top = Val::Px(crate::status_hud::plate_top(crate::touch::is_touch_device(), !party.is_empty()));
    if node.top != top {
        node.top = top;
    }
    let Some(b) = near else {
        *last_boss = None;
        return;
    };
    let frac = b.hp as f32 / b.max_hp as f32;
    let fresh = *last_boss != Some(b.mob_id);
    *last_boss = Some(b.mob_id);
    if let Ok(mut f) = fill.single_mut() {
        if fresh {
            *f = theme::SmoothFill::at(frac);
        } else {
            f.set(frac);
        }
    }
    if let Ok(mut tr) = trail.single_mut() {
        if fresh {
            *tr = theme::TrailFill { target: frac, shown: frac, hold: 0.0 };
        } else {
            tr.set(frac);
        }
    }
    if let Ok(mut tx) = title.single_mut() {
        let want = format!("{} · Nv {}", b.name, b.level);
        if tx.0 != want {
            tx.0 = want;
        }
    }
    if let Ok(mut tx) = info.single_mut() {
        let mut want = format!("{} / {}   ·   Sua contribuição: {}%", b.hp, b.max_hp, b.my_share_pct);
        if let Some(left) = b.left_secs {
            want.push_str(&stay_text(left));
        }
        if tx.0 != want {
            tx.0 = want;
        }
    }
}

fn update_boss_phase(
    net: Res<Net>,
    time: Res<Time>,
    mut last: Local<Option<(u64, usize)>>,
    mut flash: Local<f32>,
    player: Query<&crate::player::ClientPlayer>,
    mut line: Query<(&mut Text, &mut TextColor, &mut UiTransform), With<BossPhase>>,
    mut notches: Query<(&BossNotch, &mut Node)>,
) {
    *flash = (*flash - time.delta_secs()).max(0.0);
    let (Ok(me), Ok((mut text, mut color, mut xf))) = (player.single(), line.single_mut()) else { return };
    let here = me.position.truncate();
    let near = bosses(&net).into_iter().filter(|b| b.hp > 0 && b.pos.distance(here) <= BAR_RANGE).min_by(|a, b| a.pos.distance(here).total_cmp(&b.pos.distance(here)));
    let Some(b) = near else {
        *last = None;
        return;
    };
    let kit = bk::kit_for(&b.name);
    let phase = kit.phase_at(b.hp, b.max_hp);
    if last.is_some_and(|l| l.0 == b.mob_id && l.1 < phase) {
        *flash = PHASE_FLASH_SECS;
    }
    *last = Some((b.mob_id, phase));
    let want = bk::phase_label(kit, b.hp, b.max_hp);
    if text.0 != want {
        text.0 = want;
    }
    let k = *flash / PHASE_FLASH_SECS;
    let blink = if (*flash * 6.0) as u32 % 2 == 1 { Color::WHITE } else { PHASE_COLOR };
    color.set_if_neq(TextColor(blink));
    xf.set_if_neq(UiTransform::from_scale(Vec2::splat(1.0 + 0.35 * k)));
    for (n, mut node) in &mut notches {
        let at = Val::Percent(kit.phases[n.0].from_pct as f32);
        if node.left != at {
            node.left = at;
        }
    }
}

fn stay_text(left: u64) -> String {
    if left == 0 { "   ·   fica até o fim da luta".to_string() } else { format!("   ·   some em {}", fmt_left(left)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_boss_past_its_time_stays_for_the_fight() {
        assert!(stay_text(0).contains("fim da luta"));
        assert!(stay_text(61).contains("some em"));
    }

    #[test]
    fn share_and_time_format() {
        assert_eq!(share_pct(0, 0), 0);
        assert_eq!(share_pct(25, 100), 25);
        assert_eq!(share_pct(1, 3), 33);
        assert_eq!(fmt_left(125), "2:05");
        assert_eq!(fmt_left(0), "0:00");
    }
}
