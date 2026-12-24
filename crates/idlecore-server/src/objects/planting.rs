use super::*;

pub fn ensure_deco(ctx: &ReducerContext, hex_id: u64, q: i32, r: i32, terrain: TerrainType) {
    use crate::types::{deco_hex, ground_deco, DecoHex, GroundDeco};
    let known = ctx.db.deco_hex().hex_id().find(hex_id);
    match &known {
        Some(row) if row.regrown => return,
        Some(_) => {
            ctx.db.deco_hex().hex_id().update(DecoHex { hex_id, regrown: true });
        }
        None => {
            ctx.db.deco_hex().insert(DecoHex { hex_id, regrown: true });
        }
    }
    let cell = idlecore_core::slots::SLOT_SIZE;
    for d in idlecore_core::world_deco::roll_tile(q, r, terrain) {
        let (ox, oy) = idlecore_core::slots::slot_offset_in_tile(d.slot_x, d.slot_y);
        if !deco_fits(ctx, hex_id, d.slot_x, d.slot_y) {
            continue;
        }
        ctx.db.ground_deco().insert(GroundDeco {
            deco_id: 0,
            hex_id,
            kind: d.kind.to_string(),
            slot_x: d.slot_x,
            slot_y: d.slot_y,
            offset_x: ox + d.jitter_x * cell,
            offset_y: oy + d.jitter_y * cell,
            hex_q: q,
            hex_r: r,
        });
    }
}

pub fn deco_fits(ctx: &ReducerContext, hex_id: u64, slot_x: i32, slot_y: i32) -> bool {
    use crate::types::{ground_deco, hex_tile, PlotState};
    let tilled = ctx.db.hex_tile().hex_id().find(hex_id).and_then(|h| h.plots).is_some_and(|p| crate::types::plot_map_from_json(&p).contains_key(&PlotState::key(slot_x, slot_y)));
    !tilled
        && slot_open(ctx, hex_id, slot_x, slot_y)
        && !ctx.db.ground_deco().deco_by_hex().filter(hex_id).any(|d| (d.slot_x, d.slot_y) == (slot_x, slot_y))
}

pub fn slot_open(ctx: &ReducerContext, hex_id: u64, slot_x: i32, slot_y: i32) -> bool {
    let (ox, oy) = idlecore_core::slots::slot_offset_in_tile(slot_x, slot_y);
    let taken: Vec<(f32, f32)> = ctx.db.world_object().object_by_hex().filter(hex_id).map(|o| (o.offset_x, o.offset_y)).collect();
    !cell_taken(&taken, ox, oy)
        && !idlecore_core::landmarks::covers(slot_x, slot_y)
        && !crate::housing::built_at(ctx, slot_x, slot_y)
        && idlecore_core::scenery::tree_at_slot(slot_x, slot_y).is_none()
}

pub const DECO_BACK_MIN_SECS: u64 = 2 * 3600;
pub const DECO_BACK_MAX_SECS: u64 = 5 * 3600;

pub fn deco_back_in(roll: u64) -> u64 {
    DECO_BACK_MIN_SECS + roll % (DECO_BACK_MAX_SECS - DECO_BACK_MIN_SECS)
}

pub fn pick_deco(ctx: &ReducerContext, d: crate::types::GroundDeco) {
    use crate::types::{deco_regrow, ground_deco, DecoRegrow};
    ctx.db.ground_deco().deco_id().delete(d.deco_id);
    ctx.db.deco_regrow().insert(DecoRegrow {
        id: 0,
        back_at: crate::types::now_secs(ctx) + deco_back_in(ctx.random::<u64>()),
        hex_id: d.hex_id,
        kind: d.kind,
        slot_x: d.slot_x,
        slot_y: d.slot_y,
        offset_x: d.offset_x,
        offset_y: d.offset_y,
        hex_q: d.hex_q,
        hex_r: d.hex_r,
    });
}

pub fn regrow_deco(ctx: &ReducerContext) {
    use crate::types::{deco_regrow, ground_deco, GroundDeco};
    let due: Vec<_> = ctx.db.deco_regrow().regrow_by_time().filter(0..=crate::types::now_secs(ctx)).collect();
    for d in due {
        ctx.db.deco_regrow().id().delete(d.id);
        if deco_fits(ctx, d.hex_id, d.slot_x, d.slot_y) {
            ctx.db.ground_deco().insert(GroundDeco {
                deco_id: 0,
                hex_id: d.hex_id,
                kind: d.kind,
                slot_x: d.slot_x,
                slot_y: d.slot_y,
                offset_x: d.offset_x,
                offset_y: d.offset_y,
                hex_q: d.hex_q,
                hex_r: d.hex_r,
            });
        }
    }
}

