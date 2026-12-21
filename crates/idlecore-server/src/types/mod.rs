use spacetimedb::ReducerContext;
use spacetimedb::ScheduleAt;

mod player_tables;
mod world_tables;
mod economy_tables;
mod social_tables;
mod capital_tables;
pub use player_tables::*;
pub use world_tables::*;
pub use economy_tables::*;
pub use social_tables::*;
pub use capital_tables::*;

pub fn now_secs(ctx: &ReducerContext) -> u64 {
    ctx.timestamp.to_micros_since_unix_epoch() as u64 / 1_000_000
}

pub fn now_ms(ctx: &ReducerContext) -> u64 {
    ctx.timestamp.to_micros_since_unix_epoch() as u64 / 1_000
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(idle_gains_tick), public, accessor = scheduled_idle_gains)]
pub struct ScheduledIdleGains {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(plant_growth_tick), public, accessor = scheduled_plant_growth)]
pub struct ScheduledPlantGrowth {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(voice_cleanup_tick), public, accessor = scheduled_voice_cleanup)]
pub struct ScheduledVoiceCleanup {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(combat_cleanup_tick), public, accessor = scheduled_combat_cleanup)]
pub struct ScheduledCombatCleanup {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(market_cleanup_tick), public, accessor = scheduled_market_cleanup)]
pub struct ScheduledMarketCleanup {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(eco_maintenance_tick), public, accessor = scheduled_eco_maintenance)]
pub struct ScheduledEcoMaintenance {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(mob_tick), public, accessor = scheduled_mob_tick)]
pub struct ScheduledMobTick {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(combat_tick), public, accessor = scheduled_combat_tick)]
pub struct ScheduledCombatTick {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(raid_tick), public, accessor = scheduled_raid_tick)]
pub struct ScheduledRaidTick {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

pub const MAX_PLAYERS_PER_HEX: usize = 8;
pub const RESPAWN_MIN_SECS: u64 = 10 * 60;
pub const RESPAWN_MAX_SECS: u64 = 60 * 60;
pub const HEX_LOCK_TIMEOUT_SECS: u64 = 2;
pub const HARVEST_CONFLICT_COOLDOWN: u64 = 3;
pub const ACTION_COOLDOWN_SECS: u64 = 1;
pub const VEHICLE_MAINTENANCE_PER_HOUR: u64 = 5;
pub const HARVEST_GOLD_REWARD: u64 = 15;
pub const HARVEST_XP_REWARD: u64 = 10;
pub const CLEAN_COST: u64 = 20;
pub const CLEAN_GOLD_REWARD: u64 = 20;
pub const CLEAN_XP_REWARD: u64 = 15;
pub const ECO_FOR_CLEAN: i64 = 10;
pub const ECO_FOR_PLANT_TREE: i64 = 5;
pub const ECO_FOR_HARVEST_TREE: i64 = 2;
pub const RATING_FOR_CLEAN: i32 = 10;
pub const RATING_FOR_PLANT: i32 = 5;
pub const RATING_FOR_HARVEST: i32 = 2;
pub const POLLUTION_RESPAWN_SECS: u64 = 48 * 3600;
pub const LISTING_PUBLISH_COST: u64 = 50;
pub const LISTING_RENEWAL_COST: u64 = 10;
pub const LISTING_DURATION_SECS: u64 = 30 * 24 * 3600;
pub const LISTING_RENEWAL_PERIOD: u64 = 7 * 24 * 3600;
pub const LISTING_GRACE_SECS: u64 = 24 * 3600;
pub const PLATFORM_FEE_PERMILLE: u64 = 50;
pub const ESCROW_SECS: u64 = 48 * 3600;
pub const DISPUTE_REFUND_PENALTY_PERMILLE: u64 = 20;
pub const RAPID_LOGIN_BAN_SECS: u64 = 90 * 24 * 3600;
pub const RAPID_LOGIN_WINDOW_SECS: u64 = 300;
pub const IDLE_DECAY_GRACE_SECS: u64 = 7 * 24 * 3600;
pub const STARTING_GOLD: u64 = 100;

pub use idlecore_core::teleport::TELEPORT_BASE_COST;
pub const TELEPORT_COOLDOWN_SECS: u64 = 60;

pub const MAX_OBJECTS_PER_HEX: u8 = 6;
pub use idlecore_core::world_object::{OBJ_CRAFT_BENCH, OBJ_GRASS, OBJ_LOG, OBJ_ROCK, OBJ_TREE};
pub use idlecore_core::crafting::{
    AXE as ITEM_AXE, GRASS as ITEM_GRASS, HOE as ITEM_HOE, LOG as ITEM_LOG, PICKAXE as ITEM_PICKAXE,
    SEED as ITEM_SEED, SHOVEL as ITEM_SHOVEL, STONE as ITEM_STONE, WATERING_CAN as ITEM_WATERING_CAN,
    WOOD as ITEM_WOOD, WORKBENCH as ITEM_WORKBENCH,
};
pub const GRASS_PER_TUFT: u64 = 2;
pub const STONE_PER_ROCK: u64 = 2;
pub const SEEDS_PER_GRASS: u64 = 2;
pub const WOOD_PER_TREE: u64 = 3;
pub const SEEDS_PER_TREE: u64 = 2;
pub const TREE_GROWTH_SECS: u64 = 600;
pub const GRASS_GROWTH_SECS: u64 = 75;
pub const BENCH_LOG_COST: u64 = 4;
pub const CRAFT_XP: u64 = 3;
pub const GATHER_XP: u64 = 2;
pub const HARVEST_TREE_XP: u64 = 5;

pub use idlecore_core::defense_config::{
    ITEM_ARROW_TOWER, ITEM_BALLISTA, ITEM_BONE, ITEM_BONE_BARRICADE, ITEM_CAPITAL_CORE,
    ITEM_METAL_PART,
};

pub fn tile_id_of(q: i32, r: i32) -> u64 {
    idlecore_core::grid::TileCoord::new(q, r).to_id()
}

pub fn hex_coords_of(hex_id: u64) -> (i32, i32) {
    let c = idlecore_core::grid::TileCoord::from_id(hex_id);
    (c.x, c.y)
}

pub use idlecore_core::grid::tile_distance;

pub fn tile_center(q: i32, r: i32) -> (f64, f64) {
    idlecore_core::grid::tile_center_global(q, r)
}

use spacetimedb::reducer;

#[reducer]
pub fn idle_gains_tick(ctx: &ReducerContext, _row: ScheduledIdleGains) {
    crate::scheduler::idle_gains_tick_body(ctx);
}

#[reducer]
pub fn plant_growth_tick(ctx: &ReducerContext, _row: ScheduledPlantGrowth) {
    crate::scheduler::plant_growth_tick_body(ctx);
}

#[reducer]
pub fn combat_cleanup_tick(ctx: &ReducerContext, _row: ScheduledCombatCleanup) {
    crate::scheduler::combat_cleanup_tick_body(ctx);
}

#[reducer]
pub fn voice_cleanup_tick(ctx: &ReducerContext, _row: ScheduledVoiceCleanup) {
    crate::scheduler::voice_cleanup_tick_body(ctx);
}

#[reducer]
pub fn market_cleanup_tick(ctx: &ReducerContext, _row: ScheduledMarketCleanup) {
    crate::scheduler::market_cleanup_tick_body(ctx);
}

#[reducer]
pub fn eco_maintenance_tick(ctx: &ReducerContext, _row: ScheduledEcoMaintenance) {
    crate::scheduler::eco_maintenance_tick_body(ctx);
}

#[reducer]
pub fn mob_tick(ctx: &ReducerContext, _row: ScheduledMobTick) {
    crate::scheduler::mob_tick_body(ctx);
}

#[reducer]
pub fn raid_tick(ctx: &ReducerContext, _row: ScheduledRaidTick) {
    crate::scheduler::raid_tick_body(ctx);
}

#[reducer]
pub fn combat_tick(ctx: &ReducerContext, _row: ScheduledCombatTick) {
    crate::scheduler::combat_tick_body(ctx);
}

#[cfg(test)]
mod tests;
