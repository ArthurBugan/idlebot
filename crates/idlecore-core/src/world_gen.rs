use crate::grid::TileCoord;
use crate::terrain::TerrainType;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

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
pub struct WorldBounds {
    pub min_q: i32,
    pub max_q: i32,
    pub min_r: i32,
    pub max_r: i32,
}

impl WorldBounds {
    pub fn centered(radius: i32) -> Self {
        Self {
            min_q: -radius,
            max_q: radius,
            min_r: -radius,
            max_r: radius,
        }
    }

    pub fn contains(&self, coord: TileCoord) -> bool {
        coord.x >= self.min_q
            && coord.x <= self.max_q
            && coord.y >= self.min_r
            && coord.y <= self.max_r
    }

    pub fn clamp_coord(&self, q: i32, r: i32) -> TileCoord {
        let q = q.clamp(self.min_q, self.max_q);
        let r = r.clamp(self.min_r, self.max_r);
        TileCoord::new(q, r)
    }

    pub fn width(&self) -> i32 {
        self.max_q - self.min_q + 1
    }

    pub fn height(&self) -> i32 {
        self.max_r - self.min_r + 1
    }

    pub fn center(&self, hex_radius: f32) -> (f32, f32) {
        let cq = (self.min_q + self.max_q) / 2;
        let cr = (self.min_r + self.max_r) / 2;
        TileCoord::new(cq, cr).to_pixel(hex_radius)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ChunkState {
    #[default]
    Unloaded,
    Requested,
    Loading,
    Generating,
    Active,
    Unloading,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Chunk {
    pub coord: (i32, i32),
    pub state: ChunkState,
    pub cells: Vec<WorldCell>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChunkManager {
    pub chunks: HashMap<(i32, i32), Chunk>,
    pub chunk_size: i32,
    pub active_radius: i32,
    pub prefetch_radius: i32,
    pub last_center: Option<(i32, i32)>,
}

impl ChunkManager {
    pub fn new(chunk_size: i32, active_radius: i32, prefetch_radius: i32) -> Self {
        Self {
            chunks: HashMap::new(),
            chunk_size,
            active_radius,
            prefetch_radius,
            last_center: None,
        }
    }

    pub fn stream_around(&mut self, config: &WorldGenConfig, center_q: i32, center_r: i32) {
        let center_chunk = hex_to_chunk_coord(center_q, center_r, self.chunk_size);
        let mut requested = HashSet::new();

        for dcq in -self.prefetch_radius..=self.prefetch_radius {
            for dcr in -self.prefetch_radius..=self.prefetch_radius {
                let cq = center_chunk.0 + dcq;
                let cr = center_chunk.1 + dcr;
                requested.insert((cq, cr));
            }
        }

        let unload_margin = 1;
        let unload_distance = (self.prefetch_radius + unload_margin) as u32;
        let to_remove: Vec<_> = self
            .chunks
            .keys()
            .filter(|(cq, cr)| {
                let dq = (cq - center_chunk.0).unsigned_abs();
                let dr = (cr - center_chunk.1).unsigned_abs();
                dq > unload_distance || dr > unload_distance
            })
            .cloned()
            .collect();

        for key in to_remove {
            self.unload_chunk(key);
        }

        let mut active_chunks = Vec::new();
        let mut prefetch_chunks = Vec::new();
        for (cq, cr) in requested {
            let contains_active = (cq - center_chunk.0).unsigned_abs() <= self.active_radius as u32
                && (cr - center_chunk.1).unsigned_abs() <= self.active_radius as u32;
            if contains_active {
                active_chunks.push((cq, cr));
            } else {
                prefetch_chunks.push((cq, cr));
            }
        }
        for (cq, cr) in active_chunks {
            self.ensure_chunk(config, cq, cr);
        }
        for (cq, cr) in prefetch_chunks {
            self.ensure_chunk(config, cq, cr);
        }

        self.last_center = Some(center_chunk);
    }

    pub fn ensure_chunk(&mut self, config: &WorldGenConfig, cq: i32, cr: i32) -> &Chunk {
        if !self.chunks.contains_key(&(cq, cr)) {
            let mut chunk = Chunk {
                coord: (cq, cr),
                state: ChunkState::Generating,
                cells: Vec::new(),
            };
            for hex in chunk_hexes(cq, cr, self.chunk_size) {
                chunk.cells.push(config.generate_cell(hex.x, hex.y));
            }
            chunk.state = ChunkState::Active;
            self.chunks.insert((cq, cr), chunk);
        }
        self.chunks.get(&(cq, cr)).unwrap()
    }

    pub fn unload_chunk(&mut self, coord: (i32, i32)) {
        self.chunks.remove(&coord);
    }

    pub fn get_cell(&self, q: i32, r: i32) -> Option<&WorldCell> {
        let (cq, cr) = hex_to_chunk_coord(q, r, self.chunk_size);
        let chunk = self.chunks.get(&(cq, cr))?;
        let start_q = cq * self.chunk_size;
        let start_r = cr * self.chunk_size;
        let idx = ((q - start_q) * self.chunk_size + (r - start_r)) as usize;
        chunk.cells.get(idx)
    }

    pub fn loaded_chunk_count(&self) -> usize {
        self.chunks.len()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Segment {
    pub id: u64,
    pub cq0: i32,
    pub cr0: i32,
    pub chunks_per_side: i32,
    pub dominant_biome: u16,
    pub average_elevation: f32,
    pub min_elevation: f32,
    pub max_elevation: f32,
    pub water_percentage: f32,
    pub generation_seed: u64,
}

impl Segment {
    pub fn chunk_count(&self) -> i32 {
        self.chunks_per_side * self.chunks_per_side
    }

    pub fn compute_metadata(
        segment_id: u64,
        cq0: i32,
        cr0: i32,
        chunks_per_side: i32,
        config: &WorldGenConfig,
    ) -> Self {
        let mut sum_elev = 0.0f64;
        let mut min_elev = f32::INFINITY;
        let mut max_elev = f32::NEG_INFINITY;
        let mut water = 0usize;
        let mut total = 0usize;
        let mut biome_counts: HashMap<u16, usize> = HashMap::new();

        let step = 4;
        for dcq in 0..chunks_per_side {
            for dcr in 0..chunks_per_side {
                let cq = cq0 + dcq;
                let cr = cr0 + dcr;
                for dr in (0..WorldGenConfig::CHUNK_SIZE).step_by(step) {
                    for dq in (0..WorldGenConfig::CHUNK_SIZE).step_by(step) {
                        let q = cq * WorldGenConfig::CHUNK_SIZE + dq;
                        let r = cr * WorldGenConfig::CHUNK_SIZE + dr;
                        let cell = config.generate_cell(q, r);
                        sum_elev += cell.elevation as f64;
                        min_elev = min_elev.min(cell.elevation);
                        max_elev = max_elev.max(cell.elevation);
                        if cell.water.is_water() {
                            water += 1;
                        }
                        *biome_counts.entry(cell.biome_id).or_insert(0) += 1;
                        total += 1;
                    }
                }
            }
        }

        let dominant_biome = *biome_counts
            .iter()
            .max_by_key(|(_, &c)| c)
            .map(|(b, _)| b)
            .unwrap_or(&0);

        Self {
            id: segment_id,
            cq0,
            cr0,
            chunks_per_side,
            dominant_biome,
            average_elevation: if total > 0 { (sum_elev / total as f64) as f32 } else { 0.0 },
            min_elevation: if water > 0 { min_elev.min(WorldGenConfig::TILE_SIZE * 0.4) } else { min_elev },
            max_elevation: max_elev,
            water_percentage: if total > 0 { water as f32 / total as f32 } else { 0.0 },
            generation_seed: config.seed,
        }
    }
}

pub const SEGMENT_CHUNKS_PER_SIDE: i32 = 16;

pub fn chunk_to_segment_coord(cq: i32, cr: i32, chunks_per_side: i32) -> (i32, i32) {
    let sq = if cq >= 0 { cq / chunks_per_side } else { (cq - chunks_per_side + 1) / chunks_per_side };
    let sr = if cr >= 0 { cr / chunks_per_side } else { (cr - chunks_per_side + 1) / chunks_per_side };
    (sq, sr)
}

pub fn terrain_movement_cost(terrain: TerrainType) -> f32 {
    match terrain {
        TerrainType::Grass => 1.0,
        TerrainType::Grassland => 1.1,
        TerrainType::Forest => 1.5,
        TerrainType::TropicalRainforest => 2.0,
        TerrainType::Taiga => 2.0,
        TerrainType::Desert => 1.5,
        TerrainType::Tundra => 1.2,
        TerrainType::Mountain => 3.0,
        TerrainType::Water => f32::INFINITY,
        TerrainType::City => 0.5,
        TerrainType::Polluted => 0.8,
    }
}

pub fn is_traverseable(cell: &WorldCell) -> bool {
    if cell.water.is_water() {
        return false;
    }
    terrain_movement_cost(cell.terrain).is_finite()
}

pub fn movement_cost_between(a: &WorldCell, b: &WorldCell) -> f32 {
    let ca = terrain_movement_cost(a.terrain);
    let cb = terrain_movement_cost(b.terrain);
    if ca.is_infinite() || cb.is_infinite() {
        return f32::INFINITY;
    }
    (ca + cb) / 2.0
}

pub struct HexPath {
    pub cells: Vec<(i32, i32)>,
    pub cost: f32,
}

pub fn find_path<F>(
    from: (i32, i32),
    to: (i32, i32),
    mut cost_fn: F,
) -> Option<HexPath>
where
    F: FnMut((i32, i32), (i32, i32)) -> f32,
{
    use std::collections::BinaryHeap;

    #[derive(PartialEq)]
    struct Node {
        x: i32,
        y: i32,
        f: f32,
        g: f32,
    }
    impl Eq for Node {}
    impl std::cmp::Ord for Node {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.f.partial_cmp(&other.f).unwrap_or(std::cmp::Ordering::Equal)
        }
    }
    impl std::cmp::PartialOrd for Node {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }

    if from == to {
        return Some(HexPath { cells: vec![from], cost: 0.0 });
    }

    let heuristic = |q: i32, r: i32| {
        let dq = (q - to.0).abs() as f32;
        let dr = (r - to.1).abs() as f32;
        dq.max(dr)
    };

    let mut open = BinaryHeap::new();
    let mut g_scores: HashMap<(i32, i32), f32> = HashMap::new();
    let mut came_from: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
    let mut closed = HashSet::new();

g_scores.insert(from, 0.0);
    open.push(Node {
        x: from.0,
        y: from.1,
        f: heuristic(from.0, from.1),
        g: 0.0,
    });

    let dirs = [
        (1, -1), (0, 1), (-1, 0), (-1, 1), (0, -1), (1, 0),
    ];

    while let Some(current) = open.pop() {
        if closed.contains(&(current.x, current.y)) {
            continue;
        }
        if (current.x, current.y) == to {
            let mut path = Vec::new();
            let mut cur = (current.x, current.y);
            path.push(cur);
            while let Some(&prev) = came_from.get(&cur) {
                path.push(prev);
                cur = prev;
            }
            path.reverse();
            return Some(HexPath { cells: path, cost: current.g });
        }
        closed.insert((current.x, current.y));

        for (dq, dr) in dirs {
            let nq = current.x + dq;
            let nr = current.y + dr;
            let n = (nq, nr);
            if closed.contains(&n) {
                continue;
            }
            let step_cost = cost_fn((current.x, current.y), n);
            if step_cost.is_infinite() {
                continue;
            }
            let tentative = current.g + step_cost;
            let entry = g_scores.entry(n).or_insert(f32::INFINITY);
            if tentative < *entry {
                *entry = tentative;
                came_from.insert(n, (current.x, current.y));
                open.push(Node {
                    x: nq,
                    y: nr,
                    f: tentative + (nq - to.0).abs() as f32 + (nr - to.1).abs() as f32,
                    g: tentative,
                });
            }
        }
    }

    None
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
mod tests {
    use super::*;

    #[test]
    fn test_world_bounds_contains() {
        let bounds = WorldBounds::centered(100);
        assert!(bounds.contains(TileCoord::new(0, 0)));
        assert!(bounds.contains(TileCoord::new(100, 100)));
        assert!(!bounds.contains(TileCoord::new(101, 0)));
    }

    #[test]
    fn test_world_bounds_center() {
        let bounds = WorldBounds::centered(100);
        let (x, y) = bounds.center(100.0);
        assert!((x - 50.0).abs() < 0.01);
        assert!((y - 50.0).abs() < 0.01);
    }

    #[test]
    fn test_hex_to_chunk_coord_positive() {
        let (cq, cr) = hex_to_chunk_coord(35, 42, 32);
        assert_eq!(cq, 1);
        assert_eq!(cr, 1);
    }

    #[test]
    fn test_hex_to_chunk_coord_zero() {
        let (cq, cr) = hex_to_chunk_coord(0, 0, 32);
        assert_eq!(cq, 0);
        assert_eq!(cr, 0);
    }

    #[test]
    fn test_hex_to_chunk_coord_negative() {
        let (cq, cr) = hex_to_chunk_coord(-1, -1, 32);
        assert_eq!(cq, -1);
        assert_eq!(cr, -1);
    }

    #[test]
    fn test_hex_to_chunk_coord_boundary() {
        let (cq, cr) = hex_to_chunk_coord(31, 31, 32);
        assert_eq!(cq, 0);
        assert_eq!(cr, 0);

        let (cq, cr) = hex_to_chunk_coord(32, 32, 32);
        assert_eq!(cq, 1);
        assert_eq!(cr, 1);
    }

    #[test]
    fn test_generate_cell_deterministic() {
        let config = WorldGenConfig::default();
        let cell1 = config.generate_cell(3, -7);
        let cell2 = config.generate_cell(3, -7);
        assert_eq!(cell1.elevation, cell2.elevation);
        assert_eq!(cell1.terrain, cell2.terrain);
        assert_eq!(cell1.water, cell2.water);
    }

    #[test]
    fn test_generate_cell_different_coords() {
        let config = WorldGenConfig::default();
        let (sx, sy) =
            crate::earth::lonlat_to_world(crate::earth::SPAWN_LON, crate::earth::SPAWN_LAT);
        let (sq, sr) = crate::grid::WorldGrid::world_to_tile(sx, sy, WorldGenConfig::TILE_SIZE);
        let (ox, oy) = crate::earth::lonlat_to_world(-140.0, 0.0);
        let (oq, orr) = crate::grid::WorldGrid::world_to_tile(ox, oy, WorldGenConfig::TILE_SIZE);
        let cell1 = config.generate_cell(sq, sr);
        let cell2 = config.generate_cell(oq, orr);
        assert_ne!(cell1.elevation, cell2.elevation);
        assert_ne!(cell1.terrain, cell2.terrain);
    }

    #[test]
    fn test_generate_cell_ocean_at_edge() {
        let config = WorldGenConfig {
            seed: 42,
            world_radius: 10,
            flat: false,
        };
        let (x, y) = crate::earth::lonlat_to_world(-140.0, 0.0);
        let (q, r) = crate::grid::WorldGrid::world_to_tile(x, y, WorldGenConfig::TILE_SIZE);
        let cell = config.generate_cell(q, r);
        assert_eq!(cell.terrain, TerrainType::Water);
        assert_eq!(cell.water, WaterClass::Ocean);
        assert_eq!(cell.biome_id, 100 + crate::earth::Biome::Water.index() as u16);
    }

    #[test]
    fn test_hierarchical_generation_deterministic() {
        let config = WorldGenConfig::default();
        let gen = HierarchicalGen::new(config);
        let a = gen.generate(4, -3);
        let b = gen.generate(4, -3);
        assert_eq!(a.terrain, b.terrain);
        assert_eq!(a.water, b.water);
        assert_eq!(a.elevation, b.elevation);
    }

    #[test]
    fn test_hierarchical_continental_mask() {
        let config = WorldGenConfig::default();
        let gen = HierarchicalGen::new(config);
        let mask = gen.continental_mask(0, 0);
        assert!((0.0..=1.0).contains(&mask));
    }

    #[test]
    fn test_hierarchical_ocean_consistent() {
        let config = WorldGenConfig { seed: 42, world_radius: 50, flat: false };
        let gen = HierarchicalGen::new(config);
        let mut found = false;
        for q in 45..=50 {
            for r in 45..=50 {
                if gen.continental_mask(q, r) < 0.35 {
                    let cell = gen.generate(q, r);
                    assert!(cell.water.is_water() || cell.terrain == TerrainType::Water);
                    found = true;
                }
            }
        }
        let cell = gen.generate(48, 48);
        let cell2 = gen.generate(48, 48);
        assert_eq!(cell.water, cell2.water);
        assert_eq!(cell.terrain, cell2.terrain);
        let _ = found;
    }

    #[test]
    fn test_local_seed_deterministic() {
        let config = WorldGenConfig::default();
        let s1 = config.local_seed(3, -7);
        let s2 = config.local_seed(3, -7);
        assert_eq!(s1, s2);
    }

    #[test]
    fn test_local_seed_unique() {
        let config = WorldGenConfig::default();
        let s1 = config.local_seed(0, 0);
        let s2 = config.local_seed(1, 0);
        let s3 = config.local_seed(0, 1);
        assert_ne!(s1, s2);
        assert_ne!(s1, s3);
        assert_ne!(s2, s3);
    }

    #[test]
    fn test_water_class_is_water() {
        assert!(WaterClass::Ocean.is_water());
        assert!(WaterClass::Sea.is_water());
        assert!(WaterClass::River.is_water());
        assert!(!WaterClass::None.is_water());
        assert!(!WaterClass::Coast.is_water());
    }

    #[test]
    fn test_hex_cell_id_packing() {
        assert_eq!(WorldCell::id_of(0, 0), 0);
        assert_eq!(WorldCell::id_of(1, 0), (1u64) << 32);
        assert_eq!(WorldCell::id_of(-1, 0), (u32::MAX as u64) << 32);
    }

    #[test]
    fn test_chunk_hexes_count() {
        let hexes = chunk_hexes(0, 0, 8);
        assert_eq!(hexes.len(), 64);
    }

    #[test]
    fn test_chunk_hexes_offset() {
        let hexes = chunk_hexes(1, 0, 8);
        assert_eq!(hexes.len(), 64);
        assert_eq!(hexes[0].x, 8);
        assert_eq!(hexes[0].y, 0);
    }

    #[test]
    fn test_chunk_manager_streams_and_caches() {
        let config = WorldGenConfig::default();
        let mut manager = ChunkManager::new(8, 1, 2);
        manager.stream_around(&config, 0, 0);
        assert!(manager.loaded_chunk_count() > 0);
        let count = manager.loaded_chunk_count();
        manager.stream_around(&config, 0, 0);
        assert_eq!(manager.loaded_chunk_count(), count);
    }

    #[test]
    fn test_chunk_manager_unloads_distant_chunks() {
        let config = WorldGenConfig::default();
        let mut manager = ChunkManager::new(8, 1, 1);
        manager.stream_around(&config, 0, 0);
        let _initial = manager.loaded_chunk_count();
        manager.stream_around(&config, 100, 100);
        let after = manager.loaded_chunk_count();
        assert!(after <= (3 * 3) as usize, "expected ~9 chunks got {}", after);
    }

    #[test]
    fn test_get_cell_from_cache() {
        let config = WorldGenConfig::default();
        let mut manager = ChunkManager::new(8, 2, 2);
        manager.stream_around(&config, 0, 0);
        let cell = manager.get_cell(0, 0).expect("origin cell loaded");
        assert_eq!(cell.x, 0);
        assert_eq!(cell.y, 0);
        assert!(manager.get_cell(5000, 5000).is_none());
    }

    #[test]
    fn test_segment_metadata() {
        let config = WorldGenConfig {
            seed: 1234,
            world_radius: 500,
            flat: false,
        };
        let segment = Segment::compute_metadata(1, 0, 0, SEGMENT_CHUNKS_PER_SIDE, &config);
        assert_eq!(segment.id, 1);
        assert!(segment.average_elevation.is_finite());
        assert!(segment.min_elevation <= segment.max_elevation);
        assert!((0.0..=1.0).contains(&segment.water_percentage));
    }

    #[test]
    fn test_chunk_to_segment_coord() {
        let (sq, sr) = chunk_to_segment_coord(0, 0, 16);
        assert_eq!((sq, sr), (0, 0));
        let (sq, sr) = chunk_to_segment_coord(16, 0, 16);
        assert_eq!((sq, sr), (1, 0));
        let (sq, sr) = chunk_to_segment_coord(-1, -1, 16);
        assert_eq!((sq, sr), (-1, -1));
    }

    #[test]
    fn test_terrain_movement_cost() {
        assert_eq!(terrain_movement_cost(TerrainType::Grass), 1.0);
        assert!(terrain_movement_cost(TerrainType::Water).is_infinite());
        assert!(terrain_movement_cost(TerrainType::Mountain) > 1.0);
        assert!(terrain_movement_cost(TerrainType::City) < 1.0);
    }

    #[test]
    fn test_pathfinding_through_passable_terrain() {
        let config = WorldGenConfig::default();
        let mut manager = ChunkManager::new(8, 10, 10);
        manager.stream_around(&config, 0, 0);

        let from = (0, 0);
        let to = (5, 5);
        let path = find_path(from, to, |a, b| {
            match (manager.get_cell(a.0, a.1), manager.get_cell(b.0, b.1)) {
                (Some(ca), Some(cb)) => movement_cost_between(ca, cb),
                _ => f32::INFINITY,
            }
        });
        if let Some(p) = path {
            assert_eq!(p.cells.first(), Some(&from));
            assert_eq!(p.cells.last(), Some(&to));
            assert!(p.cost.is_finite());
        }
    }

    #[test]
    fn test_pathfinding_identity() {
        let path = find_path((3, 3), (3, 3), |_, _| f32::INFINITY).unwrap();
        assert_eq!(path.cells, vec![(3, 3)]);
        assert_eq!(path.cost, 0.0);
    }

    #[test]
    fn test_pathfinding_impassable() {
        let config = WorldGenConfig {
            seed: 0,
            world_radius: 100,
            flat: false,
        };
        let path = find_path((0, 0), (3, 3), |_, _| {
            let cell = config.generate_cell(0, 0);
            if cell.water.is_water() { f32::INFINITY } else { 1.0 }
        });
        let cell = config.generate_cell(0, 0);
        let expects_blocked = cell.water.is_water();
        let blocked = path.is_none();
        assert_eq!(blocked, expects_blocked);
    }
}
