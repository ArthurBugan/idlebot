use spacetimedb::ReducerContext;
use spacetimedb::ScheduleAt;

mod player_tables;
mod world_tables;
mod economy_tables;
mod social_tables;
mod folk_tables;
mod chat_tables;
mod server_tables;
mod capital_tables;
mod storage_tables;
mod quest_tables;
mod hunt_tables;
mod theme_tables;
mod map_tables;
mod travel_tables;
mod land_tables;
mod live_tables;
pub use player_tables::*;
pub use world_tables::*;
pub use economy_tables::*;
pub use social_tables::*;
pub use folk_tables::*;
pub use chat_tables::*;
pub use server_tables::*;
pub use capital_tables::*;
pub use storage_tables::*;
pub use quest_tables::*;
pub use hunt_tables::*;
pub use theme_tables::*;
pub use live_tables::*;
pub use map_tables::*;
pub use travel_tables::*;
pub use land_tables::*;

pub fn now_secs(ctx: &ReducerContext) -> u64 {
    ctx.timestamp.to_micros_since_unix_epoch() as u64 / 1_000_000
}

pub fn now_ms(ctx: &ReducerContext) -> u64 {
    ctx.timestamp.to_micros_since_unix_epoch() as u64 / 1_000
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(combat_tick), accessor = scheduled_combat_tick)]
pub struct ScheduledCombatTick {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(mob_tick), accessor = scheduled_mob_tick)]
pub struct ScheduledMobTick {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(plant_growth_tick), accessor = scheduled_plant_growth)]
pub struct ScheduledPlantGrowth {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(combat_cleanup_tick), accessor = scheduled_combat_cleanup)]
pub struct ScheduledCombatCleanup {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(rain_tick), accessor = scheduled_rain)]
pub struct ScheduledRain {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(idle_gains_tick), accessor = scheduled_idle_gains)]
pub struct ScheduledIdleGains {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

#[derive(Clone, Debug)]
#[spacetimedb::table(scheduled(eco_maintenance_tick), accessor = scheduled_eco_maintenance)]
pub struct ScheduledEcoMaintenance {
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub payload: u64,
}

macro_rules! scheduled_jobs {
    ($($tick:ident: $table:ident, $row:ident;)*) => {
        $(
            #[spacetimedb::reducer]
            pub fn $tick(ctx: &ReducerContext, _row: $row) {
                crate::scheduler::$tick(ctx);
            }
        )*

        pub const SCHEDULED: &[&str] = &[$(stringify!($tick)),*];

        pub fn arm_jobs(ctx: &ReducerContext) {
            $(crate::jobs::arm!(ctx, stringify!($tick), $table, $row);)*
        }
    };
}

scheduled_jobs! {
    combat_tick: scheduled_combat_tick, ScheduledCombatTick;
    mob_tick: scheduled_mob_tick, ScheduledMobTick;
    plant_growth_tick: scheduled_plant_growth, ScheduledPlantGrowth;
    combat_cleanup_tick: scheduled_combat_cleanup, ScheduledCombatCleanup;
    rain_tick: scheduled_rain, ScheduledRain;
    idle_gains_tick: scheduled_idle_gains, ScheduledIdleGains;
    eco_maintenance_tick: scheduled_eco_maintenance, ScheduledEcoMaintenance;
}

pub const RESPAWN_MIN_SECS: u64 = 10 * 60;
pub const RESPAWN_MAX_SECS: u64 = 60 * 60;
pub const STARTING_GOLD: u64 = 100;

pub const MAX_OBJECTS_PER_HEX: u8 = 6;
pub use idlecore_core::world_object::{OBJ_CRAFT_BENCH, OBJ_GRASS, OBJ_LOG, OBJ_ROCK, OBJ_TREE};
pub use idlecore_core::crafting::{SEED as ITEM_SEED, WOOD as ITEM_WOOD, WORKBENCH as ITEM_WORKBENCH};
pub const GRASS_PER_TUFT: u64 = 2;
pub const WOOD_PER_TREE: u64 = 3;
pub const TREE_GROWTH_SECS: u64 = 600;
pub const GRASS_GROWTH_SECS: u64 = 75;
pub const CRAFT_XP: u64 = 3;
pub const GATHER_XP: u64 = 2;
pub const HARVEST_TREE_XP: u64 = 5;

pub use idlecore_core::crafting::{BONE as ITEM_BONE, METAL_PART as ITEM_METAL_PART};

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

#[cfg(test)]
mod tests;
