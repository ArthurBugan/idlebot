use spacetimedb::{ReducerContext, Table};
use crate::economy::{add_xp, find_player};
use crate::types::{
    object_removed, player, player_item, world_object, GATHER_XP, GRASS_GROWTH_SECS, GRASS_PER_TUFT, HARVEST_TREE_XP, ITEM_SEED, ITEM_WOOD, ITEM_WORKBENCH, MAX_OBJECTS_PER_HEX, OBJ_GRASS,
    OBJ_LOG,
    OBJ_ROCK, OBJ_TREE, TREE_GROWTH_SECS, WOOD_PER_TREE,
};
use crate::world::ensure_hex;
use idlecore_core::terrain::TerrainType;

mod spawn;
mod items;
mod gather;
mod planting;
pub use spawn::*;
pub use items::*;
pub use gather::*;
pub use planting::*;

use crate::types::WorldObject as WorldObjectRow;

#[cfg(test)]
mod tests;
