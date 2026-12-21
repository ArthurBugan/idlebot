use crate::grid::TileCoord;
use crate::terrain::TerrainType;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

mod chunks;
mod path;
pub use chunks::*;
pub use path::*;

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
    pub coord: TileCoord,
    pub x: i32,
    pub y: i32,
    pub elevation: f32,
    pub terrain: TerrainType,
    pub water: WaterClass,
    pub moisture: f32,
    pub temperature: f32,
    pub biome_id: u16,
    pub flags: u8,
    pub seed: u64,
}

impl WorldCell {
    pub fn id_of(q: i32, r: i32) -> u64 {
        let q_u32 = q as u32;
        let r_u32 = r as u32;
        (q_u32 as u64) << 32 | (r_u32 as u64)
    }

    pub fn world_pos(&self, hex_radius: f32) -> (f32, f32) {
        self.coord.to_pixel(hex_radius)
    }

    pub const FLAG_RESOURCE: u8 = 0b0001;
    pub const FLAG_ROAD: u8 = 0b0010;
    pub const FLAG_SETTLEMENT: u8 = 0b0100;

    pub fn has_resource(self) -> bool {
        self.flags & Self::FLAG_RESOURCE != 0
    }
    pub fn has_road(self) -> bool {
        self.flags & Self::FLAG_ROAD != 0
    }
    pub fn has_settlement(self) -> bool {
        self.flags & Self::FLAG_SETTLEMENT != 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WorldGenConfig {
    pub seed: u64,
    pub world_radius: i32,
    pub flat: bool,
}

impl Default for WorldGenConfig {
    fn default() -> Self {
        Self {
            seed: 42,
            world_radius: 1000,
            flat: false,
        }
    }
}

impl WorldGenConfig {
    pub const HEX_SIZE: f32 = 10.0;

    pub const TILE_SIZE: f32 = 17.320508075688772;

    pub const CHUNK_SIZE: i32 = 32;

    pub fn generate_cell(&self, q: i32, r: i32) -> WorldCell {
        let coord = TileCoord::new(q, r);
        let seed = self.local_seed(q, r);

        if let Some(biome) = crate::earth::biome_at_tile(q, r) {
            return self.earth_cell(coord, q, r, biome, seed);
        }

        let elevation = if self.flat { 0.5 } else { self.elevation(q, r) };

        let latitude = self.latitude(q, r);
        let temperature = self.temperature(elevation, latitude);
        let moisture = self.moisture(q, r, latitude);

        let (terrain, water, biome_id) = self.terrain_and_biome(elevation, latitude, temperature, moisture, q, r);

        let flags = self.flags(terrain, elevation, moisture);

        WorldCell {
            coord,
            x: q,
            y: r,
            elevation,
            terrain,
            water,
            moisture,
            temperature,
            biome_id,
            flags,
            seed,
        }
    }

    fn earth_cell(&self, coord: TileCoord, q: i32, r: i32, biome: crate::earth::Biome, seed: u64) -> WorldCell {
        let terrain = biome.terrain();
        let water = biome.water_class();
        let elevation = biome.elevation();
        let moisture = biome.moisture();
        let temperature = crate::earth::temperature_at_lat(crate::earth::tile_lonlat(q, r).1);
        WorldCell {
            coord,
            x: q,
            y: r,
            elevation,
            terrain,
            water,
            moisture,
            temperature,
            biome_id: 100 + biome.index() as u16,
            flags: self.flags(terrain, elevation, moisture),
            seed,
        }
    }

    fn latitude(&self, _q: i32, r: i32) -> f64 {
        let radius = self.world_radius as f64;
        let lat_norm = r as f64 / radius;
        (lat_norm * 90.0).clamp(-90.0, 90.0)
    }

    fn noise2d(&self, seed: u64, x: f64, y: f64, octaves: u32, lacunarity: f64, gain: f64) -> f64 {
        let mut amp = 0.5;
        let mut freq = 1.0;
        let mut sum = 0.0;
        let mut max_amp = 0.0;

        for _ in 0..octaves {
            let nx = x * freq + seed as f64 * 12.9898;
            let ny = y * freq + seed as f64 * 78.233;
            let vx = (nx * 0.12345 + ny * 0.34567).sin() * 43758.5453123;
            let noise = (vx - vx.floor()) as f64;
            sum += noise * amp;
            max_amp += amp;
            amp *= gain;
            freq *= lacunarity;
        }

        sum / max_amp
    }

    fn elevation(&self, q: i32, r: i32) -> f32 {
        let radius = self.world_radius as f64;
        let nq = q as f64 / radius;
        let nr = r as f64 / radius;

        let large = self.noise2d(self.seed, nq * 0.5, nr * 0.5, 5, 2.0, 0.5);
        let med = self.noise2d(self.seed.wrapping_add(999), nq * 2.0, nr * 2.0, 3, 2.0, 0.5);
        let fine = self.noise2d(self.seed.wrapping_add(7777), nq * 8.0, nr * 8.0, 2, 2.0, 0.5);

        let combined = large * 0.6 + med * 0.3 + fine * 0.1;
        combined as f32
    }

    fn temperature(&self, elevation: f32, latitude: f64) -> f32 {
        let abs_lat = latitude.abs();
        let lat_temp = 1.0 - (abs_lat / 90.0) as f32;
        let elev_temp = 1.0 - elevation * 0.5;
        (lat_temp * 0.7 + elev_temp * 0.3).clamp(-1.0, 1.0)
    }

    fn moisture(&self, q: i32, r: i32, _latitude: f64) -> f32 {
        let radius = self.world_radius as f64;
        let nq = q as f64 / radius;
        let nr = r as f64 / (radius as f64 * 0.5);
        let base = self.noise2d(self.seed.wrapping_add(1337), nq * 3.0, nr * 3.0, 4, 2.0, 0.5);
        let coast_effect = 0.2;
        (base + coast_effect).clamp(0.0, 1.0) as f32
    }

    fn terrain_and_biome(
        &self,
        elevation: f32,
        latitude: f64,
        temperature: f32,
        moisture: f32,
        _q: i32,
        _r: i32,
    ) -> (TerrainType, WaterClass, u16) {
        let abs_lat = latitude.abs();

        if elevation < 0.35 {
            return (TerrainType::Water, WaterClass::Ocean, 0);
        }
        if elevation < 0.45 {
            return (TerrainType::Water, WaterClass::Coast, 1);
        }

        if elevation > 0.75 {
            return (TerrainType::Mountain, WaterClass::None, 2);
        }

        let temp_cat = temp_category(temperature, abs_lat);
        let moisture_cat = moisture_category(moisture);
        let biome_id = biome_from_climate(temp_cat, moisture_cat);
        let terrain = terrain_from_biome(biome_id);

        (terrain, WaterClass::None, biome_id)
    }

    fn flags(&self, terrain: TerrainType, elevation: f32, moisture: f32) -> u8 {
        let mut f = 0u8;
        if terrain == TerrainType::Mountain && elevation > 0.85 {
            f |= WorldCell::FLAG_RESOURCE;
        }
        if terrain == TerrainType::Desert && moisture < 0.1 {
            f |= WorldCell::FLAG_RESOURCE;
        }
        f
    }

    fn local_seed(&self, q: i32, r: i32) -> u64 {
        let h1 = (self.seed.wrapping_mul(0x9E3779B185EBCA87)).wrapping_add(q as u64);
        let h2 = h1 ^ (h1 >> 30);
        let h3 = h2.wrapping_mul(0xBF52E9D9);
        let h4 = h3 ^ (h3 >> 27);
        let h5 = h4.wrapping_mul(0x9E3779B97C4B3A1F);
        let h6 = h5.wrapping_add(r as u64);
        h6 ^ (h6 >> 31)
    }
}

fn temp_category(temp: f32, abs_lat: f64) -> u8 {
    if abs_lat > 66.0 {
        0
    } else if temp < -0.3 {
        0
    } else if temp < 0.1 {
        1
    } else if temp < 0.4 {
        2
    } else if temp < 0.7 {
        3
    } else {
        4
    }
}

fn moisture_category(moisture: f32) -> u8 {
    if moisture < 0.2 {
        0
    } else if moisture < 0.4 {
        1
    } else if moisture < 0.6 {
        2
    } else if moisture < 0.8 {
        3
    } else {
        4
    }
}

fn biome_from_climate(temp_cat: u8, moisture_cat: u8) -> u16 {
    const TABLE: [[u16; 5]; 5] = [
        [0, 0, 0, 0, 0],
        [0, 1, 0, 0, 0],
        [2, 2, 3, 3, 4],
        [5, 5, 6, 6, 7],
        [5, 8, 9, 9, 10],
    ];
    TABLE[temp_cat as usize][moisture_cat as usize]
}

fn terrain_from_biome(id: u16) -> TerrainType {
    match id {
        0 => TerrainType::Tundra,
        1 => TerrainType::Taiga,
        2 => TerrainType::Grassland,
        3 => TerrainType::Grass,
        4 => TerrainType::TropicalRainforest,
        5 => TerrainType::Desert,
        6 => TerrainType::Grassland,
        7 => TerrainType::Forest,
        8 => TerrainType::Desert,
        9 => TerrainType::TropicalRainforest,
        _ => TerrainType::Grass,
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct HierarchicalGen {
    pub config: WorldGenConfig,
}

impl HierarchicalGen {
    pub fn new(config: WorldGenConfig) -> Self {
        Self { config }
    }

    pub fn continental_mask(&self, q: i32, r: i32) -> f32 {
        let radius = self.config.world_radius as f64;
        let nq = q as f64 / radius;
        let nr = r as f64 / radius;
        self.config
            .noise2d(self.config.seed, nq * 0.25, nr * 0.25, 4, 2.0, 0.5) as f32
    }

    pub fn climate_band(&self, q: i32, r: i32) -> f32 {
        let radius = self.config.world_radius as f64;
        let lat_norm = (r as f64 / radius).clamp(-1.0, 1.0);
        let base = 1.0 - lat_norm.abs();
        let jitter = self
            .config
            .noise2d(self.config.seed.wrapping_add(31), q as f64 * 0.5, r as f64 * 0.5, 2, 2.0, 0.5);
        ((base * 0.8 + jitter * 0.2) as f32).clamp(0.0, 1.0)
    }

    pub fn generate(&self, q: i32, r: i32) -> WorldCell {
        let continent = self.continental_mask(q, r);
        let climate = self.climate_band(q, r);
        let mut cell = self.config.generate_cell(q, r);
        let water_threshold = 0.35;
        if continent < water_threshold {
            cell.water = WaterClass::Ocean;
            cell.terrain = TerrainType::Water;
            cell.elevation = (continent / water_threshold - 0.5) * 0.2;
        } else {
            let local = cell.elevation;
            cell.elevation = (local * 0.6 + (continent - water_threshold) / (1.0 - water_threshold) * 0.6)
                .clamp(0.0, 1.0);
            let temp = cell.temperature * 0.7 + (climate - 0.5) * 0.6;
            let (terrain, water, biome_id) = self.config.terrain_and_biome(
                cell.elevation,
                latitude_for(cell.y, self.config.world_radius),
                temp,
                cell.moisture,
                q,
                r,
            );
            cell.terrain = terrain;
            cell.water = water;
            cell.biome_id = biome_id;
        }
        cell
    }
}

fn latitude_for(r: i32, world_radius: i32) -> f64 {
    ((r as f64 / world_radius as f64).clamp(-1.0, 1.0)) * 90.0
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
