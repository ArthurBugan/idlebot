use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicI32, Ordering};

static ORIGIN_TILE_X: AtomicI32 = AtomicI32::new(0);
static ORIGIN_TILE_Y: AtomicI32 = AtomicI32::new(0);

pub fn render_origin() -> (i32, i32) {
    (
        ORIGIN_TILE_X.load(Ordering::Relaxed),
        ORIGIN_TILE_Y.load(Ordering::Relaxed),
    )
}

pub fn set_render_origin(tx: i32, ty: i32) -> (f32, f32) {
    let (ox, oy) = render_origin();
    ORIGIN_TILE_X.store(tx, Ordering::Relaxed);
    ORIGIN_TILE_Y.store(ty, Ordering::Relaxed);
    (
        ((ox as i64 - tx as i64) as f64 * TILE_SIZE as f64) as f32,
        ((oy as i64 - ty as i64) as f64 * TILE_SIZE as f64) as f32,
    )
}

pub fn local_to_global(x: f32, y: f32) -> (f64, f64) {
    let (ox, oy) = render_origin();
    (
        x as f64 + ox as f64 * TILE_SIZE as f64,
        y as f64 + oy as f64 * TILE_SIZE as f64,
    )
}

pub fn global_to_tile(gx: f64, gy: f64) -> (i32, i32) {
    let size = TILE_SIZE as f64;
    ((gx / size).floor() as i32, (gy / size).floor() as i32)
}

pub fn tile_center_global(q: i32, r: i32) -> (f64, f64) {
    let size = TILE_SIZE as f64;
    ((q as f64 + 0.5) * size, (r as f64 + 0.5) * size)
}

