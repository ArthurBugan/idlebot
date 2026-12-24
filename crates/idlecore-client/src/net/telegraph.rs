use idlecore_core::combat_event::{detail_actor, detail_damage, detail_is_crit, CE_PLAYER_HIT, CE_PLAYER_HURT};
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::collections::HashMap;
use std::sync::Mutex;

use idlecore_core::action_combat::{Shape, Swing, AI_RECOVER, AI_STAGGER};

use crate::net::td::{Missile, Telegraph};

const TELEGRAPH_Z: f32 = 50_000.0;
const TEX: u32 = 128;
const TELEGRAPH_LEAD_MS: f32 = 200.0;

pub struct TelegraphPlugin;

impl Plugin for TelegraphPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TelegraphState>()
            .add_systems(Startup, init_textures)
            .add_systems(Update, (update_telegraphs, spawn_swings, fade_fx, fly_arrows, fly_bombs, mob_cues, hit_indicators, tick_indicators));
    }
}

#[derive(Resource, Default)]
struct TelegraphState {
    disc: Handle<Image>,
    shadow: Handle<Image>,
    ball: Handle<Image>,
    last_event: u64,
    salt: u32,
    font: Handle<Font>,
    shadows: HashMap<u64, Entity>,
    last_ai: HashMap<u64, u8>,
    sectors: HashMap<u32, Handle<Image>>,
    live: HashMap<u64, (Entity, Entity, u8)>,
    seen: HashMap<u64, (u64, u64)>,
    aimed: HashMap<u64, Telegraph>,
    thrown: HashMap<u64, u64>,
    bombs: HashMap<u64, Vec2>,
}

#[derive(Component)]
struct TelegraphArea;

#[derive(Component)]
struct FadeFx {
    left: f32,
    total: f32,
    alpha: f32,
    grow: f32,
}

struct SwingReq {
    origin: Vec2,
    angle: f32,
    swing: Swing,
    step: u8,
    reach: f32,
    weapon: u8,
}

static SWINGS: Mutex<Vec<SwingReq>> = Mutex::new(Vec::new());

pub fn queue_swing(origin: Vec2, angle: f32, swing: Swing, step: u8, weapon: u8) {
    queue_swing_at(origin, angle, swing, step, 10.0, weapon);
}

pub fn material_tint(weapon: u8) -> Option<[f32; 3]> {
    let material = weapon.checked_sub(1)? % idlecore_core::player_combat::WEA_MATERIALS.len() as u8;
    Some(match material {
        0 => return None,
        1 => [1.0, 0.70, 0.45],
        2 => [0.85, 0.90, 1.0],
        3 => [1.0, 0.86, 0.30],
        4 => [0.72, 0.95, 0.95],
        5 => [1.0, 0.28, 0.32],
        6 => [0.50, 0.82, 1.0],
        7 => [0.62, 0.40, 0.95],
        8 => [1.0, 0.62, 0.90],
        _ => [0.70, 0.45, 1.0],
    })
}

fn swing_color(step: u8, weapon: u8) -> Color {
    let (base, alpha) = match step {
        9 => ([0.55, 0.85, 1.0], 0.55),
        8 => return Color::srgba(1.0, 0.82, 0.25, 0.75),
        2 => ([1.0, 0.92, 0.55], 0.55),
        _ => ([1.0, 1.0, 1.0], 0.38),
    };
    let [r, g, b] = material_tint(weapon).unwrap_or(base);
    Color::srgba(r, g, b, alpha)
}

pub fn queue_swing_at(origin: Vec2, angle: f32, swing: Swing, step: u8, reach: f32, weapon: u8) {
    if let Ok(mut q) = SWINGS.lock() {
        q.push(SwingReq { origin, angle, swing, step, reach, weapon });
    }
}

