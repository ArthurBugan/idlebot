use super::*;

#[derive(Component)]
pub struct SceneryTrunk(pub i32, pub i32, pub &'static str);

#[derive(Component)]
pub struct TreeShake(pub f32);

#[derive(Component)]
pub struct TreeHitAnim(pub f32);

#[derive(Component)]
pub struct FallingTree {
    pub(super) t: f32,
    pub(super) dir: f32,
}

#[derive(Component)]
pub struct LogPop(pub(super) f32);

pub(super) const HIT_FRAME_SECS: [f32; 4] = [0.0, 0.07, 0.11, 0.11];

pub fn sync_scenery_stumps(
    mut commands: Commands,
    time: Res<Time>,
    net: Res<crate::net::plugin::Net>,
    sliced: Res<crate::slice::SlicedAtlas>,
    player: Res<PlayerTransform>,
    mut seen: Local<HashMap<u64, u8>>,
    mut every: Local<f32>,
    mut trees: Query<(Entity, &SceneryTrunk, &mut Visibility, &mut Transform, &mut Sprite, Option<&mut TreeShake>, Option<&mut TreeHitAnim>)>,
    mut falling: Query<(Entity, &mut FallingTree, &mut Transform, &mut Sprite), Without<SceneryTrunk>>,
    mut logs: Query<(Entity, &mut LogPop, &mut Transform, &mut Sprite), (Without<SceneryTrunk>, Without<FallingTree>)>,
) {
    use crate::nature_art::{hit_key, stump_key};
    let dt = time.delta_secs();
    let image = |key: &str| sliced.items.get(key).cloned();
    for (e, trunk, _, mut tf, mut sprite, shake, hit) in trees.iter_mut() {
        if let Some(mut sh) = shake {
            sh.0 -= dt;
            if sh.0 <= 0.0 {
                tf.rotation = Quat::IDENTITY;
                commands.entity(e).remove::<TreeShake>();
            } else {
                tf.rotation = Quat::from_rotation_z((sh.0 * 40.0).sin() * 0.06 * sh.0 / 0.35);
            }
        }
        if let Some(mut h) = hit {
            h.0 += dt;
            let mut acc = 0.0;
            let mut frame = None;
            for (i, d) in HIT_FRAME_SECS.iter().enumerate().skip(1) {
                acc += d;
                if h.0 < acc {
                    frame = Some(i as u32);
                    break;
                }
            }
            let key = match frame {
                Some(f) => hit_key(trunk.2, f),
                None => {
                    commands.entity(e).remove::<TreeHitAnim>();
                    trunk.2.to_string()
                }
            };
            if let Some(img) = image(&key) {
                sprite.image = img;
            }
        }
    }
    for (e, mut f, mut tf, mut sprite) in falling.iter_mut() {
        f.t += dt;
        let k = (f.t / 0.7).min(1.0);
        tf.rotation = Quat::from_rotation_z(f.dir * k * k * std::f32::consts::FRAC_PI_2);
        let fade = ((f.t - 0.7) / 0.35).clamp(0.0, 1.0);
        sprite.color = Color::srgba(1.0, 1.0, 1.0, 1.0 - fade);
        if f.t > 1.05 {
            commands.entity(e).despawn();
        }
    }
    for (e, mut l, mut tf, mut sprite) in logs.iter_mut() {
        l.0 += dt;
        let k = (l.0 / 0.25).min(1.0);
        tf.scale = Vec3::splat(0.4 + 0.6 * k);
        let fade = ((l.0 - 1.6) / 0.5).clamp(0.0, 1.0);
        sprite.color = Color::srgba(1.0, 1.0, 1.0, 1.0 - fade);
        if l.0 > 2.1 {
            commands.entity(e).despawn();
        }
    }
    *every -= dt;
    if *every > 0.0 {
        return;
    }
    *every = 0.1;
    let now = crate::time_ext::now_unix_secs();
    let rows: HashMap<u64, (u8, u64)> = {
        use crate::net::gen::SceneryStumpTableAccess;
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        conn.db.scenery_stump().iter().map(|r| (r.key, (r.hits, r.regrow_at))).collect()
    };
    let me = player.translation.truncate();
    for (e, trunk, mut vis, tf, mut sprite, _, _) in trees.iter_mut() {
        let key = idlecore_core::scenery::stump_key(trunk.0, trunk.1);
        let (hits, regrow) = rows.get(&key).copied().unwrap_or((0, 0));
        let felled = regrow > now;
        let built_over = idlecore_core::scenery::built_over(regrow, now);
        vis.set_if_neq(if built_over { Visibility::Hidden } else { Visibility::Visible });
        let prev = seen.insert(key, if felled { u8::MAX } else { hits });
        let was_felled = prev == Some(u8::MAX);
        if felled && !was_felled {
            if let Some(stump) = image(&stump_key(trunk.2)) {
                if prev.is_some() {
                    let dir = if tf.translation.x >= me.x { -1.0 } else { 1.0 };
                    commands.spawn((
                        Name::new("falling-tree"),
                        FallingTree { t: 0.0, dir },
                        Sprite { image: image(trunk.2).unwrap_or_else(|| sprite.image.clone()), custom_size: sprite.custom_size, flip_x: sprite.flip_x, ..default() },
                        bevy::sprite::Anchor::BOTTOM_CENTER,
                        Transform::from_translation(tf.translation + Vec3::Z * 0.01),
                    ));
                    if let Some(log) = image(crate::nature_art::LOGS_KEY) {
                        let side = -dir * crate::nature_art::TEXEL * 14.0;
                        commands.spawn((
                            Name::new("log-pop"),
                            LogPop(0.0),
                            Sprite { image: log, custom_size: Some(crate::nature_art::drawn_size(crate::nature_art::LOGS_KEY) * 0.8), ..default() },
                            bevy::sprite::Anchor::BOTTOM_CENTER,
                            Transform::from_translation(tf.translation + Vec3::new(side, 0.0, 0.02)),
                        ));
                    }
                }
                sprite.image = stump;
                sprite.custom_size = Some(crate::nature_art::drawn_size(&stump_key(trunk.2)));
                commands.entity(e).remove::<TreeHitAnim>().remove::<TreeShake>();
            }
        } else if !felled && was_felled {
            if let Some(img) = image(trunk.2) {
                sprite.image = img;
                sprite.custom_size = Some(crate::nature_art::drawn_size(trunk.2));
            }
        } else if !felled && prev.is_some_and(|b| hits > b) {
            commands.entity(e).insert((TreeShake(0.35), TreeHitAnim(0.0)));
        }
    }
}

pub const TRUNK_RADIUS: Vec2 = Vec2::new(0.95, 0.55);

pub fn trunk_base(t: &Transform) -> Vec2 {
    Vec2::new(t.translation.x, t.translation.y + crate::nature_art::TEXEL * 2.5)
}

pub fn hits_trunk(trunks: &[Vec2], p: Vec2) -> bool {
    trunks.iter().any(|c| {
        let d = (p - *c) / TRUNK_RADIUS;
        d.length_squared() < 1.0
    })
}
