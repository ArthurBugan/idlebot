use super::*;

pub(super) static TD_SNAPSHOT: std::sync::Mutex<Option<TdSnapshot>> = std::sync::Mutex::new(None);

#[derive(Clone)]
pub(super) struct MobRow {
    pub(super) mob_id: u64,
    pub(super) spawn_at: u64,
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) kind: String,
    pub(super) hp: u32,
    pub(super) ai_state: u8,
    pub(super) state_until_ms: u64,
    pub(super) elite: bool,
    pub(super) boss: bool,
    pub(super) max_hp: u32,
    pub(super) level: u32,
    pub(super) affixes: u8,
    pub(super) slow_until_ms: u64,
    pub(super) poise: u32,
    pub(super) shape: u8,
    pub(super) aim: Vec2,
    pub(super) attack_size: f32,
    pub(super) attack_width: f32,
    pub(super) windup_ms: u32,
    pub(super) face: Option<Vec2>,
}

#[derive(Clone, Debug)]
pub(crate) struct Telegraph {
    pub mob_id: u64,
    pub missile: Missile,
    pub shape: u8,
    pub origin: Vec2,
    pub aim: Vec2,
    pub size: f32,
    pub width: f32,
    pub state_until_ms: u64,
    pub windup_ms: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Missile {
    None,
    Arrow,
    Bomb,
}

pub(crate) fn missile_of(kind: &str, shape: u8) -> Missile {
    use idlecore_core::{action_combat::Shape, mob_ai::Family};
    match (idlecore_core::mob_ai::family(kind), Shape::from_u8(shape)) {
        (Family::Archer, Shape::Line) => Missile::Arrow,
        (Family::Bomber | Family::Healer, Shape::Circle) => Missile::Bomb,
        _ => Missile::None,
    }
}

pub(crate) fn poised(kind: &str, elite: bool) -> bool {
    elite || idlecore_core::action_combat::is_colossal(kind)
}

pub(super) fn poise_bar(poise: u32) -> (f32, f32) {
    let left = 1.0 - clamp_ratio(poise as f32, idlecore_core::fight::POISE_FULL as f32);
    (1.6 * left + 0.02, -(0.8 * (1.0 - left)))
}

pub(crate) fn mob_positions() -> Vec<Vec2> {
    let Ok(guard) = TD_SNAPSHOT.lock() else { return Vec::new() };
    let Some(snap) = guard.as_ref() else { return Vec::new() };
    snap.mobs.iter().map(|m| Vec2::new(m.x, m.y)).collect()
}

pub(crate) fn roamer_states() -> HashMap<u64, u8> {
    let Ok(guard) = TD_SNAPSHOT.lock() else { return HashMap::new() };
    let Some(snap) = guard.as_ref() else { return HashMap::new() };
    snap.mobs.iter().map(|m| (m.mob_id, m.ai_state)).collect()
}

pub(crate) fn roamer_faces() -> HashMap<u64, Vec2> {
    let Ok(guard) = TD_SNAPSHOT.lock() else { return HashMap::new() };
    let Some(snap) = guard.as_ref() else { return HashMap::new() };
    snap.mobs.iter().filter_map(|m| m.face.map(|f| (m.mob_id, f))).collect()
}

pub(crate) fn roamer_telegraphs() -> Vec<Telegraph> {
    let Ok(guard) = TD_SNAPSHOT.lock() else { return Vec::new() };
    let Some(snap) = guard.as_ref() else { return Vec::new() };
    snap.mobs
        .iter()
        .filter(|m| m.ai_state == idlecore_core::action_combat::AI_WINDUP && m.shape != 0)
        .map(|m| Telegraph {
            mob_id: m.mob_id,
            missile: missile_of(&m.kind, m.shape),
            shape: m.shape,
            origin: Vec2::new(m.x, m.y),
            aim: m.aim,
            size: m.attack_size,
            width: m.attack_width,
            state_until_ms: m.state_until_ms,
            windup_ms: m.windup_ms,
        })
        .chain(snap.blasts.iter().map(|(id, at, radius, until, delay)| Telegraph {
            mob_id: u64::MAX - id,
            missile: Missile::None,
            shape: idlecore_core::action_combat::Shape::Circle as u8,
            origin: *at,
            aim: *at,
            size: *radius,
            width: 0.0,
            state_until_ms: *until,
            windup_ms: *delay,
        }))
        .collect()
}

#[derive(Clone, Default)]
pub(super) struct TdSnapshot {
    pub(super) mobs: Vec<MobRow>,
    pub(super) events: Vec<FxEventRow>,
    pub(super) blasts: Vec<(u64, Vec2, f32, u64, u32)>,
    pub(super) now: u64,
}

#[derive(Clone)]
pub(super) struct FxEventRow {
    pub(super) event_id: u64,
    pub(super) kind: String,
    pub(super) attacker_mob: u64,
    pub(super) target_hex_id: u64,
    pub(super) slot_x: i32,
    pub(super) slot_y: i32,
    pub(super) detail: String,
}

pub(super) fn clamp_ratio(hp: f32, max: f32) -> f32 {
    if max <= 0.0 {
        return 0.0;
    }
    (hp / max).clamp(0.0, 1.0)
}

pub(crate) fn mob_level_text(level: u32) -> String {
    format!("Nv {}", level.max(1))
}

pub(super) fn mob_level_label(level: u32, elite: bool, bar_y: f32, font: Option<&Handle<Font>>) -> impl Bundle {
    (
        Text2d::new(mob_level_text(level)),
        TextFont {
            font: font.map(bevy::text::FontSource::from).unwrap_or_default(),
            font_size: 15.0.into(),
            ..default()
        },
        TextColor(if elite { Color::srgb(1.0, 0.82, 0.3) } else { Color::srgb(0.95, 0.95, 0.9) }),
        TextShadow { color: Color::BLACK, offset: Vec2::new(1.0, -1.0) },
        bevy::sprite::Anchor::CENTER_RIGHT,
        Transform::from_xyz(-0.95, bar_y, 0.05).with_scale(Vec3::splat(0.032)),
    )
}

pub(super) fn mob_affix_label(affixes: u8, bar_y: f32, font: Option<&Handle<Font>>) -> impl Bundle {
    (
        Text2d::new(idlecore_core::affixes::names(affixes).join(" · ")),
        TextFont {
            font: font.map(bevy::text::FontSource::from).unwrap_or_default(),
            font_size: 13.0.into(),
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.62, 0.25)),
        TextShadow { color: Color::BLACK, offset: Vec2::new(1.0, -1.0) },
        bevy::sprite::Anchor::BOTTOM_CENTER,
        Transform::from_xyz(0.0, bar_y + 0.3, 0.05).with_scale(Vec3::splat(0.032)),
    )
}

pub(super) fn bar_color(ratio: f32) -> Color {
    if ratio > 0.6 {
        Color::srgb(0.25, 0.9, 0.3)
    } else if ratio > 0.3 {
        Color::srgb(0.95, 0.8, 0.2)
    } else {
        Color::srgb(0.95, 0.25, 0.2)
    }
}
