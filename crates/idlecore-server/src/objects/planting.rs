use idlecore_core::notices as nt;
use super::*;
use crate::types::{deco_hex, deco_regrow, ground_deco, hex_coords_of, hex_tile, now_secs, tile_distance, DecoHex, DecoRegrow, GroundDeco, PlotState};

pub fn ensure_deco(ctx: &ReducerContext, hex_id: u64, q: i32, r: i32, terrain: TerrainType) {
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
    for d in rolled_deco(hex_id, q, r, terrain) {
        if deco_fits(ctx, hex_id, d.slot_x, d.slot_y) {
            ctx.db.ground_deco().insert(d);
        }
    }
}

pub fn rolled_deco(hex_id: u64, q: i32, r: i32, terrain: TerrainType) -> Vec<crate::types::GroundDeco> {
    let cell = idlecore_core::slots::SLOT_SIZE;
    idlecore_core::world_deco::roll_tile(q, r, terrain)
        .into_iter()
        .map(|d| {
            let (ox, oy) = idlecore_core::slots::slot_offset_in_tile(d.slot_x, d.slot_y);
            crate::types::GroundDeco {
                deco_id: 0,
                hex_id,
                kind: d.kind.to_string(),
                slot_x: d.slot_x,
                slot_y: d.slot_y,
                offset_x: ox + d.jitter_x * cell,
                offset_y: oy + d.jitter_y * cell,
                hex_q: q,
                hex_r: r,
            }
        })
        .collect()
}

pub fn deco_fits(ctx: &ReducerContext, hex_id: u64, slot_x: i32, slot_y: i32) -> bool {
    let tilled = ctx.db.hex_tile().hex_id().find(hex_id).and_then(|h| h.plots).is_some_and(|p| crate::types::plot_map_from_json(&p).contains_key(&PlotState::key(slot_x, slot_y)));
    !tilled
        && slot_open(ctx, hex_id, slot_x, slot_y)
        && !ctx.db.ground_deco().deco_by_hex().filter(hex_id).any(|d| (d.slot_x, d.slot_y) == (slot_x, slot_y))
}

pub fn slot_open(ctx: &ReducerContext, hex_id: u64, slot_x: i32, slot_y: i32) -> bool {
    let (ox, oy) = idlecore_core::slots::slot_offset_in_tile(slot_x, slot_y);
    let taken: Vec<(f32, f32)> = ctx.db.world_object().object_by_hex().filter(hex_id).map(|o| (o.offset_x, o.offset_y)).collect();
    !cell_taken(&taken, ox, oy) && ground_open(ctx, slot_x, slot_y)
}

pub fn ground_open(ctx: &ReducerContext, slot_x: i32, slot_y: i32) -> bool {
    !idlecore_core::landmarks::covers(slot_x, slot_y)
        && !crate::housing::built_at(ctx, slot_x, slot_y)
        && idlecore_core::scenery::tree_at_slot(slot_x, slot_y).is_none()
}

pub const DECO_BACK_MIN_SECS: u64 = 2 * 3600;
pub const DECO_BACK_MAX_SECS: u64 = 5 * 3600;

pub fn deco_back_in(roll: u64) -> u64 {
    DECO_BACK_MIN_SECS + roll % (DECO_BACK_MAX_SECS - DECO_BACK_MIN_SECS)
}

