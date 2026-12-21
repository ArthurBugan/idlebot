use spacetimedb::{ReducerContext, Table};
use idlecore_core::action_combat as ac;
use idlecore_core::crafting::{self as cr, Output, Station};
use crate::economy::{add_xp, find_player};
use crate::objects::{add_item, count_item, remove_item};
use crate::types::{bot, gear, ground_deco, item_known, player, recipe_known, scenery_stump, world_object, ItemKnown, Player, RecipeKnown, SceneryStump};
use idlecore_core::blueprints as bp;

pub fn mark_known(ctx: &ReducerContext, address: &str, item: &str) {
    let key = format!("{address}|{item}");
    if ctx.db.item_known().key().find(&key).is_none() {
        ctx.db.item_known().insert(ItemKnown { key, player: address.to_string(), item: item.to_string() });
    }
}

pub fn is_bot(ctx: &ReducerContext, address: &str) -> bool {
    ctx.db.bot().address().find(address.to_string()).is_some()
}

pub fn knows_blueprint(ctx: &ReducerContext, address: &str, id: &str) -> bool {
    is_bot(ctx, address) || ctx.db.recipe_known().key().find(format!("{address}|{id}")).is_some()
}

pub fn learn_blueprint(ctx: &ReducerContext, address: &str, id: &str) -> bool {
    let key = format!("{address}|{id}");
    if ctx.db.recipe_known().key().find(&key).is_some() {
        return false;
    }
    ctx.db.recipe_known().insert(RecipeKnown {
        key,
        player: address.to_string(),
        recipe: id.to_string(),
        learned_at: crate::types::now_ms(ctx),
    });
    true
}

pub fn inspire(ctx: &ReducerContext, address: &str, gained: &str) {
    if gained.starts_with(bp::SCROLL_PREFIX) || is_bot(ctx, address) {
        return;
    }
    let Some(p) = find_player(ctx, address) else { return };
    let found = bp::inspiration(
        gained,
        p.level,
        |i| ctx.db.item_known().key().find(format!("{address}|{i}")).is_some(),
        |id| ctx.db.recipe_known().key().find(format!("{address}|{id}")).is_some(),
        || ctx.random::<u64>(),
    );
    if let Some(b) = found {
        learn_blueprint(ctx, address, b.id);
        tracing::info!("INSPIRED {address} {}", b.id);
    }
}

pub fn write_scroll(ctx: &ReducerContext, address: &str, id: &str) -> Result<(), String> {
    let address = address.to_lowercase();
    let b = bp::get(id).ok_or("Receita desconhecida")?;
    if !knows_blueprint(ctx, &address, b.id) {
        return Err("Você ainda não conhece essa receita".to_string());
    }
    for (i, n) in bp::SCROLL_COST {
        if count_item(ctx, &address, i) < *n as u64 {
            return Err(format!("Pergaminho precisa de {} Fibras e {} Graveto", bp::SCROLL_COST[0].1, bp::SCROLL_COST[1].1));
        }
    }
    for (i, n) in bp::SCROLL_COST {
        remove_item(ctx, &address, i, *n as u64);
    }
    add_item(ctx, &address, &bp::scroll_item(b.id), 1);
    Ok(())
}

pub fn read_scroll(ctx: &ReducerContext, address: &str, item: &str) -> Result<String, String> {
    let address = address.to_lowercase();
    let b = bp::scroll_of(item).ok_or("Isso não é um pergaminho de receita")?;
    if count_item(ctx, &address, item) == 0 {
        return Err("Você não tem esse pergaminho".to_string());
    }
    if knows_blueprint(ctx, &address, b.id) {
        return Err(format!("Você já conhece {}", b.label));
    }
    remove_item(ctx, &address, item, 1);
    learn_blueprint(ctx, &address, b.id);
    Ok(format!("Aprendeu {}", b.label))
}

fn object_world_pos(hex_id: u64, ox: f32, oy: f32) -> (f64, f64) {
    let (q, r) = crate::types::hex_coords_of(hex_id);
    let (cx, cy) = crate::types::tile_center(q, r);
    (cx + ox as f64, cy + oy as f64)
}

