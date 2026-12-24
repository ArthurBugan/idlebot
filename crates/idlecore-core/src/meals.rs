use crate::powers::{Power, Powers};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meal {
    pub food: &'static str,
    pub mins: u64,
    pub gives: &'static [(Power, u32)],
}

const fn m(food: &'static str, mins: u64, gives: &'static [(Power, u32)]) -> Meal {
    Meal { food, mins, gives }
}

pub const MEALS: [Meal; 12] = [
    m("Meat Skewer", 8, &[(Power::Might, 3)]),
    m("Farm Omelette", 10, &[(Power::LightWork, 15)]),
    m("Fish Pie", 10, &[(Power::QuickBite, 15), (Power::DoubleCatch, 6)]),
    m("Hunter Stew", 12, &[(Power::Might, 5), (Power::Vitality, 4)]),
    m("Honey Roast", 12, &[(Power::Vitality, 8)]),
    m("Harvest Cauldron", 15, &[(Power::GreenThumb, 10), (Power::DoubleGather, 8)]),
    m("Creamy Salmon", 15, &[(Power::Guard, 4), (Power::Vitality, 6)]),
    m("Herb Tuna", 15, &[(Power::Precision, 4), (Power::Might, 6)]),
    m("Mushroom Risotto", 20, &[(Power::BreathOnKill, 10), (Power::HasteOnKill, 4)]),
    m("Jungle Feast", 20, &[(Power::Might, 9), (Power::Vitality, 8)]),
    m("Glacier Sashimi", 25, &[(Power::Guard, 7), (Power::Precision, 5)]),
    m("Golden Banquet", 30, &[(Power::Might, 10), (Power::Guard, 7), (Power::GoldFind, 15)]),
];

pub const MAX_SECS: u64 = 3_600;

pub fn meal(food: &str) -> Option<&'static Meal> {
    MEALS.iter().find(|m| m.food == food)
}

impl Meal {
    pub fn secs(&self, longer_pct: u32) -> u64 {
        (self.mins * 60 * u64::from(100 + longer_pct) / 100).min(MAX_SECS)
    }

    pub fn grant(&self, powers: &mut Powers) {
        for (power, n) in self.gives {
            powers.add(*power, *n);
        }
    }

    pub fn describe(&self) -> String {
        let effects: Vec<String> = self.gives.iter().map(|(p, n)| p.describe(*n)).collect();
        format!("Por {} min: {}", self.mins, effects.join(" · "))
    }
}

pub fn healed(heal: u32, better_pct: u32) -> u32 {
    (u64::from(heal) * u64::from(100 + better_pct) / 100) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting as cr;
    use crate::professions as pf;

    #[test]
    fn every_meal_is_cooked_heals_and_stays_modest() {
        for m in &MEALS {
            let r = cr::RECIPES.iter().find(|r| r.name == m.food).unwrap_or_else(|| panic!("{}", m.food));
            assert!(r.station.is_cooking() && cr::heal_of(m.food).is_some_and(|h| h >= 40), "{}", m.food);
            assert!((1..=3).contains(&m.gives.len()));
            assert!(m.gives.iter().all(|(p, n)| *n > 0 && *n <= p.cap() / 2), "{}", m.food);
            assert!(m.describe().starts_with("Por "));
        }
        assert!(meal("Bread").is_none());
    }

    #[test]
    fn harder_meals_last_longer_and_heal_more() {
        let of = |m: &Meal| {
            let r = cr::RECIPES.iter().find(|r| r.name == m.food).unwrap();
            (pf::requirement(r).unwrap().1, m.mins, cr::heal_of(m.food).unwrap())
        };
        for w in MEALS.windows(2) {
            let (a, b) = (of(&w[0]), of(&w[1]));
            assert!(a.0 < b.0 && a.1 <= b.1 && a.2 < b.2, "{} {}", w[0].food, w[1].food);
        }
        assert_eq!(of(&MEALS[11]).0, pf::MAX_LEVEL);
    }

    #[test]
    fn longer_meals_still_have_an_end() {
        let feast = meal("Golden Banquet").unwrap();
        assert_eq!((feast.secs(0), feast.secs(50), feast.secs(900)), (1_800, 2_700, MAX_SECS));
        assert_eq!((healed(60, 0), healed(60, 50)), (60, 90));
    }

    #[test]
    fn a_meal_never_passes_the_limit_of_an_effect() {
        let mut p = Powers::default();
        for _ in 0..20 {
            MEALS[11].grant(&mut p);
        }
        assert_eq!((p.of(Power::Might), p.of(Power::Guard)), (Power::Might.cap(), Power::Guard.cap()));
    }
}
