use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use bevy::sprite::Anchor;
use idlecore_core::action_combat as ac;
use idlecore_core::mob_ai::{self as ai, family};
use spacetimedb_sdk::Table;

use super::gen::{HeroFireTableAccess, MobHazardTableAccess};
use super::plugin::Net;
use super::td::{mob_body_scale, roamer_states, TdMobAnim, TdMobMarker, TdMove};

const CLOUD_Z: f32 = 49_900.0;
const LOOK_SECS: f32 = 3.5;
const WAVE_SECS: f32 = 0.7;
const MEND_BEAT_SECS: f32 = 1.6;
const WAVE_SIZE: f32 = 26.0;
const TEX: u32 = 96;

pub struct MobFeelPlugin;

impl Plugin for MobFeelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FeelArt>()
            .add_systems(Startup, init_art)
            .add_systems(Update, (add_hops, hop_arcs, idle_looks, draw_clouds, roar_waves, mend_waves, fade_waves));
    }
}

#[derive(Resource, Default)]
struct FeelArt {
    cloud: Handle<Image>,
    wave: Handle<Image>,
}

#[derive(Component, Default)]
struct Hop {
    from: Vec2,
    to: Vec2,
    foot: Option<f32>,
}

const HERO_POOL: u64 = 1 << 63;
const HERO_FIRE: [f32; 3] = [1.0, 0.72, 0.22];

struct Pool {
    x: f64,
    y: f64,
    radius: f32,
    life: u64,
    color: [f32; 3],
}

#[derive(Component)]
struct Cloud(u64);

#[derive(Component)]
struct Wave {
    age: f32,
    delay: f32,
}

pub fn faces_target(state: u8) -> bool {
    matches!(state, ac::AI_NOTICE | ac::AI_CHASE | ac::AI_RECOVER | ai::AI_ROAR)
}

pub fn mark_for(state: u8, tough: bool) -> Option<(&'static str, Color)> {
    match state {
        ac::AI_NOTICE => Some(("!", Color::srgb(1.0, 0.85, 0.2))),
        ac::AI_STAGGER if tough => Some(("Atordoado!", Color::srgb(1.0, 0.86, 0.35))),
        ai::AI_SEARCH => Some(("?", Color::srgb(0.75, 0.9, 1.0))),
        _ => None,
    }
}

pub fn hop_height(len: f32, at: f32) -> f32 {
    if len < 0.4 {
        return 0.0;
    }
    (len * 0.45).min(4.5) * (at.clamp(0.0, 1.0) * std::f32::consts::PI).sin()
}

pub fn cloud_color(kind: &str) -> [f32; 3] {
    match kind {
        "Myconid Red" => [0.85, 0.25, 0.3],
        "Blue Sprout Slime" => [0.6, 0.85, 1.0],
        k if k.ends_with("Goblin") => [1.0, 0.5, 0.15],
        "Myconid Purple" | "Myconid Pink" => [0.75, 0.4, 0.9],
        _ => [0.55, 0.85, 0.3],
    }
}

