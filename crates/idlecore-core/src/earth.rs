use crate::grid::{global_to_local, local_to_global, TILE_SIZE};
use crate::terrain::TerrainType;
use crate::world_gen::WaterClass;
use std::sync::OnceLock;

pub const METERS_PER_PIXEL: f64 = 0.3;
pub const PIXELS_PER_SLOT: f64 = 16.0;
pub const METERS_PER_UNIT: f64 =
    METERS_PER_PIXEL * PIXELS_PER_SLOT / crate::slots::SLOT_SIZE as f64;

const EQUATOR_HALF_M: f64 = 20_037_508.342_789_244;
const MERIDIAN_HALF_M: f64 = 10_001_965.729;

pub const EARTH_HALF_W_UNITS: f64 = EQUATOR_HALF_M / METERS_PER_UNIT;
pub const EARTH_HALF_H_UNITS: f64 = MERIDIAN_HALF_M / METERS_PER_UNIT;

static BIOME_RLE_Z: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/earth_biomes.rle.z"));
static CITIES_JSON_Z: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/earth_cities.json.z"));

fn inflate(z: &[u8]) -> Vec<u8> {
    miniz_oxide::inflate::decompress_to_vec_zlib(z).unwrap_or_default()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Biome {
    Water = 0,
    PolarIce = 1,
    Tundra = 2,
    Taiga = 3,
    Forest = 4,
    Rainforest = 5,
    Grassland = 6,
    Desert = 7,
    Mountain = 8,
    Grass = 9,
    City = 10,
    Lake = 11,
}

impl Biome {
    pub fn from_index(i: u8) -> Option<Self> {
        Some(match i {
            0 => Self::Water,
            1 => Self::PolarIce,
            2 => Self::Tundra,
            3 => Self::Taiga,
            4 => Self::Forest,
            5 => Self::Rainforest,
            6 => Self::Grassland,
            7 => Self::Desert,
            8 => Self::Mountain,
            9 => Self::Grass,
            10 => Self::City,
            11 => Self::Lake,
            _ => return None,
        })
    }

    pub fn index(self) -> u8 {
        self as u8
    }

    pub fn terrain(self) -> TerrainType {
        match self {
            Self::Water | Self::Lake => TerrainType::Water,
            Self::PolarIce | Self::Tundra => TerrainType::Tundra,
            Self::Taiga => TerrainType::Taiga,
            Self::Forest => TerrainType::Forest,
            Self::Rainforest => TerrainType::TropicalRainforest,
            Self::Grassland => TerrainType::Grassland,
            Self::Desert => TerrainType::Desert,
            Self::Mountain => TerrainType::Mountain,
            Self::Grass => TerrainType::Grass,
            Self::City => TerrainType::City,
        }
    }

    pub fn water_class(self) -> WaterClass {
        match self {
            Self::Water => WaterClass::Ocean,
            Self::Lake => WaterClass::Lake,
            _ => WaterClass::None,
        }
    }

    pub fn is_land(self) -> bool {
        !matches!(self, Self::Water | Self::Lake)
    }

    pub fn map_color(self) -> [u8; 3] {
        match self {
            Self::Water => [38, 84, 150],
            Self::Lake => [64, 128, 196],
            Self::PolarIce => [236, 242, 247],
            Self::Tundra => [168, 168, 140],
            Self::Taiga => [44, 92, 70],
            Self::Forest => [58, 128, 52],
            Self::Rainforest => [26, 94, 36],
            Self::Grassland => [186, 176, 104],
            Self::Desert => [226, 198, 132],
            Self::Mountain => [124, 112, 102],
            Self::Grass => [112, 176, 72],
            Self::City => [150, 146, 140],
        }
    }

    pub fn elevation(self) -> f32 {
        match self {
            Self::Water => 0.15,
            Self::Lake => 0.2,
            Self::PolarIce => 0.35,
            Self::Tundra => 0.3,
            Self::Taiga => 0.45,
            Self::Forest => 0.45,
            Self::Rainforest => 0.35,
            Self::Grassland => 0.35,
            Self::Desert => 0.25,
            Self::Mountain => 0.85,
            Self::Grass => 0.4,
            Self::City => 0.4,
        }
    }

    pub fn moisture(self) -> f32 {
        match self {
            Self::Water | Self::Lake => 1.0,
            Self::PolarIce => 0.15,
            Self::Tundra => 0.25,
            Self::Taiga => 0.6,
            Self::Forest => 0.75,
            Self::Rainforest => 0.95,
            Self::Grassland => 0.4,
            Self::Desert => 0.05,
            Self::Mountain => 0.35,
            Self::Grass => 0.6,
            Self::City => 0.5,
        }
    }
}

pub fn global_to_lonlat(gx: f64, gy: f64) -> (f64, f64) {
    (gx / EARTH_HALF_W_UNITS * 180.0, gy / EARTH_HALF_H_UNITS * 90.0)
}

pub fn lonlat_to_global(lon: f64, lat: f64) -> (f64, f64) {
    (lon / 180.0 * EARTH_HALF_W_UNITS, lat / 90.0 * EARTH_HALF_H_UNITS)
}

pub fn world_to_lonlat(x: f32, y: f32) -> (f64, f64) {
    let (gx, gy) = local_to_global(x, y);
    global_to_lonlat(gx, gy)
}

pub fn lonlat_to_world(lon: f64, lat: f64) -> (f32, f32) {
    let (gx, gy) = lonlat_to_global(lon, lat);
    global_to_local(gx, gy)
}

pub fn lonlat_to_tile(lon: f64, lat: f64) -> (i32, i32) {
    let (gx, gy) = lonlat_to_global(lon, lat);
    let size = TILE_SIZE as f64;
    ((gx / size).floor() as i32, (gy / size).floor() as i32)
}

pub fn tile_lonlat(q: i32, r: i32) -> (f64, f64) {
    let size = TILE_SIZE as f64;
    global_to_lonlat((q as f64 + 0.5) * size, (r as f64 + 0.5) * size)
}

pub fn world_tile_extent() -> (i32, i32) {
    let size = TILE_SIZE as f64;
    (
        (EARTH_HALF_W_UNITS / size).floor() as i32,
        (EARTH_HALF_H_UNITS / size).floor() as i32,
    )
}

pub const SPAWN_LON: f64 = -90.0;
pub const SPAWN_LAT: f64 = 45.5;

pub fn spawn_tile() -> (i32, i32) {
    lonlat_to_tile(SPAWN_LON, SPAWN_LAT)
}

pub fn is_land_at(x: f32, y: f32) -> bool {
    biome_at(x, y).is_some_and(Biome::is_land)
}

pub fn is_land_tile(q: i32, r: i32) -> bool {
    biome_at_tile(q, r).map_or_else(|| crate::depths::inside_tile(q, r), |b| b.is_land() || crate::bridges::at_tile(q, r).is_some())
}

pub fn nearest_land_tile(q: i32, r: i32, max_rings: u32) -> Option<(i32, i32)> {
    for ring in 0..=max_rings {
        for dx in -(ring as i32)..=(ring as i32) {
            for dy in [-(ring as i32), ring as i32] {
                for (cq, cr) in [(q + dx, r + dy), (q + dy, r + dx)] {
                    if is_land_tile(cq, cr) {
                        return Some((cq, cr));
                    }
                }
            }
        }
    }
    None
}

pub fn resolve_spawn_tile() -> (i32, i32) {
    let (sq, sr) = spawn_tile();
    if is_land_tile(sq, sr) {
        return (sq, sr);
    }
    nearest_land_tile(sq, sr, 1024).unwrap_or((sq, sr))
}

pub fn is_land_global(gx: f64, gy: f64) -> bool {
    let (q, r) = crate::grid::global_to_tile(gx, gy);
    is_land_tile(q, r)
}

pub fn is_spawnable_tile(q: i32, r: i32) -> bool {
    matches!(biome_at_tile(q, r), Some(b) if b.is_land() && b != Biome::PolarIce)
}

pub fn random_land_tile(mut next_u64: impl FnMut() -> u64, attempts: u32) -> (i32, i32) {
    let mut unit = || (next_u64() >> 11) as f64 / (1u64 << 53) as f64;
    for _ in 0..attempts {
        let lon = unit() * 360.0 - 180.0;
        let lat = (unit() * 2.0 - 1.0).asin().to_degrees();
        let (q, r) = lonlat_to_tile(lon, lat);
        if is_spawnable_tile(q, r) {
            return (q, r);
        }
    }
    resolve_spawn_tile()
}

pub fn in_world_bounds(x: f32, y: f32) -> bool {
    let (gx, gy) = local_to_global(x, y);
    gx.abs() <= EARTH_HALF_W_UNITS && gy.abs() <= EARTH_HALF_H_UNITS
}

struct BiomeRaster {
    w: u32,
    h: u32,
    row_start: &'static [u8],
    runs: &'static [u8],
}

impl BiomeRaster {
    fn parse(bytes: &'static [u8]) -> Option<Self> {
        if bytes.len() < 12 || &bytes[0..4] != b"EBR1" {
            return None;
        }
        let w = u32::from_le_bytes(bytes[4..8].try_into().ok()?);
        let h = u32::from_le_bytes(bytes[8..12].try_into().ok()?);
        let table_end = 12 + (h as usize + 1) * 4;
        let row_start = bytes.get(12..table_end)?;
        let runs = &bytes[table_end..];
        let raster = Self { w, h, row_start, runs };
        (raster.row(h) as usize * 3 == runs.len()).then_some(raster)
    }

    fn row(&self, y: u32) -> u32 {
        let i = y as usize * 4;
        u32::from_le_bytes(self.row_start[i..i + 4].try_into().unwrap())
    }

    fn class_at(&self, x: u32, y: u32) -> u8 {
        let (a, b) = (self.row(y) as usize, self.row(y + 1) as usize);
        let run_x = |i: usize| u16::from_le_bytes([self.runs[i * 3], self.runs[i * 3 + 1]]) as u32;
        let (mut lo, mut hi) = (a, b);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if run_x(mid) <= x {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        self.runs[lo * 3 + 2]
    }
}

fn raster() -> Option<&'static BiomeRaster> {
    static RASTER: OnceLock<Option<BiomeRaster>> = OnceLock::new();
    RASTER.get_or_init(|| BiomeRaster::parse(Box::leak(inflate(BIOME_RLE_Z).into_boxed_slice()))).as_ref()
}

fn raster_biome(u: f64, v: f64) -> Biome {
    let Some(r) = raster() else { return Biome::Water };
    let x = (u.floor() as i64).rem_euclid(r.w as i64) as u32;
    let y = (v.floor() as i64).clamp(0, r.h as i64 - 1) as u32;
    Biome::from_index(r.class_at(x, y)).unwrap_or(Biome::Water)
}

fn lattice(x: i64, y: i64, seed: u64) -> f64 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ seed.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    (h >> 11) as f64 / (1u64 << 53) as f64
}

