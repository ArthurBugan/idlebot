pub mod types;
pub mod capital;
pub mod defense;
pub mod buildings;
pub mod world;
pub mod economy;
pub mod player;
pub mod movement;
pub mod combat;
pub mod roam;
pub mod loot;
pub mod interactions;
pub mod objects;
pub mod crafting;
pub mod fishing;
pub mod bots;
pub mod mobs;
pub mod teleport;
pub mod vehicles;
pub mod cosmetics;
pub mod market;
pub mod voice;
pub mod idle;
pub mod eco;
pub mod scheduler;
pub mod party;
pub mod world_boss;
pub mod scroll_market;
pub mod mastery;
pub mod upgrade;
pub mod stamina;
pub mod professions;
pub mod skills;

use spacetimedb::{reducer, ReducerContext, ScheduleAt, TimeDuration, Table};
use crate::types::{scheduled_idle_gains, scheduled_plant_growth, scheduled_voice_cleanup, scheduled_market_cleanup, scheduled_eco_maintenance, scheduled_mob_tick, scheduled_raid_tick, scheduled_combat_cleanup, scheduled_combat_tick };
use std::time::Duration;

fn address_of(ctx: &ReducerContext) -> Option<String> {
    crate::player::address_of_identity(ctx, &ctx.sender().to_string())
}