pub fn global_to_local(x: f64, y: f64) -> (f32, f32) {
    let (ox, oy) = render_origin();
    (
        (x - ox as f64 * TILE_SIZE as f64) as f32,
        (y - oy as f64 * TILE_SIZE as f64) as f32,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct TileCoord {
    pub x: i32,
    pub y: i32,
}

pub const TILE_SIZE: f32 = crate::world_gen::WorldGenConfig::TILE_SIZE;

impl TileCoord {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn center(&self, tile_size: f32) -> [f32; 3] {
        let (x, y) = self.to_pixel(tile_size);
        [x, y, 0.0]
    }

    pub fn to_pixel(&self, tile_size: f32) -> (f32, f32) {
        WorldGrid::tile_center(self.x, self.y, tile_size)
    }

    pub fn to_id(&self) -> u64 {
        ((self.x as u32 as u64) << 32) | (self.y as u32 as u64)
    }

    pub fn from_id(id: u64) -> Self {
        const LIMIT: i64 = 1_000_000_000;
        let x = ((id >> 32) as u32 as i32 as i64).clamp(-LIMIT, LIMIT);
        let y = ((id & 0xFFFF_FFFF) as u32 as i32 as i64).clamp(-LIMIT, LIMIT);
        Self::new(x as i32, y as i32)
    }

    pub fn neighbors(&self) -> [(i32, i32); 8] {
        let dirs = [
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
        ];
        dirs.map(|(dx, dy)| (self.x + dx, self.y + dy))
    }

    pub fn neighbor(&self, direction: i32) -> Self {
        let dirs = [
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
        ];
        let (dx, dy) = dirs[direction as usize];
        Self::new(self.x + dx, self.y + dy)
    }

    pub fn distance(&self, other: &TileCoord) -> i32 {
        (self.x - other.x).abs().max((self.y - other.y).abs())
    }
}

pub fn tile_distance(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    (x1 - x2).abs().max((y1 - y2).abs())
}

pub fn hex_line(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let total = tile_distance(x0, y0, x1, y1);
    if total == 0 {
        return vec![(x0, y0)];
    }
    let half = i64::from(total) / 2;
    let round = |n: i64| {
        if n >= 0 {
            (n + half) / total as i64
        } else {
            -((-n + half) / total as i64)
        }
    };
    let mut out = Vec::with_capacity(total as usize + 1);
    for t in 0..=i64::from(total) {
        let node = (
            x0 + round(t * i64::from(x1 - x0)) as i32,
            y0 + round(t * i64::from(y1 - y0)) as i32,
        );
        if out.last() != Some(&node) {
            out.push(node);
        }
    }
    out
}

pub fn world_pos_to_tile(world_x: f32, world_z: f32, tile_size: f32) -> (i32, i32) {
    WorldGrid::world_to_tile(world_x, world_z, tile_size)
}

pub struct WorldGrid;

impl WorldGrid {
    pub fn tile_center(x: i32, y: i32, tile_size: f32) -> (f32, f32) {
        let (ox, oy) = render_origin();
        (
            (x as i64 - ox as i64) as f32 * tile_size + tile_size * 0.5,
            (y as i64 - oy as i64) as f32 * tile_size + tile_size * 0.5,
        )
    }

    pub fn tile_center_local(x: i32, y: i32) -> (f32, f32) {
        Self::tile_center(x, y, TILE_SIZE)
    }

    pub fn world_to_tile(world_x: f32, world_z: f32, tile_size: f32) -> (i32, i32) {
        let (ox, oy) = render_origin();
        (
            (world_x / tile_size).floor() as i32 + ox,
            (world_z / tile_size).floor() as i32 + oy,
        )
    }

    pub fn distance(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
        (x1 - x2).unsigned_abs().max((y1 - y2).unsigned_abs()) as i32
    }

    pub fn tiles_in_square(center_x: i32, center_y: i32, radius: i32) -> Vec<TileCoord> {
        let mut result = Vec::new();
        for x in -radius..=radius {
            for y in -radius..=radius {
                result.push(TileCoord::new(center_x + x, center_y + y));
            }
        }
        result
    }
}

impl core::ops::Add for TileCoord {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl core::ops::Sub for TileCoord {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_center_local_uses_world_tile_size() {
        assert_eq!(WorldGrid::tile_center_local(3, -2), WorldGrid::tile_center(3, -2, TILE_SIZE));
        assert_eq!(TILE_SIZE, crate::world_gen::WorldGenConfig::TILE_SIZE);
    }

    #[test]
    fn tile_center_is_lattice() {
        let t = TileCoord::new(3, -2);
        let (x, y) = t.to_pixel(20.0);
        assert_eq!(x, 70.0);
        assert_eq!(y, -30.0);
    }

    #[test]
    fn center_hex_at_origin_maps_to_tile_zero() {
        let (x, y) = world_pos_to_tile(0.0, 0.0, 10.0);
        assert_eq!((x, y), (0, 0));
        let (x, y) = world_pos_to_tile(TILE_SIZE * 0.5, TILE_SIZE * 0.5, TILE_SIZE);
        assert_eq!((x, y), (0, 0));
    }

    #[test]
    fn to_id_roundtrip_all_quadrants() {
        for (x, y) in [(5, -3), (-3, 5), (5, -100), (-50, -40), (0, 0)] {
            let t = TileCoord::new(x, y);
            assert_eq!(TileCoord::from_id(t.to_id()), t);
        }
    }

    #[test]
    fn id_encoding_matches_canonical_world_cell_and_server_scheme() {
        use crate::world_gen::WorldCell;
        for x in -200..=200 {
            for y in -200..=200 {
                let t = TileCoord::new(x, y);
                assert_eq!(t.to_id(), WorldCell::id_of(x, y), "({x},{y})");
                assert_eq!(TileCoord::from_id(t.to_id()), t);
            }
        }
    }

    #[test]
    fn garbage_id_does_not_panic() {
        for id in [u64::MAX, 1, 0xFFFFFFFF, 0x80000000_00000000] {
            let t = TileCoord::from_id(id);
            assert!(t.x.abs() <= 1_000_000_000 && t.y.abs() <= 1_000_000_000);
        }
    }

    #[test]
    fn neighbors_count_and_reach() {
        let t = TileCoord::new(4, 3);
        let neighbors = t.neighbors();
        assert_eq!(neighbors.len(), 8);
        for (x, y) in &neighbors {
            assert_eq!(t.distance(&TileCoord::new(*x, *y)), 1);
        }
        assert_eq!(tile_distance(0, 0, 3, 3), 3);
        assert_eq!(tile_distance(0, 0, -2, 5), 5);
        assert_eq!(tile_distance(2, -1, 2, -1), 0);
    }

    #[test]
    fn tiles_in_square_is_square_and_inclusive() {
        let tiles = WorldGrid::tiles_in_square(10, -4, 2);
        assert_eq!(tiles.len(), 25);
        assert!(tiles.contains(&TileCoord::new(12, -6)));
        assert!(tiles.contains(&TileCoord::new(8, -2)));
        assert!(!tiles.contains(&TileCoord::new(13, -4)));
    }

    #[test]
    fn hex_line_is_a_king_path() {
        for &(x0, y0, x1, y1) in &[(0, 0, 6, 2), (1, -1, -5, 4), (0, 0, 8, 8), (-3, 2, 4, -7)] {
            let line = hex_line(x0, y0, x1, y1);
            assert_eq!(*line.first().unwrap(), (x0, y0));
            assert_eq!(*line.last().unwrap(), (x1, y1));
            assert_eq!(line.len() as i32, tile_distance(x0, y0, x1, y1) + 1);
            for w in line.windows(2) {
                assert_eq!(
                    tile_distance(w[0].0, w[0].1, w[1].0, w[1].1),
                    1,
                    "segment not one step"
                );
            }
            assert_eq!(line, hex_line(x0, y0, x1, y1));
        }
    }

    #[test]
    fn hex_line_same_node_is_single() {
        assert_eq!(hex_line(2, 3, 2, 3), vec![(2, 3)]);
    }

    #[test]
    fn hex_line_reentry_advances_toward_the_goal() {
        let line = hex_line(0, 0, 6, 0);
        let mid = line[3];
        assert_eq!(mid, (3, 0));
        assert_eq!(line[line.len() - 2], (5, 0));
    }

    #[test]
    fn floor_division_roundtrip() {
        let mut x = -40.0_f32;
        while x < 40.0 {
            let mut y = -40.0_f32;
            while y < 40.0 {
                let (tx, ty) = WorldGrid::world_to_tile(x, y, TILE_SIZE);
                let (cx, cy) = WorldGrid::tile_center(tx, ty, TILE_SIZE);
                assert_eq!(WorldGrid::world_to_tile(cx, cy, TILE_SIZE), (tx, ty));
                y += 3.3;
            }
            x += 5.1;
        }
    }
}
