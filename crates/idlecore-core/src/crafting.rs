use crate::action_combat::{SLOT_ARMOR, SLOT_BOOTS, SLOT_HELMET, SLOT_LEGS};
use crate::world_object::{OBJ_ANVIL, OBJ_CAMPFIRE, OBJ_COOKING_POT, OBJ_CRAFT_BENCH, OBJ_FURNACE};

pub const STICK: &str = "Stick";
pub const FIBER: &str = "Fiber";
pub const PEBBLE: &str = "Pebble";
pub const ROPE: &str = "Rope";
pub const WOOD: &str = "Wood";
pub const STONE: &str = "Stone";
pub const LEATHER: &str = "Leather";
pub const FEATHER: &str = "Feather";
pub const BONE: &str = "Bone";
pub const SLIME_GEL: &str = "SlimeGel";
pub const SPORE: &str = "Spore";
pub const MUSHROOM: &str = "Mushroom";
pub const COAL: &str = "Coal";
pub const COPPER_ORE: &str = "Copper Ore";
pub const IRON_ORE: &str = "Iron Ore";
pub const COPPER_INGOT: &str = "Copper Ingot";
pub const IRON_INGOT: &str = "Iron Ingot";
pub const GOLD_ORE: &str = "Gold Ore";
pub const GOLD_INGOT: &str = "Gold Ingot";
pub const METAL_PART: &str = "MetalPart";
pub const ARROW: &str = "Arrow";
pub const SEED: &str = "Seed";
pub const GRASS: &str = "Grass";
pub const LOG: &str = "Log";
pub const PICKAXE: &str = "Pickaxe";
pub const AXE: &str = "Axe";
pub const SHOVEL: &str = "Shovel";
pub const HOE: &str = "Hoe";
pub const BANDAGE: &str = "Bandage";
pub const POTION: &str = "Healing Potion";
pub const WORKBENCH: &str = "Workbench";
pub const FURNACE: &str = "Furnace";
pub const ANVIL: &str = "Anvil";
pub const CAPITAL_CORE: &str = "CapitalCore";
pub const WATERING_CAN: &str = "WateringCan";
pub const COOKING_POT: &str = "Cooking Pot";
pub const CAMPFIRE: &str = "Campfire";
pub const CAMPFIRE_REST_SECS: u64 = 600;
pub const RESTED_XP_PCT: u64 = 10;
pub const RESTED_REGEN_MULT: u32 = 3;
pub const FISHING_ROD: &str = crate::fishing::FISHING_ROD;
pub const ANY_FISH: &str = crate::fishing::ANY_FISH;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Station {
    Hand,
    Workbench,
    Furnace,
    Anvil,
    Kitchen,
    Campfire,
}

impl Station {
    pub fn object_kind(self) -> Option<&'static str> {
        match self {
            Station::Hand => None,
            Station::Workbench => Some(OBJ_CRAFT_BENCH),
            Station::Furnace => Some(OBJ_FURNACE),
            Station::Anvil => Some(OBJ_ANVIL),
            Station::Kitchen => Some(OBJ_COOKING_POT),
            Station::Campfire => Some(OBJ_CAMPFIRE),
        }
    }

    pub fn satisfied_by(self, near: Station) -> bool {
        self == near || (self == Station::Campfire && near == Station::Kitchen)
    }

    pub fn is_cooking(self) -> bool {
        matches!(self, Station::Kitchen | Station::Campfire)
    }

    pub fn label(self) -> &'static str {
        match self {
            Station::Hand => "Mãos",
            Station::Workbench => "Bancada",
            Station::Furnace => "Fornalha",
            Station::Anvil => "Bigorna",
            Station::Kitchen => "Panela",
            Station::Campfire => "Fogueira",
        }
    }

    pub fn of_item(item: &str) -> Option<Station> {
        match item {
            WORKBENCH => Some(Station::Workbench),
            FURNACE => Some(Station::Furnace),
            ANVIL => Some(Station::Anvil),
            COOKING_POT => Some(Station::Kitchen),
            CAMPFIRE => Some(Station::Campfire),
            _ => None,
        }
    }

    pub fn of_object(kind: &str) -> Option<Station> {
        match kind {
            OBJ_CRAFT_BENCH => Some(Station::Workbench),
            OBJ_FURNACE => Some(Station::Furnace),
            OBJ_ANVIL => Some(Station::Anvil),
            OBJ_COOKING_POT => Some(Station::Kitchen),
            OBJ_CAMPFIRE => Some(Station::Campfire),
            _ => None,
        }
    }
}

