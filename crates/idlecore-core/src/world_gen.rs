use crate::grid::TileCoord;
use crate::terrain::TerrainType;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

mod chunks;
pub use chunks::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum WaterClass {
    #[default]
    None,
    Ocean,
    Sea,
    Lake,
    River,
    Wetland,
    Coast,
}

impl WaterClass {
    pub fn is_water(self) -> bool {
        matches!(
            self,
            WaterClass::Ocean | WaterClass::Sea | WaterClass::Lake | WaterClass::River
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WorldCell {
    pub x: i32,
    pub y: i32,
    pub terrain: TerrainType,
    pub water: WaterClass,
}

impl WorldCell {
    pub fn id_of(q: i32, r: i32) -> u64 {
        crate::grid::TileCoord::new(q, r).to_id()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct WorldGenConfig;

impl WorldGenConfig {
    pub const TILE_SIZE: f32 = 17.320508075688772;

    pub const CHUNK_SIZE: i32 = 32;

    pub fn generate_cell(&self, q: i32, r: i32) -> WorldCell {
        let (terrain, water) = crate::earth::biome_at_tile(q, r)
            .map_or((TerrainType::Tundra, WaterClass::None), |b| (b.terrain(), b.water_class()));
        WorldCell { x: q, y: r, terrain, water }
    }
}

pub fn hex_to_chunk_coord(q: i32, r: i32, chunk_size: i32) -> (i32, i32) {
    let cq = if q >= 0 { q / chunk_size } else { (q - chunk_size + 1) / chunk_size };
    let cr = if r >= 0 { r / chunk_size } else { (r - chunk_size + 1) / chunk_size };
    (cq, cr)
}

pub fn chunk_hexes(cq: i32, cr: i32, chunk_size: i32) -> Vec<TileCoord> {
    let mut result = Vec::new();
    let start_q = cq * chunk_size;
    let start_r = cr * chunk_size;
    for dq in 0..chunk_size {
        for dr in 0..chunk_size {
            let q = start_q + dq;
            let r = start_r + dr;
            let s = -q - r;
            if q.unsigned_abs() <= i32::MAX as u32
                && r.unsigned_abs() <= i32::MAX as u32
                && s.unsigned_abs() <= i32::MAX as u32
            {
                result.push(TileCoord::new(q, r));
            }
        }
    }
    result
}

#[cfg(test)]
mod tests;
