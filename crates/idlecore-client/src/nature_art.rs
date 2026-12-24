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

pub const TREES: [(TreeStyle, &str); 17] = [
    (TreeStyle::Broadleaf, "scn_broad_0"),
    (TreeStyle::Broadleaf, "scn_broad_1"),
    (TreeStyle::Broadleaf, "scn_broad_2"),
    (TreeStyle::DarkBroadleaf, "scn_dark_0"),
    (TreeStyle::DarkBroadleaf, "scn_dark_1"),
    (TreeStyle::Pine, "scn_pine_0"),
    (TreeStyle::Pine, "scn_pine_1"),
    (TreeStyle::SnowPine, "scn_snow_0"),
    (TreeStyle::SnowPine, "scn_snow_1"),
    (TreeStyle::Autumn, "scn_autumn_0"),
    (TreeStyle::Autumn, "scn_autumn_1"),
    (TreeStyle::Dead, "scn_dead_0"),
    (TreeStyle::Dead, "scn_dead_1"),
    (TreeStyle::Deep, "scn_deep_0"),
    (TreeStyle::Deep, "scn_deep_1"),
    (TreeStyle::Palm, "scn_palm_0"),
    (TreeStyle::Palm, "scn_palm_1"),
];

pub const TREE_HIT_FRAMES: u32 = 4;
pub const LOGS_KEY: &str = "scn_logs";

pub fn hit_key(key: &str, frame: u32) -> String {
    format!("{key}_hit_{frame}")
}

pub fn stump_key(key: &str) -> String {
    format!("{key}_stump")
}

pub fn tree_key(style: TreeStyle, salt: u64) -> &'static str {
    let keys: Vec<&'static str> = TREES.iter().filter(|t| t.0 == style).map(|t| t.1).collect();
    keys[(salt as usize / 7) % keys.len()]
}

pub fn drawn_size(key: &str) -> Vec2 {
    crate::art::size(key) * TEXEL
}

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
        assert!(crate::art::find(LOGS_KEY).is_some());
    }

    #[test]
    fn hit_frames_match_the_tree_and_stumps_are_lower() {
        for (_, key) in TREES {
            let full = drawn_size(key);
            for f in 0..TREE_HIT_FRAMES {
                assert_eq!(drawn_size(&hit_key(key, f)), full, "{key} {f}");
            }
            let stump = drawn_size(&stump_key(key));
            assert!(stump.x == full.x && stump.y < full.y * 0.5, "{key}");
        }
    }
}