pub const STATION_REACH: f64 = 7.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Output {
    Item(&'static str, u32),
    Weapon(u8),
    Armor { slot: u8, def: u32 },
}

#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    pub id: &'static str,
    pub name: &'static str,
    pub label: &'static str,
    pub station: Station,
    pub inputs: &'static [(&'static str, u32)],
    pub output: Output,
}

const fn item(id: &'static str, label: &'static str, station: Station, inputs: &'static [(&'static str, u32)], out: &'static str, qty: u32) -> Recipe {
    Recipe { id, name: out, label, station, inputs, output: Output::Item(out, qty) }
}

const fn weapon(id: &'static str, name: &'static str, label: &'static str, station: Station, inputs: &'static [(&'static str, u32)], weapon_id: u8) -> Recipe {
    Recipe { id, name, label, station, inputs, output: Output::Weapon(weapon_id) }
}

const fn armor(id: &'static str, name: &'static str, label: &'static str, station: Station, inputs: &'static [(&'static str, u32)], slot: u8, def: u32) -> Recipe {
    Recipe { id, name, label, station, inputs, output: Output::Armor { slot, def } }
}

use Station::*;

pub const RECIPES: &[Recipe] = &[
    item("rope", "Corda", Hand, &[(FIBER, 3)], ROPE, 1),
    weapon("club", "Wood Sword", "Porrete de madeira", Hand, &[(STICK, 4), (ROPE, 1)], 1),
    item("workbench", "Bancada", Hand, &[(STICK, 6), (PEBBLE, 4), (ROPE, 1)], WORKBENCH, 1),
    item("bandage", "Bandagem", Hand, &[(FIBER, 2), (SLIME_GEL, 1)], BANDAGE, 1),
    item("campfire", "Fogueira", Hand, &[(STICK, 4), (PEBBLE, 4), (WOOD, 2)], CAMPFIRE, 1),
    weapon("wood_pickaxe", "Wood Pickaxe", "Picareta de madeira", Workbench, &[(STICK, 3), (PEBBLE, 3), (ROPE, 1)], 21),
    weapon("wood_axe", "Wood Axe", "Machado de madeira", Workbench, &[(STICK, 3), (PEBBLE, 3), (ROPE, 1)], 11),
    weapon("wood_hoe", "Wood Hoe", "Enxada de madeira", Workbench, &[(STICK, 3), (ROPE, 1)], 31),
    weapon("wood_shovel", "Wood Shovel", "Pá de madeira", Workbench, &[(STICK, 3), (PEBBLE, 2)], 41),
    weapon("wood_bow", "Wood Bow", "Arco de madeira", Workbench, &[(STICK, 4), (ROPE, 2)], 61),
    item("arrows", "Flechas ×6", Workbench, &[(STICK, 3), (PEBBLE, 1), (FEATHER, 1)], ARROW, 6),
    item("watering_can", "Regador", Workbench, &[(WOOD, 4), (SLIME_GEL, 2)], WATERING_CAN, 1),
    armor("leather_helmet", "Leather Helmet", "Capuz de couro", Workbench, &[(LEATHER, 3), (ROPE, 1)], SLOT_HELMET, 1),
    armor("leather_chest", "Leather Chestplate", "Colete de couro", Workbench, &[(LEATHER, 6), (ROPE, 2)], SLOT_ARMOR, 3),
    armor("leather_legs", "Leather Leggings", "Calça de couro", Workbench, &[(LEATHER, 4), (ROPE, 1)], SLOT_LEGS, 2),
    armor("leather_boots", "Leather Boots", "Botas de couro", Workbench, &[(LEATHER, 3)], SLOT_BOOTS, 1),
    item("potion", "Poção de cura", Workbench, &[(MUSHROOM, 2), (SPORE, 1), (SLIME_GEL, 1)], POTION, 1),
    item("cooking_pot", "Panela", Workbench, &[(STONE, 8), (WOOD, 4), (PEBBLE, 4)], COOKING_POT, 1),
    item("fishing_rod", "Vara de pesca", Workbench, &[(STICK, 4), (ROPE, 2), (FIBER, 2)], FISHING_ROD, 1),
    item("bread", "Pão", Kitchen, &[("Wheat", 3)], "Bread", 1),
    item("baked_potato", "Batata assada", Campfire, &[("Potato", 1), (WOOD, 1)], "Baked Potato", 1),
    item("corn_cob", "Milho cozido", Campfire, &[("Corn", 1)], "Corn on the Cob", 1),
    item("fried_mushrooms", "Cogumelos fritos", Campfire, &[(MUSHROOM, 3)], "Fried Mushrooms", 1),
    item("salad", "Salada", Kitchen, &[("Cabbage", 1), ("Tomato", 1), ("Carrot", 1)], "Salad", 1),
    item("vegetable_mix", "Legumes refogados", Kitchen, &[("Carrot", 1), ("Beetroot", 1), ("Onion", 1)], "Vegetable Mix", 1),
    item("rice_bowl", "Tigela de arroz", Kitchen, &[("Rice", 2), ("Carrot", 1)], "Rice Bowl", 1),
    item("pumpkin_soup", "Sopa de abóbora", Kitchen, &[("Pumpkin", 1), ("Onion", 1)], "Pumpkin Soup", 1),
    item("baked_fish", "Peixe assado", Campfire, &[(ANY_FISH, 1), (WOOD, 1)], "Baked Fish", 1),
    item("maki_sushi", "Sushi", Kitchen, &[("Rice", 2), (ANY_FISH, 1)], "Maki Sushi", 1),
    item("fish_stew", "Ensopado de peixe", Kitchen, &[(ANY_FISH, 2), ("Potato", 1), ("Onion", 1)], "Fish Stew", 1),
    item("strawberry_tart", "Torta de morango", Kitchen, &[("Strawberry", 3), ("Wheat", 2)], "Tarte aux fraises", 1),
    item("blueberry_tart", "Torta de mirtilo", Kitchen, &[("Blueberry", 3), ("Wheat", 2)], "Tarte aux myrtilles", 1),
    item("furnace", "Fornalha", Workbench, &[(STONE, 12), (WOOD, 2)], FURNACE, 1),
    item("capital_core", "Núcleo da capital", Workbench, &[(STONE, 10), (WOOD, 6), (BONE, 4), (SLIME_GEL, 2)], CAPITAL_CORE, 1),
    item("coal", "Carvão", Furnace, &[(WOOD, 2)], COAL, 1),
    item("copper_ingot", "Barra de cobre", Furnace, &[(COPPER_ORE, 2), (COAL, 1)], COPPER_INGOT, 1),
    item("iron_ingot", "Barra de ferro", Furnace, &[(IRON_ORE, 2), (COAL, 1)], IRON_INGOT, 1),
    item("gold_ingot", "Barra de ouro", Furnace, &[(GOLD_ORE, 2), (COAL, 2)], GOLD_INGOT, 1),
    item("anvil", "Bigorna", Workbench, &[(COPPER_INGOT, 5), (STONE, 6)], ANVIL, 1),
    item("metal_parts", "Peças de metal ×2", Anvil, &[(COPPER_INGOT, 1)], METAL_PART, 2),
    weapon("copper_sword", "Copper Sword", "Espada de cobre", Anvil, &[(COPPER_INGOT, 3), (STICK, 2)], 2),
    weapon("copper_pickaxe", "Copper Pickaxe", "Picareta de cobre", Anvil, &[(COPPER_INGOT, 3), (STICK, 2)], 22),
    weapon("copper_axe", "Copper Axe", "Machado de cobre", Anvil, &[(COPPER_INGOT, 3), (STICK, 2)], 12),
    weapon("copper_bow", "Copper Bow", "Arco de cobre", Anvil, &[(COPPER_INGOT, 2), (STICK, 3), (ROPE, 2)], 62),
    armor("copper_helmet", "Copper Helmet", "Elmo de cobre", Anvil, &[(COPPER_INGOT, 4), (LEATHER, 1)], SLOT_HELMET, 2),
    armor("copper_chest", "Copper Chestplate", "Peitoral de cobre", Anvil, &[(COPPER_INGOT, 7), (LEATHER, 2)], SLOT_ARMOR, 5),
    armor("copper_legs", "Copper Leggings", "Grevas de cobre", Anvil, &[(COPPER_INGOT, 5), (LEATHER, 1)], SLOT_LEGS, 3),
    armor("copper_boots", "Copper Boots", "Botas de cobre", Anvil, &[(COPPER_INGOT, 3), (LEATHER, 1)], SLOT_BOOTS, 2),
    weapon("iron_sword", "Iron Sword", "Espada de ferro", Anvil, &[(IRON_INGOT, 3), (LEATHER, 1), (STICK, 1)], 3),
    weapon("iron_pickaxe", "Iron Pickaxe", "Picareta de ferro", Anvil, &[(IRON_INGOT, 3), (STICK, 2)], 23),
    weapon("iron_axe", "Iron Axe", "Machado de ferro", Anvil, &[(IRON_INGOT, 3), (STICK, 2)], 13),
    weapon("iron_bow", "Iron Bow", "Arco de ferro", Anvil, &[(IRON_INGOT, 2), (STICK, 3), (ROPE, 2), (FEATHER, 2)], 63),
    armor("iron_helmet", "Iron Helmet", "Elmo de ferro", Anvil, &[(IRON_INGOT, 4), (LEATHER, 1)], SLOT_HELMET, 3),
    armor("iron_chest", "Iron Chestplate", "Peitoral de ferro", Anvil, &[(IRON_INGOT, 7), (LEATHER, 2)], SLOT_ARMOR, 8),
    armor("iron_legs", "Iron Leggings", "Grevas de ferro", Anvil, &[(IRON_INGOT, 5), (LEATHER, 1)], SLOT_LEGS, 5),
    armor("iron_boots", "Iron Boots", "Botas de ferro", Anvil, &[(IRON_INGOT, 3), (LEATHER, 1)], SLOT_BOOTS, 3),
    weapon("gold_sword", "Gold Sword", "Espada de ouro", Anvil, &[(GOLD_INGOT, 3), (IRON_INGOT, 1), (LEATHER, 1)], 4),
    weapon("gold_pickaxe", "Gold Pickaxe", "Picareta de ouro", Anvil, &[(GOLD_INGOT, 3), (IRON_INGOT, 1), (STICK, 2)], 24),
    weapon("gold_axe", "Gold Axe", "Machado de ouro", Anvil, &[(GOLD_INGOT, 3), (IRON_INGOT, 1), (STICK, 2)], 14),
    weapon("gold_bow", "Gold Bow", "Arco de ouro", Anvil, &[(GOLD_INGOT, 2), (IRON_INGOT, 1), (ROPE, 2), (FEATHER, 3)], 64),
    armor("gold_helmet", "Gold Helmet", "Elmo de ouro", Anvil, &[(GOLD_INGOT, 4), (IRON_INGOT, 1), (LEATHER, 1)], SLOT_HELMET, 4),
    armor("gold_chest", "Gold Chestplate", "Peitoral de ouro", Anvil, &[(GOLD_INGOT, 7), (IRON_INGOT, 2), (LEATHER, 2)], SLOT_ARMOR, 11),
    armor("gold_legs", "Gold Leggings", "Grevas de ouro", Anvil, &[(GOLD_INGOT, 5), (IRON_INGOT, 1), (LEATHER, 1)], SLOT_LEGS, 7),
    armor("gold_boots", "Gold Boots", "Botas de ouro", Anvil, &[(GOLD_INGOT, 3), (IRON_INGOT, 1), (LEATHER, 1)], SLOT_BOOTS, 4),
];

pub fn recipe(id: &str) -> Option<&'static Recipe> {
    RECIPES.iter().find(|r| r.id == id)
}

pub fn discovered(recipe: &Recipe, known: impl Fn(&str) -> bool) -> bool {
    recipe.inputs.iter().any(|(i, _)| known(i)) || known(recipe.name)
}

pub fn input_items(item: &'static str) -> Vec<&'static str> {
    if item == ANY_FISH {
        crate::fishing::FISH.iter().map(|f| f.name).collect()
    } else {
        vec![item]
    }
}

pub fn have_input(item: &'static str, have: impl Fn(&str) -> u64) -> u64 {
    input_items(item).into_iter().map(have).sum()
}

pub fn take_plan(item: &'static str, need: u64, have: impl Fn(&str) -> u64) -> Vec<(&'static str, u64)> {
    let mut left = need;
    let mut plan = Vec::new();
    for i in input_items(item) {
        if left == 0 {
            break;
        }
        let take = have(i).min(left);
        if take > 0 {
            plan.push((i, take));
            left -= take;
        }
    }
    plan
}

pub fn missing(recipe: &Recipe, have: impl Fn(&str) -> u64, times: u32) -> Vec<(&'static str, u64)> {
    recipe
        .inputs
        .iter()
        .filter_map(|(i, n)| {
            let need = *n as u64 * times.max(1) as u64;
            let got = have_input(i, &have);
            (got < need).then(|| (*i, need - got))
        })
        .collect()
}

pub fn heal_of(item: &str) -> Option<u32> {
    match item {
        BANDAGE => Some(25),
        POTION => Some(60),
        MUSHROOM => Some(6),
        "Bread" => Some(22),
        "Baked Potato" => Some(18),
        "Corn on the Cob" => Some(16),
        "Fried Mushrooms" => Some(24),
        "Salad" => Some(35),
        "Vegetable Mix" => Some(32),
        "Rice Bowl" => Some(30),
        "Pumpkin Soup" => Some(42),
        "Baked Fish" => Some(28),
        "Maki Sushi" => Some(40),
        "Fish Stew" => Some(60),
        "Tarte aux fraises" | "Tarte aux myrtilles" => Some(48),
        i if crate::fishing::is_fish(i) => Some(crate::fishing::RAW_FISH_HEAL),
        i => crate::farming::crop(i).map(|c| c.heal).filter(|h| *h > 0),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub item: &'static str,
    pub pct: u32,
    pub min: u32,
    pub max: u32,
}

const fn d(item: &'static str, pct: u32, min: u32, max: u32) -> Drop {
    Drop { item, pct, min, max }
}

pub fn mob_drops(kind: &str) -> &'static [Drop] {
    match kind {
        "Big Slime" => { const T: &[Drop] = &[d(SLIME_GEL, 100, 4, 6), d(COAL, 100, 2, 3), d(COPPER_ORE, 100, 2, 4), d(GOLD_ORE, 60, 1, 2)]; T },
        "Black Slime" => { const T: &[Drop] = &[d(SLIME_GEL, 85, 2, 3), d(COAL, 40, 1, 2)]; T },
        "Pupple Slime" => { const T: &[Drop] = &[d(SLIME_GEL, 75, 1, 2), d(SPORE, 25, 1, 1)]; T },
        k if k.contains("Slime") => { const T: &[Drop] = &[d(SLIME_GEL, 65, 1, 2)]; T },
        "Spear Goblin" => { const T: &[Drop] = &[d(LEATHER, 75, 1, 2), d(BONE, 50, 1, 1)]; T },
        "Archer Goblin" => { const T: &[Drop] = &[d(FEATHER, 85, 1, 3), d(LEATHER, 40, 1, 1), d(BONE, 40, 1, 1)]; T },
        "Bomb Goblin" => { const T: &[Drop] = &[d(COAL, 65, 1, 2), d(METAL_PART, 35, 1, 1), d(LEATHER, 30, 1, 1)]; T },
        "Venom Bloom" => { const T: &[Drop] = &[d(SPORE, 85, 1, 2), d(FIBER, 70, 2, 3)]; T },
        k if k.ends_with("Sprout Slime") => { const T: &[Drop] = &[d(SLIME_GEL, 60, 1, 2), d(SEED, 45, 1, 2), d(FIBER, 40, 1, 2)]; T },
        "Spike" => { const T: &[Drop] = &[d(BONE, 60, 1, 2), d(PEBBLE, 60, 1, 3), d(SPORE, 30, 1, 1)]; T },
        k if k.starts_with("Myconid") => { const T: &[Drop] = &[d(SPORE, 70, 1, 2), d(MUSHROOM, 55, 1, 2)]; T },
        _ => { const T: &[Drop] = &[d(BONE, 40, 1, 1)]; T },
    }
}

pub fn roll_drops(kind: &str, mut rand: impl FnMut() -> u64) -> Vec<(&'static str, u32)> {
    mob_drops(kind)
        .iter()
        .filter_map(|dr| {
            if rand() % 100 >= dr.pct as u64 {
                return None;
            }
            let span = (dr.max - dr.min + 1) as u64;
            Some((dr.item, dr.min + (rand() % span) as u32))
        })
        .collect()
}

pub fn deco_yield(kind: &str) -> Option<&'static [(&'static str, u32)]> {
    Some(match kind {
        k if k.starts_with("tuft") || k.starts_with("flower") => &[(FIBER, 1)],
        k if k.starts_with("bush") || k.starts_with("blue_bush") || k.starts_with("leaf_spray") => &[(STICK, 2)],
        k if k.starts_with("pebbles_stone") => &[(PEBBLE, 2), (STONE, 1)],
        k if k.starts_with("pebbles") => &[(PEBBLE, 2)],
        k if k.starts_with("mush") => &[(MUSHROOM, 1)],
        "driftwood" => &[(WOOD, 1), (STICK, 1)],
        _ => return None,
    })
}

pub const DECO_REACH: f64 = 2.6;

pub fn pickaxe_tier(owned_weapon_ids: impl Iterator<Item = u8>) -> Option<u8> {
    owned_weapon_ids
        .filter(|id| (21..=30).contains(id))
        .map(|id| id - 21)
        .max()
}

pub fn used_in(item: &str) -> impl Iterator<Item = &'static Recipe> + '_ {
    RECIPES.iter().filter(move |r| r.inputs.iter().any(|(i, _)| *i == item))
}

pub const ROCK_HAND_HITS: u8 = 3;
pub const TREE_SHAKES: u8 = 3;

pub const IRON_ZONE_LEVEL: u32 = 15;
pub const GOLD_ZONE_LEVEL: u32 = 30;

pub fn required_level(recipe: &Recipe) -> u32 {
    let id = recipe.id;
    match () {
        _ if id.starts_with("gold") => 30,
        _ if id.starts_with("iron") => 18,
        _ if id.starts_with("copper") || id == "anvil" || id == "metal_parts" => 8,
        _ if id == "furnace" || id == "potion" => 5,
        _ if id.starts_with("leather") => 3,
        _ => 1,
    }
}

pub fn rock_yield(tier: Option<u8>, roll: u64, zone_level: u32) -> Vec<(&'static str, u32)> {
    match tier {
        None => vec![(PEBBLE, 2)],
        Some(t) => {
            let mut out = vec![(STONE, 2)];
            if roll % 100 < 35 {
                out.push((COPPER_ORE, 1 + (roll / 100 % 2) as u32));
            }
            if (roll / 7) % 100 < 20 {
                out.push((COAL, 1));
            }
            if t >= 1 && zone_level >= IRON_ZONE_LEVEL && (roll / 13) % 100 < 30 {
                out.push((IRON_ORE, 1));
            }
            if t >= 2 && zone_level >= GOLD_ZONE_LEVEL && (roll / 17) % 100 < 15 {
                out.push((GOLD_ORE, 1));
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recipe_ids_are_unique_and_inputs_positive() {
        let mut seen = std::collections::HashSet::new();
        for r in RECIPES {
            assert!(seen.insert(r.id), "{}", r.id);
            assert!(!r.inputs.is_empty());
            assert!(r.inputs.iter().all(|(_, n)| *n > 0));
        }
    }

    #[test]
    fn weapon_outputs_exist() {
        for r in RECIPES {
            if let Output::Weapon(id) = r.output {
                let w = crate::player_combat::weapon(id).expect("weapon id");
                assert_eq!(w.name, r.name);
            }
        }
    }

    #[test]
    fn every_input_is_obtainable() {
        let mut obtainable: std::collections::HashSet<&str> =
            [STICK, FIBER, PEBBLE, MUSHROOM, WOOD, STONE, SEED].into_iter().collect();
        for k in ["Slime", "Spear Goblin", "Archer Goblin", "Bomb Goblin", "Myconid", "Venom Bloom"] {
            for dr in mob_drops(k) {
                obtainable.insert(dr.item);
            }
        }
        for (i, _) in rock_yield(Some(1), 0, 60).into_iter().chain(rock_yield(Some(1), 35 * 7 * 13 + 3, 60)) {
            obtainable.insert(i);
        }
        obtainable.insert(COPPER_ORE);
        obtainable.insert(IRON_ORE);
        obtainable.insert(GOLD_ORE);
        for c in crate::farming::CROPS {
            obtainable.insert(c.name);
        }
        obtainable.insert(ANY_FISH);
        let mut changed = true;
        while changed {
            changed = false;
            for r in RECIPES {
                if r.inputs.iter().all(|(i, _)| obtainable.contains(i)) {
                    if let Output::Item(o, _) = r.output {
                        changed |= obtainable.insert(o);
                    }
                }
            }
        }
        for r in RECIPES {
            for (i, _) in r.inputs {
                assert!(obtainable.contains(i), "{} needs unobtainable {}", r.id, i);
            }
        }
    }

    #[test]
    fn hand_start_reaches_workbench() {
        let wb = recipe("workbench").unwrap();
        assert_eq!(wb.station, Station::Hand);
        assert!(wb.inputs.iter().all(|(i, _)| [STICK, PEBBLE, ROPE].contains(i)));
    }

    #[test]
    fn drops_roll_in_range() {
        let mut s = 1u64;
        let mut rng = || {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            s >> 33
        };
        for _ in 0..200 {
            for (item, n) in roll_drops("Archer Goblin", &mut rng) {
                let dr = mob_drops("Archer Goblin").iter().find(|d| d.item == item).unwrap();
                assert!(n >= dr.min && n <= dr.max);
            }
        }
    }

    #[test]
    fn rocks_need_a_pickaxe_for_stone() {
        assert_eq!(rock_yield(None, 0, 1), vec![(PEBBLE, 2)]);
        assert!(rock_yield(Some(0), 1, 1).iter().any(|(i, _)| *i == STONE));
        let deep = 35 * 7 * 13 * 17 * 5 + 1;
        let shallow: Vec<_> = (0..400u64).flat_map(|r| rock_yield(Some(2), r * 7919 + deep, 5)).collect();
        assert!(shallow.iter().all(|(i, _)| *i != IRON_ORE && *i != GOLD_ORE));
        let rich: Vec<_> = (0..400u64).flat_map(|r| rock_yield(Some(2), r * 7919, 40)).collect();
        assert!(rich.iter().any(|(i, _)| *i == IRON_ORE) && rich.iter().any(|(i, _)| *i == GOLD_ORE));
        assert_eq!(pickaxe_tier([1u8, 21, 22].into_iter()), Some(1));
        assert_eq!(pickaxe_tier([1u8, 11].into_iter()), None);
    }
}
