use spacetimedb::{ReducerContext, Table};
use idlecore_core::action_combat as ac;
use idlecore_core::crafting::{self as cr, Output, Station};
use crate::economy::{add_xp, find_player};
use crate::objects::{add_item, count_item, remove_item};
use crate::types::{gear, ground_deco, item_known, player, world_object, ItemKnown, Player};

pub fn mark_known(ctx: &ReducerContext, address: &str, item: &str) {
    let key = format!("{address}|{item}");
    if ctx.db.item_known().key().find(&key).is_none() {
        ctx.db.item_known().insert(ItemKnown { key, player: address.to_string(), item: item.to_string() });
    }
}

fn object_world_pos(hex_id: u64, ox: f32, oy: f32) -> (f64, f64) {
    let (q, r) = crate::types::hex_coords_of(hex_id);
    let (cx, cy) = crate::types::tile_center(q, r);
    (cx + ox as f64, cy + oy as f64)
}

pub fn station_near(ctx: &ReducerContext, p: &Player, station: Station) -> bool {
    let Some(kind) = station.object_kind() else { return true };
    for dq in -1..=1 {
        for dr in -1..=1 {
            let hex = crate::types::tile_id_of(p.hex_q + dq, p.hex_r + dr);
            for o in ctx.db.world_object().object_by_hex().filter(hex) {
                if o.kind != kind {
                    continue;
                }
                let (x, y) = object_world_pos(o.hex_id, o.offset_x, o.offset_y);
                if (x - p.position_x).hypot(y - p.position_y) <= cr::STATION_REACH {
                    return true;
                }
            }
        }
    }
    false
}

fn grant_piece(ctx: &ReducerContext, address: &str, slot: u8, weapon_id: u8, name: &str, def: u32) {
    let g = crate::loot::grant_common(ctx, address, slot, weapon_id, name, def);
    let slot_free = !ctx
        .db
        .gear()
        .gear_by_owner()
        .filter(address)
        .any(|o| o.equipped && o.slot == slot);
    if slot_free {
        let _ = crate::loot::equip(ctx, address, g.gear_id);
    }
    mark_known(ctx, address, name);
}

pub fn craft_recipe(ctx: &ReducerContext, address: &str, recipe_id: &str, times: u32) -> Result<String, String> {
    let address = address.to_lowercase();
    let recipe = cr::recipe(recipe_id).ok_or("Receita desconhecida")?;
    let times = times.clamp(1, 20);
    let mut p = find_player(ctx, &address).ok_or("Player not found")?;
    let need = cr::required_level(recipe);
    if p.level.max(1) < need {
        return Err(format!("Requer nível {need}"));
    }
    if !station_near(ctx, &p, recipe.station) {
        return Err(format!("Precisa estar perto de uma {}", recipe.station.label()));
    }
    let missing = cr::missing(recipe, |i| count_item(ctx, &address, i), times);
    if !missing.is_empty() {
        let list: Vec<String> = missing.iter().map(|(i, n)| format!("{n} {i}")).collect();
        return Err(format!("Faltam: {}", list.join(", ")));
    }
    for (i, n) in recipe.inputs {
        remove_item(ctx, &address, i, *n as u64 * times as u64);
    }
    for _ in 0..times {
        match recipe.output {
            Output::Item(item, qty) => add_item(ctx, &address, item, qty as u64),
            Output::Weapon(id) => grant_piece(ctx, &address, ac::SLOT_WEAPON, id, recipe.name, 0),
            Output::Armor { slot, def } => grant_piece(ctx, &address, slot, 0, recipe.name, def),
        }
    }
    add_xp(ctx, &mut p, crate::types::CRAFT_XP * times as u64, "craft");
    Ok(format!("Craftou {} ×{times}", recipe.label))
}

pub fn place_station(ctx: &ReducerContext, address: &str, hex_id: u64, slot_x: i32, slot_y: i32, item: &str) -> Result<(), String> {
    let station = Station::of_item(item).ok_or("Esse item não é uma estação")?;
    let kind = station.object_kind().ok_or("Esse item não é uma estação")?;
    crate::objects::place_object_from_item(ctx, address, hex_id, slot_x, slot_y, item, kind)
}

pub fn gather_deco(ctx: &ReducerContext, address: &str, deco_id: u64) -> Result<(), String> {
    let address = address.to_lowercase();
    let mut p = find_player(ctx, &address).ok_or("Player not found")?;
    if !crate::combat::is_alive(&p, crate::types::now_secs(ctx)) {
        return Err("Morto".to_string());
    }
    let d = ctx.db.ground_deco().deco_id().find(deco_id).ok_or("Já foi coletado")?;
    let yields = cr::deco_yield(&d.kind).ok_or("Nada para coletar")?;
    let (x, y) = object_world_pos(d.hex_id, d.offset_x, d.offset_y);
    if (x - p.position_x).hypot(y - p.position_y) > cr::DECO_REACH {
        return Err("Longe demais".to_string());
    }
    ctx.db.ground_deco().deco_id().delete(deco_id);
    for (item, n) in yields {
        add_item(ctx, &address, item, *n as u64);
    }
    add_xp(ctx, &mut p, 1, "forage");
    Ok(())
}

pub fn use_item(ctx: &ReducerContext, address: &str, item: &str) -> Result<(), String> {
    let address = address.to_lowercase();
    let heal = cr::heal_of(item).ok_or("Esse item não pode ser usado")?;
    let mut p = find_player(ctx, &address).ok_or("Player not found")?;
    let now = crate::types::now_secs(ctx);
    if !crate::combat::is_alive(&p, now) {
        return Err("Morto".to_string());
    }
    let max = crate::combat::max_hp_of(&p);
    let cur = crate::combat::hp_of(&p);
    if cur >= max {
        return Err("Vida cheia".to_string());
    }
    if !remove_item(ctx, &address, item, 1) {
        return Err(format!("Sem {item}"));
    }
    p.player_hp = (cur + heal).min(max);
    ctx.db.player().address().update(p);
    Ok(())
}
