use idlecore_core::notices as nt;
use std::collections::{BTreeMap, HashSet};

use spacetimedb::{ReducerContext, Table};

use idlecore_core::bag::{self, Stash};
use idlecore_core::crafting::{self as cr, Output};
use idlecore_core::housing::CHEST;
use idlecore_core::gather::{self, Chest, Need, Source, Stock};
use idlecore_core::professions::{craft_action, Prof};

use crate::economy::{add_xp, find_player};
use crate::objects::{add_item, count_item, remove_item};
use crate::types::{chest_item, defense_structure, gear, item_lock, player_item, ChestItem, DefenseStructure, ItemLock, Player};

fn lock_key(address: &str, item: &str) -> String {
    format!("{address}|{item}")
}

pub fn is_locked(ctx: &ReducerContext, address: &str, item: &str) -> bool {
    ctx.db.item_lock().key().find(lock_key(address, item)).is_some()
}

pub fn gear_locked(ctx: &ReducerContext, address: &str, gear_id: u64) -> bool {
    is_locked(ctx, address, &format!("{}{gear_id}", bag::GEAR_PREFIX))
}

fn owns(ctx: &ReducerContext, address: &str, item: &str) -> bool {
    match bag::gear_id_of(item) {
        Some(id) => ctx.db.gear().gear_id().find(id).is_some_and(|g| g.owner == address) && item == format!("{}{id}", bag::GEAR_PREFIX),
        None => count_item(ctx, address, item) > 0,
    }
}

pub fn set_lock(ctx: &ReducerContext, address: &str, item: &str, locked: bool) -> Result<(), String> {
    let key = lock_key(address, item);
    if !locked {
        ctx.db.item_lock().key().delete(key);
        return Ok(());
    }
    if !owns(ctx, address, item) {
        return Err(nt::NO_TEM_ITEM.wire());
    }
    if ctx.db.item_lock().key().find(&key).is_none() {
        ctx.db.item_lock().insert(ItemLock { key, player: address.to_string(), item: item.to_string() });
    }
    Ok(())
}

fn chest_pos(s: &DefenseStructure) -> (f64, f64) {
    let (q, r) = crate::types::hex_coords_of(s.hex_id);
    let (cx, cy) = crate::types::tile_center(q, r);
    (cx + f64::from(s.offset_x), cy + f64::from(s.offset_y))
}

pub fn usable_chest(chest_owner: &str, kind: &str, me: &str) -> bool {
    kind == CHEST && chest_owner == me
}

fn near_chests(ctx: &ReducerContext, p: &Player) -> Vec<(u64, f64)> {
    let r = gather::CHEST_REACH_TILES;
    let mut out = Vec::new();
    for dq in -r..=r {
        for dr in -r..=r {
            let hex = crate::types::tile_id_of(p.hex_q + dq, p.hex_r + dr);
            for s in ctx.db.defense_structure().structure_by_hex().filter(hex) {
                let at = chest_pos(&s);
                let me = (p.position_x, p.position_y);
                if usable_chest(&s.owner, &s.kind, &p.address) && gather::chest_in_reach(me, at) {
                    out.push((s.structure_id, (me.0 - at.0).hypot(me.1 - at.1)));
                }
            }
        }
    }
    out
}