fn value_noise(x: f64, y: f64, seed: u64) -> f64 {
    let (xf, yf) = (x.floor(), y.floor());
    let (xi, yi) = (xf as i64, yf as i64);
    let (fx, fy) = (x - xf, y - yf);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let a = lattice(xi, yi, seed);
    let b = lattice(xi + 1, yi, seed);
    let c = lattice(xi, yi + 1, seed);
    let d = lattice(xi + 1, yi + 1, seed);
    let top = a + (b - a) * sx;
    let bottom = c + (d - c) * sx;
    top + (bottom - top) * sy
}

fn raster_cell_m() -> f64 {
    raster().map_or(f64::MAX, |r| 2.0 * MERIDIAN_HALF_M / r.h as f64)
}

pub fn biome_at_lonlat_detail(lon: f64, lat: f64, detail_m: f64) -> Option<Biome> {
    if !(-180.0..=180.0).contains(&lon) || !(-90.0..=90.0).contains(&lat) {
        return None;
    }
    let r = raster()?;
    let mut u = (lon + 180.0) / 360.0 * r.w as f64;
    let mut v = (90.0 - lat) / 180.0 * r.h as f64;
    let cell_m = raster_cell_m();
    let mx = u * cell_m;
    let my = v * cell_m;
    const WARPS: [(f64, f64, u64); 3] = [(3.0, 0.9, 11), (0.6, 0.25, 23), (0.1, 0.05, 37)];
    for (wavelength, amplitude, seed) in WARPS {
        if wavelength * cell_m < detail_m * 2.0 {
            break;
        }
        let (nu, nv) = (u / wavelength, v / wavelength);
        u += (value_noise(nu, nv, seed) - 0.5) * 2.0 * amplitude;
        v += (value_noise(nu + 71.3, nv - 19.7, seed + 1) - 0.5) * 2.0 * amplitude;
    }
    let biome = raster_biome(u, v);

    const CLEARING_M: f64 = 300.0;
    const POND_M: f64 = 120.0;
    if CLEARING_M >= detail_m * 2.0
        && matches!(biome, Biome::Forest | Biome::Taiga | Biome::Rainforest)
        && value_noise(mx / CLEARING_M, my / CLEARING_M, 53) > 0.82
    {
        return Some(if biome == Biome::Taiga { Biome::Grassland } else { Biome::Grass });
    }
    if POND_M >= detail_m * 2.0
        && matches!(biome, Biome::Forest | Biome::Grass | Biome::Grassland | Biome::Taiga)
        && value_noise(mx / POND_M, my / POND_M, 67) > 0.93
    {
        return Some(Biome::Lake);
    }
    Some(biome)
}

