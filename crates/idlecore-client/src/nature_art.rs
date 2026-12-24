use bevy::prelude::*;
use idlecore_core::earth::Biome;
use idlecore_core::terrain::TerrainType;

pub const TEXEL: f32 = crate::player::PLAYER_SIZE / 32.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TreeStyle {
    Broadleaf,
    DarkBroadleaf,
    Pine,
    SnowPine,
    Autumn,
    Palm,
    Dead,
    Deep,
}

const T: &str = "models/Objects/Tree/Common/Shadow/";

pub struct TreeArt {
    pub style: TreeStyle,
    pub key: &'static str,
    pub file: &'static str,
    pub x: u32,
    pub y: u32,
    pub hit: Option<(&'static str, u32)>,
    pub stump: (&'static str, u32, u32),
}

const fn t(
    style: TreeStyle,
    key: &'static str,
    file: &'static str,
    x: u32,
    y: u32,
    hit: Option<(&'static str, u32)>,
    stump: (&'static str, u32, u32),
) -> TreeArt {
    TreeArt { style, key, file, x, y, hit, stump }
}

const MAHOGANY_ANIM: &str = "Mahogany_Tree_Animation.png";
const MAPLE_ANIM: &str = "Maple_Tree_Animation.png";
const PINE_ANIM: &str = "Pine_Tree_Animation.png";
const BIRCH_ANIM: &str = "Birch_Tree_Animation.png";
const MAHOGANY_STUMP: (&str, u32, u32) = (MAHOGANY_ANIM, 0, 5 * 48);
const MAPLE_STUMP: (&str, u32, u32) = (MAPLE_ANIM, 0, 5 * 48);
const PINE_STUMP: (&str, u32, u32) = (PINE_ANIM, 0, 3 * 48);
const BIRCH_STUMP: (&str, u32, u32) = (BIRCH_ANIM, 0, 2 * 48);
const PALM: &str = "../../../../Crops/Fruits_Tree/Summer/Coconut_tree.png";
const PALM_STUMP: (&str, u32, u32) = (PALM, 256, 0);

pub const TREE_SPRITES: [TreeArt; 16] = [
    t(TreeStyle::Broadleaf, "scn_broad_0", "Mahogany_Tree.png", 96, 0, Some((MAHOGANY_ANIM, 1)), MAHOGANY_STUMP),
    t(TreeStyle::Broadleaf, "scn_broad_1", "Maple_Tree.png", 0, 48, Some((MAPLE_ANIM, 1)), MAPLE_STUMP),
    t(TreeStyle::Broadleaf, "scn_broad_2", "Birch_Tree.png", 96, 0, Some((BIRCH_ANIM, 1)), BIRCH_STUMP),
    t(TreeStyle::DarkBroadleaf, "scn_dark_0", "Mahogany_Tree.png", 192, 0, Some((MAHOGANY_ANIM, 4)), MAHOGANY_STUMP),
    t(TreeStyle::DarkBroadleaf, "scn_dark_1", "Maple_Tree.png", 128, 48, Some((MAPLE_ANIM, 4)), MAPLE_STUMP),
    t(TreeStyle::Pine, "scn_pine_0", "Pine_Tree.png", 96, 0, Some((PINE_ANIM, 1)), PINE_STUMP),
    t(TreeStyle::SnowPine, "scn_snow_0", "Pine_Tree.png", 128, 0, None, PINE_STUMP),
    t(TreeStyle::SnowPine, "scn_snow_1", "Birch_Tree.png", 160, 0, None, BIRCH_STUMP),
    t(TreeStyle::Autumn, "scn_autumn_0", "Maple_Tree.png", 64, 48, Some((MAPLE_ANIM, 2)), MAPLE_STUMP),
    t(TreeStyle::Autumn, "scn_autumn_1", "Mahogany_Tree.png", 128, 0, Some((MAHOGANY_ANIM, 2)), MAHOGANY_STUMP),
    t(TreeStyle::Dead, "scn_dead_0", "Pine_Tree.png", 160, 0, Some((PINE_ANIM, 2)), PINE_STUMP),
    t(TreeStyle::Dead, "scn_dead_1", "Maple_Tree.png", 192, 48, Some((MAPLE_ANIM, 6)), MAPLE_STUMP),
    t(TreeStyle::Deep, "scn_deep_0", "../../Deep_Forest/Tree.png", 64, 0, None, MAHOGANY_STUMP),
    t(TreeStyle::Deep, "scn_deep_1", "../../Deep_Forest/Tree.png", 64, 48, None, MAHOGANY_STUMP),
    t(TreeStyle::Palm, "scn_palm_0", PALM, 160, 0, None, PALM_STUMP),
    t(TreeStyle::Palm, "scn_palm_1", PALM, 32, 0, None, PALM_STUMP),
];

pub const TREE_HIT_FRAMES: u32 = 4;
pub const LOGS_KEY: &str = "scn_logs";
pub const LOGS_PATH: &str = "models/Objects/Tree/TREE_TRUNKS_copiar.png";

pub fn hit_key(key: &str, frame: u32) -> String {
    format!("{key}_hit_{frame}")
}

pub fn stump_key(key: &str) -> String {
    format!("{key}_stump")
}

pub fn tree_sprite_path(file: &str) -> String {
    let full = format!("{T}{file}");
    let mut parts: Vec<&str> = Vec::new();
    for p in full.split('/') {
        if p == ".." {
            parts.pop();
        } else {
            parts.push(p);
        }
    }
    parts.join("/")
}

pub fn tree_key(style: TreeStyle, salt: u64) -> &'static str {
    let keys: Vec<&'static str> = TREE_SPRITES.iter().filter(|t| t.style == style).map(|t| t.key).collect();
    keys[(salt as usize / 7) % keys.len()]
}

pub const TREE_SIZE: Vec2 = Vec2::new(32.0 * TEXEL, 48.0 * TEXEL);

pub fn tree_style(biome: Option<Biome>, salt: u64) -> TreeStyle {
    let roll = salt % 10;
    match biome {
        Some(Biome::Forest) => match roll {
            0..=2 => TreeStyle::Pine,
            3 => TreeStyle::Deep,
            _ => TreeStyle::DarkBroadleaf,
        },
        Some(Biome::Rainforest) => match roll {
            0..=3 => TreeStyle::Palm,
            4..=6 => TreeStyle::Deep,
            _ => TreeStyle::DarkBroadleaf,
        },
        Some(Biome::Grassland) => if roll < 4 { TreeStyle::Autumn } else { TreeStyle::Broadleaf },
        Some(Biome::Desert) => if roll < 7 { TreeStyle::Dead } else { TreeStyle::Palm },
        Some(Biome::Taiga) => if roll < 3 { TreeStyle::SnowPine } else { TreeStyle::Pine },
        Some(Biome::Tundra | Biome::PolarIce) => if roll < 8 { TreeStyle::SnowPine } else { TreeStyle::Dead },
        Some(Biome::Mountain) => if roll < 5 { TreeStyle::SnowPine } else { TreeStyle::Pine },
        _ => if roll < 2 { TreeStyle::DarkBroadleaf } else { TreeStyle::Broadleaf },
    }
}

pub fn terrain_biome(t: TerrainType) -> Option<Biome> {
    Some(match t {
        TerrainType::Grass => Biome::Grass,
        TerrainType::Forest => Biome::Forest,
        TerrainType::Desert => Biome::Desert,
        TerrainType::Tundra => Biome::Tundra,
        TerrainType::Taiga => Biome::Taiga,
        TerrainType::Grassland => Biome::Grassland,
        TerrainType::TropicalRainforest => Biome::Rainforest,
        TerrainType::Mountain => Biome::Mountain,
        TerrainType::Water | TerrainType::City | TerrainType::Polluted => return None,
    })
}

pub struct SceneryTree {
    pub style: TreeStyle,
    pub salt: u64,
    pub offset: Vec2,
}

pub fn scenery_tree(sx: i32, sy: i32, terrain: TerrainType) -> Option<SceneryTree> {
    let spot = idlecore_core::scenery::tree_spot(sx, sy, terrain).filter(|_| !idlecore_core::bridges::landing(sx, sy))?;
    let style = tree_style(terrain_biome(terrain), spot.salt);
    Some(SceneryTree { style, salt: spot.salt, offset: Vec2::new(spot.offset.0, spot.offset.1) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_style_has_a_sprite_on_disk() {
        for style in [
            TreeStyle::Broadleaf,
            TreeStyle::DarkBroadleaf,
            TreeStyle::Pine,
            TreeStyle::SnowPine,
            TreeStyle::Autumn,
            TreeStyle::Palm,
            TreeStyle::Dead,
            TreeStyle::Deep,
        ] {
            assert!(!tree_key(style, 3).is_empty());
        }
        for t in TREE_SPRITES {
            for file in [Some(t.file), t.hit.map(|h| h.0), Some(t.stump.0)].into_iter().flatten() {
                let p = tree_sprite_path(file);
                assert!(crate::skins::exists_exact_case(&p), "{p}");
            }
        }
        assert!(crate::skins::exists_exact_case(LOGS_PATH));
    }
}
