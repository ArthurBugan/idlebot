use super::*;
use idlecore_core::materials as mt;
use idlecore_core::player_combat::WeaponAnim;

pub fn tool_tier(ctx: &ReducerContext, address: &str, kind: WeaponAnim) -> Option<u8> {
    mt::tool_tier(crate::types::gear_weapon_ids(ctx, address).into_iter(), kind)
}

pub fn reaped(ctx: &ReducerContext, address: &str) -> bool {
    ctx.random::<u64>() % 100 < mt::reap_pct(tool_tier(ctx, address, WeaponAnim::Sickle))
}

pub fn owns_station(placed_by: Option<&str>, who: &str) -> bool {
    placed_by == Some(who)
}

pub fn tool_effort(ctx: &ReducerContext, address: &str, kind: idlecore_core::stamina::Use) -> f32 {
    use idlecore_core::stamina::Use;
    let tool = match kind {
        Use::Chop => WeaponAnim::Axe,
        Use::Mine => WeaponAnim::Pickaxe,
        Use::Till => WeaponAnim::Hoe,
        Use::Dig => WeaponAnim::Shovel,
        _ => return 1.0,
    };
    mt::effort_mult(tool_tier(ctx, address, tool))
}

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
    let better = |kind| mt::extra_unit(tool_tier(ctx, &p.address, kind), ctx.random::<u64>());
    match obj.kind.as_str() {
        OBJ_GRASS => {
            if let Some(e) = growth_block(OBJ_GRASS, obj.mature_at, now) {
                return Err(e);
            }
            ctx.db.world_object().object_id().delete(object_id);
            consume_slot(ctx, obj.hex_id, obj.slot);
            add_item(ctx, &p.address, idlecore_core::crafting::FIBER, (GRASS_PER_TUFT + u64::from(reaped(ctx, &p.address))) * plenty);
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
                let n = u64::from(n + better(WeaponAnim::Pickaxe)) + u64::from(extra && i == 0);
                add_item(ctx, &p.address, item, n * plenty);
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
            add_item(ctx, &p.address, ITEM_WOOD, (2 + u64::from(extra) + u64::from(better(WeaponAnim::Axe))) * plenty);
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
                add_item(ctx, &p.address, ITEM_WOOD, (WOOD_PER_TREE + u64::from(extra) + u64::from(better(WeaponAnim::Axe))) * plenty);
                add_item(ctx, &p.address, idlecore_core::crafting::STICK, 2);
                add_item(ctx, &p.address, ITEM_SEED, 1 + object_id % 2);
                add_xp(ctx, &mut p, HARVEST_TREE_XP, "harvest_tree");
                crate::quests::record(ctx, &p.address, idlecore_core::quests::Event::Chopped);
            }
        }
        "Campfire" => crate::crafting::rest_at_campfire(ctx, &mut p, object_id),
        other => return Err(format!("{other} cannot be gathered")),
    }
    touch(ctx, &p.address, now);
    Ok(())
}

pub fn station_item(kind: &str) -> Option<&'static str> {
    use idlecore_core::crafting::{self as cr, Station};
    Some(match Station::of_object(kind)? {
        Station::Workbench => ITEM_WORKBENCH,
        Station::Furnace => cr::FURNACE,
        Station::Anvil => cr::ANVIL,
        Station::Kitchen => cr::COOKING_POT,
        Station::Campfire => cr::CAMPFIRE,
        Station::Hand => return None,
    })
}

pub fn pick_up_station(ctx: &ReducerContext, address: &str, object_id: u64) -> Result<(), String> {
    use crate::types::{now_secs, tile_distance};
    let now = now_secs(ctx);
    let p = find_player(ctx, &address.to_lowercase()).ok_or_else(|| "Player not found".to_string())?;
    if !crate::combat::is_alive(&p, now) {
        return Err("Você está caído".to_string());
    }
    let obj = ctx.db.world_object().object_id().find(object_id).ok_or_else(|| "Isto não está mais aqui".to_string())?;
    let item = station_item(&obj.kind).ok_or_else(|| "Isto não pode ser recolhido".to_string())?;
    let (q, r) = crate::types::hex_coords_of(obj.hex_id);
    if tile_distance(p.hex_q, p.hex_r, q, r) > 1 {
        return Err("Chegue mais perto para recolher".to_string());
    }
    if !owns_station(obj.planted_by.as_deref(), &p.address) {
        return Err("Só quem colocou pode recolher".to_string());
    }
    ctx.db.world_object().object_id().delete(object_id);
    consume_slot(ctx, obj.hex_id, obj.slot);
    add_item(ctx, &p.address, item, 1);
    Ok(())
}

pub(super) fn cell_taken(existing_offsets: &[(f32, f32)], offset_x: f32, offset_y: f32) -> bool {
    existing_offsets
        .iter()
        .any(|&(x, y)| (x - offset_x).abs() < 0.1 && (y - offset_y).abs() < 0.1)
}