pub fn regional_biome_at_lonlat(lon: f64, lat: f64) -> Option<Biome> {
    biome_at_lonlat_detail(lon, lat, 50_000.0)
}

pub fn regional_terrain_at_lonlat(lon: f64, lat: f64) -> Option<TerrainType> {
    regional_biome_at_lonlat(lon, lat).map(Biome::terrain)
}

pub fn biome_at_lonlat(lon: f64, lat: f64) -> Option<Biome> {
    biome_at_lonlat_detail(lon, lat, 0.0)
}

pub fn biome_at_tile(q: i32, r: i32) -> Option<Biome> {
    let (lon, lat) = tile_lonlat(q, r);
    biome_at_lonlat(lon, lat)
}

pub fn biome_at(x: f32, y: f32) -> Option<Biome> {
    let (lon, lat) = world_to_lonlat(x, y);
    biome_at_lonlat(lon, lat)
}

pub fn terrain_at(x: f32, y: f32) -> Option<TerrainType> {
    biome_at(x, y).map(Biome::terrain)
}

pub fn terrain_at_tile(q: i32, r: i32) -> Option<TerrainType> {
    biome_at_tile(q, r).map(Biome::terrain)
}

pub fn temperature_at_lat(lat: f64) -> f32 {
    let t = (90.0 - lat.abs()) / 90.0 * 1.6 - 0.3;
    t.clamp(-1.0, 1.0) as f32
}

