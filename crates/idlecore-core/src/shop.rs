use crate::crafting as cr;
use crate::folk::Folk;
use crate::housing as hs;
use crate::livestock as ls;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Good {
    pub item: &'static str,
    pub qty: u32,
    pub price: u64,
    pub level: u32,
}

const fn good(item: &'static str, qty: u32, price: u64, level: u32) -> Good {
    Good { item, qty, price, level }
}

pub const MAX_LOTS: u32 = 20;

pub const BASICS: &[Good] = &[
    good(cr::BANDAGE, 1, 15, 1),
    good(cr::ARROW, 10, 20, 1),
    good(cr::ROPE, 1, 12, 1),
];

const METAL: &[Good] = &[
    good(cr::COAL, 3, 30, 1),
    good(cr::COPPER_INGOT, 1, 45, 5),
    good(cr::IRON_INGOT, 1, 110, 15),
];

const TACKLE: &[Good] = &[good(cr::FISHING_ROD, 1, 120, 1), good(cr::BAIT, 5, 40, 1)];

const KITCHEN: &[Good] = &[good("Bread", 1, 30, 1), good("Vegetable Mix", 1, 48, 5), good("Fish Stew", 1, 95, 12)];

const REMEDIES: &[Good] = &[good(cr::POTION, 1, 45, 5), good(cr::TONIC, 1, 60, 5), good(cr::GREAT_POTION, 1, 140, 20), good(cr::RETURN_SCROLL, 1, 60, 1)];

const FARM: &[Good] = &[
    good(cr::SEED, 5, 25, 1),
    good(ls::FEED, 5, 30, 1),
    good("Tomato Seeds", 1, 25, 3),
    good("Pumpkin Seeds", 1, 40, 5),
    good("Sunflower Seeds", 1, 40, 5),
    good("RareHerb Seeds", 1, 80, 12),
    good("Chicken", 1, 400, 1),
    good("Sheep", 1, 900, 5),
    good("Cow", 1, 1_200, 8),
];

pub const STALLS: [(Folk, &[Good]); 6] = [
    (Folk::Merchant, BASICS),
    (Folk::Smith, METAL),
    (Folk::Fisher, TACKLE),
    (Folk::Cook, KITCHEN),
    (Folk::Witch, REMEDIES),
    (Folk::Farmer, FARM),
];

pub const DECOR: &[Good] = &[
    good("armchair", 1, 1_500, 1),
    good("sofa", 1, 2_500, 1),
    good("cat_tower", 1, 4_000, 10),
    good("phone_booth", 1, 6_000, 15),
    good("moai", 1, 12_000, 25),
    good("fountain", 1, 25_000, 35),
];

pub fn goods() -> impl Iterator<Item = &'static Good> {
    STALLS.iter().flat_map(|s| s.1).chain(DECOR)
}

pub fn seller(item: &str) -> Option<Folk> {
    if decor(item).is_some() {
        return Some(Folk::Merchant);
    }
    STALLS.iter().find(|s| s.1.iter().any(|g| g.item == item)).map(|s| s.0)
}

pub fn get(item: &str) -> Option<&'static Good> {
    goods().find(|g| g.item == item)
}

pub fn decor(item: &str) -> Option<&'static hs::Piece> {
    DECOR.iter().find(|g| g.item == item).and_then(|g| hs::buildable(g.item))
}

impl Good {
    pub fn total(&self, lots: u32) -> u64 {
        self.price * u64::from(lots)
    }

    pub fn refusal(&self, lots: u32, level: u32, gold: u64) -> Option<String> {
        if !(1..=MAX_LOTS).contains(&lots) {
            Some(format!("Compre de 1 a {MAX_LOTS} por vez"))
        } else if level < self.level {
            Some(format!("Precisa de nível {}", self.level))
        } else if gold < self.total(lots) {
            Some(format!("Falta ouro: custa {}", self.total(lots)))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_good_is_known_and_priced_once() {
        let mut seen = std::collections::HashSet::new();
        for g in goods() {
            assert!(seen.insert(g.item) && g.qty > 0 && g.price > 0, "{}", g.item);
            assert_ne!(crate::bag::category(g.item), crate::bag::Category::Other, "{}", g.item);
        }
    }

    #[test]
    fn animals_cost_what_their_breed_says_and_everything_has_a_seller() {
        for b in &ls::BREEDS {
            let g = get(b.item).unwrap();
            assert_eq!((g.price, g.level, seller(b.item)), (b.price, b.level, Some(Folk::Farmer)));
        }
        assert!(goods().all(|g| seller(g.item).is_some()));
        assert_eq!((seller("fountain"), seller(cr::POTION), seller("nada")), (Some(Folk::Merchant), Some(Folk::Witch), None));
    }

    #[test]
    fn decor_is_only_sold_and_goes_to_the_rare_shelf() {
        for g in DECOR {
            let p = decor(g.item).unwrap();
            assert_eq!(p.cost, &[(g.item, 1)]);
            assert_eq!(p.group(), hs::Group::Rare);
        }
        assert!(decor("table").is_none() && decor(cr::SEED).is_none());
        assert!(DECOR.windows(2).all(|w| w[0].price < w[1].price && hs::get(w[0].item).unwrap().comfort < hs::get(w[1].item).unwrap().comfort));
    }

    #[test]
    fn purchases_check_lots_level_and_gold() {
        let g = get(cr::POTION).unwrap();
        assert!(g.refusal(0, 60, 9_999).is_some() && g.refusal(MAX_LOTS + 1, 60, 9_999).is_some());
        assert!(g.refusal(1, 4, 9_999).unwrap().contains("nível 5"));
        assert!(g.refusal(3, 5, 134).unwrap().contains("135"));
        assert_eq!(g.refusal(3, 5, 135), None);
    }

    #[test]
    fn seeds_never_sell_for_more_than_a_harvest_pays_at_once() {
        for c in FARM.iter().filter_map(|g| crate::farming::crop_of_seed(g.item)) {
            let name = c.name;
            assert!(get(c.seed).unwrap().price < crate::farming::reward(c).0 * 2, "{name}");
        }
    }
}
