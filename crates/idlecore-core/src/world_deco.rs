use crate::terrain::TerrainType;

const CELLS: i32 = crate::slots::SLOTS_PER_TILE;

pub const GARNISH_ONE_IN: u64 = 45;
pub const CRITTER_ONE_IN: u64 = 220;

pub fn garnish(terrain: TerrainType) -> &'static [&'static str] {
    match terrain {
        TerrainType::Grass => &[
            "flowers_pink", "flowers_purple", "flower_white", "blue_bush", "bush", "mush_tan", "tuft", "tuft",
        ],
        TerrainType::Grassland => &["tuft_dry", "tuft_dry", "flower_white_dry", "pebbles", "bush_dry"],
        TerrainType::Forest => &[
            "bush_forest", "mush_tan_forest", "mush_tan2_forest", "leaf_spray_forest", "pebbles_forest", "tuft",
        ],
        TerrainType::TropicalRainforest => &["bush_jungle", "leaf_spray_jungle", "mush_tan2_jungle", "flowers_pink"],
        TerrainType::Desert => &["pebbles_stone_desert", "pebbles_desert", "driftwood"],
        TerrainType::Tundra => &["sparkle_frost", "pebbles_frost"],
        TerrainType::Taiga => &["mush_blue", "mush_baby2", "sparkle_taiga", "pebbles_forest"],
        TerrainType::Mountain => &["pebbles_stone", "mush_baby", "pebbles"],
        TerrainType::Polluted => &["pebbles_burnt", "pebbles_toxic", "droplet_toxic"],
        TerrainType::Water | TerrainType::City => &[],
    }
}

pub fn critters(terrain: TerrainType) -> &'static [&'static str] {
    match terrain {
        TerrainType::Grass => &["butterfly", "bee"],
        TerrainType::Grassland => &["bee"],
        TerrainType::Forest => &["monarch"],
        TerrainType::TropicalRainforest => &["butterfly"],
        _ => &[],
    }
}

pub fn wildlife(terrain: TerrainType) -> &'static [&'static str] {
    match terrain {
        TerrainType::Grass => &["rabbit", "crow", "duck", "rabbit"],
        TerrainType::Grassland => &["deer", "rabbit", "crow"],
        TerrainType::Forest => &["deer", "rabbit", "fox", "frog"],
        TerrainType::TropicalRainforest => &["capybara", "frog", "turtle"],
        TerrainType::Desert => &["crow", "turtle"],
        TerrainType::Tundra => &["penguin"],
        TerrainType::Taiga => &["deer", "fox", "rabbit"],
        TerrainType::Mountain => &["goat", "goat", "crow"],
        TerrainType::Polluted => &["crow"],
        TerrainType::Water | TerrainType::City => &[],
    }
}

fn mix(mut h: u64) -> u64 {
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^ (h >> 33)
}

#[derive(Clone, Debug, PartialEq)]
pub struct DecoRoll {
    pub kind: &'static str,
    pub slot_x: i32,
    pub slot_y: i32,
    pub jitter_x: f32,
    pub jitter_y: f32,
}

pub fn roll_tile(q: i32, r: i32, terrain: TerrainType) -> Vec<DecoRoll> {
    let g = garnish(terrain);
    let c = critters(terrain);
    let mut out = Vec::new();
    for i in 0..CELLS {
        for j in 0..CELLS {
            let (sx, sy) = (q * CELLS + i, r * CELLS + j);
            let h = mix(((sx as u32 as u64) << 32) ^ (sy as u32 as u64) ^ 0xDEC0_0DE5);
            let kind = if !c.is_empty() && h % CRITTER_ONE_IN == 0 {
                c[((h >> 12) % c.len() as u64) as usize]
            } else if !g.is_empty() && (h >> 7) % GARNISH_ONE_IN == 0 {
                g[((h >> 20) % g.len() as u64) as usize]
            } else {
                continue;
            };
            let jx = ((h >> 40) % 61) as f32 / 100.0 - 0.3;
            let jy = ((h >> 48) % 61) as f32 / 100.0 - 0.3;
            out.push(DecoRoll { kind, slot_x: sx, slot_y: sy, jitter_x: jx, jitter_y: jy });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rolls_are_deterministic_and_sparse() {
        let a = roll_tile(120, -45, TerrainType::Grass);
        assert_eq!(a, roll_tile(120, -45, TerrainType::Grass));
        let mut total = 0;
        for q in 0..60 {
            total += roll_tile(q, 7, TerrainType::Forest).len();
        }
        let per_tile = total as f32 / 60.0;
        assert!((0.1..0.9).contains(&per_tile), "{per_tile}");
        assert!(roll_tile(3, 3, TerrainType::Water).is_empty());
        assert!(roll_tile(3, 3, TerrainType::City).is_empty());
    }

    #[test]
    fn rolls_stay_inside_their_tile() {
        for d in roll_tile(-9, 14, TerrainType::Grass) {
            assert_eq!(crate::slots::slot_tile(d.slot_x, d.slot_y), (-9, 14));
            assert!(d.jitter_x.abs() <= 0.3 && d.jitter_y.abs() <= 0.3);
        }
    }
}