pub fn pick_deco(ctx: &ReducerContext, d: crate::types::GroundDeco) {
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
        return Err(nt::OUTSIDE_AREA.wire());
    }
    if idlecore_core::landmarks::covers(slot_x, slot_y) {
        return Err(nt::NO_CONSTRUIR_NUM_LUGAR.wire());
    }
    if crate::housing::solid_at(ctx, slot_x, slot_y).is_some() {
        return Err(nt::EXISTE_CONSTRUCAO_AQUI.wire());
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
        return Err(nt::SPOT_TAKEN.wire());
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

struct Sow {
    item: &'static str,
    lacking: nt::Notice,
    kind: &'static str,
    grow_secs: u64,
    tag: &'static str,
    log: &'static str,
    guarded: bool,
}

pub fn plant_tree(ctx: &ReducerContext, address: &str, hex_id: u64, slot_x: i32, slot_y: i32) -> Result<(), String> {
    let sow = Sow { item: ITEM_SEED, lacking: nt::NO_SEEDS, kind: OBJ_TREE, grow_secs: TREE_GROWTH_SECS, tag: "plant_tree", log: "PLANT-TREE", guarded: true };
    plant(ctx, address, hex_id, slot_x, slot_y, sow)
}

pub fn plant_grass(ctx: &ReducerContext, address: &str, hex_id: u64, slot_x: i32, slot_y: i32) -> Result<(), String> {
    let sow = Sow { item: idlecore_core::crafting::FIBER, lacking: nt::SEM_FIBRA_COLETE_GRAMA, kind: OBJ_GRASS, grow_secs: GRASS_GROWTH_SECS, tag: "plant_grass", log: "PLANT-GRASS", guarded: false };
    plant(ctx, address, hex_id, slot_x, slot_y, sow)
}

fn plant(ctx: &ReducerContext, address: &str, hex_id: u64, slot_x: i32, slot_y: i32, sow: Sow) -> Result<(), String> {
    let now = now_secs(ctx);
    let mut p = find_player(ctx, &address.to_lowercase()).ok_or_else(|| nt::NO_PLAYER.wire())?;
    cooldown_left(&p, now)?;

    let (hq, hr) = hex_coords_of(hex_id);
    ensure_hex(ctx, hq, hr);
    let tile = crate::world::tile(ctx, hex_id).ok_or_else(|| nt::NO_PLACE.wire())?;
    if tile_distance(p.hex_q, p.hex_r, hq, hr) > 1 {
        return Err(nt::TOO_FAR.wire());
    }
    crate::land::guest(ctx, &p.address, (hq, hr))?;
    let plantable = matches!(
        tile.terrain.as_str(),
        "Grass" | "Forest" | "Grassland" | "Taiga" | "TropicalRainforest" | "Tundra" | "Desert"
    );
    if !plantable {
        return Err(nt::NO_GROW.wire());
    }
    if sow.guarded {
        if idlecore_core::villages::covers(slot_x, slot_y) {
            return Err(nt::NO_PLANTAR_DENTRO_VILA.wire());
        }
        let plots = tile.plots.as_deref().map(crate::types::plot_map_from_json).unwrap_or_default();
        if plots.contains_key(&PlotState::key(slot_x, slot_y)) {
            return Err(nt::TERRA_ARADA_SEMENTES.wire());
        }
        if crate::housing::built_at(ctx, slot_x, slot_y) {
            return Err(nt::EXISTE_CONSTRUCAO_AQUI.wire());
        }
    }
    let (offset_x, offset_y) = require_empty_cell(ctx, hex_id, hq, hr, slot_x, slot_y)?;
    let Some(slot) = free_slot(ctx, hex_id) else {
        return Err(nt::PLACE_FULL.wire());
    };

    remove_item(ctx, &p.address, sow.item, 1).then_some(()).ok_or_else(|| sow.lacking.wire())?;

    ctx.db.world_object().insert(WorldObjectRow {
        object_id: 0,
        hex_id,
        slot,
        kind: sow.kind.to_string(),
        offset_x,
        offset_y,
        mature_at: now + sow.grow_secs,
        planted_by: Some(p.address.clone()),
        hits: 0,
        hex_q: hq,
        hex_r: hr,
    });
    add_xp(ctx, &mut p, 1, sow.tag);
    touch(ctx, &p.address, now);
    spacetimedb::log::info!("{} {address} @hex {hex_id} slot {slot} cell ({slot_x},{slot_y})", sow.log);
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
    let now = now_secs(ctx);
    let mut p = find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| nt::NO_PLAYER.wire())?;
    let (hq, hr) = hex_coords_of(hex_id);
    ensure_hex(ctx, hq, hr);
    let tile = crate::world::tile(ctx, hex_id)
        .ok_or_else(|| nt::NO_PLACE.wire())?;
    if tile_distance(p.hex_q, p.hex_r, hq, hr) > 1 {
        return Err(nt::TOO_FAR.wire());
    }
    crate::land::guest(ctx, &p.address, (hq, hr))?;
    if tile.terrain == "Water" {
        return Err(nt::NO_CONSTRUIR_AGUA.wire());
    }
    let (offset_x, offset_y) = require_empty_cell(ctx, hex_id, hq, hr, slot_x, slot_y)?;
    let Some(slot) = free_slot(ctx, hex_id) else {
        return Err(nt::PLACE_FULL.wire());
    };
    if !remove_item(ctx, &p.address, item, 1) {
        return Err(nt::SEM.with(&[&item]));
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
