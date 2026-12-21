use super::*;

#[derive(Resource, Default)]
pub struct WorldObjectState {
    pub visuals: HashMap<u64, Entity>,
    pub rendered: HashMap<u64, (String, bool, i32, i32, u8)>,
}

pub(super) fn kind_height(kind: &str, mature: bool) -> f32 {
    match kind {
        OBJ_GRASS if mature => 1.8,
        OBJ_GRASS => 0.9,
        OBJ_ROCK => 2.2,
        OBJ_TREE if mature => 4.2,
        OBJ_TREE => 2.4,
        OBJ_LOG => 1.3,
        OBJ_CRAFT_BENCH => 2.6,
        OBJ_CAMPFIRE => 3.8,
        _ => 2.0,
    }
}

pub const HIT_SHAKE_SECS: f32 = 0.28;

#[derive(Component)]
pub struct HitShake {
    pub base_x: f32,
    pub left: f32,
}

pub fn damage_wear(kind: &str, hits: u8) -> f32 {
    let max = match kind {
        OBJ_ROCK => idlecore_core::crafting::ROCK_HAND_HITS,
        OBJ_TREE => idlecore_core::crafting::TREE_SHAKES,
        _ => return 0.0,
    };
    (hits as f32 / max.max(1) as f32).clamp(0.0, 1.0)
}

pub fn shake_hit_objects(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Transform, &mut HitShake)>) {
    for (e, mut tf, mut shake) in &mut q {
        shake.left -= time.delta_secs();
        if shake.left <= 0.0 {
            tf.translation.x = shake.base_x;
            commands.entity(e).remove::<HitShake>();
            continue;
        }
        let k = shake.left / HIT_SHAKE_SECS;
        tf.translation.x = shake.base_x + (shake.left * 70.0).sin() * 0.18 * k;
    }
}

