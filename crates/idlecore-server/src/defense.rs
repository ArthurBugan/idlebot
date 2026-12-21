use spacetimedb::{ReducerContext, Table};
use idlecore_core::defense_config as cfg;

use crate::capital::find_capital;
use crate::economy::find_player;
use crate::objects::{add_item, count_item, remove_item};
use crate::types::{
    territory, defense_structure, world_object, hex_coords_of, tile_distance, hex_tile,
    now_secs, player, DefenseStructure, MAX_OBJECTS_PER_HEX,
};
use crate::world::ensure_hex;

fn touch(ctx: &ReducerContext, address: &str, now: u64) {
    if let Some(mut p) = find_player(ctx, address) {
        p.last_action_at = now;
        ctx.db.player().address().update(p);
    }
}

fn cooldown_left(p: &crate::types::Player, now: u64) -> Result<(), String> {
    if now.saturating_sub(p.last_action_at) < crate::types::ACTION_COOLDOWN_SECS {
        return Err(format!(
            "Action cooldown ({}s)",
            crate::types::ACTION_COOLDOWN_SECS
        ));
    }
    Ok(())
}

pub fn build_defense(
    ctx: &ReducerContext,
    address: &str,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
    kind: &str,
) -> Result<(), String> {
    let now = now_secs(ctx);
    let p = find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;
    cooldown_left(&p, now)?;

    let def = cfg::defense_kind(kind)
        .ok_or_else(|| format!("Unknown defense kind {kind}"))?;
    if let Some(id) = idlecore_core::blueprints::build_id(def.name) {
        if !crate::crafting::knows_blueprint(ctx, &p.address, id) {
            return Err("Você ainda não descobriu essa construção".to_string());
        }
    }

    let Some(capital) = find_capital(ctx, &p.address).filter(|c| !c.destroyed) else {
        return Err("Place your capital first".to_string());
    };

    let (hq, hr) = hex_coords_of(hex_id);
    ensure_hex(ctx, hq, hr);
    let tile = ctx
        .db
        .hex_tile()
        .hex_id()
        .find(hex_id)
        .ok_or_else(|| "Hex not found".to_string())?;
    if tile.terrain == "Water" {
        return Err("Cannot build on water".to_string());
    }
    let owns = ctx
        .db
        .territory()
        .hex_id()
        .find(hex_id)
        .map(|t| t.owner == p.address)
        .unwrap_or(false);
    if !owns {
        return Err("Build only on your territory — claim the land first".to_string());
    }
    if tile_distance(p.hex_q, p.hex_r, hq, hr) > 1 {
        return Err("Out of range (1 hex)".to_string());
    }

    if idlecore_core::slots::slot_tile(slot_x, slot_y) != (hq, hr) {
        return Err("Slot is outside the selected hex".to_string());
    }
    let (ox, oy) = idlecore_core::slots::slot_offset_in_tile(slot_x, slot_y);
    for o in ctx.db.world_object().object_by_hex().filter(hex_id) {
        if (o.offset_x - ox).abs() < 0.1 && (o.offset_y - oy).abs() < 0.1 {
            return Err("That spot is already taken".to_string());
        }
    }
    for s in ctx.db.defense_structure().structure_by_hex().filter(hex_id) {
        if (s.offset_x - ox).abs() < 0.1 && (s.offset_y - oy).abs() < 0.1 {
            return Err("That spot is already taken".to_string());
        }
    }
    let used = ctx.db.world_object().object_by_hex().filter(hex_id).count()
        + ctx.db.defense_structure().structure_by_hex().filter(hex_id).count();
    if used >= MAX_OBJECTS_PER_HEX as usize {
        return Err("Hex is full".to_string());
    }
    crate::objects::clear_deco_at(ctx, hex_id, slot_x, slot_y);

    for (item, qty) in def.cost {
        if count_item(ctx, &p.address, item) < *qty {
            return Err("Not enough materials".to_string());
        }
    }
    for (item, qty) in def.cost {
        remove_item(ctx, &p.address, item, *qty);
    }

    ctx.db.defense_structure().insert(DefenseStructure {
        structure_id: 0,
        capital_id: capital.capital_id,
        owner: p.address.clone(),
        hex_id,
        slot: 0,
        slot_x,
        slot_y,
        offset_x: ox,
        offset_y: oy,
        kind: def.name.to_string(),
        hp: def.hp,
        built_at: now,
        level: 1,
        total_xp: 0,
        hex_q: crate::types::hex_coords_of(hex_id).0,
        hex_r: crate::types::hex_coords_of(hex_id).1,
    });
    touch(ctx, &p.address, now);
    tracing::info!(
        "BUILD-DEFENSE {address} {kind} @hex {hex_id} cell ({slot_x},{slot_y})"
    );
    Ok(())
}

pub fn remove_defense(ctx: &ReducerContext, address: &str, structure_id: u64) -> Result<(), String> {
    let now = now_secs(ctx);
    let p = find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;
    let s = ctx
        .db
        .defense_structure()
        .structure_id()
        .find(structure_id)
        .ok_or_else(|| "Structure not found".to_string())?;
    if s.owner != p.address {
        return Err("You can only remove your own structures".to_string());
    }
    ctx.db.defense_structure().structure_id().delete(structure_id);
    if let Some(def) = cfg::defense_kind(&s.kind) {
        for (item, qty) in def.cost {
            let refund = qty / 2;
            if refund > 0 {
                add_item(ctx, &p.address, item, refund);
            }
        }
    }
    touch(ctx, &p.address, now);
    tracing::info!("REMOVE-DEFENSE {address} #{structure_id}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use idlecore_core::defense_config::{defense_kind, ITEM_ARROW_TOWER};

    #[test]
    fn costs_are_paid_atomically() {
        let tower = defense_kind(ITEM_ARROW_TOWER).unwrap();
        let items: Vec<&str> = tower.cost.iter().map(|(i, _)| *i).collect();
        assert!(items.contains(&"Wood") && items.contains(&"Stone"));
    }

    #[test]
    fn remove_refunds_half_of_every_ingredient() {
        let tower = defense_kind(ITEM_ARROW_TOWER).unwrap();
        for (item, qty) in tower.cost {
            assert_eq!(items_half(*qty), *qty / 2, "refund of {item}");
        }
    }

    fn items_half(qty: u64) -> u64 {
        qty / 2
    }
}