pub fn temperature_at(x: f32, y: f32) -> f32 {
    temperature_at_lat(world_to_lonlat(x, y).1)
}

pub fn terrain_name(t: TerrainType) -> &'static str {
    match t {
        TerrainType::Grass => "Grass",
        TerrainType::Forest => "Forest",
        TerrainType::Water => "Water",
        TerrainType::City => "City",
        TerrainType::Desert => "Desert",
        TerrainType::Polluted => "Polluted",
        TerrainType::Tundra => "Tundra",
        TerrainType::Taiga => "Taiga",
        TerrainType::Grassland => "Grassland",
        TerrainType::TropicalRainforest => "TropicalRainforest",
        TerrainType::Mountain => "Mountain",
    }
}

pub fn eco_rating_for(t: TerrainType) -> i32 {
    match t {
        TerrainType::Grass => 50,
        TerrainType::Grassland => 45,
        TerrainType::Forest => 55,
        TerrainType::Taiga => 45,
        TerrainType::TropicalRainforest => 65,
        TerrainType::Tundra => 20,
        TerrainType::Desert => 12,
        TerrainType::Mountain => 25,
        TerrainType::City => 10,
        TerrainType::Water => 30,
        TerrainType::Polluted => 5,
    }
}

pub fn materials_for(t: TerrainType) -> &'static [(&'static str, u32)] {
    match t {
        TerrainType::Grass => &[("Wheat", 3), ("Fiber", 2)],
        TerrainType::Forest => &[("Wood", 3), ("Resin", 1)],
        TerrainType::Taiga => &[("Timber", 2), ("Fur", 2)],
        TerrainType::TropicalRainforest => &[("Exotic Fruit", 2), ("Medicinal Herbs", 2)],
        TerrainType::Grassland => &[("Wheat", 2), ("Hides", 1)],
        TerrainType::Desert => &[("Sandstone", 2), ("Rare Minerals", 1)],
        TerrainType::Mountain => &[("Ore", 2), ("Stone", 3)],
        TerrainType::Tundra => &[("Stone", 2), ("Arctic Moss", 1)],
        TerrainType::City => &[("Scrap", 3), ("Components", 2)],
        TerrainType::Polluted => &[("Toxic Waste", 2), ("Scrap", 2)],
        TerrainType::Water => &[("Fish", 3), ("Algae", 1)],
    }
}