pub fn station_near(ctx: &ReducerContext, p: &Player, station: Station) -> bool {
    if station.object_kind().is_none() {
        return true;
    }
    for dq in -1..=1 {
        for dr in -1..=1 {
            let hex = crate::types::tile_id_of(p.hex_q + dq, p.hex_r + dr);
            for o in ctx.db.world_object().object_by_hex().filter(hex) {
                if !Station::of_object(&o.kind).is_some_and(|st| station.satisfied_by(st)) {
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
    if !knows_blueprint(ctx, &address, recipe.id) {
        return Err("Você ainda não descobriu essa receita".to_string());
    }
    let need = cr::required_level(recipe);
    if p.level.max(1) < need {
        return Err(format!("Requer nível {need}"));
    }
    if !station_near(ctx, &p, recipe.station) {
        return Err(format!("Precisa estar perto de uma {}", recipe.station.label()));
    }
    if let Some((prof, need)) = idlecore_core::professions::requirement(recipe) {
        let have = crate::professions::level(ctx, &address, prof);
        if have < need {
            return Err(format!("Requer {} nível {need} (você tem {have})", prof.label()));
        }
    }
    let missing = cr::missing(recipe, |i| count_item(ctx, &address, i), times);
    if !missing.is_empty() {
        let list: Vec<String> = missing.iter().map(|(i, n)| format!("{n} {i}")).collect();
        return Err(format!("Faltam: {}", list.join(", ")));
    }
    let saved = idlecore_core::professions::Prof::of_action(idlecore_core::professions::craft_action(recipe.station)) == Some(idlecore_core::professions::Prof::Smithing)
        && crate::professions::perk(ctx, &address, idlecore_core::professions::Prof::Smithing);
    for (i, n) in recipe.inputs {
        let need = if saved { *n as u64 * (times as u64 - 1) } else { *n as u64 * times as u64 };
        for (item, take) in cr::take_plan(i, need, |x| count_item(ctx, &address, x)) {
            remove_item(ctx, &address, item, take);
        }
    }
    let cooking = recipe.station.is_cooking();
    for _ in 0..times {
        match recipe.output {
            Output::Item(item, qty) => {
                let bonus = cooking && crate::professions::perk(ctx, &address, idlecore_core::professions::Prof::Cooking);
                add_item(ctx, &address, item, qty as u64 + u64::from(bonus))
            }
            Output::Weapon(id) => grant_piece(ctx, &address, ac::SLOT_WEAPON, id, recipe.name, 0),
            Output::Armor { slot, def } => grant_piece(ctx, &address, slot, 0, recipe.name, def),
        }
    }
    add_xp(ctx, &mut p, crate::types::CRAFT_XP * times as u64, idlecore_core::professions::craft_action(recipe.station));
    Ok(format!("Craftou {} ×{times}", recipe.label))
}

pub fn place_station(ctx: &ReducerContext, address: &str, hex_id: u64, slot_x: i32, slot_y: i32, item: &str) -> Result<(), String> {
    let station = Station::of_item(item).ok_or("Esse item não é uma estação")?;
    let kind = station.object_kind().ok_or("Esse item não é uma estação")?;
    let object_id = crate::objects::place_object_from_item(ctx, address, hex_id, slot_x, slot_y, item, kind)?;
    if station == Station::Campfire {
        if let Some(mut p) = find_player(ctx, &address.to_lowercase()) {
            rest_at_campfire(ctx, &mut p, object_id);
        }
    }
    Ok(())
}

pub fn bind_campfire(ctx: &ReducerContext, address: &str, object_id: u64) {
    use crate::types::{respawn_point, world_object, RespawnPoint};
    let Some(obj) = ctx.db.world_object().object_id().find(object_id) else { return };
    let (q, r) = crate::types::hex_coords_of(obj.hex_id);
    let row = RespawnPoint { player: address.to_string(), hex_q: q, hex_r: r, set_at: crate::types::now_secs(ctx), campfire_id: object_id };
    if ctx.db.respawn_point().player().find(&row.player).is_some() {
        ctx.db.respawn_point().player().update(row);
    } else {
        ctx.db.respawn_point().insert(row);
    }
}

pub fn bound_campfire(ctx: &ReducerContext, address: &str) -> Option<u64> {
    use crate::types::{respawn_point, world_object};
    let id = ctx.db.respawn_point().player().find(&address.to_string())?.campfire_id;
    (id != 0 && ctx.db.world_object().object_id().find(id).is_some_and(|o| o.kind == "Campfire")).then_some(id)
}

pub fn rest_at_campfire(ctx: &ReducerContext, p: &mut Player, object_id: u64) {
    let now = crate::types::now_secs(ctx);
    bind_campfire(ctx, &p.address, object_id);
    p.rested_until = now + cr::CAMPFIRE_REST_SECS;
    if p.hostile_until < now {
        p.player_hp = crate::combat::max_hp_of(p);
    }
    ctx.db.player().address().update(p.clone());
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

pub fn chop_scenery(ctx: &ReducerContext, address: &str, slot_x: i32, slot_y: i32) -> Result<String, String> {
    use idlecore_core::scenery as sc;
    let address = address.to_lowercase();
    let mut p = find_player(ctx, &address).ok_or("Player not found")?;
    let now = crate::types::now_secs(ctx);
    if !crate::combat::is_alive(&p, now) {
        return Err("Morto".to_string());
    }
    let spot = sc::tree_at_slot(slot_x, slot_y).ok_or("Não há árvore aqui")?;
    let (q, r) = idlecore_core::slots::slot_tile(slot_x, slot_y);
    let (cx, cy) = crate::types::tile_center(q, r);
    let (ox, oy) = sc::trunk_offset_in_tile(slot_x, slot_y, &spot);
    if (cx + ox as f64 - p.position_x).hypot(cy + oy as f64 - p.position_y) > sc::CHOP_REACH {
        return Err("Longe demais".to_string());
    }
    let key = sc::stump_key(slot_x, slot_y);
    let mut row = ctx.db.scenery_stump().key().find(key).unwrap_or(SceneryStump { key, slot_x, slot_y, hits: 0, regrow_at: 0 });
    if row.regrow_at > now {
        return Err("Só sobrou o toco".to_string());
    }
    let has_axe = crate::types::gear_weapon_ids(ctx, &address)
        .into_iter()
        .filter_map(idlecore_core::player_combat::weapon)
        .any(|w| w.anim == idlecore_core::player_combat::WeaponAnim::Axe);
    row.hits = row.hits.saturating_add(if has_axe { 2 } else { 1 });
    if row.hits < sc::CHOP_HITS {
        row.regrow_at = 0;
        if ctx.db.scenery_stump().key().find(key).is_some() {
            ctx.db.scenery_stump().key().update(row);
        } else {
            ctx.db.scenery_stump().insert(row);
        }
        return Ok("chop".to_string());
    }
    row.hits = 0;
    row.regrow_at = now + sc::REGROW_SECS;
    if ctx.db.scenery_stump().key().find(key).is_some() {
        ctx.db.scenery_stump().key().update(row);
    } else {
        ctx.db.scenery_stump().insert(row);
    }
    let extra = crate::professions::perk(ctx, &address, idlecore_core::professions::Prof::Woodcutting);
    for (i, (item, n)) in sc::CHOP_YIELD.iter().enumerate() {
        add_item(ctx, &address, item, *n as u64 + u64::from(extra && i == 0));
    }
    if ctx.random::<u64>() % 100 < sc::SEED_CHANCE_PCT {
        add_item(ctx, &address, cr::SEED, 1);
    }
    add_xp(ctx, &mut p, 2, "chop");
    Ok("felled".to_string())
}

pub fn clear_regrown_stumps(ctx: &ReducerContext) {
    let now = crate::types::now_secs(ctx);
    let done: Vec<u64> = ctx
        .db
        .scenery_stump()
        .iter()
        .filter(|s| (s.regrow_at > 0 && s.regrow_at <= now) || (s.regrow_at == 0 && s.hits == 0))
        .map(|s| s.key)
        .collect();
    for k in done {
        ctx.db.scenery_stump().key().delete(k);
    }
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
    let refreshed = crate::stamina::restore(ctx, &address, idlecore_core::stamina::food_stamina(heal), crate::types::now_ms(ctx));
    if cur >= max && !refreshed {
        return Err("Vida cheia".to_string());
    }
    if !remove_item(ctx, &address, item, 1) {
        return Err(format!("Sem {item}"));
    }
    p.player_hp = (cur + heal).min(max);
    ctx.db.player().address().update(p);
    Ok(())
}