fn texture(alpha: impl Fn(f32) -> f32) -> Image {
    let c = TEX as f32 / 2.0;
    let mut px = vec![255u8; (TEX * TEX * 4) as usize];
    for y in 0..TEX {
        for x in 0..TEX {
            let r = (x as f32 + 0.5 - c).hypot(y as f32 + 0.5 - c) / c;
            px[((y * TEX + x) * 4 + 3) as usize] = (alpha(r).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    Image::new(
        bevy::render::render_resource::Extent3d { width: TEX, height: TEX, depth_or_array_layers: 1 },
        bevy::render::render_resource::TextureDimension::D2,
        px,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::default(),
    )
}

fn init_art(mut art: ResMut<FeelArt>, mut images: ResMut<Assets<Image>>) {
    art.cloud = images.add(texture(|r| match r {
        r if r > 1.0 => 0.0,
        r if r > 0.94 => 1.0,
        r => 0.45 + 0.3 * (1.0 - r),
    }));
    art.wave = images.add(texture(|r| if r > 1.0 { 0.0 } else { ((r - 0.7) / 0.3).max(0.0).powi(2) }));
}

fn add_hops(mut commands: Commands, mobs: Query<(Entity, &TdMobAnim), (With<TdMobMarker>, Without<Hop>)>) {
    for (e, a) in &mobs {
        if family(&a.kind).hops() {
            commands.entity(e).try_insert(Hop::default());
        }
    }
}

fn hop_arcs(mut mobs: Query<(&TdMobAnim, &TdMove, &Transform, &Sprite, &mut Hop, &mut Anchor)>) {
    for (_, mv, xf, sprite, mut hop, mut anchor) in &mut mobs {
        let here = xf.translation.truncate();
        let foot = *hop.foot.get_or_insert(anchor.0.y);
        if hop.to != mv.target {
            hop.from = here;
            hop.to = mv.target;
        }
        let len = hop.from.distance(hop.to);
        let done = if len > 0.01 { 1.0 - here.distance(hop.to) / len } else { 1.0 };
        let tall = sprite.custom_size.map_or(1.0, |s| s.y).max(0.1);
        let y = foot - hop_height(len, done) / tall;
        if (anchor.0.y - y).abs() > 1e-4 {
            anchor.0.y = y;
        }
    }
}

pub fn look_row(id: u64, beat: u64) -> Option<usize> {
    let h = (id ^ beat.wrapping_mul(0x9E37_79B9_7F4A_7C15)).wrapping_mul(0xBF58_476D_1CE4_E5B9) >> 40;
    (h % 3 != 0).then_some((h / 3 % 4) as usize)
}

fn idle_looks(time: Res<Time>, mut mobs: Query<&mut TdMobAnim, With<TdMobMarker>>, mut last: Local<HashMap<u64, u64>>, mut t: Local<f32>) {
    *t += time.delta_secs();
    if *t < 0.25 {
        return;
    }
    *t = 0.0;
    let states = roamer_states();
    last.retain(|id, _| states.contains_key(id));
    for mut a in &mut mobs {
        if states.get(&a.mob_id) != Some(&ac::AI_IDLE) || a.walk_hold > 0.0 {
            continue;
        }
        let beat = ((time.elapsed_secs() + (a.mob_id % 7) as f32 * 0.5) / LOOK_SECS) as u64;
        if last.insert(a.mob_id, beat) == Some(beat) {
            continue;
        }
        if let Some(row) = look_row(a.mob_id, beat) {
            a.row = row;
        }
    }
}

fn draw_clouds(
    mut commands: Commands,
    net: Res<Net>,
    art: Res<FeelArt>,
    time: Res<Time>,
    mut seen: Local<HashMap<u64, (u64, u64)>>,
    mut clouds: Query<(Entity, &Cloud, &mut Transform, &mut Sprite)>,
) {
    let now = crate::time_ext::now_unix_ms();
    let rows: HashMap<u64, Pool> = {
        let Ok(guard) = net.conn.lock() else { return };
        let Some(conn) = guard.as_ref() else { return };
        let (pools, fires) = (conn.db.mob_hazard(), conn.db.hero_fire());
        let danger = pools.iter().map(|h| (h.hazard_id, Pool { x: h.x, y: h.y, radius: h.radius, life: h.until_ms.saturating_sub(h.born_ms), color: cloud_color(&h.kind) }));
        let mine = fires.iter().filter(|f| f.mob_id == 0).map(|f| (f.fire_id | HERO_POOL, Pool { x: f.x, y: f.y, radius: f.radius, life: f.until_ms.saturating_sub(f.born_ms), color: HERO_FIRE }));
        danger.chain(mine).collect()
    };
    seen.retain(|id, _| rows.contains_key(id));
    let mut drawn = HashSet::new();
    for (e, c, mut xf, mut sprite) in &mut clouds {
        let Some(h) = rows.get(&c.0) else {
            commands.entity(e).try_despawn();
            continue;
        };
        drawn.insert(c.0);
        let (first, life) = seen.get(&c.0).copied().unwrap_or((now, 1));
        let age = now.saturating_sub(first) as f32 / 1000.0;
        let left = life as f32 / 1000.0 - age;
        let fade = (age / 0.3).min(left / 0.5).clamp(0.15, 1.0);
        let wave = (time.elapsed_secs() * 3.0 + c.0 as f32).sin();
        let at = crate::floating_origin::server_to_local(h.x, h.y);
        xf.translation = at.extend(CLOUD_Z);
        xf.scale = Vec3::splat(0.98 + 0.02 * wave);
        sprite.color.set_alpha((0.6 + 0.1 * wave) * fade);
    }
    for (id, h) in rows.iter().filter(|(id, _)| !drawn.contains(id)) {
        seen.insert(*id, (now, h.life));
        let [r, g, b] = h.color;
        let at = crate::floating_origin::server_to_local(h.x, h.y);
        commands.spawn((
            Name::new("mob-cloud"),
            Cloud(*id),
            Sprite { image: art.cloud.clone(), color: Color::srgba(r, g, b, 0.1), custom_size: Some(Vec2::splat(h.radius * 2.0)), ..default() },
            Transform::from_translation(at.extend(CLOUD_Z)),
        ));
    }
}

fn roar_waves(
    mut commands: Commands,
    art: Res<FeelArt>,
    mut last: Local<HashSet<u64>>,
    mut shake: ResMut<crate::plugins::camera::CameraShake>,
    mobs: Query<(&TdMobAnim, &Transform), With<TdMobMarker>>,
) {
    let roaring: HashSet<u64> = roamer_states().into_iter().filter(|s| s.1 == ai::AI_ROAR).map(|s| s.0).collect();
    for (a, xf) in &mobs {
        if !roaring.contains(&a.mob_id) || last.contains(&a.mob_id) {
            continue;
        }
        shake.shake(0.6);
        let scale = mob_body_scale(&a.kind, a.elite, a.boss);
        for i in 0..3 {
            commands.spawn((
                Name::new("roar-wave"),
                Wave { age: 0.0, delay: i as f32 * 0.4 },
                Sprite { image: art.wave.clone(), color: Color::srgba(1.0, 0.75, 0.3, 0.0), custom_size: Some(Vec2::splat(WAVE_SIZE)), ..default() },
                Transform::from_xyz(xf.translation.x, xf.translation.y + scale, CLOUD_Z + 200.0).with_scale(Vec3::splat(0.1)),
            ));
        }
    }
    *last = roaring;
}

fn mend_waves(
    mut commands: Commands,
    art: Res<FeelArt>,
    time: Res<Time>,
    mut left: Local<f32>,
    mobs: Query<(&TdMobAnim, &Transform), With<TdMobMarker>>,
) {
    *left -= time.delta_secs();
    if *left > 0.0 {
        return;
    }
    *left = MEND_BEAT_SECS;
    let states = roamer_states();
    for (a, xf) in &mobs {
        if ai::family(&a.kind) != ai::Family::Healer || !states.get(&a.mob_id).is_some_and(|s| ai::mends(*s)) {
            continue;
        }
        commands.spawn((
            Name::new("mend-wave"),
            Wave { age: 0.0, delay: 0.0 },
            Sprite { image: art.wave.clone(), color: Color::srgba(0.45, 1.0, 0.5, 0.0), custom_size: Some(Vec2::splat(ai::MEND_RADIUS as f32 * 2.0)), ..default() },
            Transform::from_xyz(xf.translation.x, xf.translation.y, CLOUD_Z).with_scale(Vec3::splat(0.1)),
        ));
    }
}

fn fade_waves(mut commands: Commands, time: Res<Time>, mut waves: Query<(Entity, &mut Wave, &mut Transform, &mut Sprite)>) {
    for (e, mut w, mut xf, mut sprite) in &mut waves {
        if w.delay > 0.0 {
            w.delay -= time.delta_secs();
            continue;
        }
        w.age += time.delta_secs();
        let k = w.age / WAVE_SECS;
        if k >= 1.0 {
            commands.entity(e).try_despawn();
            continue;
        }
        xf.scale = Vec3::splat(0.15 + 0.85 * k);
        sprite.color.set_alpha(0.9 * (1.0 - k));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hops_start_and_land_on_the_ground() {
        assert_eq!(hop_height(3.0, 0.0), 0.0);
        assert!(hop_height(3.0, 1.0).abs() < 1e-5);
        assert!(hop_height(3.0, 0.5) > 1.0);
        assert_eq!(hop_height(0.1, 0.5), 0.0);
        assert!(hop_height(30.0, 0.5) <= 4.5);
    }

    #[test]
    fn marks_tell_noticing_from_searching() {
        assert_eq!(mark_for(ac::AI_NOTICE, false).unwrap().0, "!");
        assert_eq!(mark_for(ai::AI_SEARCH, false).unwrap().0, "?");
        assert!(mark_for(ac::AI_CHASE, false).is_none() && mark_for(ac::AI_IDLE, false).is_none());
        assert!(faces_target(ac::AI_CHASE) && !faces_target(ai::AI_FLEE) && !faces_target(ai::AI_RETURN));
    }

    #[test]
    fn idle_enemies_look_different_ways() {
        let rows: HashSet<Option<usize>> = (0..40).map(|b| look_row(5, b)).collect();
        assert_eq!(rows.len(), 5);
        assert_ne!((0..20).map(|b| look_row(1, b)).collect::<Vec<_>>(), (0..20).map(|b| look_row(2, b)).collect::<Vec<_>>());
    }

    #[test]
    fn masks_leave_the_safe_places_empty() {
        use crate::net::telegraph::{cross_depth, donut_depth};
        assert!(donut_depth(0.1, 0.1, 0.4) < 0.0 && donut_depth(0.7, 0.0, 0.4) > 0.0 && donut_depth(1.1, 0.0, 0.4) < 0.0);
        assert!(cross_depth(0.9, 0.0, 0.1) > 0.0 && cross_depth(0.0, -0.9, 0.1) > 0.0 && cross_depth(0.5, 0.5, 0.1) < 0.0);
    }
}
