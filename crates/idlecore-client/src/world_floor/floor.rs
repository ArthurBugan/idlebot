use super::*;

pub(super) fn slot_hash(sx: i32, sy: i32, salt: u32) -> u32 {
    let mut x = (sx as u32).wrapping_mul(0x9E37_79B9)
        ^ (sy as u32).wrapping_mul(0x85EB_CA6B)
        ^ salt.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 13;
    x = x.wrapping_mul(0x27D4_EB2F);
    x ^= x >> 16;
    x
}

#[derive(Resource, Default)]
pub struct SolidFloorTextures {
    pub by_terrain: HashMap<TerrainType, Vec<(Handle<Image>, [f32; 3])>>,
    pub path_variants: Vec<(Handle<Image>, [f32; 3])>,
}

#[derive(Resource, Default)]
pub struct RaidPathSlots {
    pub lane: std::collections::HashSet<(i32, i32)>,
    pub pad: std::collections::HashSet<(i32, i32)>,
    pub dirty: bool,
}

pub fn init_solid_floor_textures(
    mut solid: ResMut<SolidFloorTextures>,
    mut images: ResMut<Assets<Image>>,
    mut done: Local<bool>,
) {
    if *done || !solid.by_terrain.is_empty() {
        return;
    }
    let mut make = |pal: crate::ground_art::GroundPalette, salt: u32| -> Vec<(Handle<Image>, [f32; 3])> {
        (0..crate::ground_art::GROUND_VARIANTS as u32)
            .map(|v| (images.add(crate::ground_art::ground_image(pal, salt * 31 + v + 1)), [1.0, 1.0, 1.0]))
            .collect()
    };
    solid.path_variants = make(crate::ground_art::path_palette(), 97);
    for (i, terrain) in terrains_iter().enumerate() {
        if terrain == TerrainType::City {
            continue;
        }
        let variants = make(crate::ground_art::palette(terrain), i as u32 + 1);
        solid.by_terrain.insert(terrain, variants);
    }
    *done = true;
}

pub fn soften_tint(t: [f32; 3], amount: f32) -> [f32; 3] {
    [1.0 + (t[0] - 1.0) * amount, 1.0 + (t[1] - 1.0) * amount, 1.0 + (t[2] - 1.0) * amount]
}

pub(super) fn terrains_iter() -> impl Iterator<Item = TerrainType> {
    [
        TerrainType::Grass,
        TerrainType::Forest,
        TerrainType::Desert,
        TerrainType::Polluted,
        TerrainType::Tundra,
        TerrainType::Taiga,
        TerrainType::Grassland,
        TerrainType::TropicalRainforest,
        TerrainType::Mountain,
        TerrainType::City,
    ]
    .into_iter()
}

#[cfg(test)]
pub(super) fn cell_variant(q: i32, r: i32, n: usize) -> usize {
    let mut x = (q as u32).wrapping_mul(0x9E37_79B9) ^ (r as u32).wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 16;
    (x % n as u32) as usize
}

#[derive(Resource, Default)]
pub struct FloorTiles {
    pub live: HashMap<(i32, i32), Entity>,
    pub standing: HashMap<(i32, i32), Entity>,
    pub last_player_slot: Option<(i32, i32)>,
    pub last_spawn_r: Option<f32>,
    pub last_chunk_sig: usize,
}

pub fn realign_floor_after_shift(
    mut shifted: MessageReader<crate::floating_origin::OriginShifted>,
    tiles: Res<FloorTiles>,
    mut transforms: Query<&mut Transform>,
) {
    if shifted.read().count() == 0 {
        return;
    }
    for (&(sx, sy), &entity) in &tiles.live {
        if let Ok(mut t) = transforms.get_mut(entity) {
            let (cx, cy) = slot_center(sx, sy);
            t.translation = Vec3::new(cx, cy, t.translation.z);
        }
    }
}

pub const FLOOR_SPAWN_RADIUS_SLOTS: i32 = 16;

pub const FLOOR_MAX_RADIUS_UNITS: f32 = 260.0;

pub const FLOOR_HIDE_BELOW_ZOOM: f32 = 2.5;

pub(super) const FLOOR_SPAWNS_PER_PASS: usize = if cfg!(target_arch = "wasm32") { 160 } else { 512 };

pub(super) const RENDER_RADIUS_HEXES: f32 = 12.0 * WorldGenConfig::TILE_SIZE;

pub(super) const SPRITE_SPAWNS_PER_PASS: usize = 32;

