use std::collections::HashSet;

use crate::corruption::{area_of, Area, AREA_TILES};

pub const BLOCK: i32 = 8;

pub fn place(q: i32, r: i32) -> Option<(Area, u64)> {
    crate::earth::biome_at_tile(q, r)?;
    let a = area_of(q, r);
    let bit = a.1.rem_euclid(BLOCK) * BLOCK + a.0.rem_euclid(BLOCK);
    Some(((a.0.div_euclid(BLOCK), a.1.div_euclid(BLOCK)), 1 << bit))
}

pub fn key(player: &str, block: Area) -> String {
    format!("{player}:{}:{}", block.0, block.1)
}

pub fn areas(block: Area, mask: u64) -> impl Iterator<Item = Area> {
    (0..BLOCK * BLOCK).filter(move |i| mask >> i & 1 == 1).map(move |i| (block.0 * BLOCK + i % BLOCK, block.1 * BLOCK + i / BLOCK))
}

pub fn grouped(areas: impl Iterator<Item = Area>, side: i32) -> HashSet<Area> {
    areas.map(|a| (a.0.div_euclid(side), a.1.div_euclid(side))).collect()
}

pub fn side_for(px_per_unit: f64, min_px: f64) -> i32 {
    let area = f64::from(AREA_TILES) * f64::from(crate::world_gen::WorldGenConfig::TILE_SIZE) * px_per_unit;
    let mut side = 1;
    while f64::from(side) * area < min_px && side < 1 << 20 {
        side *= 2;
    }
    side
}

pub fn bounds(cell: Area, side: i32) -> ((f64, f64), f64) {
    let size = f64::from(AREA_TILES) * f64::from(side) * f64::from(crate::world_gen::WorldGenConfig::TILE_SIZE);
    let lo = crate::grid::tile_center_global(cell.0 * side * AREA_TILES, cell.1 * side * AREA_TILES);
    let half = f64::from(crate::world_gen::WorldGenConfig::TILE_SIZE) * 0.5;
    ((lo.0 - half + size * 0.5, lo.1 - half + size * 0.5), size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_area_has_its_own_bit_and_comes_back() {
        for (q, r) in [(0, 0), (-1, -1), (700, -900), (-532_000, 249_990), (870_000, -173_000)] {
            let (block, bit) = place(q, r).unwrap();
            assert_eq!(bit.count_ones(), 1);
            assert_eq!(areas(block, bit).collect::<Vec<_>>(), vec![area_of(q, r)]);
        }
        let v = crate::villages::VILLAGES[0].center_tile();
        let near: HashSet<_> = (0..BLOCK).flat_map(|x| (0..BLOCK).map(move |y| (x, y))).map(|(x, y)| place(v.0 + x * AREA_TILES, v.1 + y * AREA_TILES).unwrap()).collect();
        assert_eq!(near.len(), 64);
        assert_eq!(areas((3, -2), u64::MAX).collect::<HashSet<_>>().len(), 64);
        assert_eq!(areas((3, -2), 0).count(), 0);
    }

    #[test]
    fn the_depths_are_not_a_region() {
        let a = crate::depths::Arena { place: 4, layout: 0 }.entry(0);
        let (q, r) = crate::grid::global_to_tile(a.0, a.1);
        assert_eq!(place(q, r), None);
    }

    #[test]
    fn far_views_join_areas_and_never_lose_one() {
        let seen = [(0, 0), (1, 0), (-1, 0), (900, -7)];
        assert_eq!(grouped(seen.into_iter(), 1).len(), 4);
        assert_eq!(grouped(seen.into_iter(), 2), HashSet::from([(0, 0), (-1, 0), (450, -4)]));
        assert_eq!(side_for(1.0, 8.0), 1);
        let globe = side_for(4e-5, 8.0);
        assert!(globe > 64 && globe.count_ones() == 1);
        for side in [1, 2, 8, globe] {
            let (q, r) = (12_345, -6_789);
            let cell = *grouped([area_of(q, r)].into_iter(), side).iter().next().unwrap();
            let (c, size) = bounds(cell, side);
            let p = crate::grid::tile_center_global(q, r);
            assert!((p.0 - c.0).abs() <= size * 0.5 && (p.1 - c.1).abs() <= size * 0.5);
        }
    }
}