pub fn materials_for_name(terrain: &str) -> &'static [(&'static str, u32)] {
    let all = [
        (TerrainType::Grass, materials_for(TerrainType::Grass)),
        (TerrainType::Forest, materials_for(TerrainType::Forest)),
        (TerrainType::Taiga, materials_for(TerrainType::Taiga)),
        (
            TerrainType::TropicalRainforest,
            materials_for(TerrainType::TropicalRainforest),
        ),
        (TerrainType::Grassland, materials_for(TerrainType::Grassland)),
        (TerrainType::Desert, materials_for(TerrainType::Desert)),
        (TerrainType::Mountain, materials_for(TerrainType::Mountain)),
        (TerrainType::Tundra, materials_for(TerrainType::Tundra)),
        (TerrainType::City, materials_for(TerrainType::City)),
        (TerrainType::Polluted, materials_for(TerrainType::Polluted)),
        (TerrainType::Water, materials_for(TerrainType::Water)),
    ];
    all.iter()
        .find(|(t, _)| terrain_name(*t) == terrain)
        .map(|(_, m)| *m)
        .unwrap_or(&[])
}

#[derive(Debug, Clone)]
pub struct EarthCity {
    pub name: String,
    pub population: u32,
    pub lon: f64,
    pub lat: f64,
}

