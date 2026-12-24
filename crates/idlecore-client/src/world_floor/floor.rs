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
    pub trail: Vec<Handle<Image>>,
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
    for (i, terrain) in terrains_iter().enumerate() {
        if terrain == TerrainType::City {
            continue;
        }
        let variants = make(crate::ground_art::palette(terrain), i as u32 + 1);
        solid.by_terrain.insert(terrain, variants);
    }
    solid.trail = (0..16).map(|m| images.add(crate::housing::art::trail_image(m))).collect();
    *done = true;
}

const TRAIL_Z: f32 = FLOOR_TILE_Z + 300.0;

pub fn trail_mask(sx: i32, sy: i32) -> Option<u8> {
    use crate::housing::art::{E, N, S, W};
    let web = idlecore_core::trails::near(sx, sy).filter(|w| w.has((sx, sy)))?;
    let joins = |x: i32, y: i32| web.has((x, y)) || idlecore_core::villages::at(x, y, 0).is_some();
    Some([(N, 0, 1), (E, 1, 0), (S, 0, -1), (W, -1, 0)].into_iter().filter(|(_, x, y)| joins(sx + x, sy + y)).fold(0, |m, (bit, ..)| m | bit))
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
    shores: Query<(), With<Shore>>,
) {
    if shifted.read().count() == 0 {
        return;
    }
    for (&(sx, sy), &entity) in tiles.live.iter().chain(tiles.standing.iter().filter(|s| shores.contains(*s.1))) {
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
    water: Res<WaterTextures>,
    solid: Res<SolidFloorTextures>,
    city: Option<Res<CityTextures>>,
    sliced: Res<crate::slice::SlicedAtlas>,
    mut shores: ResMut<Shores>,
    mut images: ResMut<Assets<Image>>,
    mut lots: Local<HashMap<(i64, i64), crate::village::Lot>>,
) {
    if solid.by_terrain.is_empty() {
        return;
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

    let deep_row = idlecore_core::depths::first_row() - 40;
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
            if hr >= deep_row {
                continue;
            }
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
            let kind = |q: i32, r: i32| terrain_of.get(&idlecore_core::grid::TileCoord::new(q, r).to_id()).map(|t| t.0).filter(|t| *t != TerrainType::Water);
            let pale = if shallow.contains(&idlecore_core::grid::TileCoord::new(tile.0, tile.1).to_id()) { shallow_share(*sx, *sy, |q, r| kind(q, r).is_some()) } else { 0.0 };
            let edge = |dx: i32, dy: i32| { let t = slot_tile(*sx + dx, *sy + dy); kind(t.0, t.1) };
            if pale > 0.5 && !tiles.standing.contains_key(&(*sx, *sy)) {
                if let Some(shore) = shores.edge(&mut images, (*sx, *sy), Vec2::new(cx, cy), &edge) {
                    tiles.standing.insert((*sx, *sy), commands.spawn(shore).id());
                }
            }
            let tint = if pale > 0.0 {
                [base[0] * (1.0 + 0.5 * pale), base[1] * (1.0 + 0.35 * pale), base[2] * (1.0 + 0.2 * pale)]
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
            let Some(variants) = solid.by_terrain.get(&terrain) else { continue };
            if variants.is_empty() {
                continue;
            }
            let d = { let (gx, gy) = idlecore_core::grid::local_to_global(cx, cy); floor_detail(gx, gy, *terrain, variants.len()) };
            let pick = slot_hash(*sx, *sy, 0x6A09_E667) as usize % variants.len();
            let (handle, base_tint) = variants[pick].clone();
            let soft = soften_tint(d.tint, 0.35);
            let tint = [
                base_tint[0] * soft[0],
                base_tint[1] * soft[1],
                base_tint[2] * soft[2],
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
        if !matches!(*terrain, TerrainType::Water | TerrainType::City) {
            if let Some(image) = trail_mask(*sx, *sy).and_then(|m| solid.trail.get(m as usize)) {
                let dirt = Sprite { image: image.clone(), custom_size: Some(Vec2::splat(SLOT_SIZE * 1.02)), ..default() };
                commands.entity(entity).with_child((Name::new("trail"), dirt, Transform::from_xyz(0.0, 0.0, TRAIL_Z - z)));
            }
        }
        spawned += 1;

        if !tiles.standing.contains_key(&(*sx, *sy)) {
            if let Some(tree) = crate::nature_art::scenery_tree(*sx, *sy, *terrain) {
                if let Some(image) = sliced.items.get(crate::nature_art::tree_key(tree.style, tree.salt)).cloned() {
                    let size = crate::nature_art::drawn_size(crate::nature_art::tree_key(tree.style, tree.salt));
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
                let (frames, bob): (Vec<&'static str>, bool) = match piece {
                    Piece::House(v) => (vec![HOUSES[v]], false),
                    Piece::Fountain => (FOUNTAIN.to_vec(), true),
                    Piece::Stall => (STALL.to_vec(), true),
                    Piece::Prop(k) => (vec![k], false),
                };
                let handles: Vec<Handle<Image>> = frames.iter().filter_map(|k| sliced.items.get(*k).cloned()).collect();
                if handles.len() == frames.len() {
                    let size = crate::nature_art::drawn_size(frames[0]);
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
    fn trail_pieces_join_each_other_and_vanish_elsewhere() {
        use crate::housing::art::{E, N, S, W};
        let web = idlecore_core::trails::of(&idlecore_core::villages::VILLAGES[0]);
        for (x, y) in web.slots() {
            let m = trail_mask(x, y).unwrap();
            assert_ne!(m, 0, "lonely piece at {x},{y}");
            for (bit, back, dx, dy) in [(N, S, 0, 1), (S, N, 0, -1), (E, W, 1, 0), (W, E, -1, 0)] {
                if m & bit != 0 {
                    assert!(trail_mask(x + dx, y + dy).is_none_or(|n| n & back != 0));
                }
            }
        }
        assert_eq!(trail_mask(0, 0), None);
        assert!(TRAIL_Z > FLOOR_TILE_Z + 4096.0 * 0.05 && TRAIL_Z < -39_000.0);
    }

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