pub fn update_world_object_visuals(
    mut commands: Commands,
    sliced: Res<crate::slice::SlicedAtlas>,
    net: Res<crate::net::plugin::Net>,
    player_transform: Res<PlayerTransform>,
    extent: Res<crate::plugins::camera::ViewExtent>,
    props: Res<PropTextures>,
    time: Res<Time>,
    mut next_scan: Local<f64>,
    mut last_px: Local<f32>,
    mut last_py: Local<f32>,
    mut state: ResMut<WorldObjectState>,
) {
    if !props.ready {
        return;
    }
    let px = player_transform.translation.x;
    let py = player_transform.translation.y;
    let moved = ((px - *last_px).powi(2) + (py - *last_py).powi(2)).sqrt();
    let interval = if moved > 2.0 { 0.15 } else { 1.0 };
    if time.elapsed_secs_f64() < *next_scan {
        return;
    }
    *next_scan = time.elapsed_secs_f64() + interval;
    *last_px = px;
    *last_py = py;
    let conn_guard = net.conn.lock().unwrap();
    let Some(conn) = conn_guard.as_ref() else { return };
    let max_dist = (RENDER_RADIUS_HEXES + 2.0 * WorldGenConfig::TILE_SIZE)
        .max((extent.half_diagonal * 1.1).min(230.0));

    let now = now_unix_secs();

    let mut seen: std::collections::HashSet<u64> = std::collections::HashSet::new();
    let mut pending: Vec<(f32, u64)> = Vec::new();
    for row in crate::net::gen::WorldObjectTableAccess::world_object(&conn.db).iter() {
        let coord = idlecore_core::grid::TileCoord::from_id(row.hex_id);
        let (hx, hy) = idlecore_core::grid::WorldGrid::tile_center_local(coord.x, coord.y);
        let wx = hx + row.offset_x;
        let wy = hy + row.offset_y;
        if (wx - px).powi(2) + (wy - py).powi(2) > max_dist * max_dist {
            continue;
        }
        seen.insert(row.object_id);

        let mature = row.mature_at == 0 || now >= row.mature_at;
        let key = (
            row.kind.clone(),
            mature,
            (wx * 16.0) as i32,
            (wy * 16.0) as i32,
            row.hits,
        );
        if state.rendered.get(&row.object_id) == Some(&key) {
            continue;
        }
        let dx = wx - px;
        let dy = wy - py;
        pending.push((dx * dx + dy * dy, row.object_id));
    }

    if pending.len() > SPRITE_SPAWNS_PER_PASS {
        pending.sort_by(|a, b| a.0.total_cmp(&b.0));
        pending.truncate(SPRITE_SPAWNS_PER_PASS);
    }

    for (_, object_id) in pending {
        let Some(row) = crate::net::gen::WorldObjectTableAccess::world_object(&conn.db)
            .object_id()
            .find(&object_id)
        else {
            continue;
        };
        let coord = idlecore_core::grid::TileCoord::from_id(row.hex_id);
        let (hx, hy) = idlecore_core::grid::WorldGrid::tile_center_local(coord.x, coord.y);
        let wx = hx + row.offset_x;
        let wy = hy + row.offset_y;
        let mature = row.mature_at == 0 || now >= row.mature_at;
        let flip = row.object_id % 2 == 0;
        let (handle, height, aspect, tint) = match row.kind.as_str() {
            OBJ_GRASS => {
                if mature {
                    (
                        &props.grass_mature,
                        kind_height(OBJ_GRASS, true),
                        props.grass_mature_aspect,
                        Color::srgb(0.42, 0.72, 0.38),
                    )
                } else {
                    (
                        &props.sapling,
                        kind_height(OBJ_GRASS, false),
                        props.sapling_aspect,
                        Color::srgb(0.65, 0.85, 0.5),
                    )
                }
            }
            OBJ_ROCK => (&props.rock, kind_height(OBJ_ROCK, true), props.rock_aspect, Color::WHITE),
            OBJ_LOG => (&props.log, kind_height(OBJ_LOG, true), props.log_aspect, Color::WHITE),
            OBJ_CRAFT_BENCH => (&props.bench, kind_height(OBJ_CRAFT_BENCH, true), props.bench_aspect, Color::WHITE),
            OBJ_COOKING_POT => {
                let Some(h) = sliced.items.get(&crate::food_art::pot_key(1)) else { continue };
                (h, kind_height(OBJ_CRAFT_BENCH, true), 1.0, Color::WHITE)
            }
            OBJ_CAMPFIRE => {
                let Some(h) = sliced.items.get(&crate::food_art::campfire_key(0)) else { continue };
                (h, kind_height(OBJ_CAMPFIRE, true), 0.5, Color::WHITE)
            }
            OBJ_FURNACE | OBJ_ANVIL => {
                let key = if row.kind == OBJ_FURNACE { atlas::FURNACE } else { atlas::ANVIL };
                let Some(h) = sliced.items.get(key) else { continue };
                (h, kind_height(OBJ_CRAFT_BENCH, true), 1.0, Color::WHITE)
            }
            OBJ_TREE => {
                if mature {
                    (&props.tree, kind_height(OBJ_TREE, true), props.tree_aspect, Color::WHITE)
                } else {
                    (
                        &props.sapling,
                        kind_height(OBJ_TREE, false),
                        props.sapling_aspect,
                        Color::srgb(0.65, 0.85, 0.5),
                    )
                }
            }
            other => {
                warn!("unknown world object kind '{other}'");
                continue;
            }
        };
        let base_size = Vec2::new(height * aspect, height);
        let wear = damage_wear(&row.kind, row.hits);
        let tint = tint.mix(&Color::srgb(0.45, 0.38, 0.32), wear * 0.6);
        let size = base_size * (1.0 - wear * 0.12);
        let was_hit = state.rendered.get(&row.object_id).is_some_and(|k| k.4 < row.hits);
        let key = (
            row.kind.clone(),
            mature,
            (wx * 16.0) as i32,
            (wy * 16.0) as i32,
            row.hits,
        );

        if let Some(entity) = state.visuals.get(&row.object_id).copied() {
            commands.entity(entity).despawn();
        }
        let sprite = commands.spawn((
            Name::new(format!("obj-{}-{}", row.kind, row.object_id)),
            Sprite {
                image: handle.clone(),
                custom_size: Some(size),
                color: tint,
                flip_x: flip,
                ..default()
            },
            Transform::from_xyz(
                wx,
                wy - idlecore_core::slots::SLOT_SIZE * 0.25 + size.y * 0.5,
                prop_depth(wy) + 0.55,
            ),
            Visibility::Visible,
        ));
        let sprite_id = sprite.id();
        match row.kind.as_str() {
            OBJ_CAMPFIRE => {
                commands.entity(sprite_id).insert(crate::lighting::GameLight::fire());
            }
            OBJ_FURNACE => {
                commands.entity(sprite_id).insert((crate::lighting::GameLight::forge(), crate::shadows::CastsSunShadow));
            }
            OBJ_TREE | OBJ_ROCK | OBJ_CRAFT_BENCH | OBJ_LOG | OBJ_ANVIL | OBJ_COOKING_POT => {
                commands.entity(sprite_id).insert(crate::shadows::CastsSunShadow);
            }
            _ => {}
        }
        if was_hit {
            commands.entity(sprite_id).insert(HitShake { base_x: wx, left: HIT_SHAKE_SECS });
        }
        if row.kind == OBJ_COOKING_POT || row.kind == OBJ_CAMPFIRE {
            let frames: Vec<Handle<Image>> = if row.kind == OBJ_CAMPFIRE {
                (0..crate::food_art::CAMPFIRE_FRAMES).filter_map(|f| sliced.items.get(&crate::food_art::campfire_key(f)).cloned()).collect()
            } else {
                (1..crate::food_art::POT_FRAMES).filter_map(|f| sliced.items.get(&crate::food_art::pot_key(f)).cloned()).collect()
            };
            if !frames.is_empty() {
                commands.entity(sprite_id).insert(DecoAnim {
                    frames,
                    index: (row.object_id % 4) as usize,
                    timer: Timer::from_seconds(0.15, TimerMode::Repeating),
                });
            }
        }
        state.visuals.insert(row.object_id, sprite_id);
        state.rendered.insert(row.object_id, key);
    }

    let stale: Vec<u64> = state
        .visuals
        .keys()
        .filter(|id| !seen.contains(id))
        .copied()
        .collect();
    for object_id in stale {
        if let Some(entity) = state.visuals.remove(&object_id) {
            commands.entity(entity).despawn();
        }
        state.rendered.remove(&object_id);
    }
}

#[cfg(test)]
mod wear_tests {
    use super::*;

    #[test]
    fn wear_grows_with_hits_and_ignores_other_kinds() {
        assert_eq!(damage_wear("Rock", 0), 0.0);
        assert!(damage_wear("Rock", 1) > 0.0 && damage_wear("Rock", 1) < damage_wear("Rock", 2));
        assert_eq!(damage_wear("Tree", 200), 1.0);
        assert_eq!(damage_wear("Grass", 3), 0.0);
    }
}