fn held(items: &[&'static str], count: impl Fn(&str) -> u64) -> BTreeMap<String, u64> {
    items.iter().map(|i| (i.to_string(), count(i))).filter(|(_, n)| *n > 0).collect()
}

pub(crate) fn chest_row(ctx: &ReducerContext, chest_id: u64, item: &str) -> Option<ChestItem> {
    ctx.db.chest_item().key().find(format!("{chest_id}|{item}"))
}

fn plan_for(ctx: &ReducerContext, p: &Player, needs: &[Need]) -> Result<Vec<gather::Take>, Vec<Need>> {
    let mut items: Vec<&'static str> = needs.iter().flat_map(|(i, _)| cr::input_items(i)).collect();
    items.sort_unstable();
    items.dedup();
    let mut stock = Stock { bag: held(&items, |i| count_item(ctx, &p.address, i)), chests: Vec::new() };
    if let Ok(plan) = gather::plan(needs, &stock) {
        return Ok(plan);
    }
    stock.chests = near_chests(ctx, p)
        .into_iter()
        .map(|(id, distance)| Chest { id, distance, items: held(&items, |i| chest_row(ctx, id, i).map_or(0, |r| r.count)) })
        .collect();
    gather::plan(needs, &stock)
}

pub fn missing(ctx: &ReducerContext, p: &Player, needs: &[Need]) -> Vec<Need> {
    plan_for(ctx, p, needs).err().unwrap_or_default()
}

pub fn pay(ctx: &ReducerContext, p: &Player, needs: &[Need]) -> Result<(), String> {
    let plan = plan_for(ctx, p, needs).map_err(|m| missing_text(&m))?;
    for t in plan {
        let done = match t.from {
            Source::Bag => remove_item(ctx, &p.address, t.item, t.count),
            Source::Chest(id) => take_from_chest(ctx, id, t.item, t.count),
        };
        if !done {
            return Err(nt::MATERIAL_MUDOU_TENTE.wire());
        }
    }
    Ok(())
}

pub fn missing_text(missing: &[Need]) -> String {
    let list: Vec<String> = missing.iter().map(|(i, n)| format!("{n} {i}")).collect();
    format!("Faltam: {}", list.join(", "))
}

pub(crate) fn take_from_chest(ctx: &ReducerContext, chest_id: u64, item: &str, count: u64) -> bool {
    let Some(mut row) = chest_row(ctx, chest_id, item) else { return false };
    let Some(left) = row.count.checked_sub(count) else { return false };
    if left == 0 {
        ctx.db.chest_item().key().delete(row.key);
    } else {
        row.count = left;
        ctx.db.chest_item().key().update(row);
    }
    true
}

pub(crate) fn put_in_chest(ctx: &ReducerContext, chest_id: u64, item: &str, count: u64) -> Result<(), String> {
    match chest_row(ctx, chest_id, item) {
        Some(mut row) => {
            row.count = row.count.checked_add(count).ok_or(nt::NO_BAU_AGUENTA_TANTO)?;
            ctx.db.chest_item().key().update(row);
        }
        None => {
            ctx.db.chest_item().insert(ChestItem { key: format!("{chest_id}|{item}"), structure_id: chest_id, item: item.to_string(), count });
        }
    }
    Ok(())
}

pub fn reach_chest(ctx: &ReducerContext, address: &str, chest_id: u64) -> Result<(), String> {
    let p = find_player(ctx, address).ok_or(nt::NO_PLAYER)?;
    if !crate::combat::is_alive(&p, crate::types::now_secs(ctx)) {
        return Err(nt::DEAD.wire());
    }
    let s = ctx.db.defense_structure().structure_id().find(chest_id).ok_or(nt::CHEST_GONE)?;
    if !usable_chest(&s.owner, &s.kind, address) {
        return Err(nt::CHEST_OWNER.wire());
    }
    if !gather::chest_in_reach((p.position_x, p.position_y), chest_pos(&s)) {
        return Err(nt::LONGE_DEMAIS_BAU.wire());
    }
    Ok(())
}

pub fn stash(ctx: &ReducerContext, address: &str, chest_id: u64, mode: Stash) -> Result<(), String> {
    reach_chest(ctx, address, chest_id)?;
    let mine: Vec<(String, u64)> = ctx.db.player_item().items_by_player().filter(address).map(|i| (i.item, i.count)).collect();
    let kinds: Vec<String> = ctx.db.chest_item().chest_by_structure().filter(chest_id).map(|i| i.item).collect();
    let locked: HashSet<String> = ctx.db.item_lock().locks_by_player().filter(address).map(|l| l.item).collect();
    let plan = bag::stash_plan(&mine, &kinds, mode, |i| locked.contains(i));
    if plan.is_empty() {
        return Err(nt::NADA_GUARDAR_AQUI.wire());
    }
    for (item, count) in plan {
        if !remove_item(ctx, address, &item, count) {
            return Err(nt::MOCHILA_MUDOU_TENTE.wire());
        }
        put_in_chest(ctx, chest_id, &item, count)?;
    }
    Ok(())
}

pub fn craft_many(ctx: &ReducerContext, address: &str, recipe_id: &str, times: u32) -> Result<String, String> {
    let address = address.to_lowercase();
    let recipe = cr::recipe(recipe_id).ok_or(nt::RECEITA_DESCONHECIDA)?;
    let times = gather::check_batch(times)?;
    let mut p = find_player(ctx, &address).ok_or(nt::NO_PLAYER)?;
    crate::crafting::check_craft(ctx, &p, recipe)?;
    let short = missing(ctx, &p, &gather::needs(recipe.inputs, times));
    if !short.is_empty() {
        return Err(missing_text(&short));
    }
    let action = craft_action(recipe.station);
    let smithing = action == idlecore_core::professions::SMITH_ACTION;
    let cooking = recipe.station.is_cooking();
    let powers = crate::powers::of(ctx, &address);
    let mut paid = 0;
    for _ in 0..times {
        if !(smithing && crate::professions::perk(ctx, &address, Prof::Smithing)) {
            paid += 1;
        }
        match recipe.output {
            Output::Item(item, qty) => {
                let bonus = cooking && (crate::professions::perk(ctx, &address, Prof::Cooking) || powers.hits(idlecore_core::powers::Power::ExtraPortion, ctx.random::<u32>()));
                add_item(ctx, &address, item, u64::from(qty) + u64::from(bonus));
            }
            output => crate::crafting::grant_output(ctx, &address, recipe, output),
        }
        p = find_player(ctx, &address).ok_or(nt::NO_PLAYER)?;
        add_xp(ctx, &mut p, crate::types::CRAFT_XP, action);
        if let Some(prof) = Prof::of_action(action) {
            crate::professions::gain(ctx, &address, prof, idlecore_core::professions::lesson_xp(recipe));
        }
    }
    pay(ctx, &p, &gather::needs(recipe.inputs, paid))?;
    crate::quests::record(ctx, &address, idlecore_core::quests::Event::Crafted { recipe, times });
    Ok(format!("Craftou {} ×{times}", recipe.label))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_my_own_storage_chests_count() {
        assert!(usable_chest("ana", CHEST, "ana"));
        assert!(!usable_chest("bia", CHEST, "ana"));
        assert!(!usable_chest("ana", "ArrowTower", "ana"));
    }

    #[test]
    fn locks_are_per_player() {
        assert_ne!(lock_key("ana", "Wood"), lock_key("bia", "Wood"));
        assert_eq!(lock_key("ana", "gear:7"), "ana|gear:7");
    }

    #[test]
    fn shortage_message_names_every_item() {
        assert_eq!(missing_text(&[(cr::WOOD, 2), (cr::STONE, 1)]), "Faltam: 2 Wood, 1 Stone");
    }

    #[test]
    fn both_sides_agree_on_the_chest_size() {
        assert_eq!(bag::CHEST_KINDS as u64, crate::buildings::CHEST_CAPACITY_ROWS);
    }
}
