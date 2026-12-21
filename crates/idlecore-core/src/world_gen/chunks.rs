use super::*;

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