pub fn update_world_floor(
    mut commands: Commands,
    streaming_world: Res<StreamingWorldResource>,
    player_transform: Res<PlayerTransform>,
    extent: Res<crate::plugins::camera::ViewExtent>,
    zoom: Res<crate::plugins::camera::CameraZoom>,
    mut tiles: ResMut<FloorTiles>,
    mut paths: ResMut<RaidPathSlots>,
    water: Res<WaterTextures>,
    solid: Res<SolidFloorTextures>,
    city: Option<Res<CityTextures>>,
    sliced: Res<crate::slice::SlicedAtlas>,
    mut lots: Local<HashMap<(i64, i64), crate::village::Lot>>,
) {
    if solid.by_terrain.is_empty() {
        return;
    }
    if paths.dirty {
        paths.dirty = false;
        tiles.last_player_slot = None;
        let repaint: Vec<(i32, i32)> = tiles
            .live
            .keys()
            .filter(|s| paths.lane.contains(s) || paths.pad.contains(s))
            .copied()
            .collect();
        for (sx, sy) in repaint {
            if let Some(entity) = tiles.live.remove(&(sx, sy)) {
                commands.entity(entity).despawn();
                if let Some(be) = tiles.standing.remove(&(sx, sy)) {
                    commands.entity(be).despawn();
                }
            }
        }
    }
    let px = player_transform.translation.x;
    let py = player_transform.translation.y;
    let player_slot = world_pos_to_slot(px, py);

    let (psx, psy) = player_slot;
    let min_r = FLOOR_SPAWN_RADIUS_SLOTS as f32 * SLOT_SIZE;
    let spawn_r = if zoom.scale < FLOOR_HIDE_BELOW_ZOOM {
        0.0
    } else {
        min_r.max((extent.half_diagonal * 1.15).min(FLOOR_MAX_RADIUS_UNITS))
    };
    let spawn_slots = (spawn_r / SLOT_SIZE).ceil() as i32;
    let spawn_r2 = spawn_r * spawn_r;

    let chunk_count = streaming_world.chunks.chunks.keys().fold(0usize, |acc, &(q, r)| {
        acc ^ ((q as usize).wrapping_mul(0x9E37_79B9) ^ (r as usize).wrapping_mul(0x85EB_CA6B)).rotate_left(7)
    });
    if tiles.last_player_slot == Some(player_slot)
        && tiles.last_spawn_r == Some(spawn_r)
        && tiles.last_chunk_sig == chunk_count
    {
        return;
    }

    let (hq, hr) = world_pos_to_tile(px, py, WorldGenConfig::TILE_SIZE);
    let (ccq, ccr) = hex_to_chunk_coord(hq, hr, WorldGenConfig::CHUNK_SIZE);
    let mut terrain_of: HashMap<u64, (TerrainType, WaterClass)> = HashMap::new();
    for cq in (ccq - 2)..=(ccq + 2) {
        for cr in (ccr - 2)..=(ccr + 2) {
            let Some(chunk) = streaming_world.chunks.chunks.get(&(cq, cr)) else { continue };
            for cell in &chunk.cells {
                let id = idlecore_core::grid::TileCoord::new(cell.x, cell.y).to_id();
                terrain_of.insert(id, (cell.terrain, cell.water));
            }
        }
    }

    let mut shallow: std::collections::HashSet<u64> = std::collections::HashSet::new();
    for (&id, &(t, _)) in &terrain_of {
        if t == TerrainType::Water {
            continue;
        }
        let tile = idlecore_core::grid::TileCoord::from_id(id);
        for (nx, ny) in tile.neighbors() {
            shallow.insert(idlecore_core::grid::TileCoord::new(nx, ny).to_id());
        }
    }

    let mut wanted: Vec<(f32, i32, i32, TerrainType, WaterClass)> = Vec::new();
    for sx in (psx - spawn_slots)..=(psx + spawn_slots) {
        for sy in (psy - spawn_slots)..=(psy + spawn_slots) {
            let (cx, cy) = slot_center(sx, sy);
            let dx = cx - px;
            let dy = cy - py;
            let d2 = dx * dx + dy * dy;
            if d2 > spawn_r2 {
                continue;
            }
            let (hq, hr) = slot_tile(sx, sy);
            let Some(&(terrain, wat)) =
                terrain_of.get(&idlecore_core::grid::TileCoord::new(hq, hr).to_id())
            else {
                continue;
            };
            wanted.push((d2, sx, sy, terrain, wat));
        }
    }
    wanted.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut spawned = 0usize;
    let mut complete = true;
    for (_, sx, sy, terrain, wat) in &wanted {
        if tiles.live.contains_key(&(*sx, *sy)) {
            continue;
        }
        if spawned >= FLOOR_SPAWNS_PER_PASS {
            complete = false;
            break;
        }
        let (cx, cy) = slot_center(*sx, *sy);
        let (image, tint) = if *terrain == TerrainType::Water {
            let Some(white) = water.white.clone() else { continue };
            let base = water
                .by_class
                .get(&wat)
                .or_else(|| water.by_class.values().next())
                .copied()
                .unwrap_or([0.15, 0.36, 0.58]);
            let tile = slot_tile(*sx, *sy);
            let tint = if shallow.contains(&idlecore_core::grid::TileCoord::new(tile.0, tile.1).to_id()) {
                [base[0] * 1.5, base[1] * 1.35, base[2] * 1.2]
            } else {
                let h = slot_hash(*sx, *sy, 0x5E17_A17D);
                match h % 3 {
                    0 => [base[0] * 0.92, base[1] * 0.95, base[2] * 0.98],
                    1 => base,
                    _ => [base[0] * 1.06, base[1] * 1.05, base[2] * 1.04],
                }
            };
            (white, tint)
        } else if *terrain == TerrainType::City {
            let (here, lot) = city_lot(*sx, *sy, &mut lots);
            match (here, lot) {
                (CityCellKind::Road, _) => {
                    let Some(c) = city.as_ref() else { continue };
                    let v = (slot_hash(*sx, *sy, 5) % 3) as f32;
                    (c.pavement.clone(), [0.95 + 0.03 * v, 0.95 + 0.03 * v, 0.95 + 0.02 * v])
                }
                (_, crate::village::Lot::Plaza(..)) => {
                    let Some(c) = city.as_ref() else { continue };
                    (c.sidewalk.clone(), [1.0, 1.0, 1.0])
                }
                _ => {
                    let Some(variants) = solid.by_terrain.get(&TerrainType::Grass) else { continue };
                    let (h, t) = &variants[(slot_hash(*sx, *sy, 3) as usize) % variants.len().max(1)];
                    (h.clone(), *t)
                }
            }
        } else {
            let on_path = paths.lane.contains(&(*sx, *sy))
                || paths.pad.contains(&(*sx, *sy));
            let Some(variants) = solid.by_terrain.get(&terrain) else { continue };
            let variants: &[(
                Handle<Image>,
                [f32; 3],
            )] = if on_path && !solid.path_variants.is_empty() {
                &solid.path_variants
            } else {
                variants
            };
            if variants.is_empty() {
                continue;
            }
            let d = { let (gx, gy) = idlecore_core::grid::local_to_global(cx, cy); floor_detail(gx, gy, *terrain, variants.len()) };
            let pick = slot_hash(*sx, *sy, 0x6A09_E667) as usize % variants.len();
            let (handle, base_tint) = variants[pick].clone();
            let dark = if paths.pad.contains(&(*sx, *sy)) { 0.62 } else { 1.0 };
            let soft = soften_tint(d.tint, 0.35);
            let tint = [
                base_tint[0] * soft[0] * dark,
                base_tint[1] * soft[1] * dark,
                base_tint[2] * soft[2] * dark,
            ];
            (handle, tint)
        };
        let z = floor_tile_z(&image);
        let entity = commands
            .spawn((
                Name::new(format!("tile({sx},{sy})")),
                Sprite {
                    image,
                    custom_size: Some(Vec2::splat(SLOT_SIZE * 1.02)),
                    color: Color::srgb(tint[0], tint[1], tint[2]),
                    flip_x: false,
                    ..default()
                },
                Transform::from_xyz(cx, cy, z),
            ))
            .id();
        tiles.live.insert((*sx, *sy), entity);
        spawned += 1;

        let on_path = paths.lane.contains(&(*sx, *sy)) || paths.pad.contains(&(*sx, *sy));
        if !on_path && !tiles.standing.contains_key(&(*sx, *sy)) {
            if let Some(tree) = crate::nature_art::scenery_tree(*sx, *sy, *terrain) {
                if let Some(image) = sliced.items.get(crate::nature_art::tree_key(tree.style, tree.salt)).cloned() {
                    let size = crate::nature_art::TREE_SIZE;
                    let (tx, ty) = (cx + tree.offset.x, cy + tree.offset.y);
                    let t = commands
                        .spawn((
                            Name::new("scenery-tree"),
                            SceneryTrunk(*sx, *sy, crate::nature_art::tree_key(tree.style, tree.salt)),
                            crate::shadows::CastsSunShadow,
                            Sprite {
                                image,
                                custom_size: Some(size),
                                flip_x: tree.salt & 1 == 1,
                                ..default()
                            },
                            bevy::sprite::Anchor::BOTTOM_CENTER,
                            Transform::from_xyz(tx, ty - crate::nature_art::TEXEL * 2.5, prop_depth(ty)),
                            Visibility::Visible,
                        ))
                        .id();
                    tiles.standing.insert((*sx, *sy), t);
                }
            }
        }

        if *terrain == TerrainType::City && !tiles.standing.contains_key(&(*sx, *sy)) {
            let (_, lot) = city_lot(*sx, *sy, &mut lots);
            if let Some(piece) = crate::village::piece_at(*sx, *sy, lot, city_kind_at) {
                use crate::village::{Piece, FOUNTAIN, HOUSES, STALL};
                let (frames, rect, bob): (Vec<&'static str>, (u32, u32, u32, u32), bool) = match piece {
                    Piece::House(v) => (vec![HOUSES[v].key], HOUSES[v].rect, false),
                    Piece::Fountain => (FOUNTAIN.iter().map(|f| f.key).collect(), FOUNTAIN[0].rect, true),
                    Piece::Stall => (STALL.iter().map(|f| f.key).collect(), STALL[0].rect, true),
                    Piece::Prop(k) => (vec![k], crate::village::prop(k).rect, false),
                };
                let handles: Vec<Handle<Image>> = frames.iter().filter_map(|k| sliced.items.get(*k).cloned()).collect();
                if handles.len() == frames.len() {
                    let size = Vec2::new(rect.2 as f32, rect.3 as f32) * crate::nature_art::TEXEL;
                    let mut e = commands.spawn((
                        Name::new("village-piece"),
                        crate::shadows::CastsSunShadow,
                        Sprite {
                            image: handles[0].clone(),
                            custom_size: Some(size),
                            flip_x: matches!(piece, Piece::Prop(_)) && (*sx ^ *sy) & 1 == 1,
                            ..default()
                        },
                        bevy::sprite::Anchor::BOTTOM_CENTER,
                        Transform::from_xyz(cx, cy - SLOT_SIZE * 0.45, prop_depth(cy - SLOT_SIZE * 0.45)),
                        Visibility::Visible,
                    ));
                    match piece {
                        Piece::Prop("vil_lamp") => {
                            e.insert(crate::lighting::GameLight::lamp(size.y));
                        }
                        Piece::House(_) if (*sx ^ *sy).rem_euclid(3) != 0 => {
                            e.insert(crate::lighting::GameLight::window(size.y));
                        }
                        _ => {}
                    }
                    if bob && handles.len() > 1 {
                        e.insert(DecoAnim {
                            frames: handles,
                            index: 0,
                            timer: Timer::from_seconds(0.16, TimerMode::Repeating),
                        });
                    }
                    let id = e.id();
                    tiles.standing.insert((*sx, *sy), id);
                }
            }
        }
    }

    let despawn_r2 = (spawn_r + 2.0 * SLOT_SIZE).powi(2);
    let px2 = px;
    let py2 = py;
    let mut removed_slots: Vec<(i32, i32)> = Vec::new();
    tiles.live.retain(|(sx, sy), entity| {
        let (cx, cy) = slot_center(*sx, *sy);
        let dx = cx - px2;
        let dy = cy - py2;
        if dx * dx + dy * dy > despawn_r2 {
            commands.entity(*entity).despawn();
            removed_slots.push((*sx, *sy));
            return false;
        }
        true
    });
    for (sx, sy) in removed_slots {
        if let Some(be) = tiles.standing.remove(&(sx, sy)) {
            commands.entity(be).despawn();
        }
    }

    if complete {
        tiles.last_player_slot = Some(player_slot);
        tiles.last_spawn_r = Some(spawn_r);
        tiles.last_chunk_sig = chunk_count;
    }
}

#[cfg(test)]
mod tests_floor_variants {
    use super::*;

    #[test]
    fn cell_variant_is_deterministic_and_in_range() {
        for q in -50..50 {
            for r in -50..50 {
                let v = cell_variant(q, r, 3);
                assert!(v < 3);
                assert_eq!(v, cell_variant(q, r, 3));
            }
        }
        assert_ne!(cell_variant(0, 0, 3), cell_variant(1, 0, 3));
    }
}
