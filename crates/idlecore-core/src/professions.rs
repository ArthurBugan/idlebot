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
            "mine" | "chip_rock" => Some(Prof::Mining),
            "plant" | "till" | "water" | "harvest" | "plant_tree" => Some(Prof::Farming),
            COOK_ACTION => Some(Prof::Cooking),
            "fish" => Some(Prof::Fishing),
            SMITH_ACTION => Some(Prof::Smithing),
            _ => None,
        }
    }
}

pub fn craft_action(station: Station) -> &'static str {
    match station {
        Station::Kitchen | Station::Campfire => COOK_ACTION,
        Station::Anvil | Station::Furnace => SMITH_ACTION,
        _ => "craft",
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

pub fn requirement(r: &Recipe) -> Option<(Prof, u32)> {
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
        let stew = cr::recipe("fish_stew").unwrap();
        assert_eq!(requirement(stew), Some((Prof::Cooking, 4)));
        assert_eq!(requirement(cr::recipe("rope").unwrap()), None);
        assert_eq!(requirement(cr::recipe("baked_potato").unwrap()), None);
    }
}