pub fn clear_deco_at(ctx: &ReducerContext, hex_id: u64, slot_x: i32, slot_y: i32) {
    use crate::types::ground_deco;
    let ids: Vec<u64> = ctx
        .db
        .ground_deco()
        .deco_by_hex()
        .filter(hex_id)
        .filter(|d| d.slot_x == slot_x && d.slot_y == slot_y)
        .map(|d| d.deco_id)
        .collect();
    for id in ids {
        ctx.db.ground_deco().deco_id().delete(id);
    }
}

pub(super) fn require_empty_cell(
    ctx: &ReducerContext,
    hex_id: u64,
    hq: i32,
    hr: i32,
    slot_x: i32,
    slot_y: i32,
) -> Result<(f32, f32), String> {
    if idlecore_core::slots::slot_tile(slot_x, slot_y) != (hq, hr) {
        return Err("Slot is outside the selected hex".to_string());
    }
    if idlecore_core::landmarks::covers(slot_x, slot_y) {
        return Err("Não dá para construir num lugar antigo".to_string());
    }
    if crate::housing::solid_at(ctx, slot_x, slot_y).is_some() {
        return Err("Já existe uma construção aqui".to_string());
    }
    let offset = idlecore_core::slots::slot_offset_in_tile(slot_x, slot_y);
    let existing: Vec<(f32, f32)> = ctx
        .db
        .world_object()
        .object_by_hex()
        .filter(hex_id)
        .map(|o| (o.offset_x, o.offset_y))
        .collect();
    if cell_taken(&existing, offset.0, offset.1) {
        return Err("That spot is already taken".to_string());
    }
    clear_deco_at(ctx, hex_id, slot_x, slot_y);
    Ok(offset)
}

pub(super) fn free_slot(ctx: &ReducerContext, hex_id: u64) -> Option<u8> {
    let used: std::collections::HashSet<u8> = ctx
        .db
        .world_object()
        .object_by_hex()
        .filter(hex_id)
        .map(|o| o.slot)
        .collect();
    (0..MAX_OBJECTS_PER_HEX).find(|s| !used.contains(s))
}

pub fn plant_tree(
    ctx: &ReducerContext,
    address: &str,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
) -> Result<(), String> {
    use crate::types::{hex_coords_of, tile_distance, hex_tile, now_secs};
    let now = now_secs(ctx);
    let mut p = find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;
    cooldown_left(&p, now)?;

    let (hq, hr) = hex_coords_of(hex_id);
    ensure_hex(ctx, hq, hr);
    let tile = ctx
        .db
        .hex_tile()
        .hex_id()
        .find(hex_id)
        .ok_or_else(|| "Hex not found".to_string())?;
    if tile_distance(p.hex_q, p.hex_r, hq, hr) > 1 {
        return Err("Out of range (1 hex)".to_string());
    }
    let plantable = matches!(
        tile.terrain.as_str(),
        "Grass" | "Forest" | "Grassland" | "Taiga" | "TropicalRainforest" | "Tundra" | "Desert"
    );
    if !plantable {
        return Err(format!("Cannot grow trees on {} here", tile.terrain));
    }
    if idlecore_core::villages::covers(slot_x, slot_y) {
        return Err("Não dá para plantar dentro da vila".to_string());
    }
    let plots = tile.plots.as_deref().map(crate::types::plot_map_from_json).unwrap_or_default();
    if plots.contains_key(&crate::types::PlotState::key(slot_x, slot_y)) {
        return Err("Terra arada é para sementes de plantação".to_string());
    }
    if crate::housing::built_at(ctx, slot_x, slot_y) {
        return Err("Já existe uma construção aqui".to_string());
    }
    let (offset_x, offset_y) = require_empty_cell(ctx, hex_id, hq, hr, slot_x, slot_y)?;
    let Some(slot) = free_slot(ctx, hex_id) else {
        return Err("Hex is full".to_string());
    };

    remove_item(ctx, &p.address, ITEM_SEED, 1)
        .then_some(())
        .ok_or_else(|| "No seeds — destroy tall grass first".to_string())?;

    ctx.db.world_object().insert(WorldObjectRow {
        object_id: 0,
        hex_id,
        slot,
        kind: OBJ_TREE.to_string(),
        offset_x,
        offset_y,
        mature_at: now + TREE_GROWTH_SECS,
        planted_by: Some(p.address.clone()),
        hits: 0,
        hex_q: crate::types::hex_coords_of(hex_id).0,
        hex_r: crate::types::hex_coords_of(hex_id).1,
    });
    add_xp(ctx, &mut p, 1, "plant_tree");
    touch(ctx, &p.address, now);
    tracing::info!("PLANT-TREE {address} @hex {hex_id} slot {slot} cell ({slot_x},{slot_y})");
    Ok(())
}

