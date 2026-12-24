use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};
use idlecore_core::action_combat as ac;
use idlecore_core::crafting::{self as cr, Output, Station};
use crate::economy::{add_xp, find_player};
use crate::objects::{add_item, count_item, remove_item};
use crate::types::{bot, gear, ground_deco, item_known, player, recipe_known, scenery_stump, world_object, ItemKnown, Player, RecipeKnown, SceneryStump};
use idlecore_core::blueprints as bp;
use idlecore_core::materials as mt;
use idlecore_core::player_combat::WeaponAnim;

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
    let b = bp::get(id).ok_or(nt::RECEITA_DESCONHECIDA)?;
    if !knows_blueprint(ctx, &address, b.id) {
        return Err(nt::NO_CONHECE_RECEITA.wire());
    }
    let p = find_player(ctx, &address).ok_or(nt::NO_PLAYER)?;
    crate::storage::pay(ctx, &p, &bp::copy_cost(&b)).map_err(|_| nt::FALTAM_MATERIAIS.wire())?;
    add_item(ctx, &address, &bp::scroll_item(b.id), 1);
    Ok(())
}

pub fn read_scroll(ctx: &ReducerContext, address: &str, item: &str) -> Result<String, String> {
    let address = address.to_lowercase();
    let b = bp::scroll_of(item).ok_or(nt::NO_PERGAMINHO_RECEITA)?;
    if count_item(ctx, &address, item) == 0 {
        return Err(nt::NO_TEM_PERGAMINHO.wire());
    }
    if knows_blueprint(ctx, &address, b.id) {
        return Err(nt::CONHECE.with(&[&b.label]));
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
    if station.object_kind().is_none() || crate::villages::has_station(p, station) || crate::works::has_station(ctx, p, station) {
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

pub fn grant_output(ctx: &ReducerContext, address: &str, recipe: &cr::Recipe, output: Output) {
    match output {
        Output::Item(item, qty) => add_item(ctx, address, item, qty as u64),
        Output::Weapon(id) => grant_piece(ctx, address, ac::SLOT_WEAPON, id, recipe.name, 0),
        Output::Armor { slot, def } => grant_piece(ctx, address, slot, 0, recipe.name, def),
    }
}

fn grant_piece(ctx: &ReducerContext, address: &str, slot: u8, weapon_id: u8, name: &str, def: u32) {
    let smith = crate::professions::level(ctx, address, idlecore_core::professions::Prof::Smithing);
    let mut r = ac::Roller::new(ctx.random::<u64>());
    let g = crate::loot::grant_roll(ctx, address, idlecore_core::materials::craft_gear(&mut r, slot, weapon_id, name, def, smith));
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

pub fn check_craft(ctx: &ReducerContext, p: &Player, recipe: &cr::Recipe) -> Result<(), String> {
    if !knows_blueprint(ctx, &p.address, recipe.id) {
        return Err(nt::NO_DESCOBRIU_RECEITA.wire());
    }
    let need = cr::required_level(recipe);
    if p.level.max(1) < need {
        return Err(nt::REQUER_NIVEL.with(&[&need]));
    }
    if !station_near(ctx, p, recipe.station) {
        return Err(nt::ESTAR_PERTO.with(&[&recipe.station.label()]));
    }
    if let Some((prof, need)) = idlecore_core::professions::requirement(recipe) {
        let have = crate::professions::level(ctx, &p.address, prof);
        if have < need {
            return Err(nt::REQUER_NIVEL_TEM.with(&[&prof.label(), &need, &have]));
        }
    }
    Ok(())
}

pub fn craft_recipe(ctx: &ReducerContext, address: &str, recipe_id: &str, times: u32) -> Result<String, String> {
    crate::storage::craft_many(ctx, address, recipe_id, times.clamp(1, 20))
}

pub fn place_station(ctx: &ReducerContext, address: &str, hex_id: u64, slot_x: i32, slot_y: i32, item: &str) -> Result<(), String> {
    let station = Station::of_item(item).ok_or(nt::NO_ITEM_ESTACAO)?;
    let kind = station.object_kind().ok_or(nt::NO_ITEM_ESTACAO)?;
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
    crate::housing::unbind_home(ctx, &p.address);
    p.rested_until = p.rested_until.max(now + cr::CAMPFIRE_REST_SECS);
    if p.hostile_until < now {
        p.player_hp = crate::combat::max_hp_of(p);
    }
    ctx.db.player().address().update(p.clone());
}

pub fn gather_deco(ctx: &ReducerContext, address: &str, deco_id: u64) -> Result<(), String> {
    let address = address.to_lowercase();
    let mut p = find_player(ctx, &address).ok_or(nt::NO_PLAYER)?;
    if !crate::combat::is_alive(&p, crate::types::now_secs(ctx)) {
        return Err(nt::DEAD.wire());
    }
    let d = ctx.db.ground_deco().deco_id().find(deco_id).ok_or(nt::FOI_COLETADO)?;
    let yields = cr::deco_yield(&d.kind).ok_or(nt::NADA_COLETAR)?;
    let (x, y) = object_world_pos(d.hex_id, d.offset_x, d.offset_y);
    if (x - p.position_x).hypot(y - p.position_y) > cr::DECO_REACH {
        return Err(nt::TOO_FAR.wire());
    }
    crate::objects::pick_deco(ctx, d.clone());
    let plenty = crate::constellation::harvest_mult(ctx, &address);
    for (item, n) in yields {
        add_item(ctx, &address, item, *n as u64 * plenty);
    }
    add_xp(ctx, &mut p, 1, "forage");
    crate::quests::record(ctx, &address, idlecore_core::quests::Event::Foraged);
    Ok(())
}

pub fn chop_scenery(ctx: &ReducerContext, address: &str, slot_x: i32, slot_y: i32) -> Result<String, String> {
    use idlecore_core::scenery as sc;
    let address = address.to_lowercase();
    let mut p = find_player(ctx, &address).ok_or(nt::NO_PLAYER)?;
    let now = crate::types::now_secs(ctx);
    if !crate::combat::is_alive(&p, now) {
        return Err(nt::DEAD.wire());
    }
    let spot = sc::tree_at_slot(slot_x, slot_y).ok_or(nt::NO_HA_ARVORE_AQUI)?;
    let (q, r) = idlecore_core::slots::slot_tile(slot_x, slot_y);
    let (cx, cy) = crate::types::tile_center(q, r);
    let (ox, oy) = sc::trunk_offset_in_tile(slot_x, slot_y, &spot);
    if (cx + ox as f64 - p.position_x).hypot(cy + oy as f64 - p.position_y) > sc::CHOP_REACH {
        return Err(nt::TOO_FAR.wire());
    }
    let key = sc::stump_key(slot_x, slot_y);
    let mut row = ctx.db.scenery_stump().key().find(key).unwrap_or(SceneryStump { key, slot_x, slot_y, hits: 0, regrow_at: 0 });
    if row.regrow_at > now {
        return Err(nt::SO_SOBROU_TOCO.wire());
    }
    let axe = crate::objects::tool_tier(ctx, &address, WeaponAnim::Axe);
    row.hits = row.hits.saturating_add(mt::chop_power(axe));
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
    let plenty = crate::constellation::harvest_mult(ctx, &address);
    for (i, (item, n)) in sc::CHOP_YIELD.iter().enumerate() {
        let better = if i == 0 { mt::extra_unit(axe, ctx.random::<u64>()) } else { 0 };
        add_item(ctx, &address, item, (*n as u64 + u64::from(extra && i == 0) + u64::from(better)) * plenty);
    }
    if ctx.random::<u64>() % 100 < sc::SEED_CHANCE_PCT {
        add_item(ctx, &address, cr::SEED, 1);
    }
    add_xp(ctx, &mut p, 2, "chop");
    crate::quests::record(ctx, &address, idlecore_core::quests::Event::Chopped);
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
    if !cr::usable(item) {
        return Err(nt::NO_ITEM_USADO.wire());
    }
    if item == cr::RETURN_SCROLL {
        return crate::shrines::read_return(ctx, &address);
    }
    let powers = crate::powers::of(ctx, &address);
    let heal = idlecore_core::meals::healed(cr::heal_of(item).unwrap_or(0), powers.of(idlecore_core::powers::Power::HeartyMeal));
    let feast = idlecore_core::meals::meal(item).is_some();
    let breath = if item == cr::TONIC { cr::TONIC_STAMINA } else { idlecore_core::stamina::food_stamina(heal) };
    let mut p = find_player(ctx, &address).ok_or(nt::NO_PLAYER)?;
    let now = crate::types::now_secs(ctx);
    if !crate::combat::is_alive(&p, now) {
        return Err(nt::DEAD.wire());
    }
    let max = crate::combat::max_hp_of(&p);
    let cur = crate::combat::hp_of(&p);
    let refreshed = crate::stamina::restore(ctx, &address, breath, crate::types::now_ms(ctx));
    if (heal == 0 || cur >= max) && !refreshed && !feast {
        return Err(if heal == 0 { "Fôlego cheio" } else { "Vida cheia" }.to_string());
    }
    if !remove_item(ctx, &address, item, 1) {
        return Err(nt::SEM.with(&[&item]));
    }
    p.player_hp = (cur + heal).min(max);
    ctx.db.player().address().update(p);
    if feast {
        crate::meals::start(ctx, &address, item, &powers);
    }
    Ok(())
}
