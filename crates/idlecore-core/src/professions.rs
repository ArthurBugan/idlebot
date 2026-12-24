use crate::crafting::{self as cr, Recipe, Station};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Prof {
    Woodcutting = 0,
    Mining = 1,
    Farming = 2,
    Cooking = 3,
    Fishing = 4,
    Smithing = 5,
}

pub const ALL: [Prof; 6] = [Prof::Woodcutting, Prof::Mining, Prof::Farming, Prof::Cooking, Prof::Fishing, Prof::Smithing];
pub const MAX_LEVEL: u32 = 50;
pub const XP_PER_ACTION_XP: u64 = 2;
pub const COOK_ACTION: &str = "craft_cook";
pub const SMITH_ACTION: &str = "craft_smith";
pub const BENCH_ACTION: &str = "craft_bench";
pub const TEND_XP: u64 = 6;

pub const NEEDS: [(&str, Prof, u32); 25] = [
    ("rice_bowl", Prof::Cooking, 3),
    ("salad", Prof::Cooking, 4),
    ("pumpkin_soup", Prof::Cooking, 5),
    ("vegetable_mix", Prof::Cooking, 6),
    ("meat_skewer", Prof::Cooking, 7),
    ("maki_sushi", Prof::Cooking, 8),
    ("fish_stew", Prof::Cooking, 10),
    ("strawberry_tart", Prof::Cooking, 12),
    ("blueberry_tart", Prof::Cooking, 12),
    ("farm_omelette", Prof::Cooking, 14),
    ("cake", Prof::Cooking, 16),
    ("fish_pie", Prof::Cooking, 18),
    ("hunter_stew", Prof::Cooking, 22),
    ("honey_roast", Prof::Cooking, 26),
    ("harvest_cauldron", Prof::Cooking, 30),
    ("creamy_salmon", Prof::Cooking, 34),
    ("herb_tuna", Prof::Cooking, 38),
    ("mushroom_risotto", Prof::Cooking, 41),
    ("jungle_feast", Prof::Cooking, 44),
    ("glacier_sashimi", Prof::Cooking, 47),
    ("golden_banquet", Prof::Cooking, 50),
    ("metal_parts", Prof::Smithing, 3),
    ("iron_ingot", Prof::Smithing, 3),
    ("gold_ingot", Prof::Smithing, 10),
    ("anvil", Prof::Smithing, 2),
];

impl Prof {
    pub fn from_u8(v: u8) -> Option<Prof> {
        ALL.get(v as usize).copied()
    }

    pub fn label(self) -> &'static str {
        match self {
            Prof::Woodcutting => "Lenhador",
            Prof::Mining => "Mineração",
            Prof::Farming => "Agricultura",
            Prof::Cooking => "Culinária",
            Prof::Fishing => "Pesca",
            Prof::Smithing => "Forja",
        }
    }

    pub fn perk_label(self) -> &'static str {
        match self {
            Prof::Woodcutting => "madeira extra",
            Prof::Mining => "minério extra",
            Prof::Farming => "colheita dupla",
            Prof::Cooking => "porção extra",
            Prof::Fishing => "peixe raro",
            Prof::Smithing => "economiza material",
        }
    }

    pub fn of_action(action: &str) -> Option<Prof> {
        match action {
            "chop" | "harvest_tree" | "gather_log" | "shake_tree" => Some(Prof::Woodcutting),
            "mine" | "chip_rock" | "dig" => Some(Prof::Mining),
            "plant" | "till" | "water" | "harvest" | "plant_tree" | "plant_grass" | "gather" | "forage" => Some(Prof::Farming),
            COOK_ACTION => Some(Prof::Cooking),
            "fish" => Some(Prof::Fishing),
            SMITH_ACTION | BENCH_ACTION => Some(Prof::Smithing),
            _ => None,
        }
    }
}

pub fn craft_action(station: Station) -> &'static str {
    match station {
        Station::Kitchen | Station::Campfire => COOK_ACTION,
        Station::Anvil | Station::Furnace => SMITH_ACTION,
        Station::Workbench => BENCH_ACTION,
        Station::Hand => "craft",
    }
}

pub fn xp_to_reach(level: u32) -> u64 {
    let l = level.clamp(1, MAX_LEVEL) as u64 - 1;
    15 * l * l
}

pub fn level_for(xp: u64) -> u32 {
    let mut lvl = 1;
    while lvl < MAX_LEVEL && xp >= xp_to_reach(lvl + 1) {
        lvl += 1;
    }
    lvl
}

pub fn progress(xp: u64) -> (u32, u64, u64) {
    let lvl = level_for(xp);
    if lvl >= MAX_LEVEL {
        return (lvl, 0, 0);
    }
    let base = xp_to_reach(lvl);
    (lvl, xp - base, xp_to_reach(lvl + 1) - base)
}

pub fn perk_pct(prof: Prof, level: u32) -> u64 {
    let l = level.min(MAX_LEVEL) as u64;
    match prof {
        Prof::Woodcutting | Prof::Mining | Prof::Cooking => l,
        Prof::Farming => l * 3 / 2,
        Prof::Fishing => l / 2,
        Prof::Smithing => l * 4 / 5,
    }
}

pub fn perk_hits(prof: Prof, level: u32, roll: u64) -> bool {
    roll % 100 < perk_pct(prof, level)
}

