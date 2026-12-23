use super::*;

pub(super) fn respawn_delay(hex_id: u64, slot: u8) -> u64 {
    crate::types::RESPAWN_MIN_SECS
        + obj_hash(hex_id, slot) % (crate::types::RESPAWN_MAX_SECS - crate::types::RESPAWN_MIN_SECS)
}

pub fn consume_slot(ctx: &ReducerContext, hex_id: u64, slot: u8) {
    let key = format!("{}:{}", hex_id, slot);
    let respawn_at = crate::types::now_secs(ctx) + respawn_delay(hex_id, slot);
    match ctx.db.object_removed().key().find(key.clone()) {
        Some(mut row) => {
            row.respawn_at = respawn_at;
            ctx.db.object_removed().key().update(row);
        }
        None => {
            ctx.db.object_removed().insert(crate::types::ObjectRemoved {
                key,
                hex_id,
                slot,
                respawn_at,
            });
        }
    }
}

pub(super) fn cooldown_left(p: &crate::types::Player, now: u64) -> Result<(), String> {
    if now.saturating_sub(p.last_action_at) < crate::types::ACTION_COOLDOWN_SECS {
        return Err(format!(
            "Action cooldown ({}s)",
            crate::types::ACTION_COOLDOWN_SECS
        ));
    }
    Ok(())
}

pub(super) fn growth_block(kind: &str, mature_at: u64, now: u64) -> Option<String> {
    (mature_at != 0 && now < mature_at)
        .then(|| format!("{kind} still growing ({}s left)", mature_at - now))
}

pub(super) fn touch(ctx: &ReducerContext, address: &str, now: u64) {
    if let Some(mut p) = find_player(ctx, address) {
        p.last_action_at = now;
        ctx.db.player().address().update(p);
    }
}

pub fn effort_of(kind: &str) -> Option<idlecore_core::stamina::Use> {
    use idlecore_core::stamina::Use;
    match kind {
        OBJ_GRASS | OBJ_LOG => Some(Use::Gather),
        OBJ_ROCK => Some(Use::Mine),
        OBJ_TREE => Some(Use::Chop),
        _ => None,
    }
}

pub fn gather_effort(ctx: &ReducerContext, object_id: u64) -> Option<idlecore_core::stamina::Use> {
    ctx.db.world_object().object_id().find(object_id).and_then(|o| effort_of(&o.kind))
}

