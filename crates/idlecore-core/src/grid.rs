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
}

pub fn chebyshev(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

pub fn tile_distance(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    chebyshev((x1, y1), (x2, y2))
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
        tile_distance(x1, y1, x2, y2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_center_is_lattice() {
        let (x, y) = WorldGrid::tile_center(3, -2, 20.0);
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
            assert_eq!(tile_distance(t.x, t.y, *x, *y), 1);
        }
        assert_eq!(tile_distance(0, 0, 3, 3), 3);
        assert_eq!(tile_distance(0, 0, -2, 5), 5);
        assert_eq!(tile_distance(2, -1, 2, -1), 0);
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
