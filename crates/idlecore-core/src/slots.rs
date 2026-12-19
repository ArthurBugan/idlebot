use crate::grid::world_pos_to_tile;
use crate::world_gen::WorldGenConfig;

pub const SLOTS_PER_TILE: i32 = 4;

pub const SLOT_SIZE: f32 = crate::grid::TILE_SIZE / SLOTS_PER_TILE as f32;

pub fn world_pos_to_slot(x: f32, y: f32) -> (i32, i32) {
    let (ox, oy) = crate::grid::render_origin();
    (
        (x / SLOT_SIZE).floor() as i32 + ox * SLOTS_PER_TILE,
        (y / SLOT_SIZE).floor() as i32 + oy * SLOTS_PER_TILE,
    )
}

pub fn slot_center(sx: i32, sy: i32) -> (f32, f32) {
    let (ox, oy) = crate::grid::render_origin();
    (
        ((sx as i64 - ox as i64 * SLOTS_PER_TILE as i64) as f32 + 0.5) * SLOT_SIZE,
        ((sy as i64 - oy as i64 * SLOTS_PER_TILE as i64) as f32 + 0.5) * SLOT_SIZE,
    )
}

pub fn slot_offset_in_tile(sx: i32, sy: i32) -> (f32, f32) {
    let half = crate::grid::TILE_SIZE * 0.5;
    (
        (sx.rem_euclid(SLOTS_PER_TILE) as f32 + 0.5) * SLOT_SIZE - half,
        (sy.rem_euclid(SLOTS_PER_TILE) as f32 + 0.5) * SLOT_SIZE - half,
    )
}

pub fn slot_at_tile_offset(q: i32, r: i32, ox: f32, oy: f32) -> (i32, i32) {
    let half = crate::grid::TILE_SIZE * 0.5;
    let cell = |o: f32| (((o + half) / SLOT_SIZE).floor() as i32).clamp(0, SLOTS_PER_TILE - 1);
    (q * SLOTS_PER_TILE + cell(ox), r * SLOTS_PER_TILE + cell(oy))
}

pub fn tile_slots(q: i32, r: i32) -> impl Iterator<Item = (i32, i32)> {
    (0..SLOTS_PER_TILE).flat_map(move |i| {
        (0..SLOTS_PER_TILE).map(move |j| (q * SLOTS_PER_TILE + i, r * SLOTS_PER_TILE + j))
    })
}

pub fn slot_tile(sx: i32, sy: i32) -> (i32, i32) {
    (
        sx.div_euclid(SLOTS_PER_TILE),
        sy.div_euclid(SLOTS_PER_TILE),
    )
}

pub fn pos_slot_tile(x: f32, y: f32) -> (i32, i32) {
    let (sx, sy) = world_pos_to_slot(x, y);
    slot_tile(sx, sy)
}

pub fn slot_tile_via_world(sx: i32, sy: i32) -> (i32, i32) {
    let (cx, cy) = slot_center(sx, sy);
    world_pos_to_tile(cx, cy, WorldGenConfig::TILE_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::TileCoord;

    #[test]
    fn world_slot_roundtrip_hits_slot_centers() {
        for sx in -50..=50 {
            for sy in -50..=50 {
                let (cx, cy) = slot_center(sx, sy);
                assert_eq!(world_pos_to_slot(cx, cy), (sx, sy));
                for (dx, dy) in [(0.3, 0.0), (-0.45, 0.45), (0.49, -0.49)] {
                    assert_eq!(
                        world_pos_to_slot(cx + dx * SLOT_SIZE, cy + dy * SLOT_SIZE),
                        (sx, sy)
                    );
                }
            }
        }
    }

    #[test]
    fn slot_tile_equals_world_lookup_everywhere() {
        for sx in -40..=40 {
            for sy in -40..=40 {
                assert_eq!(slot_tile(sx, sy), slot_tile_via_world(sx, sy));
            }
        }
    }

    #[test]
    fn each_tile_owns_exactly_sixteen_slots() {
        let (tx, ty) = slot_tile(10, -7);
        let mut count = 0;
        for sx in (tx * SLOTS_PER_TILE)..(tx * SLOTS_PER_TILE + SLOTS_PER_TILE) {
            for sy in (ty * SLOTS_PER_TILE)..(ty * SLOTS_PER_TILE + SLOTS_PER_TILE) {
                assert_eq!(slot_tile(sx, sy), (tx, ty));
                count += 1;
            }
        }
        assert_eq!(count, (SLOTS_PER_TILE * SLOTS_PER_TILE) as usize);
    }

    #[test]
    fn slot_tile_agrees_with_tile_coord() {
        for sx in -20..=20 {
            for sy in -20..=20 {
                let (tx, ty) = slot_tile(sx, sy);
                let t = TileCoord::new(tx, ty);
                assert_eq!(t.x, tx);
                assert_eq!(t.y, ty);
                assert_eq!(t.distance(&TileCoord::new(tx, ty)), 0);
            }
        }
    }

    #[test]
    fn negative_coords_floor_correctly() {
        assert_eq!(world_pos_to_slot(-0.5, -0.5), (-1, -1));
        assert_eq!(world_pos_to_slot(0.0, 0.0), (0, 0));
        assert_eq!(slot_center(-1, -1).0, -0.5 * SLOT_SIZE);
        assert_eq!(slot_center(-1, -1).1, -0.5 * SLOT_SIZE);
        assert_eq!(slot_tile(0, -7), (0, -2));
    }

    #[test]
    fn tile_relative_slot_math_matches_world_math() {
        for (q, r) in [(0, 0), (-3, 7), (12, -9)] {
            let (hx, hy) = crate::grid::WorldGrid::tile_center(q, r, crate::grid::TILE_SIZE);
            for (sx, sy) in tile_slots(q, r) {
                assert_eq!(slot_tile(sx, sy), (q, r));
                let (ox, oy) = slot_offset_in_tile(sx, sy);
                let (cx, cy) = slot_center(sx, sy);
                assert!((cx - hx - ox).abs() < 1e-3 && (cy - hy - oy).abs() < 1e-3);
                assert_eq!(slot_at_tile_offset(q, r, ox, oy), (sx, sy));
            }
        }
    }
}
