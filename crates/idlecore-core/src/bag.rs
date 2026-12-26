use std::cmp::Reverse;

use crate::action_combat::{SLOT_CHARM, SLOT_WEAPON};
use crate::blueprints::SCROLL_PREFIX;
use crate::crafting::{self as cr, Station};
use crate::upgrade::GRADES;

pub const CHEST_KINDS: usize = 96;
pub const TOSS_GAP: f64 = 1.2;
pub const TOSS_BAR_SECS: u64 = 5;
pub const TOSS_LIFETIME_SECS: u64 = 600;
pub const TOSS_MAX: usize = 40;
const TOSS_MARK: char = '-';
pub const GEAR_PREFIX: &str = "gear:";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Category {
    Weapon,
    Armor,
    Charm,
    Tool,
    Ammo,
    Food,
    Station,
    Arcane,
    Material,
    Seed,
    Scroll,
    Other,
}

pub fn gear_category(slot: u8) -> Category {
    match slot {
        SLOT_WEAPON => Category::Weapon,
        SLOT_CHARM => Category::Charm,
        _ => Category::Armor,
    }
}

pub fn category(item: &str) -> Category {
    let ingredient = || {
        cr::used_in(item).next().is_some()
            || crate::housing::PIECES.iter().any(|p| p.cost.iter().any(|c| c.0 == item))
    };
    match item {
        i if i.starts_with(SCROLL_PREFIX) => Category::Scroll,
        i if crate::upgrade::grade_of_item(i).is_some() => Category::Arcane,
        i if Station::of_item(i).is_some() => Category::Station,
        cr::ARROW | cr::BAIT => Category::Ammo,
        cr::TONIC => Category::Food,
        cr::RETURN_SCROLL => Category::Scroll,
        crate::livestock::FEED | crate::livestock::WOOL | crate::makers::CLOTH => Category::Material,
        i if crate::livestock::breed(i).is_some() => Category::Station,
        cr::WATERING_CAN | cr::FISHING_ROD | cr::PICKAXE | cr::AXE | cr::SHOVEL | cr::HOE => Category::Tool,
        i if i == cr::SEED || crate::farming::crop_of_seed(i).is_some() => Category::Seed,
        i if cr::heal_of(i).is_some() => Category::Food,
        cr::GRASS | cr::LOG => Category::Material,
        _ if ingredient() => Category::Material,
        _ => Category::Other,
    }
}

pub fn tier(item: &str) -> u32 {
    if let Some(g) = crate::upgrade::grade_of_item(item) {
        return GRADES.iter().position(|x| *x == g).unwrap_or(0) as u32;
    }
    if crate::landmarks::relic_label(item).is_some() {
        return 9;
    }
    match item {
        cr::GOLD_INGOT => 8,
        cr::GOLD_ORE => 7,
        cr::IRON_INGOT => 6,
        cr::IRON_ORE => 5,
        cr::COPPER_INGOT => 4,
        cr::COPPER_ORE => 3,
        cr::METAL_PART => 2,
        cr::COAL => 1,
        i => cr::heal_of(i).unwrap_or(0),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub key: String,
    pub label: String,
    pub category: Category,
    pub tier: u32,
    pub power: u32,
}

impl Entry {
    pub fn item(key: &str, label: &str) -> Self {
        Self { key: key.to_string(), label: label.to_string(), category: category(key), tier: tier(key), power: 0 }
    }

    pub fn gear(key: &str, label: &str, slot: u8, rarity: u8, item_level: u32, plus: u8) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            category: gear_category(slot),
            tier: u32::from(rarity),
            power: item_level.saturating_mul(16).saturating_add(u32::from(plus)),
        }
    }
}

pub fn sort(entries: &mut [Entry]) {
    entries.sort_by_cached_key(|e| (e.category, Reverse(e.tier), Reverse(e.power), e.label.to_lowercase(), e.key.clone()));
}

