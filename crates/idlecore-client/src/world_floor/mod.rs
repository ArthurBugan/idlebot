use bevy::prelude::*;
use crate::time_ext::now_unix_secs;
use spacetimedb_sdk::Table;
use std::collections::HashMap;
use idlecore_core::grid::world_pos_to_tile;
use idlecore_core::slots::{slot_center, slot_tile, world_pos_to_slot, SLOT_SIZE};
use idlecore_core::terrain::TerrainType;
use idlecore_core::world_detail::{city_cell, floor_detail, CityCellKind};
use idlecore_core::world_gen::{WaterClass, WorldGenConfig, hex_to_chunk_coord};
use crate::player::PlayerTransform;
use crate::plugins::world::StreamingWorldResource;
use idlecore_core::world_object::{OBJ_ANVIL, OBJ_CAMPFIRE, OBJ_COOKING_POT, OBJ_CRAFT_BENCH, OBJ_FURNACE, OBJ_GRASS, OBJ_LOG, OBJ_ROCK, OBJ_TREE};

pub mod atlas;
mod action_box;
mod props;
mod scenery;
mod deco;
mod dig_spots;
mod floor;
mod objects;
mod water;
mod shore;
mod rivers;
mod city;
mod plants;
pub use action_box::*;
pub use props::*;
pub use scenery::*;
pub use deco::*;
pub use dig_spots::*;
pub use floor::*;
pub use objects::*;
pub use water::*;
pub use shore::*;
pub use rivers::*;
pub use city::*;
pub use plants::*;

pub fn floor_depth(y: f32) -> f32 {
    -y * 0.25
}

pub const FLOOR_TILE_Z: f32 = -40_000.0;

pub fn floor_tile_z(image: &Handle<Image>) -> f32 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    image.id().hash(&mut h);
    FLOOR_TILE_Z + (h.finish() % 4096) as f32 * 0.05
}

pub fn prop_depth(y: f32) -> f32 {
    130_000.0 - y
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_gear_sprite_is_in_the_atlas() {
        use idlecore_core::player_combat::{ARMOR_PIECES, WEA_KINDS, WEA_MATERIALS};
        let mut bad = Vec::new();
        for m in 0..WEA_MATERIALS.len() {
            let keys = (0..WEA_KINDS.len()).map(|k| format!("wae_{m}_{k}")).chain((0..ARMOR_PIECES.len()).map(|p| format!("wae_armor_{m}_{p}")));
            bad.extend(keys.filter(|k| crate::art::find(k).is_none()));
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
