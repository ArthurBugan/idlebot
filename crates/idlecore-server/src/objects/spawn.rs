use super::*;

pub(super) fn obj_hash(hex_id: u64, slot: u8) -> u64 {
    let mut x = hex_id.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ u64::from(slot).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ 0x6A09_E667_F3BC_C909;
    x ^= x >> 33;
    x = x.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    x ^= x >> 33;
    x.wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

pub(super) const SPACING_RADIUS: i32 = 3;

pub(super) fn hex_wins_spacing(hex_id: u64) -> bool {
    let coord = idlecore_core::grid::TileCoord::from_id(hex_id);
    let my = obj_hash(hex_id, 0);
    for dq in -SPACING_RADIUS..=SPACING_RADIUS {
        for dr in -SPACING_RADIUS..=SPACING_RADIUS {
            if dq == 0 && dr == 0 {
                continue;
            }
            let dist = dq.abs().max(dr.abs());
            if dist > SPACING_RADIUS {
                continue;
            }
            let n = idlecore_core::grid::TileCoord::new(coord.x + dq, coord.y + dr);
            if obj_hash(n.to_id(), 0) >= my {
                return false;
            }
        }
    }
    true
}

pub(super) fn natural_spawn(terrain: TerrainType, slot: u8, h: u64) -> Option<&'static str> {
    let roll = h % 100;
    let kind = match terrain {
        TerrainType::Grass => {
            if slot == 5 {
                (roll < 2).then_some(OBJ_ROCK)
            } else if slot <= 2 {
                (roll < 22).then_some(OBJ_GRASS)
            } else {
                None
            }
        }
        TerrainType::Grassland => {
            if slot == 5 {
                (roll < 2).then_some(OBJ_ROCK)
            } else if slot <= 1 {
                (roll < 24).then_some(OBJ_GRASS)
            } else {
                None
            }
        }
        TerrainType::Forest
        | TerrainType::Taiga
        | TerrainType::TropicalRainforest => {
            if slot == 5 {
                (roll < 6).then_some(OBJ_ROCK)
            } else if slot <= 2 {
                if roll < 20 {
                    Some(OBJ_GRASS)
                } else if roll < 28 {
                    Some(OBJ_LOG)
                } else {
                    None
                }
            } else {
                None
            }
        }
        TerrainType::Desert | TerrainType::Tundra => {
            if slot == 5 {
                (roll < 6).then_some(OBJ_ROCK)
            } else if slot == 0 {
                (roll < 6).then_some(OBJ_GRASS)
            } else {
                None
            }
        }
        TerrainType::Mountain => {
            if slot == 4 {
                (roll < 45).then_some(OBJ_ROCK)
            } else if slot == 0 {
                (roll < 5).then_some(OBJ_GRASS)
            } else {
                None
            }
        }
        TerrainType::City | TerrainType::Water | TerrainType::Polluted => None,
    };
    kind
}

pub fn ensure_objects(ctx: &ReducerContext, hex_id: u64, terrain: TerrainType) -> usize {
    if !hex_wins_spacing(hex_id) {
        return 0;
    }
    let now = crate::types::now_secs(ctx);
    let expired: Vec<String> = ctx
        .db
        .object_removed()
        .removed_by_hex()
        .filter(hex_id)
        .filter(|r| now >= r.respawn_at)
        .map(|r| r.key.clone())
        .collect();
    for key in expired {
        if let Some(row) = ctx.db.object_removed().key().find(key.clone()) {
            let _ = row;
            ctx.db.object_removed().key().delete(key);
        }
    }
    let occupied: std::collections::HashSet<u8> = ctx
        .db
        .world_object()
        .object_by_hex()
        .filter(hex_id)
        .map(|o| o.slot)
        .chain(ctx.db.object_removed().removed_by_hex().filter(hex_id).map(|r| r.slot))
        .collect();

    use idlecore_core::slots::{slot_at_tile_offset, slot_offset_in_tile, tile_slots};
    let (hq, hr) = crate::types::hex_coords_of(hex_id);
    let cells: Vec<(i32, i32)> = tile_slots(hq, hr).filter(|c| !idlecore_core::landmarks::covers(c.0, c.1)).collect();
    let existing: Vec<(f32, f32)> = ctx
        .db
        .world_object()
        .object_by_hex()
        .filter(hex_id)
        .map(|o| (o.offset_x, o.offset_y))
        .collect();
    let mut used_cells: std::collections::HashSet<(i32, i32)> = existing
        .iter()
        .map(|(ox, oy)| slot_at_tile_offset(hq, hr, *ox, *oy))
        .collect();

    let mut created = 0usize;
    for slot in 0..MAX_OBJECTS_PER_HEX {
        if occupied.contains(&slot) || cells.is_empty() {
            continue;
        }
        let h = obj_hash(hex_id, slot);
        let Some(kind) = natural_spawn(terrain, slot, h) else { continue };
        let start = (h % cells.len() as u64) as usize;
        let mut picked = None;
        for j in 0..cells.len() {
            let cell = cells[(start + j) % cells.len()];
            if !used_cells.contains(&cell) {
                picked = Some(cell);
                break;
            }
        }
        let Some(cell) = picked else { continue };
        used_cells.insert(cell);
        clear_deco_at(ctx, hex_id, cell.0, cell.1);
        let (offset_x, offset_y) = slot_offset_in_tile(cell.0, cell.1);
        ctx.db.world_object().insert(crate::types::WorldObject {
            object_id: 0,
            hex_id,
            slot,
            kind: kind.to_string(),
            offset_x,
            offset_y,
            mature_at: 0,
            planted_by: None,
            hits: 0,
            hex_q: crate::types::hex_coords_of(hex_id).0,
            hex_r: crate::types::hex_coords_of(hex_id).1,
        });
        created += 1;
    }
    created
}
