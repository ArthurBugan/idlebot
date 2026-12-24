use crate::earth::{biome_at_tile, temperature_at_lat, tile_lonlat, Biome};
use crate::scenery::slot_noise;

pub const FRONT_TILES: i32 = 160;
pub const FRONT_SECS: u64 = 1_200;
pub const RAIN_BITE_PCT: u64 = 70;
const COLD: f32 = -0.1;
const SALT: u32 = 0x5EA7_4E12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Sky {
    #[default]
    Clear,
    Rain,
    Snow,
}

impl Sky {
    pub fn label(self) -> &'static str {
        match self {
            Sky::Clear => "Céu limpo",
            Sky::Rain => "Chuva",
            Sky::Snow => "Neve",
        }
    }
}

pub fn wet_pct(b: Biome) -> u32 {
    match b {
        Biome::Rainforest => 45,
        Biome::PolarIce => 40,
        Biome::Tundra | Biome::Taiga => 35,
        Biome::Water | Biome::Forest | Biome::Mountain => 30,
        Biome::Grass | Biome::City | Biome::Lake => 25,
        Biome::Grassland => 20,
        Biome::Desert => 4,
    }
}

pub fn front_of(q: i32, r: i32) -> (i32, i32) {
    (q.div_euclid(FRONT_TILES), r.div_euclid(FRONT_TILES))
}

fn sky_of(front: (i32, i32), turn: u64) -> Sky {
    let mid = (front.0 * FRONT_TILES + FRONT_TILES / 2, front.1 * FRONT_TILES + FRONT_TILES / 2);
    let Some(biome) = biome_at_tile(mid.0, mid.1) else { return Sky::Clear };
    let roll = slot_noise(front.0, front.1, SALT ^ (turn as u32).wrapping_mul(0x9E37_79B9)) % 100;
    if roll >= wet_pct(biome) {
        Sky::Clear
    } else if temperature_at_lat(tile_lonlat(mid.0, mid.1).1) < COLD || matches!(biome, Biome::PolarIce | Biome::Tundra) {
        Sky::Snow
    } else {
        Sky::Rain
    }
}

pub fn at(q: i32, r: i32, now_secs: u64) -> Sky {
    if crate::depths::inside_tile(q, r) {
        return Sky::Clear;
    }
    sky_of(front_of(q, r), now_secs / FRONT_SECS)
}

pub fn bite_ms(ms: u64, sky: Sky) -> u64 {
    if sky == Sky::Rain { ms * RAIN_BITE_PCT / 100 } else { ms }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn share(q: i32, r: i32, want: Sky) -> usize {
        (0..400).filter(|t| at(q, r, t * FRONT_SECS) == want).count()
    }

    #[test]
    fn every_village_sees_rain_and_sun_but_never_snow() {
        for v in &crate::villages::VILLAGES {
            let (q, r) = v.center_tile();
            let rain = share(q, r, Sky::Rain);
            assert!((50..200).contains(&rain), "{} {rain}", v.name);
            assert_eq!(share(q, r, Sky::Snow), 0, "{}", v.name);
        }
    }

    #[test]
    fn it_snows_in_the_far_north_and_almost_never_rains_in_the_desert() {
        let (q, r) = crate::earth::lonlat_to_tile(-42.0, 75.0);
        assert!(share(q, r, Sky::Snow) > 80 && share(q, r, Sky::Rain) == 0);
        let (q, r) = crate::earth::lonlat_to_tile(10.0, 24.0);
        assert!(share(q, r, Sky::Rain) < 40);
    }

    #[test]
    fn the_weather_holds_for_one_turn_and_over_one_front() {
        let (q, r) = crate::villages::VILLAGES[0].center_tile();
        let (a, b) = front_of(q, r);
        for t in 0..50 {
            let now = at(a * FRONT_TILES, b * FRONT_TILES, t * FRONT_SECS);
            assert_eq!(at(a * FRONT_TILES + FRONT_TILES - 1, b * FRONT_TILES + 9, t * FRONT_SECS + FRONT_SECS - 1), now);
        }
    }

    #[test]
    fn fish_bite_sooner_in_the_rain() {
        assert_eq!((bite_ms(1_000, Sky::Rain), bite_ms(1_000, Sky::Clear), bite_ms(1_000, Sky::Snow)), (700, 1_000, 1_000));
    }
}
