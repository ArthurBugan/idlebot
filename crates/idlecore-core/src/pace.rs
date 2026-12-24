use crate::grid::global_to_tile;
use crate::mounts::{self, SWIM_SPEED};

pub const MAX_SAMPLES: i32 = 24;

pub fn ground(q: i32, r: i32) -> f32 {
    crate::earth::terrain_at_tile(q, r).map_or(1.0, |t| t.pace())
}

pub fn at(vehicle: &str, x: f64, y: f64) -> f32 {
    if mounts::swims(vehicle, x, y) {
        return SWIM_SPEED;
    }
    let speed = mounts::speed_of(vehicle);
    if mounts::get(vehicle).is_some_and(|m| m.name == mounts::BOAT) {
        return speed;
    }
    let (q, r) = global_to_tile(x, y);
    speed * ground(q, r)
}

pub fn best_between(vehicle: &str, from: (f64, f64), to: (f64, f64)) -> f32 {
    let (a, b) = (global_to_tile(from.0, from.1), global_to_tile(to.0, to.1));
    let tiles = (a.0 - b.0).abs().max((a.1 - b.1).abs());
    if tiles == 0 {
        return at(vehicle, to.0, to.1);
    }
    let steps = (tiles * 3).min(MAX_SAMPLES);
    (0..=steps)
        .map(|i| f64::from(i) / f64::from(steps))
        .map(|t| at(vehicle, from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t))
        .fold(0.0, f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::earth::{is_land_tile, terrain_at_tile};
    use crate::grid::tile_center_global;
    use crate::mounts::{BOAT, HORSE};
    use crate::terrain::TerrainType;

    fn spot(wanted: TerrainType, lon: f64, lat: f64) -> (f64, f64) {
        let (q, r) = crate::earth::lonlat_to_tile(lon, lat);
        let found = (0..4000).map(|i| (q + i % 64 * 9, r + i / 64 * 9)).find(|t| terrain_at_tile(t.0, t.1) == Some(wanted));
        let t = found.unwrap_or_else(|| panic!("no {wanted:?} near {lon} {lat}"));
        tile_center_global(t.0, t.1)
    }

    #[test]
    fn hills_and_jungle_slow_a_little_and_cities_help_a_little() {
        let jungle = spot(TerrainType::TropicalRainforest, -62.0, -3.0);
        let desert = spot(TerrainType::Desert, 13.0, 23.0);
        let hills = spot(TerrainType::Mountain, 86.0, 30.0);
        let city = spot(TerrainType::City, -0.12, 51.5);
        assert_eq!(at("None", desert.0, desert.1), 1.0);
        assert!(at("None", hills.0, hills.1) < at("None", jungle.0, jungle.1));
        assert!(at("None", jungle.0, jungle.1) < 1.0 && at("None", city.0, city.1) > 1.0);
        for p in [jungle, hills, city, desert] {
            assert!((0.85..=1.1).contains(&at("None", p.0, p.1)), "the effect stays light");
            assert!((at(HORSE, p.0, p.1) - 2.0 * at("None", p.0, p.1)).abs() < 1e-5);
            assert_eq!(at(BOAT, p.0, p.1), 4.0);
        }
    }

    #[test]
    fn water_keeps_its_own_rules() {
        let sea = tile_center_global(crate::earth::lonlat_to_tile(-140.0, 0.0).0, crate::earth::lonlat_to_tile(-140.0, 0.0).1);
        assert_eq!(at("None", sea.0, sea.1), SWIM_SPEED);
        assert_eq!(at(BOAT, sea.0, sea.1), 4.0);
        let arena = crate::depths::Arena { place: 4, layout: 0 }.entry(0);
        assert_eq!(at("None", arena.0, arena.1), 1.0);
    }

    #[test]
    fn the_server_limit_never_drops_below_what_the_client_walked() {
        let v = crate::villages::VILLAGES[2].center();
        for (i, start) in [v, spot(TerrainType::TropicalRainforest, -62.0, -3.0), spot(TerrainType::City, -0.12, 51.5), spot(TerrainType::Mountain, 86.0, 30.0)].into_iter().enumerate() {
            for vehicle in ["None", HORSE] {
                for a in 0..32 {
                    let (sin, cos) = (f64::from(a) * 0.1963 + i as f64).sin_cos();
                    let (mut x, mut y) = start;
                    for _ in 0..60 {
                        let from = (x, y);
                        let mut walked = 0.0;
                        for _ in 0..6 {
                            let step = 10.0 * f64::from(at(vehicle, x, y)) / 60.0;
                            x += cos * step;
                            y += sin * step;
                            walked += step;
                        }
                        let allowed = 10.0 * f64::from(best_between(vehicle, from, (x, y))) * 0.1;
                        assert!(walked <= allowed + 1e-6, "{walked} > {allowed}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_coast_uses_the_faster_side() {
        let v = crate::villages::VILLAGES[0].center_tile();
        let shore = (0..200_000).map(|i| (v.0 + i, v.1)).find(|t| is_land_tile(t.0, t.1) && !is_land_tile(t.0 + 1, t.1)).unwrap();
        let (land, sea) = (tile_center_global(shore.0, shore.1), tile_center_global(shore.0 + 1, shore.1));
        assert!(best_between("None", land, sea) >= at("None", land.0, land.1));
        assert_eq!(best_between("None", sea, sea), SWIM_SPEED);
    }
}
