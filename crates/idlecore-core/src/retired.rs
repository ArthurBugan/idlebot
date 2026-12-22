use crate::blueprints::SCROLL_PREFIX;
use crate::crafting::{BONE, METAL_PART, STONE, WOOD};

pub const CAPITAL_CORE: &str = "CapitalCore";
pub const CAPITAL_GOLD: u64 = 300;
pub const CAPITAL_LEVEL_GOLD: u64 = 100;
pub const CORE_GOLD: u64 = 40;
pub const SCROLL_GOLD: u64 = 40;
pub const CLAIM_COST: [(&str, u64); 2] = [(WOOD, 5), (STONE, 3)];

pub fn building_cost(kind: &str) -> &'static [(&'static str, u64)] {
    match kind {
        "BoneBarricade" => &[(BONE, 6)],
        "ArrowTower" => &[(WOOD, 8), (STONE, 4), (METAL_PART, 1)],
        "Ballista" => &[(WOOD, 6), (METAL_PART, 4), (BONE, 8)],
        "WoodWall" => &[(WOOD, 5)],
        "IronWall" => &[(METAL_PART, 6), (STONE, 4)],
        "LanternTower" => &[(WOOD, 4), (BONE, 6)],
        "CoconutTower" => &[(WOOD, 6), (METAL_PART, 3)],
        "FrostTower" => &[(STONE, 6), (BONE, 4)],
        "SpikeTrap" => &[(BONE, 4)],
        "WebTrap" => &[(WOOD, 3)],
        "FireTrap" => &[(WOOD, 3), (BONE, 3)],
        _ => &[],
    }
}

pub fn invested_xp(level: u8, bucket: u64) -> u64 {
    (1..u64::from(level.clamp(1, 5))).map(|l| 100 * l * l).sum::<u64>() + bucket
}

pub fn capital_gold(level: u32) -> u64 {
    CAPITAL_GOLD + CAPITAL_LEVEL_GOLD * u64::from(level.saturating_sub(1))
}

pub fn item_gold(item: &str) -> Option<u64> {
    if item == CAPITAL_CORE {
        return Some(CORE_GOLD);
    }
    let id = item.strip_prefix(SCROLL_PREFIX)?;
    (id == "capital_core" || id.starts_with("build:")).then_some(SCROLL_GOLD)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_old_building_gives_its_full_price_back() {
        for kind in ["BoneBarricade", "ArrowTower", "Ballista", "WoodWall", "IronWall", "LanternTower", "CoconutTower", "FrostTower", "SpikeTrap", "WebTrap", "FireTrap"] {
            assert!(!building_cost(kind).is_empty(), "{kind}");
        }
        assert!(building_cost(crate::housing::CHEST).is_empty(), "chests stay in the game");
    }

    #[test]
    fn invested_xp_adds_the_finished_levels_and_the_rest() {
        assert_eq!(invested_xp(0, 0), 0);
        assert_eq!(invested_xp(1, 40), 40);
        assert_eq!(invested_xp(3, 7), 100 + 400 + 7);
        assert_eq!(invested_xp(5, 0), invested_xp(9, 0));
    }

    #[test]
    fn stronger_capitals_pay_more() {
        assert_eq!(capital_gold(0), 300);
        assert_eq!(capital_gold(1), 300);
        assert_eq!(capital_gold(4), 600);
    }

    #[test]
    fn only_items_that_left_the_game_turn_into_gold() {
        assert_eq!(item_gold("CapitalCore"), Some(CORE_GOLD));
        assert_eq!(item_gold("Scroll:build:ArrowTower"), Some(SCROLL_GOLD));
        assert_eq!(item_gold("Scroll:capital_core"), Some(SCROLL_GOLD));
        for b in crate::blueprints::all() {
            assert_eq!(item_gold(&crate::blueprints::scroll_item(b.id)), None, "{}", b.id);
        }
        assert_eq!(item_gold("Wood"), None);
    }
}