pub fn lesson_xp(r: &Recipe) -> u64 {
    requirement(r).map_or(0, |(_, need)| 2 * u64::from(need))
}

pub fn requirement(r: &Recipe) -> Option<(Prof, u32)> {
    if let Some((_, prof, need)) = NEEDS.iter().find(|n| n.0 == r.id) {
        return Some((*prof, *need));
    }
    let uses = |item: &str| r.inputs.iter().any(|(i, _)| *i == item);
    let material = crate::materials::index_of(r.name).map_or(0, |i| crate::materials::SMITH_NEEDS[i]);
    if r.station == Station::Anvil && material > 0 {
        Some((Prof::Smithing, material))
    } else if uses(cr::GOLD_INGOT) {
        Some((Prof::Smithing, 12))
    } else if uses(cr::IRON_INGOT) && r.station == Station::Anvil {
        Some((Prof::Smithing, 5))
    } else if r.station == Station::Kitchen && r.inputs.len() >= 3 {
        Some((Prof::Cooking, 4))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_grow_quadratically_and_cap() {
        assert_eq!(level_for(0), 1);
        assert_eq!(level_for(14), 1);
        assert_eq!(level_for(15), 2);
        assert_eq!(level_for(xp_to_reach(10)), 10);
        assert_eq!(level_for(xp_to_reach(10) - 1), 9);
        assert_eq!(level_for(u64::MAX / 2), MAX_LEVEL);
        assert_eq!(progress(20), (2, 5, 45));
        assert_eq!(progress(u64::MAX / 2).0, MAX_LEVEL);
    }

    #[test]
    fn actions_map_to_the_right_craft() {
        assert_eq!(Prof::of_action("harvest_tree"), Some(Prof::Woodcutting));
        assert_eq!(Prof::of_action("mine"), Some(Prof::Mining));
        assert_eq!(Prof::of_action("harvest"), Some(Prof::Farming));
        assert_eq!(Prof::of_action("fish"), Some(Prof::Fishing));
        assert_eq!(Prof::of_action(craft_action(Station::Campfire)), Some(Prof::Cooking));
        assert_eq!(Prof::of_action(craft_action(Station::Anvil)), Some(Prof::Smithing));
        assert_eq!(Prof::of_action(craft_action(Station::Hand)), None);
        assert_eq!(Prof::of_action("roamer_kill"), None);
        assert_eq!(Prof::of_action(craft_action(Station::Workbench)), Some(Prof::Smithing));
        assert_eq!(Prof::of_action("forage"), Some(Prof::Farming));
        assert_eq!(Prof::of_action("dig"), Some(Prof::Mining));
    }

    fn unlocks(prof: Prof) -> Vec<(u32, u64)> {
        let mut all: Vec<(u32, u64)> = cr::RECIPES.iter().filter(|r| requirement(r).is_some_and(|n| n.0 == prof)).map(|r| (requirement(r).unwrap().1, lesson_xp(r))).collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    #[test]
    fn something_new_opens_all_the_way_up() {
        for (prof, last) in [(Prof::Cooking, 50), (Prof::Smithing, 48)] {
            let all = unlocks(prof);
            assert_eq!(all.last().unwrap().0, last);
            assert!(all.windows(2).all(|w| w[1].0 - w[0].0 <= 8), "{prof:?} {all:?}");
            for w in all.windows(2) {
                let craft = crate::professions::XP_PER_ACTION_XP * 3 + w[0].1;
                let crafts = (xp_to_reach(w[1].0) - xp_to_reach(w[0].0)).div_ceil(craft);
                assert!(crafts <= 120, "{prof:?} {} -> {}: {crafts}", w[0].0, w[1].0);
            }
        }
    }

    #[test]
    fn perks_scale_and_stay_below_certainty() {
        for p in ALL {
            assert_eq!(perk_pct(p, 0), 0);
            assert!(perk_pct(p, MAX_LEVEL) < 100, "{p:?}");
            assert!(perk_pct(p, 20) >= perk_pct(p, 10));
        }
        assert!(!perk_hits(Prof::Mining, 10, 10));
        assert!(perk_hits(Prof::Mining, 10, 9));
        for (i, p) in ALL.iter().enumerate() {
            assert_eq!(Prof::from_u8(i as u8), Some(*p));
        }
        assert_eq!(Prof::from_u8(6), None);
    }

    #[test]
    fn advanced_recipes_need_craft_levels() {
        let gold = cr::RECIPES.iter().find(|r| r.inputs.iter().any(|(i, _)| *i == cr::GOLD_INGOT)).unwrap();
        assert_eq!(requirement(gold), Some((Prof::Smithing, 12)));
        assert_eq!(requirement(cr::recipe("obsidian_bow").unwrap()), Some((Prof::Smithing, 48)));
        assert!(NEEDS.iter().all(|n| cr::recipe(n.0).is_some() && (1..=MAX_LEVEL).contains(&n.2)));
        let stew = cr::recipe("fish_stew").unwrap();
        assert_eq!(requirement(stew), Some((Prof::Cooking, 10)));
        assert_eq!(requirement(cr::recipe("rope").unwrap()), None);
        assert_eq!(requirement(cr::recipe("baked_potato").unwrap()), None);
    }
}