fn shape_image(half_deg: Option<f32>) -> Image {
    let mut px = vec![0u8; (TEX * TEX * 4) as usize];
    let c = TEX as f32 / 2.0;
    let half = half_deg.map(|d| d.to_radians());
    for y in 0..TEX {
        for x in 0..TEX {
            let dx = x as f32 + 0.5 - c;
            let dy = c - (y as f32 + 0.5);
            let r = (dx * dx + dy * dy).sqrt();
            if r > c {
                continue;
            }
            let mut rim = c - r;
            if let Some(h) = half {
                let a = dy.atan2(dx).abs();
                if a > h {
                    continue;
                }
                let edge = (h - a) * r;
                rim = rim.min(edge);
            }
            let alpha = if rim < 2.5 { 1.0 } else { 0.5 };
            let i = ((y * TEX + x) * 4) as usize;
            px[i] = 255;
            px[i + 1] = 255;
            px[i + 2] = 255;
            px[i + 3] = (alpha * 255.0) as u8;
        }
    }
    Image::new(
        Extent3d { width: TEX, height: TEX, depth_or_array_layers: 1 },
        TextureDimension::D2,
        px,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn init_textures(mut state: ResMut<TelegraphState>, mut images: ResMut<Assets<Image>>, assets: Res<AssetServer>) {
    state.font = crate::ui::panel::ui_font();
    state.disc = images.add(shape_image(None));
    state.shadow = images.add(soft_shadow_image());
    state.ball = images.add(ball_image());
}

fn ball_image() -> Image {
    let mut ball = mask_image(|x, y| 1.0 - x.hypot(y));
    if let Some(px) = ball.data.as_mut() {
        px.chunks_exact_mut(4).filter(|p| p[3] > 0).for_each(|p| p[3] = 255);
    }
    ball
}

fn soft_shadow_image() -> Image {
    const N: u32 = 64;
    let mut px = vec![0u8; (N * N * 4) as usize];
    let c = N as f32 / 2.0;
    for y in 0..N {
        for x in 0..N {
            let d = ((x as f32 + 0.5 - c).powi(2) + (y as f32 + 0.5 - c).powi(2)).sqrt() / c;
            let a = (1.0 - d).clamp(0.0, 1.0).powf(0.7);
            px[((y * N + x) * 4 + 3) as usize] = (a * 255.0) as u8;
        }
    }
    Image::new(
        Extent3d { width: N, height: N, depth_or_array_layers: 1 },
        TextureDimension::D2,
        px,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn mask_image(inside: impl Fn(f32, f32) -> f32) -> Image {
    let mut px = vec![0u8; (TEX * TEX * 4) as usize];
    let c = TEX as f32 / 2.0;
    for y in 0..TEX {
        for x in 0..TEX {
            let rim = inside((x as f32 + 0.5 - c) / c, (c - (y as f32 + 0.5)) / c) * c;
            if rim <= 0.0 {
                continue;
            }
            let i = ((y * TEX + x) * 4) as usize;
            px[i..i + 4].copy_from_slice(&[255, 255, 255, if rim < 2.5 { 255 } else { 128 }]);
        }
    }
    Image::new(
        Extent3d { width: TEX, height: TEX, depth_or_array_layers: 1 },
        TextureDimension::D2,
        px,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

pub fn donut_depth(x: f32, y: f32, hole: f32) -> f32 {
    let r = x.hypot(y);
    (1.0 - r).min(r - hole)
}

pub fn cross_depth(x: f32, y: f32, half: f32) -> f32 {
    let (long, short) = (x.abs().max(y.abs()), x.abs().min(y.abs()));
    (1.0 - long).min(half - short)
}

fn masked(state: &mut TelegraphState, images: &mut Assets<Image>, shape: Shape, ratio: f32) -> Handle<Image> {
    let pct = (ratio * 100.0).round().clamp(2.0, 96.0) as u32;
    let k = pct as f32 / 100.0;
    let cross = shape == Shape::Cross;
    state
        .sectors
        .entry(pct + if cross { 2000 } else { 1000 })
        .or_insert_with(|| images.add(if cross { mask_image(|x, y| cross_depth(x, y, k)) } else { mask_image(|x, y| donut_depth(x, y, k)) }))
        .clone()
}

fn sector(state: &mut TelegraphState, images: &mut Assets<Image>, half_deg: f32) -> Handle<Image> {
    let key = half_deg.round().clamp(1.0, 179.0) as u32;
    state
        .sectors
        .entry(key)
        .or_insert_with(|| images.add(shape_image(Some(key as f32))))
        .clone()
}

const DANGER: Color = Color::srgba(1.0, 0.18, 0.1, 0.32);
const DANGER_FILL: Color = Color::srgba(1.0, 0.32, 0.12, 0.55);

fn shape_sprite(
    state: &mut TelegraphState,
    images: &mut Assets<Image>,
    shape: Shape,
    size: f32,
    width: f32,
    color: Color,
) -> Sprite {
    match shape {
        Shape::Line => Sprite {
            color,
            custom_size: Some(Vec2::new(size, width)),
            ..default()
        },
        Shape::Cone => Sprite {
            image: sector(state, images, width),
            color,
            custom_size: Some(Vec2::splat(size * 2.0)),
            ..default()
        },
        Shape::Donut | Shape::Cross => Sprite {
            image: masked(state, images, shape, if shape == Shape::Donut { width / size } else { width * 0.5 / size }),
            color,
            custom_size: Some(Vec2::splat(size * 2.0)),
            ..default()
        },
        _ => Sprite {
            image: state.disc.clone(),
            color,
            custom_size: Some(Vec2::splat(size * 2.0)),
            ..default()
        },
    }
}

fn shape_placement(shape: Shape, origin: Vec2, aim: Vec2, size: f32) -> (Vec2, f32) {
    let d = aim - origin;
    let angle = if d.length() > 1e-4 { d.y.atan2(d.x) } else { 0.0 };
    match shape {
        Shape::Circle => (aim, 0.0),
        Shape::Ring | Shape::Donut => (origin, 0.0),
        Shape::Cone | Shape::Cross => (origin, angle),
        Shape::Line => (origin + Vec2::from_angle(angle) * (size / 2.0), angle),
        Shape::None => (origin, 0.0),
    }
}

fn shot_gain(ear: Vec2, at: Vec2) -> Option<f32> {
    crate::audio::distance_gain((ear.distance(at) / idlecore_core::grid::TILE_SIZE) as i32)
}

fn update_telegraphs(
    mut commands: Commands,
    mut state: ResMut<TelegraphState>,
    mut images: ResMut<Assets<Image>>,
    mut q: Query<(&mut Transform, &mut Sprite), With<TelegraphArea>>,
    hero: Query<&Transform, (With<crate::player::Player>, Without<TelegraphArea>)>,
    others: Query<&Transform, (With<crate::net::plugin::RemotePlayerMarker>, Without<TelegraphArea>)>,
) {
    let list = crate::net::td::roamer_telegraphs();
    let now = crate::time_ext::now_unix_ms();
    let ids: std::collections::HashSet<u64> = list.iter().map(|t| t.mob_id).collect();
    let states = crate::net::td::roamer_states();
    let loosed: Vec<Telegraph> = state.aimed.values().filter(|t| !ids.contains(&t.mob_id) && states.get(&t.mob_id) == Some(&AI_RECOVER)).cloned().collect();
    if !loosed.is_empty() {
        let bodies: Vec<Vec2> = hero.iter().chain(&others).map(|t| t.translation.truncate()).collect();
        for t in loosed {
            if let Some(gain) = hero.single().ok().and_then(|h| shot_gain(h.translation.truncate(), t.origin)) {
                crate::audio::emit(crate::audio::Cue::EnemyShot, 0.45 * gain);
            }
            spawn_arrow(&mut commands, t.origin, (t.aim - t.origin).to_angle(), t.size, &bodies);
        }
    }
    state.aimed = list.iter().filter(|t| t.missile == Missile::Arrow).map(|t| (t.mob_id, t.clone())).collect();
    let landed: Vec<u64> = state.thrown.keys().copied().filter(|id| !ids.contains(id)).collect();
    for id in landed {
        state.thrown.remove(&id);
        let spot = state.bombs.remove(&id).filter(|_| states.get(&id) == Some(&AI_RECOVER));
        if let Some(gain) = spot.and_then(|at| hero.single().ok().and_then(|h| shot_gain(h.translation.truncate(), at))) {
            crate::audio::emit(crate::audio::Cue::Blast, 0.55 * gain);
        }
    }
    for t in list.iter().filter(|t| t.missile == Missile::Bomb) {
        let left = t.state_until_ms.saturating_sub(now);
        if left > 0 && left <= BOMB_FLIGHT_MS && state.thrown.insert(t.mob_id, t.state_until_ms) != Some(t.state_until_ms) {
            state.bombs.insert(t.mob_id, t.aim);
            spawn_bomb(&mut commands, state.ball.clone(), t, left as f32 / 1000.0);
        }
    }

    state.seen.retain(|id, _| ids.contains(id));
    let ended: Vec<u64> = state.live.keys().copied().filter(|id| !ids.contains(id)).collect();
    for id in ended {
        if let Some((outer, fill, _)) = state.live.remove(&id) {
            commands.entity(fill).despawn();
            if let Ok((_, mut sprite)) = q.get_mut(outer) {
                sprite.color = Color::srgba(1.0, 0.85, 0.55, 0.75);
            }
            commands
                .entity(outer)
                .remove::<(TelegraphArea, crate::lighting::GameLight)>()
                .insert(FadeFx { left: 0.22, total: 0.22, alpha: 0.75, grow: 0.0 });
        }
    }

    for t in list {
        let shape = Shape::from_u8(t.shape);
        let seen = match state.seen.get(&t.mob_id) {
            Some(&(until, at)) if until == t.state_until_ms => at,
            _ => {
                state.seen.insert(t.mob_id, (t.state_until_ms, now));
                now
            }
        };
        let total = (t.windup_ms as f32 - TELEGRAPH_LEAD_MS).max(200.0);
        let progress = ((now - seen) as f32 / total).clamp(0.0, 1.0);
        let (center, rot) = shape_placement(shape, t.origin, t.aim, t.size);
        let entry = state.live.get(&t.mob_id).copied();
        let (outer, fill) = match entry {
            Some((o, f, s)) if s == t.shape => (o, f),
            other => {
                if let Some((o, f, _)) = other {
                    commands.entity(f).despawn();
                    commands.entity(o).despawn();
                }
                let outer_sprite = shape_sprite(&mut state, &mut images, shape, t.size, t.width, DANGER);
                let fill_sprite = shape_sprite(&mut state, &mut images, shape, t.size, t.width, DANGER_FILL);
                let o = commands
                    .spawn((
                        Name::new("telegraph"),
                        TelegraphArea,
                        crate::lighting::GameLight::danger(t.size),
                        outer_sprite,
                        Transform::from_xyz(center.x, center.y, TELEGRAPH_Z)
                            .with_rotation(Quat::from_rotation_z(rot)),
                    ))
                    .id();
                let f = commands
                    .spawn((
                        Name::new("telegraph-fill"),
                        TelegraphArea,
                        fill_sprite,
                        Transform::from_xyz(center.x, center.y, TELEGRAPH_Z + 1.0)
                            .with_rotation(Quat::from_rotation_z(rot)),
                    ))
                    .id();
                state.live.insert(t.mob_id, (o, f, t.shape));
                (o, f)
            }
        };
        if let Ok((mut xf, _)) = q.get_mut(outer) {
            xf.translation = Vec3::new(center.x, center.y, TELEGRAPH_Z);
            xf.rotation = Quat::from_rotation_z(rot);
        }
        if let Ok((mut xf, mut sprite)) = q.get_mut(fill) {
            let urgent = progress > 0.8 && (now / 70) % 2 == 0;
            sprite.color = if urgent { Color::srgba(1.0, 0.9, 0.7, 0.7) } else { DANGER_FILL };
            if shape == Shape::Line {
                let len = t.size * progress.max(0.02);
                sprite.custom_size = Some(Vec2::new(len, t.width));
                let dir = Vec2::from_angle(rot);
                let c = t.origin + dir * (len / 2.0);
                xf.translation = Vec3::new(c.x, c.y, TELEGRAPH_Z + 1.0);
                xf.scale = Vec3::ONE;
            } else if shape == Shape::Donut {
                xf.translation = Vec3::new(center.x, center.y, TELEGRAPH_Z + 1.0);
                xf.scale = Vec3::ONE;
                if !urgent {
                    sprite.color = DANGER_FILL.with_alpha(0.55 * progress);
                }
            } else {
                xf.translation = Vec3::new(center.x, center.y, TELEGRAPH_Z + 1.0);
                xf.scale = Vec3::new(progress.max(0.02), progress.max(0.02), 1.0);
            }
            xf.rotation = Quat::from_rotation_z(rot);
        }
    }
}

fn looses_arrows(swing: &Swing) -> bool {
    matches!(swing.shape, Shape::Line | Shape::Cone) && swing.size >= ARROW_MIN_RANGE
}

fn spawn_swings(mut commands: Commands, mut state: ResMut<TelegraphState>, mut images: ResMut<Assets<Image>>) {
    let reqs: Vec<SwingReq> = match SWINGS.lock() {
        Ok(mut q) => q.drain(..).collect(),
        Err(_) => return,
    };
    for r in reqs {
        if looses_arrows(&r.swing) {
            let angles: Vec<f32> = if r.swing.shape == Shape::Cone {
                let half = r.swing.width.to_radians();
                (0..5).map(|i| r.angle - half + half * 2.0 * i as f32 / 4.0).collect()
            } else {
                vec![r.angle]
            };
            let mobs = crate::net::td::mob_positions();
            for a in angles {
                spawn_arrow(&mut commands, r.origin, a, r.swing.size, &mobs);
            }
            continue;
        }
        let aim = r.origin + Vec2::from_angle(r.angle) * r.reach;
        let color = swing_color(r.step, r.weapon);
        let sprite = shape_sprite(&mut state, &mut images, r.swing.shape, r.swing.size, r.swing.width, color);
        let (center, rot) = shape_placement(r.swing.shape, r.origin, aim, r.swing.size);
        let a = color.alpha();
        commands.spawn((
            Name::new("swing-fx"),
            sprite,
            Transform::from_xyz(center.x, center.y, TELEGRAPH_Z + 2.0)
                .with_rotation(Quat::from_rotation_z(rot))
                .with_scale(Vec3::splat(0.85)),
            FadeFx { left: 0.16, total: 0.16, alpha: a, grow: 0.15 },
        ));
    }
}

fn fade_fx(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut FadeFx, &mut Sprite, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (e, mut f, mut sprite, mut xf) in &mut q {
        f.left -= dt;
        if f.left <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let k = f.left / f.total;
        sprite.color.set_alpha(f.alpha * k);
        if f.grow > 0.0 {
            let s = xf.scale.x + f.grow * dt / f.total;
            xf.scale = Vec3::new(s, s, 1.0);
        }
    }
}

#[derive(Component)]
struct ArrowFx {
    vel: Vec2,
    left: f32,
}

const ARROW_MIN_RANGE: f32 = 15.0;
const ARROW_SPEED: f32 = 70.0;
const ARROW_LIFT: f32 = 2.2;

fn spawn_arrow(commands: &mut Commands, origin: Vec2, angle: f32, range: f32, mobs: &[Vec2]) {
    let dir = Vec2::from_angle(angle);
    let mut reach = range;
    for m in mobs {
        let rel = *m - origin;
        let along = rel.dot(dir);
        if along <= 0.5 || along > reach {
            continue;
        }
        let off = (rel - dir * along).length();
        if off <= ac_radius() {
            reach = along;
        }
    }
    let start = origin + dir * 1.2 + Vec2::Y * ARROW_LIFT;
    let rot = Quat::from_rotation_z(angle);
    commands
        .spawn((
            Name::new("arrow-fx"),
            ArrowFx { vel: dir * ARROW_SPEED, left: (reach - 1.2).max(0.3) / ARROW_SPEED },
            Transform::from_xyz(start.x, start.y, TELEGRAPH_Z + 5.0).with_rotation(rot),
            Visibility::Visible,
        ))
        .with_children(|c| {
            c.spawn((
                Sprite { color: Color::srgb(0.62, 0.44, 0.26), custom_size: Some(Vec2::new(2.2, 0.16)), ..default() },
                Transform::from_xyz(0.0, 0.0, 0.0),
            ));
            c.spawn((
                Sprite { color: Color::srgb(0.9, 0.92, 0.98), custom_size: Some(Vec2::new(0.45, 0.34)), ..default() },
                Transform::from_xyz(1.2, 0.0, 0.1).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)).with_scale(Vec3::new(0.75, 0.75, 1.0)),
            ));
            c.spawn((
                Sprite { color: Color::srgb(0.95, 0.95, 0.9), custom_size: Some(Vec2::new(0.4, 0.4)), ..default() },
                Transform::from_xyz(-1.05, 0.0, 0.1),
            ));
            c.spawn((
                Sprite { color: Color::srgba(1.0, 1.0, 0.85, 0.25), custom_size: Some(Vec2::new(3.5, 0.12)), ..default() },
                Transform::from_xyz(-2.6, 0.0, -0.1),
            ));
        });
}

fn ac_radius() -> f32 {
    idlecore_core::action_combat::MOB_RADIUS as f32
}

fn fly_arrows(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut ArrowFx, &mut Transform)>) {
    let dt = time.delta_secs();
    for (e, mut a, mut xf) in &mut q {
        let step = dt.min(a.left.max(0.0));
        xf.translation += (a.vel * step).extend(0.0);
        a.left -= dt;
        if a.left <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

#[derive(Component)]
struct BombFx {
    mob_id: u64,
    from: Vec2,
    to: Vec2,
    t: f32,
    ttl: f32,
}

const BOMB_FLIGHT_MS: u64 = 600;
const BOMB_ARC: f32 = 4.5;

fn spawn_bomb(commands: &mut Commands, disc: Handle<Image>, t: &Telegraph, ttl: f32) {
    let from = t.origin + Vec2::Y * ARROW_LIFT;
    let ball = |color: Color, size: f32| Sprite { image: disc.clone(), color, custom_size: Some(Vec2::splat(size)), ..default() };
    commands
        .spawn((
            Name::new("bomb-fx"),
            BombFx { mob_id: t.mob_id, from, to: t.aim, t: 0.0, ttl },
            ball(Color::srgb(0.12, 0.12, 0.15), 1.5),
            Transform::from_xyz(from.x, from.y, TELEGRAPH_Z + 6.0),
        ))
        .with_children(|c| {
            c.spawn((ball(Color::srgba(1.0, 1.0, 1.0, 0.5), 0.4), Transform::from_xyz(-0.25, 0.3, 0.1)));
            c.spawn((ball(Color::srgb(1.0, 0.65, 0.15), 0.55), Transform::from_xyz(0.35, 0.85, 0.1)));
        });
}

pub fn bomb_height(k: f32) -> f32 {
    BOMB_ARC * (k.clamp(0.0, 1.0) * std::f32::consts::PI).sin()
}

fn fly_bombs(mut commands: Commands, time: Res<Time<Real>>, mut q: Query<(Entity, &mut BombFx, &mut Transform)>) {
    if q.is_empty() {
        return;
    }
    let states = crate::net::td::roamer_states();
    for (e, mut b, mut xf) in &mut q {
        b.t += time.delta_secs();
        if b.t >= b.ttl || states.get(&b.mob_id).is_none_or(|s| *s == AI_STAGGER) {
            commands.entity(e).despawn();
            continue;
        }
        let k = b.t / b.ttl;
        let at = b.from.lerp(b.to, k) + Vec2::Y * bomb_height(k);
        xf.translation = at.extend(TELEGRAPH_Z + 6.0);
        xf.rotation = Quat::from_rotation_z(-6.0 * k);
    }
}

#[derive(Component)]
struct AlertFx {
    mob_id: u64,
    left: f32,
}

#[derive(Component)]
struct MobShadow;

const ALERT_SECS: f32 = 0.7;

fn mob_cues(
    mut commands: Commands,
    time: Res<Time>,
    mut state: ResMut<TelegraphState>,
    markers: Query<(&crate::net::td::TdMobAnim, &Transform), With<crate::net::td::TdMobMarker>>,
    mut shadows: Query<&mut Transform, (With<MobShadow>, Without<crate::net::td::TdMobMarker>, Without<AlertFx>)>,
    mut alerts: Query<(Entity, &mut AlertFx, &mut Transform, &mut TextColor), (Without<crate::net::td::TdMobMarker>, Without<MobShadow>)>,
) {
    let dt = time.delta_secs();
    let pos: HashMap<u64, (Vec3, f32)> = markers
        .iter()
        .map(|(a, xf)| (a.mob_id, (xf.translation, crate::net::td::mob_body_scale(&a.kind, a.elite, a.boss))))
        .collect();

    let gone: Vec<u64> = state.shadows.keys().copied().filter(|id| !pos.contains_key(id)).collect();
    for id in gone {
        if let Some(e) = state.shadows.remove(&id) {
            commands.entity(e).try_despawn();
        }
    }
    let img = state.shadow.clone();
    for (id, (p, scale)) in &pos {
        let at = Vec3::new(p.x, p.y + 0.15, p.z - 0.6);
        match state.shadows.get(id).and_then(|e| shadows.get_mut(*e).ok()) {
            Some(mut xf) => xf.translation = at,
            None if !state.shadows.contains_key(id) => {
                let e = commands
                    .spawn((
                        Name::new("mob-shadow"),
                        MobShadow,
                        Sprite {
                            image: img.clone(),
                            color: Color::srgba(0.0, 0.0, 0.0, 0.38),
                            custom_size: Some(Vec2::new(3.2 * scale, 1.1 * scale)),
                            ..default()
                        },
                        Transform::from_translation(at),
                    ))
                    .id();
                state.shadows.insert(*id, e);
            }
            None => {}
        }
    }

    let states = crate::net::td::roamer_states();
    let tough: std::collections::HashSet<u64> = markers.iter().filter(|(a, _)| crate::net::td::poised(&a.kind, a.elite)).map(|(a, _)| a.mob_id).collect();
    for (id, ai) in &states {
        let before = state.last_ai.insert(*id, *ai);
        if let Some((mark, tint)) = crate::net::mob_feel::mark_for(*ai, tough.contains(id)).filter(|_| before != Some(*ai)) {
            if let Some((p, scale)) = pos.get(id) {
                commands.spawn((
                    Name::new("mob-alert"),
                    AlertFx { mob_id: *id, left: ALERT_SECS },
                    Text2d::new(mark),
                    TextFont { font_size: FontSize::Px(26.0), ..default() },
                    TextColor(tint),
                    TextShadow { color: Color::BLACK, offset: Vec2::new(1.5, -1.5) },
                    Transform::from_xyz(p.x, p.y + 5.5 * scale, TELEGRAPH_Z + 10.0).with_scale(Vec3::splat(0.12)),
                ));
            }
        }
    }
    state.last_ai.retain(|id, _| states.contains_key(id));
    for (e, mut a, mut xf, mut color) in &mut alerts {
        a.left -= dt;
        if a.left <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let k = 1.0 - a.left / ALERT_SECS;
        if let Some((p, scale)) = pos.get(&a.mob_id) {
            let pop = if k < 0.15 { 0.12 * (0.6 + k / 0.15 * 0.6) } else { 0.12 };
            xf.translation = Vec3::new(p.x, p.y + 5.5 * scale + k * 0.8, TELEGRAPH_Z + 10.0);
            xf.scale = Vec3::splat(pop);
        }
        if a.left < 0.25 {
            color.0.set_alpha(a.left / 0.25);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Anchor {
    Player,
    Mob(u64),
    Rival(Entity),
}

#[derive(Clone, Copy, PartialEq)]
enum NumberStyle {
    Hit,
    Crit,
    Hurt,
}

#[derive(Component)]
struct DamageNumber {
    anchor: Anchor,
    t: f32,
    start: Vec2,
    vel: Vec2,
    lift: f32,
    big: f32,
    life: f32,
    center: Option<Vec2>,
}

const NUMBER_PX: f32 = 32.0;

const NUMBER_LIFE: f32 = 0.85;
const NUMBER_GRAVITY: f32 = 22.0;

const PLAYER_CENTER: f32 = 2.4;

fn hit_indicators(
    mut commands: Commands,
    net: Res<super::plugin::Net>,
    mut state: ResMut<TelegraphState>,
    player: Query<&Transform, With<crate::player::Player>>,
    markers: Query<(&crate::net::td::TdMobAnim, &Transform), With<crate::net::td::TdMobMarker>>,
    others: Query<(Entity, &crate::net::plugin::RemotePlayerMarker, &Transform)>,
) {
    use super::gen::combat_event_table::CombatEventTableAccess;
    use spacetimedb_sdk::Table;
    let Some(me) = net.address.clone() else { return };
    let fresh: Vec<(u64, String, u64, String)> = {
        let Ok(guard) = net.conn.lock() else { return };
        let Some(conn) = guard.as_ref() else { return };
        if state.last_event == 0 {
            state.last_event = conn.db.combat_event().iter().map(|e| e.event_id).max().unwrap_or(0).max(1);
            return;
        }
        conn.db
            .combat_event()
            .iter()
            .filter(|e| e.event_id > state.last_event && (e.kind == CE_PLAYER_HURT || e.kind == CE_PLAYER_HIT))
            .map(|e| (e.event_id, e.kind.clone(), e.attacker_mob, e.detail.clone()))
            .collect()
    };
    if fresh.is_empty() {
        return;
    }
    let mut fresh = fresh;
    fresh.sort_by_key(|f| f.0);
    let Ok(pxf) = player.single() else { return };
    let ppos = pxf.translation.truncate();
    for (id, kind, mob_id, detail) in fresh {
        state.last_event = state.last_event.max(id);
        let actor = detail_actor(&detail);
        if actor.is_some_and(|a| !a.eq_ignore_ascii_case(&me)) {
            let rival = others.iter().find(|(_, m, xf)| kind == CE_PLAYER_HURT && mob_id == 0 && actor.is_some_and(|a| a.eq_ignore_ascii_case(&m.0)) && crate::net::td::duel_ground(xf.translation.truncate()));
            if let (Some((e, ..)), Some(dmg)) = (rival, detail_damage(&detail)) {
                state.salt = state.salt.wrapping_add(1);
                let (font, salt) = (state.font.clone(), state.salt);
                spawn_number(&mut commands, font, Anchor::Rival(e), dmg.to_string(), NumberStyle::Hit, 2.2, PLAYER_CENTER, None, salt);
            }
            continue;
        }
        let mob = markers.iter().find(|(a, _)| a.mob_id == mob_id).map(|(a, xf)| {
            (xf.translation.truncate(), crate::net::td::mob_body_scale(&a.kind, a.elite, a.boss))
        });
        let dmg = detail_damage(&detail);
        let Some(dmg) = dmg else { continue };
        state.salt = state.salt.wrapping_add(1);
        let salt = state.salt;
        if kind == CE_PLAYER_HURT {
            let from = mob.map(|(m, _)| (m - ppos).to_angle());
            let font = state.font.clone();
            spawn_number(&mut commands, font, Anchor::Player, format!("-{dmg}"), NumberStyle::Hurt, 2.2, PLAYER_CENTER, from, salt);
        } else {
            let Some((mpos, scale)) = mob else { continue };
            let crit = detail_is_crit(&detail);
            let away = Some((mpos - ppos).to_angle());
            let style = if crit { NumberStyle::Crit } else { NumberStyle::Hit };
            let text = if crit { format!("{dmg}!") } else { dmg.to_string() };
            let font = state.font.clone();
            spawn_number(&mut commands, font, Anchor::Mob(mob_id), text, style, 1.7 * scale, 1.9 * scale, away, salt);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_number(
    commands: &mut Commands,
    font: Handle<Font>,
    anchor: Anchor,
    text: String,
    style: NumberStyle,
    radius: f32,
    lift: f32,
    side: Option<f32>,
    salt: u32,
) {
    let h = salt.wrapping_mul(0x9E37_79B9);
    let jitter = ((h >> 8) % 1000) as f32 / 1000.0 - 0.5;
    let base = side.unwrap_or(std::f32::consts::FRAC_PI_2);
    let mut a = base + jitter * 1.75;
    if a.sin() < -0.2 {
        a = std::f32::consts::PI - a;
    }
    let dir = Vec2::from_angle(a);
    let start = dir * radius * 0.75;
    let vel = Vec2::new(dir.x * 3.2, 7.5 + dir.y.max(0.0) * 2.0);
    let (color, big) = match style {
        NumberStyle::Hit => (Color::srgb(1.0, 0.96, 0.88), 1.1),
        NumberStyle::Crit => (Color::srgb(1.0, 0.8, 0.2), 1.6),
        NumberStyle::Hurt => (Color::srgb(1.0, 0.3, 0.22), 1.35),
    };
    commands.spawn((
        Name::new("dmg-number"),
        DamageNumber { anchor, t: 0.0, start, vel, lift, big, life: NUMBER_LIFE, center: None },
        Text2d::new(text),
        TextFont { font: font.into(), font_size: FontSize::Px(NUMBER_PX), ..default() },
        TextColor(color),
        TextShadow { color: Color::srgba(0.0, 0.0, 0.0, 0.85), offset: Vec2::new(2.0, -2.0) },
        Transform::from_xyz(0.0, 0.0, TELEGRAPH_Z + 12.0).with_scale(Vec3::ZERO),
        Visibility::Hidden,
    ));
}

fn tick_indicators(
    mut commands: Commands,
    time: Res<Time>,
    player: Query<&Transform, (With<crate::player::Player>, Without<DamageNumber>)>,
    markers: Query<(&crate::net::td::TdMobAnim, &Transform), (With<crate::net::td::TdMobMarker>, Without<DamageNumber>)>,
    others: Query<&Transform, (With<crate::net::plugin::RemotePlayerMarker>, Without<DamageNumber>)>,
    mut q: Query<(Entity, &mut DamageNumber, &mut TextColor, &mut Transform, &mut Visibility)>,
) {
    let dt = time.delta_secs();
    let ppos = player.single().ok().map(|t| t.translation);
    let mobs: HashMap<u64, Vec3> = markers.iter().map(|(a, xf)| (a.mob_id, xf.translation)).collect();
    for (e, mut n, mut color, mut xf, mut vis) in &mut q {
        n.t += dt;
        if n.t >= n.life {
            commands.entity(e).despawn();
            continue;
        }
        let at = match n.anchor {
            Anchor::Player => ppos,
            Anchor::Mob(id) => mobs.get(&id).copied(),
            Anchor::Rival(e) => others.get(e).ok().map(|t| t.translation),
        };
        if let Some(c) = at {
            n.center = Some(Vec2::new(c.x, c.y + n.lift));
        }
        let Some(center) = n.center else {
            commands.entity(e).despawn();
            continue;
        };
        let off = n.start + n.vel * n.t - Vec2::Y * 0.5 * NUMBER_GRAVITY * n.t * n.t;
        xf.translation = Vec3::new(center.x + off.x, center.y + off.y, TELEGRAPH_Z + 12.0);
        let k = n.t / 0.14;
        let pop = if k < 1.0 { 1.3 * k } else { 1.0 + 0.3 * (1.0 - ((n.t - 0.14) / 0.1).min(1.0)) };
        xf.scale = Vec3::splat(pop * n.big / NUMBER_PX);
        let fade_from = n.life * 0.62;
        if n.t > fade_from {
            color.0.set_alpha(1.0 - (n.t - fade_from) / (n.life - fade_from));
        }
        vis.set_if_neq(Visibility::Visible);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_bow_attacks_loose_arrows() {
        use idlecore_core::action_combat::{weapon_swing, COMBO_LEN};
        use idlecore_core::player_combat::WEA_KINDS;
        for k in WEA_KINDS {
            for step in 0..COMBO_LEN {
                assert_eq!(looses_arrows(&weapon_swing(k.anim, step)), k.name == "Bow", "{} {step}", k.name);
            }
        }
    }

    #[test]
    fn a_shot_shows_one_arrow_and_leaves_nothing_behind() {
        let mut app = App::new();
        app.init_resource::<Time>().add_systems(Update, fly_arrows);
        spawn_arrow(&mut app.world_mut().commands(), Vec2::ZERO, 0.0, 24.0, &[]);
        app.world_mut().flush();
        assert_eq!(app.world_mut().query::<&ArrowFx>().iter(app.world()).count(), 1);
        app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs(1));
        app.update();
        assert_eq!(app.world_mut().query::<&Transform>().iter(app.world()).count(), 0);
    }

    #[test]
    fn a_thrown_bomb_rises_and_lands() {
        assert_eq!(bomb_height(0.0), 0.0);
        assert!(bomb_height(0.5) > 4.0 && bomb_height(1.0).abs() < 1e-5);
    }

    #[test]
    fn the_trail_takes_the_color_of_the_material() {
        assert_eq!(material_tint(0), None);
        assert_eq!(material_tint(1), None);
        let tints: std::collections::HashSet<String> = (2..=10).map(|w| format!("{:?}", material_tint(w).unwrap())).collect();
        assert_eq!(tints.len(), 9);
        assert_eq!(material_tint(7), material_tint(17), "same material, other weapon");
        assert!(swing_color(2, 7).alpha() > swing_color(0, 7).alpha());
    }
}