pub fn plant_grass(
    ctx: &ReducerContext,
    address: &str,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
) -> Result<(), String> {
    use crate::types::{hex_coords_of, tile_distance, hex_tile, now_secs};
    let now = now_secs(ctx);
    let mut p = find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;
    cooldown_left(&p, now)?;

    let (hq, hr) = hex_coords_of(hex_id);
    ensure_hex(ctx, hq, hr);
    let tile = ctx
        .db
        .hex_tile()
        .hex_id()
        .find(hex_id)
        .ok_or_else(|| "Hex not found".to_string())?;
    if tile_distance(p.hex_q, p.hex_r, hq, hr) > 1 {
        return Err("Out of range (1 hex)".to_string());
    }
    let plantable = matches!(
        tile.terrain.as_str(),
        "Grass" | "Forest" | "Grassland" | "Taiga" | "TropicalRainforest" | "Tundra" | "Desert"
    );
    if !plantable {
        return Err(format!("Cannot grow grass on {} here", tile.terrain));
    }
    let (offset_x, offset_y) = require_empty_cell(ctx, hex_id, hq, hr, slot_x, slot_y)?;
    let Some(slot) = free_slot(ctx, hex_id) else {
        return Err("Hex is full".to_string());
    };

    remove_item(ctx, &p.address, idlecore_core::crafting::FIBER, 1)
        .then_some(())
        .ok_or_else(|| "Sem fibra — colete grama primeiro".to_string())?;

    ctx.db.world_object().insert(WorldObjectRow {
        object_id: 0,
        hex_id,
        slot,
        kind: OBJ_GRASS.to_string(),
        offset_x,
        offset_y,
        mature_at: now + GRASS_GROWTH_SECS,
        planted_by: Some(p.address.clone()),
        hits: 0,
        hex_q: crate::types::hex_coords_of(hex_id).0,
        hex_r: crate::types::hex_coords_of(hex_id).1,
    });
    add_xp(ctx, &mut p, 1, "plant_grass");
    touch(ctx, &p.address, now);
    tracing::info!("PLANT-GRASS {address} @hex {hex_id} slot {slot} cell ({slot_x},{slot_y})");
    Ok(())
}

pub fn place_object_from_item(
    ctx: &ReducerContext,
    address: &str,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
    item: &str,
    kind: &str,
) -> Result<u64, String> {
    use crate::types::{hex_coords_of, tile_distance, hex_tile, now_secs};
    let now = now_secs(ctx);
    let mut p = find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;
    let (hq, hr) = hex_coords_of(hex_id);
    ensure_hex(ctx, hq, hr);
    let tile = ctx
        .db
        .hex_tile()
        .hex_id()
        .find(hex_id)
        .ok_or_else(|| "Hex not found".to_string())?;
    if tile_distance(p.hex_q, p.hex_r, hq, hr) > 1 {
        return Err("Out of range (1 hex)".to_string());
    }
    if tile.terrain == "Water" {
        return Err("Não dá para construir na água".to_string());
    }
    let (offset_x, offset_y) = require_empty_cell(ctx, hex_id, hq, hr, slot_x, slot_y)?;
    let Some(slot) = free_slot(ctx, hex_id) else {
        return Err("Hex is full".to_string());
    };
    if !remove_item(ctx, &p.address, item, 1) {
        return Err(format!("Sem {item}"));
    }
    let row = ctx.db.world_object().insert(WorldObjectRow {
        object_id: 0,
        hex_id,
        slot,
        kind: kind.to_string(),
        offset_x,
        offset_y,
        mature_at: 0,
        planted_by: Some(p.address.clone()),
        hits: 0,
        hex_q: crate::types::hex_coords_of(hex_id).0,
        hex_r: crate::types::hex_coords_of(hex_id).1,
    });
    add_xp(ctx, &mut p, 2, "place_station");
    touch(ctx, &p.address, now);
    Ok(row.object_id)
}