#[reducer(init)]
pub fn init(ctx: &ReducerContext) {
    tracing::info!("IdleBot module initializing");

    let (sq, sr) = idlecore_core::earth::resolve_spawn_tile();
    let count = crate::world::ensure_tiles_around(ctx, sq, sr);
    tracing::info!("Spawn area seeded at ({sq},{sr}): {count} hexes");

    if ctx.db.scheduled_idle_gains().iter().next().is_none() {
        ctx.db.scheduled_idle_gains().insert(crate::types::ScheduledIdleGains {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(300))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_plant_growth().iter().next().is_none() {
        ctx.db.scheduled_plant_growth().insert(crate::types::ScheduledPlantGrowth {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(10))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_voice_cleanup().iter().next().is_none() {
        ctx.db.scheduled_voice_cleanup().insert(crate::types::ScheduledVoiceCleanup {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(60))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_market_cleanup().iter().next().is_none() {
        ctx.db.scheduled_market_cleanup().insert(crate::types::ScheduledMarketCleanup {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(3600))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_eco_maintenance().iter().next().is_none() {
        ctx.db.scheduled_eco_maintenance().insert(crate::types::ScheduledEcoMaintenance {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(3600))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_mob_tick().iter().next().is_none() {
        ctx.db.scheduled_mob_tick().insert(crate::types::ScheduledMobTick {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(1))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_raid_tick().iter().next().is_none() {
        ctx.db.scheduled_raid_tick().insert(crate::types::ScheduledRaidTick {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(30))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_combat_cleanup().iter().next().is_none() {
        ctx.db.scheduled_combat_cleanup().insert(crate::types::ScheduledCombatCleanup {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(30))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_combat_tick().iter().next().is_none() {
        ctx.db.scheduled_combat_tick().insert(crate::types::ScheduledCombatTick {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_micros(
                250_000,
            )),
            payload: 0,
        });
    }
    tracing::info!("IdleBot schedulers registered");
}

#[reducer]
pub fn login(ctx: &ReducerContext, wallet_address: String) {
    let address = wallet_address.to_lowercase();
    match crate::player::login(ctx, &address, &ctx.sender().to_string()) {
        Ok(_) => {
            tracing::info!("LOGIN: {address} (identity {})", ctx.sender());
            crate::loot::migrate_legacy(ctx, &address);
            crate::skills::ensure_row(ctx, &address);
            if let Some(p) = crate::economy::find_player(ctx, &address) {
                let count = crate::world::ensure_tiles_around(ctx, p.hex_q, p.hex_r);
                crate::world::ensure_deco_around(ctx, p.hex_q, p.hex_r);
                tracing::info!("LOGIN ensured {count} tiles around ({},{})", p.hex_q, p.hex_r);
            }
        }
        Err(e) => tracing::warn!("LOGIN-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn logout(ctx: &ReducerContext, wallet_address: String) {
    crate::player::logout(ctx, &wallet_address.to_lowercase());
}

#[reducer(client_connected)]
pub fn client_connected(ctx: &ReducerContext) {
    tracing::debug!("CLIENT-CONNECTED: {}", ctx.sender());
}

#[reducer(client_disconnected)]
pub fn client_disconnected(ctx: &ReducerContext) {
    let sender = ctx.sender().to_string();
    if let Some(address) = crate::player::address_of_identity(ctx, &sender) {
        crate::player::logout(ctx, &address);
        tracing::info!("DISCONNECT: {address}");
    }
}

#[reducer]
pub fn update_profile(
    ctx: &ReducerContext,
    display_name: Option<String>,
    avatar: Option<String>,
    bio: Option<String>,
) {
    let Some(address) = address_of(ctx) else { return };
    let _ = crate::player::update_profile(ctx, &address, display_name, avatar, bio);
}

#[reducer]
pub fn move_player(
    ctx: &ReducerContext,
    dir_x: f32,
    dir_y: f32,
    intended_speed: f32,
    dt: f32,
    to_x: f64,
    to_y: f64,
) {
    let Some(address) = address_of(ctx) else { return };
    if let Err(e) =
        crate::movement::move_player(ctx, &address, dir_x, dir_y, intended_speed, dt, to_x, to_y)
    {
        spacetimedb::log::warn!("MOVE-REJECTED {address}: {e}");
    }
}

#[reducer]
pub fn ping(_ctx: &ReducerContext) {}

#[reducer]
pub fn heartbeat(ctx: &ReducerContext) {
    let Some(address) = address_of(ctx) else { return };
    let _ = crate::movement::heartbeat(ctx, &address);
}

#[reducer]
pub fn plant(ctx: &ReducerContext, hex_id: u64, plant_type: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    let result = crate::interactions::plant_at(ctx, &address, hex_id, &plant_type);
    crate::player::log_outcome(ctx, &address, "plant", result.clone());
    result.into_result()
}

#[reducer]
pub fn harvest(ctx: &ReducerContext, hex_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    let result = crate::interactions::harvest(ctx, &address, hex_id);
    crate::player::log_outcome(ctx, &address, "harvest", result.clone());
    result.into_result()
}

#[reducer]
pub fn clean(ctx: &ReducerContext, hex_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    let result = crate::interactions::clean(ctx, &address, hex_id);
    crate::player::log_outcome(ctx, &address, "clean", result.clone());
    result.into_result()
}

#[reducer]
pub fn gather_object(ctx: &ReducerContext, object_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    let effort = crate::objects::gather_effort(ctx, object_id);
    crate::objects::gather_object(ctx, &address, object_id)?;
    spend_for(ctx, &address, effort)
}

fn spend_for(ctx: &ReducerContext, address: &str, effort: Option<idlecore_core::stamina::Use>) -> Result<(), String> {
    match effort {
        Some(kind) => crate::stamina::try_spend(ctx, &address.to_lowercase(), kind, crate::types::now_ms(ctx)),
        None => Ok(()),
    }
}

#[reducer]
pub fn plant_tree(
    ctx: &ReducerContext,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::objects::plant_tree(ctx, &address, hex_id, slot_x, slot_y)
}

#[reducer]
pub fn plant_grass(
    ctx: &ReducerContext,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::objects::plant_grass(ctx, &address, hex_id, slot_x, slot_y)
}

#[reducer]
pub fn place_station(ctx: &ReducerContext, hex_id: u64, slot_x: i32, slot_y: i32, item: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::crafting::place_station(ctx, &address, hex_id, slot_x, slot_y, &item)
}

#[reducer]
pub fn craft_recipe(ctx: &ReducerContext, recipe_id: String, times: u32) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::crafting::craft_recipe(ctx, &address, &recipe_id, times).map(|_| ())
}

#[reducer]
pub fn write_scroll(ctx: &ReducerContext, recipe_id: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::crafting::write_scroll(ctx, &address, &recipe_id)
}

#[reducer]
pub fn read_scroll(ctx: &ReducerContext, item: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::crafting::read_scroll(ctx, &address, &item).map(|_| ())
}

#[reducer]
pub fn gather_deco(ctx: &ReducerContext, deco_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::crafting::gather_deco(ctx, &address, deco_id)?;
    spend_for(ctx, &address, Some(idlecore_core::stamina::Use::Forage))
}

#[reducer]
pub fn chop_scenery(ctx: &ReducerContext, slot_x: i32, slot_y: i32) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::crafting::chop_scenery(ctx, &address, slot_x, slot_y)?;
    spend_for(ctx, &address, Some(idlecore_core::stamina::Use::Chop))
}

#[reducer]
pub fn fish_cast(ctx: &ReducerContext, x: f64, y: f64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::fishing::cast(ctx, &address, x, y)?;
    spend_for(ctx, &address, Some(idlecore_core::stamina::Use::FishCast))
}

#[reducer]
pub fn fish_reel(ctx: &ReducerContext) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::fishing::reel(ctx, &address).map(|_| ())
}

#[reducer]
pub fn use_item(ctx: &ReducerContext, item: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::crafting::use_item(ctx, &address, &item)
}

#[reducer]
pub fn backfill_hex_coords(ctx: &ReducerContext) {
    use crate::types::{defense_structure, ground_deco, world_object};
    for mut o in ctx.db.world_object().iter().filter(|o| (o.hex_q, o.hex_r) == (0, 0) && o.hex_id != 0).collect::<Vec<_>>() {
        (o.hex_q, o.hex_r) = crate::types::hex_qr(o.hex_id);
        ctx.db.world_object().object_id().update(o);
    }
    for mut d in ctx.db.ground_deco().iter().filter(|d| (d.hex_q, d.hex_r) == (0, 0) && d.hex_id != 0).collect::<Vec<_>>() {
        (d.hex_q, d.hex_r) = crate::types::hex_qr(d.hex_id);
        ctx.db.ground_deco().deco_id().update(d);
    }
    for mut st in ctx.db.defense_structure().iter().filter(|s| (s.hex_q, s.hex_r) == (0, 0) && s.hex_id != 0).collect::<Vec<_>>() {
        (st.hex_q, st.hex_r) = crate::types::hex_qr(st.hex_id);
        ctx.db.defense_structure().structure_id().update(st);
    }
}

#[reducer]
pub fn spawn_bots(ctx: &ReducerContext, count: u32) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::bots::spawn_near(ctx, &address, count)
}

#[reducer]
pub fn remove_bots(ctx: &ReducerContext) -> Result<(), String> {
    if address_of(ctx).is_none() {
        return Err("Not logged in — connect first".to_string());
    }
    crate::bots::remove_all(ctx);
    Ok(())
}

#[reducer]
pub fn till(
    ctx: &ReducerContext,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    let result = crate::interactions::till(ctx, &address, hex_id, slot_x, slot_y);
    crate::player::log_outcome(ctx, &address, "till", result.clone());
    result.into_result()?;
    spend_for(ctx, &address, Some(idlecore_core::stamina::Use::Till))
}

#[reducer]
pub fn plant_plot(
    ctx: &ReducerContext,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
    kind: Option<String>,
) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    let result = crate::interactions::plant_plot(ctx, &address, hex_id, slot_x, slot_y, kind);
    crate::player::log_outcome(ctx, &address, "plant", result.clone());
    result.into_result()?;
    spend_for(ctx, &address, Some(idlecore_core::stamina::Use::Plant))
}

#[reducer]
pub fn water_plot(
    ctx: &ReducerContext,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    let result = crate::interactions::water_plot(ctx, &address, hex_id, slot_x, slot_y);
    crate::player::log_outcome(ctx, &address, "water", result.clone());
    result.into_result()
}

#[reducer]
pub fn harvest_plot(
    ctx: &ReducerContext,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    let result = crate::interactions::harvest_plot(ctx, &address, hex_id, slot_x, slot_y);
    crate::player::log_outcome(ctx, &address, "harvest", result.clone());
    result.into_result()
}

#[reducer]
pub fn place_capital(ctx: &ReducerContext, hex_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::capital::place_capital(ctx, &address, hex_id)
}

#[reducer]
pub fn claim_land(ctx: &ReducerContext, hex_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::capital::claim_land(ctx, &address, hex_id)
}

#[reducer]
pub fn build_defense(
    ctx: &ReducerContext,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
    kind: String,
) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::defense::build_defense(ctx, &address, hex_id, slot_x, slot_y, &kind)
}

#[reducer]
pub fn remove_defense(ctx: &ReducerContext, structure_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::defense::remove_defense(ctx, &address, structure_id)
}

#[reducer]
pub fn debug_force_wave(ctx: &ReducerContext) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::mobs::debug_force_wave(ctx, &address)
}

#[reducer]
pub fn player_attack(ctx: &ReducerContext, direction: i32) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::combat::player_attack(ctx, &address, direction)
}

#[reducer]
pub fn player_strike(ctx: &ReducerContext, angle: f32) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::combat::player_strike(ctx, &address, angle)
}

#[reducer]
pub fn player_special(ctx: &ReducerContext, angle: f32) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::combat::player_special(ctx, &address, angle)
}

#[reducer]
pub fn equip_skill(ctx: &ReducerContext, slot: u8, skill_id: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::skills::equip_skill(ctx, &address, slot, skill_id)
}

#[reducer]
pub fn use_skill(ctx: &ReducerContext, slot: u8, dir_x: f32, dir_y: f32) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::skills::use_skill(ctx, &address, slot, dir_x, dir_y)
}

#[reducer]
pub fn equip_gear(ctx: &ReducerContext, gear_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::loot::equip(ctx, &address, gear_id)
}

#[reducer]
pub fn unequip_gear(ctx: &ReducerContext, gear_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::loot::unequip(ctx, &address, gear_id)
}

#[reducer]
pub fn salvage_gear(ctx: &ReducerContext, gear_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::loot::salvage(ctx, &address, gear_id)
}

#[reducer]
pub fn player_dash(ctx: &ReducerContext, direction: i32) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::combat::player_dash(ctx, &address, direction)
}

#[reducer]
pub fn equip_weapon(ctx: &ReducerContext, tier: u8) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::combat::equip_weapon(ctx, &address, tier)
}

#[reducer]
pub fn teleport_player(ctx: &ReducerContext, target_q: i32, target_r: i32) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    let (x, y) = crate::teleport::teleport(ctx, &address, target_q, target_r)?;
    tracing::info!("TELEPORT: {address} -> ({target_q},{target_r}) at ({x},{y})");
    Ok(())
}

#[reducer]
pub fn buy_vehicle(ctx: &ReducerContext, vehicle_type: String) {
    let Some(address) = address_of(ctx) else { return };
    match crate::vehicles::buy_vehicle(ctx, &address, &vehicle_type) {
        Ok(msg) => tracing::info!("BUY-VEHICLE: {address} {msg}"),
        Err(e) => tracing::warn!("BUY-VEHICLE-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn equip_vehicle(ctx: &ReducerContext, vehicle_type: String) {
    let Some(address) = address_of(ctx) else { return };
    let _ = crate::vehicles::equip_vehicle(ctx, &address, &vehicle_type);
}

#[reducer]
pub fn buy_cosmetic(ctx: &ReducerContext, category: String, tier: String) {
    let Some(address) = address_of(ctx) else { return };
    match crate::cosmetics::buy_cosmetic(ctx, &address, &category, &tier) {
        Ok(msg) => tracing::info!("BUY-COSMETIC: {address} {msg}"),
        Err(e) => tracing::warn!("BUY-COSMETIC-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn equip_cosmetic(ctx: &ReducerContext, cosmetic_id: u32) {
    let Some(address) = address_of(ctx) else { return };
    let _ = crate::cosmetics::equip_cosmetic(ctx, &address, cosmetic_id);
}

#[reducer]
pub fn publish_listing(
    ctx: &ReducerContext,
    title: String,
    description: String,
    github_url: String,
    price_usdt: u64,
    category: String,
) {
    let Some(address) = address_of(ctx) else { return };
    match crate::market::publish(ctx, &address, title, description, github_url, price_usdt, category) {
        Ok(id) => tracing::info!("LISTING-PUBLISHED: {address} #{id}"),
        Err(e) => tracing::warn!("LISTING-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn buy_listing(ctx: &ReducerContext, listing_id: u64) {
    let Some(address) = address_of(ctx) else { return };
    match crate::market::buy(ctx, &address, listing_id) {
        Ok(()) => tracing::info!("LISTING-BOUGHT: {address} #{listing_id}"),
        Err(e) => tracing::warn!("LISTING-BUY-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn renew_listing(ctx: &ReducerContext, listing_id: u64) {
    let Some(address) = address_of(ctx) else { return };
    match crate::market::renew(ctx, &address, listing_id) {
        Ok(()) => tracing::info!("LISTING-RENEWED: {address} #{listing_id}"),
        Err(e) => tracing::warn!("LISTING-RENEW-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn release_escrow(ctx: &ReducerContext, listing_id: u64) {
    match crate::market::release_escrow(ctx, listing_id) {
        Ok(()) => tracing::info!("ESCROW-RELEASED #{listing_id}"),
        Err(e) => tracing::warn!("ESCROW-REJECTED #{listing_id}: {e}"),
    }
}

#[reducer]
pub fn dispute_listing(ctx: &ReducerContext, listing_id: u64) {
    let Some(address) = address_of(ctx) else { return };
    match crate::market::dispute(ctx, &address, listing_id) {
        Ok(()) => tracing::info!("DISPUTE: {address} #{listing_id}"),
        Err(e) => tracing::warn!("DISPUTE-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn claim_idle_gains(ctx: &ReducerContext) {
    let Some(address) = address_of(ctx) else { return };
    match crate::idle::claim(ctx, &address) {
        Ok((xp, gold)) => tracing::info!("IDLE-CLAIMED: {address} +{xp} XP +{gold}G"),
        Err(e) => tracing::warn!("IDLE-CLAIM-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn voice_join(ctx: &ReducerContext, hex_id: u64) {
    let Some(address) = address_of(ctx) else { return };
    let _ = crate::voice::join(ctx, &address, hex_id);
}

#[reducer]
pub fn voice_leave(ctx: &ReducerContext, hex_id: u64) {
    let Some(address) = address_of(ctx) else { return };
    let _ = crate::voice::leave(ctx, &address, hex_id);
}

#[reducer]
pub fn party_invite(ctx: &ReducerContext, target: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::party::invite(ctx, &address, &target)
}

#[reducer]
pub fn party_accept(ctx: &ReducerContext, from: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::party::accept(ctx, &address, &from)
}

#[reducer]
pub fn party_decline(ctx: &ReducerContext, from: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::party::decline(ctx, &address, &from)
}

#[reducer]
pub fn party_leave(ctx: &ReducerContext) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::party::leave(ctx, &address)
}

#[reducer]
pub fn revive_ally(ctx: &ReducerContext, target: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::party::revive(ctx, &address, &target)
}

#[reducer]
pub fn market_list_scroll(ctx: &ReducerContext, item: String, price: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::scroll_market::list(ctx, &address, &item, price)
}

#[reducer]
pub fn market_buy_scroll(ctx: &ReducerContext, listing_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::scroll_market::buy(ctx, &address, listing_id)
}

#[reducer]
pub fn market_cancel_scroll(ctx: &ReducerContext, listing_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::scroll_market::cancel(ctx, &address, listing_id)
}

#[reducer]
pub fn upgrade_gear(ctx: &ReducerContext, gear_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::upgrade::upgrade(ctx, &address, gear_id)
}

#[reducer]
pub fn combine_arcane(ctx: &ReducerContext, item: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::upgrade::combine(ctx, &address, &item)
}
