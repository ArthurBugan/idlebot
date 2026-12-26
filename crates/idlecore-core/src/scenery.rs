use crate::terrain::TerrainType;

pub const CHOP_HITS: u8 = 3;
pub const REGROW_SECS: u64 = 600;
pub const CHOP_REACH: f64 = 3.4;
pub const CHOP_YIELD: &[(&str, u32)] = &[(crate::crafting::WOOD, 2), (crate::crafting::STICK, 1)];
pub const SEED_CHANCE_PCT: u64 = 30;

pub fn tree_density(t: TerrainType) -> u32 {
    match t {
        TerrainType::TropicalRainforest => 230,
        TerrainType::Forest => 200,
        TerrainType::Taiga => 180,
        TerrainType::Grass => 35,
        TerrainType::Mountain => 30,
        TerrainType::Grassland => 22,
        TerrainType::Tundra => 18,
        TerrainType::Desert => 14,
        TerrainType::Water | TerrainType::City | TerrainType::Polluted => 0,
    }
}

fn mix32(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^ (h >> 16)
}

pub fn slot_noise(sx: i32, sy: i32, salt: u32) -> u32 {
    mix32((sx as u32).wrapping_mul(0x8da6_b343) ^ (sy as u32).wrapping_mul(0xd816_3841) ^ salt)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreeSpot {
    pub salt: u64,
    pub offset: (f32, f32),
}

pub fn tree_spot(sx: i32, sy: i32, terrain: TerrainType) -> Option<TreeSpot> {
    let density = tree_density(terrain);
    if density == 0 {
        return None;
    }
    let grove = slot_noise(sx.div_euclid(5), sy.div_euclid(5), 0x51ED_270B) % 1000;
    let scale = 0.35 + grove as f32 / 1000.0 * 1.4;
    let roll = slot_noise(sx, sy, 0xA54F_F53A) % 1000;
    if roll as f32 >= density as f32 * scale {
        return None;
    }
    if crate::landmarks::covers(sx, sy) {
        return None;
    }
    let salt = slot_noise(sx, sy, 0x3C6E_F372) as u64;
    let jx = (slot_noise(sx, sy, 0x1F83_D9AB) % 1000) as f32 / 1000.0 - 0.5;
    let jy = (slot_noise(sx, sy, 0x5BE0_CD19) % 1000) as f32 / 1000.0 - 0.5;
    let slot = crate::slots::SLOT_SIZE;
    Some(TreeSpot { salt, offset: (jx * slot * 0.6, jy * slot * 0.6) })
}

pub fn tree_at_slot(sx: i32, sy: i32) -> Option<TreeSpot> {
    let (q, r) = crate::slots::slot_tile(sx, sy);
    tree_spot(sx, sy, crate::earth::terrain_at_tile(q, r)?).filter(|_| !crate::bridges::landing(sx, sy))
}

pub const BUILT_OVER_SECS: u64 = 5 * 365 * 24 * 3600;

pub fn built_over(regrow_at: u64, now: u64) -> bool {
    regrow_at > now + BUILT_OVER_SECS
}

pub fn stump_key(sx: i32, sy: i32) -> u64 {
    ((sx as u32 as u64) << 32) | sy as u32 as u64
}

pub fn slot_of_stump(key: u64) -> (i32, i32) {
    ((key >> 32) as u32 as i32, key as u32 as i32)
}

pub fn trunk_offset_in_tile(sx: i32, sy: i32, spot: &TreeSpot) -> (f32, f32) {
    let (ox, oy) = crate::slots::slot_offset_in_tile(sx, sy);
    (ox + spot.offset.0, oy + spot.offset.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stump_keys_round_trip_and_differ() {
        assert_ne!(stump_key(1, 2), stump_key(2, 1));
        assert_ne!(stump_key(-1, 0), stump_key(0, -1));
        let k = stump_key(-5, 7);
        assert_eq!(((k >> 32) as u32) as i32, -5);
        assert_eq!((k as u32) as i32, 7);
    }

    #[test]
    fn forests_hold_trees_and_water_none() {
        let n = (0..40).flat_map(|x| (0..40).map(move |y| (x, y))).filter(|&(x, y)| tree_spot(x, y, TerrainType::Forest).is_some()).count();
        assert!(n > 100, "{n}");
        assert!((0..40).all(|x| tree_spot(x, 3, TerrainType::Water).is_none()));
    }

    #[test]
    fn a_stump_key_gives_back_its_slot() {
        for (x, y) in [(0, 0), (-5, 7), (123_456, -98_765), (i32::MIN, i32::MAX)] {
            assert_eq!(slot_of_stump(stump_key(x, y)), (x, y));
        }
    }
}
