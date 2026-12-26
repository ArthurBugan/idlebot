use super::*;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Chunk {
    pub coord: (i32, i32),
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
            let cells = chunk_hexes(cq, cr, self.chunk_size).into_iter().map(|hex| config.generate_cell(hex.x, hex.y)).collect();
            self.chunks.insert((cq, cr), Chunk { coord: (cq, cr), cells });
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
