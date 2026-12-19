use std::collections::{HashMap, HashSet};

use idlecore_core::action_combat as ac;
use idlecore_core::crafting::{self as cr, Output, Station};

struct Sim {
    bag: HashMap<&'static str, u64>,
    stations: HashSet<Station>,
    weapons: HashSet<u8>,
    armor: HashMap<u8, (&'static str, u32)>,
    seed: u64,
    actions: u32,
}

impl Sim {
    fn new() -> Self {
        Self {
            bag: HashMap::new(),
            stations: [Station::Hand].into_iter().collect(),
            weapons: HashSet::new(),
            armor: HashMap::new(),
            seed: 0x5EED_1234,
            actions: 0,
        }
    }

    fn rand(&mut self) -> u64 {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.seed >> 17
    }

    fn have(&self, item: &str) -> u64 {
        self.bag.get(item).copied().unwrap_or(0)
    }

    fn add(&mut self, items: &[(&'static str, u32)]) {
        for (i, n) in items {
            *self.bag.entry(i).or_default() += *n as u64;
        }
    }

    fn gather(&mut self, item: &'static str) {
        self.actions += 1;
        assert!(self.actions < 20_000, "stuck gathering {item}");
        let tier = cr::pickaxe_tier(self.weapons.iter().copied());
        let deco = |k: &str| cr::deco_yield(k).unwrap().to_vec();
        let got: Vec<(&'static str, u32)> = match item {
            cr::FIBER => deco("tuft_a"),
            cr::STICK => deco("bush_a"),
            cr::PEBBLE => deco("pebbles_a"),
            cr::WOOD => deco("driftwood"),
            cr::MUSHROOM => deco("mush_a"),
            cr::STONE if tier.is_none() => deco("pebbles_stone_a"),
            cr::STONE | cr::COPPER_ORE | cr::COAL | cr::IRON_ORE | cr::GOLD_ORE => {
                let roll = self.rand();
                cr::rock_yield(tier, roll, 40)
            }
            cr::LEATHER | cr::BONE => self.kill("Spear Goblin"),
            cr::FEATHER => self.kill("Archer Goblin"),
            cr::SLIME_GEL => self.kill("Slime"),
            cr::SPORE => self.kill("Myconid"),
            other => panic!("no source for {other}"),
        };
        self.add(&got);
    }

    fn kill(&mut self, kind: &str) -> Vec<(&'static str, u32)> {
        let mut seed = self.rand();
        cr::roll_drops(kind, || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            seed >> 21
        })
    }

    fn producer(item: &str) -> Option<&'static cr::Recipe> {
        cr::RECIPES.iter().find(|r| matches!(r.output, Output::Item(o, _) if o == item) && item != cr::COAL)
    }

    fn obtain(&mut self, item: &'static str, n: u64) {
        while self.have(item) < n {
            match Self::producer(item) {
                Some(r) if self.stations.contains(&r.station) => self.craft(r.id),
                _ => self.gather(item),
            }
        }
    }

    fn craft(&mut self, id: &str) {
        let r = cr::recipe(id).unwrap_or_else(|| panic!("unknown recipe {id}"));
        assert!(self.stations.contains(&r.station), "{id} needs {:?}", r.station);
        while !cr::missing(r, |i| self.have(i), 1).is_empty() {
            for (i, n) in r.inputs {
                self.obtain(i, *n as u64);
            }
        }
        for (i, n) in r.inputs {
            *self.bag.get_mut(i).unwrap() -= *n as u64;
        }
        match r.output {
            Output::Item(o, q) => {
                if let Some(st) = Station::of_item(o) {
                    self.stations.insert(st);
                } else {
                    *self.bag.entry(o).or_default() += q as u64;
                }
            }
            Output::Weapon(w) => {
                self.weapons.insert(w);
            }
            Output::Armor { slot, def } => {
                let better = self.armor.get(&slot).is_none_or(|(_, d)| *d < def);
                if better {
                    self.armor.insert(slot, (r.name, def));
                }
            }
        }
    }

    fn armor_look(&self) -> u32 {
        self.armor.iter().fold(0, |acc, (slot, (base, _))| {
            match (ac::armor_look_shift(*slot), ac::armor_material(base)) {
                (Some(shift), Some(m)) => acc | ((m as u32 + 1) << shift),
                _ => acc,
            }
        })
    }

    fn defense(&self) -> u32 {
        self.armor.values().map(|(_, d)| d).sum()
    }
}

#[test]
fn bare_hands_to_gold_gear() {
    let mut s = Sim::new();
    for id in ["rope", "club", "workbench", "wood_pickaxe", "wood_axe"] {
        s.craft(id);
    }
    assert!(s.stations.contains(&Station::Workbench));
    assert_eq!(cr::pickaxe_tier(s.weapons.iter().copied()), Some(0));

    for id in ["leather_helmet", "leather_chest", "leather_legs", "leather_boots"] {
        s.craft(id);
    }
    let leather = s.armor_look();
    for slot in [ac::SLOT_HELMET, ac::SLOT_ARMOR, ac::SLOT_LEGS, ac::SLOT_BOOTS] {
        assert_eq!(ac::armor_look_part(leather, slot), Some(0));
    }
    let leather_def = s.defense();

    for id in ["furnace", "anvil", "copper_pickaxe", "iron_pickaxe", "iron_sword"] {
        s.craft(id);
    }
    assert_eq!(cr::pickaxe_tier(s.weapons.iter().copied()), Some(2));

    for id in ["iron_helmet", "iron_chest", "iron_legs", "iron_boots", "gold_sword", "gold_helmet", "gold_chest", "gold_legs", "gold_boots"] {
        s.craft(id);
    }
    let gold = s.armor_look();
    let gold_idx = ac::ARMOR_LOOK_MATERIALS.iter().position(|m| *m == "Gold").unwrap() as u8;
    for slot in [ac::SLOT_HELMET, ac::SLOT_ARMOR, ac::SLOT_LEGS, ac::SLOT_BOOTS] {
        assert_eq!(ac::armor_look_part(gold, slot), Some(gold_idx));
    }
    assert!(s.defense() > leather_def * 3, "gold {} vs leather {leather_def}", s.defense());
    assert!(s.weapons.contains(&4));
    assert!(s.actions < 5_000, "progression took {} actions", s.actions);
}

#[test]
fn better_weapons_hit_harder() {
    let dmg = |id: u8| idlecore_core::player_combat::weapon(id).map(|w| w.dmg).unwrap_or(0);
    let tiers = [1u8, 2, 3, 4];
    for pair in tiers.windows(2) {
        assert!(
            ac::hit_damage(dmg(pair[1]), 0, 1.0, false) > ac::hit_damage(dmg(pair[0]), 0, 1.0, false),
            "weapon {} should beat {}",
            pair[1],
            pair[0]
        );
    }
}
