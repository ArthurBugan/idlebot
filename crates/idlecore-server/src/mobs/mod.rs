use spacetimedb::{ReducerContext, Table};
use std::collections::{HashMap, HashSet};
use idlecore_core::defense_config as cfg;
use idlecore_core::grid::TileCoord;

use crate::capital::destroy_capital;
use crate::combat::{kill_or_wound};
use crate::types::{
    capital, combat_event, defense_structure, tile_center, hex_coords_of, tile_distance,
    tile_id_of, hex_tile, mob, now_secs, raid_wave, territory, Capital, DefenseStructure, Mob,
    RaidWave, CE_BOMB, CE_CAPITAL_HIT, CE_MELEE, CE_SHOT, CE_SPLASH, CE_STRUCT_FELL, CE_TRAP,
};

const MOB_TICK_AUDIT: &str = "mob_tick";
const RAID_TICK_AUDIT: &str = "raid_tick";

mod raid;
mod events;
mod targeting;
mod tick;
pub use raid::*;
pub(crate) use events::*;
pub use targeting::*;
pub use tick::*;

#[cfg(test)]
mod tests;