pub fn gather_object(
    ctx: &ReducerContext,
    address: &str,
    object_id: u64,
) -> Result<(), String> {
    use crate::types::{tile_distance, now_secs};
    let now = now_secs(ctx);
    let mut p = find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;
    cooldown_left(&p, now)?;

    let obj = ctx
        .db
        .world_object()
        .object_id()
        .find(object_id)
        .ok_or_else(|| "Object not found".to_string())?;
    let (hq, hr) = crate::types::hex_coords_of(obj.hex_id);
    let dist = tile_distance(p.hex_q, p.hex_r, hq, hr);
    if dist > 1 {
        return Err("Out of range (1 hex)".to_string());
    }

    let plenty = crate::constellation::harvest_mult(ctx, &p.address);
    match obj.kind.as_str() {
        OBJ_GRASS => {
            if let Some(e) = growth_block(OBJ_GRASS, obj.mature_at, now) {
                return Err(e);
            }
            ctx.db.world_object().object_id().delete(object_id);
            consume_slot(ctx, obj.hex_id, obj.slot);
            add_item(ctx, &p.address, idlecore_core::crafting::FIBER, GRASS_PER_TUFT * plenty);
            if object_id % 100 < 55 {
                add_item(ctx, &p.address, ITEM_SEED, 1);
            }
            add_xp(ctx, &mut p, GATHER_XP, "gather");
            crate::quests::record(ctx, &p.address, idlecore_core::quests::Event::Foraged);
            tracing::info!("GATHER {address}: grass @hex {}", obj.hex_id);
        }
        OBJ_ROCK => {
            let tier = idlecore_core::crafting::pickaxe_tier(
                crate::types::gear_weapon_ids(ctx, &p.address).into_iter(),
            );
            let roll = ctx.random::<u64>();
            let (zq, zr) = crate::types::hex_coords_of(obj.hex_id);
            let zone = idlecore_core::zones::zone_level(zq, zr);
            let extra = crate::professions::perk(ctx, &p.address, idlecore_core::professions::Prof::Mining);
            for (i, (item, n)) in idlecore_core::crafting::rock_yield(tier, roll, zone).into_iter().enumerate() {
                add_item(ctx, &p.address, item, (n as u64 + u64::from(extra && i == 0)) * plenty);
            }
            if tier.is_some() || obj.hits + 1 >= idlecore_core::crafting::ROCK_HAND_HITS {
                ctx.db.world_object().object_id().delete(object_id);
                consume_slot(ctx, obj.hex_id, obj.slot);
                add_xp(ctx, &mut p, GATHER_XP + 1, "mine");
                crate::quests::record(ctx, &p.address, idlecore_core::quests::Event::Mined);
            } else {
                let mut chipped = obj.clone();
                chipped.hits += 1;
                ctx.db.world_object().object_id().update(chipped);
                add_xp(ctx, &mut p, 1, "chip_rock");
            }
        }
        OBJ_LOG => {
            ctx.db.world_object().object_id().delete(object_id);
            consume_slot(ctx, obj.hex_id, obj.slot);
            let extra = crate::professions::perk(ctx, &p.address, idlecore_core::professions::Prof::Woodcutting);
            add_item(ctx, &p.address, ITEM_WOOD, (2 + u64::from(extra)) * plenty);
            add_item(ctx, &p.address, idlecore_core::crafting::STICK, 1 + object_id % 2);
            add_xp(ctx, &mut p, GATHER_XP + 1, "gather_log");
        }
        OBJ_TREE => {
            if let Some(e) = growth_block(OBJ_TREE, obj.mature_at, now) {
                return Err(e);
            }
            if !has_tool(ctx, &p.address, idlecore_core::crafting::AXE) {
                if obj.hits >= idlecore_core::crafting::TREE_SHAKES {
                    return Err("Esta árvore não tem mais gravetos — use um machado para derrubá-la".to_string());
                }
                let mut shaken = obj.clone();
                shaken.hits += 1;
                ctx.db.world_object().object_id().update(shaken);
                add_item(ctx, &p.address, idlecore_core::crafting::STICK, 1 + object_id % 2);
                add_xp(ctx, &mut p, 1, "shake_tree");
            } else {
                ctx.db.world_object().object_id().delete(object_id);
                consume_slot(ctx, obj.hex_id, obj.slot);
                let extra = crate::professions::perk(ctx, &p.address, idlecore_core::professions::Prof::Woodcutting);
                add_item(ctx, &p.address, ITEM_WOOD, (WOOD_PER_TREE + u64::from(extra)) * plenty);
                add_item(ctx, &p.address, idlecore_core::crafting::STICK, 2);
                add_item(ctx, &p.address, ITEM_SEED, 1 + object_id % 2);
                add_xp(ctx, &mut p, HARVEST_TREE_XP, "harvest_tree");
                crate::quests::record(ctx, &p.address, idlecore_core::quests::Event::Chopped);
            }
        }
        "Campfire" => {
            let mine = obj.planted_by.as_deref() == Some(p.address.as_str());
            if mine && crate::crafting::bound_campfire(ctx, &p.address) == Some(object_id) {
                ctx.db.world_object().object_id().delete(object_id);
                consume_slot(ctx, obj.hex_id, obj.slot);
                add_item(ctx, &p.address, idlecore_core::crafting::CAMPFIRE, 1);
            } else {
                crate::crafting::rest_at_campfire(ctx, &mut p, object_id);
            }
        }
        k if idlecore_core::crafting::Station::of_object(k).is_some() => {
            ctx.db.world_object().object_id().delete(object_id);
            consume_slot(ctx, obj.hex_id, obj.slot);
            let item = match k {
                "Furnace" => idlecore_core::crafting::FURNACE,
                "Anvil" => idlecore_core::crafting::ANVIL,
                "CookingPot" => idlecore_core::crafting::COOKING_POT,
                _ => ITEM_WORKBENCH,
            };
            add_item(ctx, &p.address, item, 1);
        }
        other => return Err(format!("{other} cannot be gathered")),
    }
    touch(ctx, &p.address, now);
    Ok(())
}

pub(super) fn cell_taken(existing_offsets: &[(f32, f32)], offset_x: f32, offset_y: f32) -> bool {
    existing_offsets
        .iter()
        .any(|&(x, y)| (x - offset_x).abs() < 0.1 && (y - offset_y).abs() < 0.1)
}