fn parse_cities() -> Vec<EarthCity> {
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&inflate(CITIES_JSON_Z)) else {
        return Vec::new();
    };
    v.as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|c| {
                    Some(EarthCity {
                        name: c["n"].as_str()?.to_string(),
                        population: c["p"].as_u64()? as u32,
                        lon: c["lon"].as_f64()?,
                        lat: c["lat"].as_f64()?,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn cities() -> &'static [EarthCity] {
    static CITIES: OnceLock<Vec<EarthCity>> = OnceLock::new();
    CITIES.get_or_init(parse_cities)
}

fn lonlat_distance_km(lon1: f64, lat1: f64, lon2: f64, lat2: f64) -> f64 {
    let dlon = (lon2 - lon1).to_radians();
    let dlat = (lat2 - lat1).to_radians();
    let mean_lat = ((lat1 + lat2) * 0.5).to_radians();
    let dx = dlon * 111.320 * mean_lat.cos();
    let dy = dlat * 110.574;
    (dx * dx + dy * dy).sqrt()
}

pub fn nearest_city(x: f32, y: f32) -> Option<(&'static EarthCity, f64)> {
    if !in_world_bounds(x, y) {
        return None;
    }
    let (lon, lat) = world_to_lonlat(x, y);
    cities()
        .iter()
        .map(|c| (c, lonlat_distance_km(lon, lat, c.lon, c.lat)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sahara_is_desert() {
        assert_eq!(regional_terrain_at_lonlat(13.0, 23.0), Some(TerrainType::Desert));
    }

    #[test]
    fn amazon_is_rainforest() {
        assert_eq!(
            regional_terrain_at_lonlat(-62.0, -3.0),
            Some(TerrainType::TropicalRainforest)
        );
    }

    #[test]
    fn siberia_is_taiga() {
        assert_eq!(regional_terrain_at_lonlat(100.0, 62.0), Some(TerrainType::Taiga));
    }

    #[test]
    fn pacific_is_water() {
        let (x, y) = lonlat_to_world(-140.0, 0.0);
        assert_eq!(terrain_at(x, y), Some(TerrainType::Water));
        assert_eq!(biome_at(x, y), Some(Biome::Water));
    }

    #[test]
    fn ice_sheets_are_tundra() {
        for (lon, lat) in [(-42.0, 72.0), (20.0, -75.0)] {
            let (x, y) = lonlat_to_world(lon, lat);
            assert_eq!(
                terrain_at(x, y),
                Some(TerrainType::Tundra),
                "ice at {lon},{lat}"
            );
        }
    }

    #[test]
    fn big_cities_are_city_terrain() {
        for (lon, lat) in [(2.35, 48.85), (-99.13, 19.43), (31.24, 30.04)] {
            let (x, y) = lonlat_to_world(lon, lat);
            assert_eq!(
                terrain_at(x, y),
                Some(TerrainType::City),
                "city at {lon},{lat}"
            );
        }
    }

    #[test]
    fn outside_map_is_none() {
        assert_eq!(biome_at(EARTH_HALF_W_UNITS as f32 * 2.0, 0.0), None);
        assert_eq!(biome_at(0.0, EARTH_HALF_H_UNITS as f32 * 2.0), None);
    }

    #[test]
    fn mapping_round_trips() {
        for &(lon, lat) in &[(0.0, 0.0), (179.9, 89.9), (-120.5, -33.2), (42.0, 12.0)] {
            let (x, y) = lonlat_to_world(lon, lat);
            let (lo, la) = world_to_lonlat(x, y);
            assert!((lo - lon).abs() < 0.01 && (la - lat).abs() < 0.01);
        }
    }

    #[test]
    fn every_terrain_has_materials_and_names_agree() {
        let terrains = [
            TerrainType::Grass,
            TerrainType::Forest,
            TerrainType::Water,
            TerrainType::City,
            TerrainType::Desert,
            TerrainType::Polluted,
            TerrainType::Tundra,
            TerrainType::Taiga,
            TerrainType::Grassland,
            TerrainType::TropicalRainforest,
            TerrainType::Mountain,
        ];
        for t in terrains {
            assert!(!materials_for(t).is_empty(), "{t:?} has no materials");
            assert!(!materials_for_name(terrain_name(t)).is_empty());
            assert!(eco_rating_for(t) > 0);
        }
    }

    #[test]
    fn cities_embedded_and_nearest_works() {
        let all = cities();
        assert!(all.len() > 3000, "expected thousands of cities");
        assert!(all.iter().any(|c| c.name == "Tokyo"));
        let (x, y) = lonlat_to_world(2.35, 48.85);
        let (city, dist) = nearest_city(x, y).expect("in bounds");
        assert_eq!(city.name, "Paris", "got {city:?}");
        assert!(dist < 100.0, "Paris within ~100 km, got {dist}");
    }

    #[test]
    fn temperature_hot_at_equator_cold_at_poles() {
        let (ex, ey) = lonlat_to_world(0.0, 0.0);
        let (px, py) = lonlat_to_world(0.0, 88.0);
        assert!(temperature_at(ex, ey) > temperature_at(px, py));
        assert!(temperature_at(px, py) < 0.0);
    }

    #[test]
    fn spawn_is_plantable_land() {
        let (sq, sr) = spawn_tile();
        let (wx, wy) = crate::grid::WorldGrid::tile_center(
            sq,
            sr,
            crate::world_gen::WorldGenConfig::TILE_SIZE,
        );
        assert!(matches!(
            terrain_at(wx, wy),
            Some(TerrainType::Forest) | Some(TerrainType::Grass)
        ));
    }

    #[test]
    fn resolve_spawn_tile_is_land() {
        let (sq, sr) = resolve_spawn_tile();
        let (wx, wy) = crate::grid::WorldGrid::tile_center(
            sq,
            sr,
            crate::world_gen::WorldGenConfig::TILE_SIZE,
        );
        assert!(is_land_at(wx, wy));
    }

    #[test]
    fn spiral_from_open_water_reaches_the_coast() {
        let (gq, gr) = lonlat_to_tile(3.4, 6.36);
        assert!(!is_land_tile(gq, gr), "start should be sea");
        let (lq, lr) = nearest_land_tile(gq, gr, 400).expect("coast reachable");
        assert_ne!((gq, gr), (lq, lr));
        assert!(is_land_tile(lq, lr), "found tile must be land");
    }

    #[test]
    fn scale_is_thirty_centimeters_per_art_pixel() {
        let slot_m = crate::slots::SLOT_SIZE as f64 * METERS_PER_UNIT;
        assert!((slot_m - 4.8).abs() < 1e-9, "slot = {slot_m} m");
        let equator_km = 2.0 * EARTH_HALF_W_UNITS * METERS_PER_UNIT / 1000.0;
        assert!((equator_km - 40_075.0).abs() < 1.0, "equator = {equator_km} km");
    }

    #[test]
    fn north_is_positive_y() {
        let (_, north) = lonlat_to_tile(0.0, 60.0);
        let (_, south) = lonlat_to_tile(0.0, -60.0);
        assert!(north > 0 && south < 0);
    }

    #[test]
    fn rle_raster_parses_and_tiles_agree_with_positions() {
        assert!(raster().is_some(), "embedded raster must parse");
        let (q, r) = spawn_tile();
        let (x, y) = crate::grid::WorldGrid::tile_center(q, r, TILE_SIZE);
        assert_eq!(biome_at(x, y), biome_at_tile(q, r));
    }

    #[test]
    fn detail_noise_varies_terrain_at_walking_scale() {
        let (q0, r0) = lonlat_to_tile(-90.0, 45.5);
        let kinds: std::collections::HashSet<_> =
            (0..100).flat_map(|i| (0..100).map(move |j| (i, j)))
                .filter_map(|(i, j)| biome_at_tile(q0 + i, r0 + j))
                .collect();
        assert!(kinds.len() >= 2, "only {kinds:?}");
    }

    #[test]
    fn random_spawns_land_anywhere() {
        let mut state = 0x1234_5678_9abc_def0u64;
        let mut rng = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut lons = Vec::new();
        for _ in 0..40 {
            let (q, r) = random_land_tile(&mut rng, 64);
            assert!(is_spawnable_tile(q, r));
            lons.push(tile_lonlat(q, r).0);
        }
        let (min, max) = lons.iter().fold((f64::MAX, f64::MIN), |(a, b), &v| (a.min(v), b.max(v)));
        assert!(max - min > 90.0, "lon spread {min}..{max}");
    }

    #[test]
    fn global_tile_helpers_round_trip() {
        for (q, r) in [(0, 0), (-521_811, 263_358), (1_000_000, -500_000)] {
            let (x, y) = crate::grid::tile_center_global(q, r);
            assert_eq!(crate::grid::global_to_tile(x, y), (q, r));
        }
    }
}