pub fn organize(slots: &mut [Option<String>], bag: usize, entry: impl Fn(&str) -> Entry) {
    let bag = bag.min(slots.len());
    let mut entries: Vec<Entry> = slots[..bag].iter().flatten().map(|k| entry(k)).collect();
    sort(&mut entries);
    let mut keys = entries.into_iter().map(|e| e.key);
    for slot in &mut slots[..bag] {
        *slot = keys.next();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stash {
    Matching,
    Materials,
}

pub fn stash_plan(bag: &[(String, u64)], chest: &[String], mode: Stash, locked: impl Fn(&str) -> bool) -> Vec<(String, u64)> {
    let mut rows: Vec<&(String, u64)> = bag.iter().filter(|(i, n)| *n > 0 && !locked(i)).collect();
    rows.sort();
    let mut free = CHEST_KINDS.saturating_sub(chest.len());
    rows.into_iter()
        .filter(|(i, _)| {
            let there = chest.contains(i);
            match mode {
                Stash::Matching => there,
                Stash::Materials if category(i) != Category::Material => false,
                Stash::Materials if there => true,
                Stash::Materials if free > 0 => {
                    free -= 1;
                    true
                }
                Stash::Materials => false,
            }
        })
        .cloned()
        .collect()
}

pub fn toss_mark(owner: &str) -> String {
    format!("{TOSS_MARK}{owner}")
}

pub fn tossed_by(lock: &str) -> Option<&str> {
    lock.strip_prefix(TOSS_MARK)
}

pub fn may_take(lock: &str, lock_until: u64, now: u64, taker: &str, friend: impl Fn(&str) -> bool) -> bool {
    lock_until <= now || lock.is_empty() || tossed_by(lock).map_or_else(|| friend(lock), |who| who != taker)
}

pub fn toss_spot(from: (f64, f64), facing: f64, reach: f64, open: impl Fn((f64, f64)) -> bool) -> (f64, f64) {
    let far = reach + TOSS_GAP;
    let at = |turn: f64| (from.0 + (facing + turn).cos() * far, from.1 + (facing + turn).sin() * far);
    let step = std::f64::consts::FRAC_PI_4;
    [0.0, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 4.0].into_iter().map(|k| at(k * step)).find(|p| open(*p)).unwrap_or_else(|| at(0.0))
}

pub fn gear_id_of(key: &str) -> Option<u64> {
    key.strip_prefix(GEAR_PREFIX)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action_combat::{RARITY_COMMON, RARITY_EPIC, RARITY_RARE, SLOT_BOOTS};

    fn slots(keys: &[&str], total: usize) -> Vec<Option<String>> {
        let mut out: Vec<Option<String>> = keys.iter().map(|k| (!k.is_empty()).then(|| k.to_string())).collect();
        out.resize(total, None);
        out
    }

    fn keys(s: &[Option<String>]) -> Vec<&str> {
        s.iter().flatten().map(String::as_str).collect()
    }

    fn rows(r: &[(&str, u64)]) -> Vec<(String, u64)> {
        r.iter().map(|(i, n)| (i.to_string(), *n)).collect()
    }

    #[test]
    fn organize_groups_by_category_then_tier_then_name() {
        let mut s = slots(&["Wood", "", "Gold Ingot", "Bread", "Scroll:rope", "Arcane:baixo", "Stone", "Arcane:alto", "Workbench", "Arrow"], 12);
        organize(&mut s, 12, |k| Entry::item(k, k));
        assert_eq!(keys(&s), ["Arrow", "Bread", "Workbench", "Arcane:alto", "Arcane:baixo", "Gold Ingot", "Stone", "Wood", "Scroll:rope"]);
        assert!(s[9..].iter().all(Option::is_none));
    }

    #[test]
    fn gear_is_sorted_by_kind_rarity_and_level() {
        let mut e = vec![
            Entry::gear("gear:1", "Botas", SLOT_BOOTS, RARITY_EPIC, 9, 0),
            Entry::gear("gear:2", "Espada", SLOT_WEAPON, RARITY_COMMON, 9, 3),
            Entry::gear("gear:3", "Arco", SLOT_WEAPON, RARITY_RARE, 2, 0),
            Entry::gear("gear:4", "Espada", SLOT_WEAPON, RARITY_COMMON, 9, 5),
            Entry::gear("gear:5", "Espada", SLOT_WEAPON, RARITY_COMMON, 10, 0),
        ];
        sort(&mut e);
        let order: Vec<&str> = e.iter().map(|x| x.key.as_str()).collect();
        assert_eq!(order, ["gear:3", "gear:5", "gear:4", "gear:2", "gear:1"]);
    }

    #[test]
    fn the_hotbar_is_never_shuffled_and_nothing_is_lost() {
        let mut s = slots(&["Wood", "Bread", "", "Arrow", "Stone", "", "Workbench"], 7);
        let before = s.clone();
        organize(&mut s, 4, |k| Entry::item(k, k));
        assert_eq!(s[4..], before[4..]);
        let (mut a, mut b) = (keys(&s), keys(&before));
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a, b);
        let once = s.clone();
        organize(&mut s, 4, |k| Entry::item(k, k));
        assert_eq!(s, once);
    }

    #[test]
    fn every_ingredient_has_a_useful_category() {
        for r in cr::RECIPES {
            for (i, _) in r.inputs {
                if *i != cr::ANY_FISH {
                    assert_ne!(category(i), Category::Other, "{i}");
                }
            }
        }
        assert_eq!(category("FieldAmber"), Category::Material);
        assert_eq!(category("Mushroom"), Category::Food);
        assert_eq!(category("Wheat"), Category::Material);
        assert_eq!(category("Wheat Seeds"), Category::Seed);
        assert_eq!(category("whatever"), Category::Other);
    }

    #[test]
    fn quick_stack_takes_only_what_the_chest_already_has() {
        let bag = rows(&[("Wood", 5), ("Stone", 2), ("Arrow", 30), ("Bone", 0)]);
        let chest = ["Wood".to_string(), "Arrow".to_string(), "Bone".to_string()];
        assert_eq!(stash_plan(&bag, &chest, Stash::Matching, |_| false), rows(&[("Arrow", 30), ("Wood", 5)]));
        assert_eq!(stash_plan(&bag, &chest, Stash::Matching, |i| i == "Arrow"), rows(&[("Wood", 5)]));
        assert!(stash_plan(&bag, &[], Stash::Matching, |_| false).is_empty());
    }

    #[test]
    fn storing_materials_keeps_food_ammo_tools_and_locked_items() {
        let bag = rows(&[("Wood", 5), ("Bread", 2), ("Arrow", 30), ("Workbench", 1), ("Scroll:rope", 1), ("Arcane:baixo", 4), ("Stone", 9)]);
        assert_eq!(stash_plan(&bag, &[], Stash::Materials, |_| false), rows(&[("Stone", 9), ("Wood", 5)]));
        assert_eq!(stash_plan(&bag, &[], Stash::Materials, |i| i == "Wood"), rows(&[("Stone", 9)]));
    }

    #[test]
    fn a_full_chest_still_tops_up_what_it_holds() {
        let bag = rows(&[("Wood", 5), ("Stone", 2), ("Coal", 1)]);
        let mut chest: Vec<String> = (0..CHEST_KINDS - 1).map(|i| format!("x{i}")).collect();
        chest.push("Wood".to_string());
        assert_eq!(stash_plan(&bag, &chest, Stash::Materials, |_| false), rows(&[("Wood", 5)]));
        chest.remove(0);
        assert_eq!(stash_plan(&bag, &chest, Stash::Materials, |_| false), rows(&[("Coal", 1), ("Wood", 5)]));
    }

    #[test]
    fn a_tossed_item_is_free_for_others_and_waits_for_its_owner() {
        let lock = toss_mark("ana");
        assert_eq!(tossed_by(&lock), Some("ana"));
        assert_eq!(tossed_by("ana"), None);
        let nobody = |_: &str| false;
        assert!(!may_take(&lock, 10, 9, "ana", nobody) && may_take(&lock, 10, 10, "ana", nobody));
        assert!(may_take(&lock, 10, 9, "beto", nobody));
    }

    #[test]
    fn monster_loot_keeps_its_owner_rule() {
        assert!(!may_take("ana", 10, 9, "beto", |_| false));
        assert!(may_take("ana", 10, 9, "beto", |o| o == "ana"));
        assert!(may_take("ana", 10, 10, "beto", |_| false) && may_take("", 10, 9, "beto", |_| false));
    }

    #[test]
    fn a_tossed_item_lands_out_of_reach_on_open_ground() {
        for reach in [2.5, 9.0] {
            for facing in [0.0, 2.0, -3.0] {
                let p = toss_spot((5.0, 5.0), facing, reach, |_| true);
                assert!((p.0 - 5.0).hypot(p.1 - 5.0) > reach);
            }
        }
        let west = toss_spot((0.0, 0.0), 0.0, 2.5, |p| p.0 < -3.0);
        assert!(west.0 < -3.0);
        assert!(toss_spot((0.0, 0.0), 0.0, 2.5, |_| false).0 > 2.5);
    }

    #[test]
    fn gear_keys_parse() {
        assert_eq!(gear_id_of("gear:12"), Some(12));
        assert_eq!(gear_id_of("gear:x"), None);
        assert_eq!(gear_id_of("Wood"), None);
    }
}
