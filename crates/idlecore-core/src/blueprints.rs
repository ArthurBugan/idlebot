use crate::earth::Biome;
use crate::crafting::{self as cr, Recipe, Station, RECIPES};
use crate::defense_config as cfg;

pub const SCROLL_PREFIX: &str = "Scroll:";
pub const BUILD_PREFIX: &str = "build:";
pub const SCROLL_COST: &[(&str, u32)] = &[(cr::FIBER, 3), (cr::STICK, 1)];
pub const MOB_SCROLL_PCT: u64 = 3;
pub const ELITE_SCROLL_PCT: u64 = 25;

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    Craft(&'static Recipe),
    Build(&'static cfg::DefenseKind),
}

#[derive(Clone, Copy, Debug)]
pub struct Blueprint {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: Kind,
}

pub const BUILDS: [(&str, &str, &str); 12] = [
    ("build:BoneBarricade", cfg::ITEM_BONE_BARRICADE, "Barricada de ossos"),
    ("build:ArrowTower", cfg::ITEM_ARROW_TOWER, "Torre de flechas"),
    ("build:Ballista", cfg::ITEM_BALLISTA, "Balista"),
    ("build:StorageChest", cfg::ITEM_STORAGE_CHEST, "Baú"),
    ("build:WoodWall", cfg::ITEM_WOOD_WALL, "Muro de madeira"),
    ("build:IronWall", cfg::ITEM_IRON_WALL, "Muro de ferro"),
    ("build:LanternTower", cfg::ITEM_LANTERN_TOWER, "Torre lanterna"),
    ("build:CoconutTower", cfg::ITEM_COCONUT_TOWER, "Torre de cocos"),
    ("build:FrostTower", cfg::ITEM_FROST_TOWER, "Torre de gelo"),
    ("build:SpikeTrap", cfg::ITEM_SPIKE_TRAP, "Armadilha de espinhos"),
    ("build:WebTrap", cfg::ITEM_WEB_TRAP, "Armadilha de teia"),
    ("build:FireTrap", cfg::ITEM_FIRE_TRAP, "Armadilha de fogo"),
];

pub fn all() -> impl Iterator<Item = Blueprint> {
    let crafts = RECIPES.iter().map(|r| Blueprint { id: r.id, label: r.label, kind: Kind::Craft(r) });
    let builds = BUILDS.iter().filter_map(|(id, kind, label)| {
        cfg::defense_kind(kind).map(|d| Blueprint { id, label, kind: Kind::Build(d) })
    });
    crafts.chain(builds)
}

pub fn get(id: &str) -> Option<Blueprint> {
    all().find(|b| b.id == id)
}

pub fn build_id(kind: &str) -> Option<&'static str> {
    BUILDS.iter().find(|(_, k, _)| *k == kind).map(|(id, _, _)| *id)
}

pub fn build_label(kind: &str) -> Option<&'static str> {
    BUILDS.iter().find(|(_, k, _)| *k == kind).map(|(_, _, l)| *l)
}

pub fn scroll_item(id: &str) -> String {
    format!("{SCROLL_PREFIX}{id}")
}

pub fn scroll_of(item: &str) -> Option<Blueprint> {
    item.strip_prefix(SCROLL_PREFIX).and_then(get)
}

impl Blueprint {
    pub fn inputs(&self) -> &'static [(&'static str, u32)] {
        match self.kind {
            Kind::Craft(r) => r.inputs,
            Kind::Build(d) => build_inputs(d.name),
        }
    }

    pub fn level(&self) -> u32 {
        match self.kind {
            Kind::Craft(r) => cr::required_level(r),
            Kind::Build(d) => match d.name {
                cfg::ITEM_BONE_BARRICADE | cfg::ITEM_WOOD_WALL | cfg::ITEM_STORAGE_CHEST | cfg::ITEM_SPIKE_TRAP => 2,
                cfg::ITEM_ARROW_TOWER | cfg::ITEM_WEB_TRAP | cfg::ITEM_COCONUT_TOWER => 6,
                cfg::ITEM_LANTERN_TOWER | cfg::ITEM_FIRE_TRAP | cfg::ITEM_IRON_WALL => 12,
                _ => 18,
            },
        }
    }

    pub fn inspiration_pct(&self) -> u64 {
        let base: u64 = match self.kind {
            Kind::Craft(r) => match r.station {
                Station::Hand => 30,
                Station::Workbench => 16,
                Station::Kitchen | Station::Campfire => 14,
                Station::Furnace => 10,
                Station::Anvil => 6,
            },
            Kind::Build(_) => 8,
        };
        (base * 10 / (10 + self.level() as u64)).max(2)
    }
}

fn build_inputs(name: &str) -> &'static [(&'static str, u32)] {
    use std::sync::OnceLock;
    static TABLE: OnceLock<Vec<(&'static str, &'static [(&'static str, u32)])>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        cfg::DEFENSE_KINDS
            .iter()
            .map(|d| {
                let v: Vec<(&'static str, u32)> = d.cost.iter().map(|(i, q)| (*i, *q as u32)).collect();
                (d.name, &*Box::leak(v.into_boxed_slice()))
            })
            .collect()
    });
    table.iter().find(|(n, _)| *n == name).map(|(_, v)| *v).unwrap_or(&[])
}

pub fn inspiration(
    gained: &str,
    level: u32,
    knows_item: impl Fn(&str) -> bool,
    knows_blueprint: impl Fn(&str) -> bool,
    mut roll: impl FnMut() -> u64,
) -> Option<Blueprint> {
    let known_input = |i: &str| knows_item(i) || (i == cr::ANY_FISH && crate::fishing::FISH.iter().any(|f| knows_item(f.name)));
    let gained_is_input = |b: &Blueprint| {
        b.inputs().iter().any(|(i, _)| *i == gained || (*i == cr::ANY_FISH && crate::fishing::is_fish(gained)))
    };
    let candidates: Vec<Blueprint> = all()
        .filter(|b| b.level() <= level.max(1) + 2)
        .filter(gained_is_input)
        .filter(|b| b.inputs().iter().all(|(i, _)| known_input(i)))
        .filter(|b| !knows_blueprint(b.id))
        .collect();
    for b in candidates {
        if roll() % 100 < b.inspiration_pct() {
            return Some(b);
        }
    }
    None
}

pub const BOSS_SCROLL_LEVEL_SLACK: u32 = 10;

const METAL_FOREST: &[Biome] = &[Biome::Forest, Biome::Taiga, Biome::Grass, Biome::Grassland];
const METAL_DRY: &[Biome] = &[Biome::Desert, Biome::City, Biome::Mountain];
const FOOD_LANDS: &[Biome] = &[Biome::Grass, Biome::Grassland, Biome::Rainforest, Biome::Forest];
const ALCHEMY_LANDS: &[Biome] = &[Biome::Rainforest, Biome::Forest];
const SIEGE_LANDS: &[Biome] = &[Biome::City, Biome::Desert, Biome::Taiga];

pub fn uses(b: &Blueprint, item: &str) -> bool {
    b.inputs().iter().any(|(i, _)| *i == item)
}

pub fn boss_only(b: &Blueprint) -> bool {
    uses(b, cr::GOLD_INGOT)
}

pub fn home_biomes(b: &Blueprint) -> Option<&'static [Biome]> {
    if b.level() <= 6 {
        return None;
    }
    match b.kind {
        Kind::Build(_) => Some(SIEGE_LANDS),
        Kind::Craft(r) if r.station.is_cooking() => Some(FOOD_LANDS),
        Kind::Craft(_) if uses(b, cr::IRON_INGOT) => Some(METAL_DRY),
        Kind::Craft(_) if uses(b, cr::COPPER_INGOT) => Some(METAL_FOREST),
        Kind::Craft(_) if uses(b, cr::SPORE) || uses(b, cr::MUSHROOM) => Some(ALCHEMY_LANDS),
        Kind::Craft(_) => None,
    }
}

pub fn drops_in(b: &Blueprint, biome: Option<Biome>) -> bool {
    match (home_biomes(b), biome) {
        (None, _) => true,
        (Some(_), None) => false,
        (Some(homes), Some(here)) => homes.contains(&here),
    }
}

pub fn region_pool(mob_level: u32, biome: Option<Biome>) -> Vec<Blueprint> {
    all().filter(|b| !boss_only(b) && b.level() <= mob_level.max(1) + 4 && drops_in(b, biome)).collect()
}

pub fn boss_pool(boss_level: u32) -> Vec<Blueprint> {
    all().filter(|b| boss_only(b) && b.level() <= boss_level.max(1) + BOSS_SCROLL_LEVEL_SLACK).collect()
}

pub fn scroll_drop(mob_level: u32, elite: bool, biome: Option<Biome>, mut roll: impl FnMut() -> u64) -> Option<Blueprint> {
    let pct = if elite { ELITE_SCROLL_PCT } else { MOB_SCROLL_PCT };
    if roll() % 100 >= pct {
        return None;
    }
    let pool = region_pool(mob_level, biome);
    if pool.is_empty() {
        return None;
    }
    Some(pool[(roll() % pool.len() as u64) as usize])
}

pub fn boss_scroll(boss_level: u32, biome: Option<Biome>, mut roll: impl FnMut() -> u64) -> Option<Blueprint> {
    let rare = boss_pool(boss_level);
    let pool = if rare.is_empty() { region_pool(boss_level, biome) } else { rare };
    if pool.is_empty() {
        return None;
    }
    Some(pool[(roll() % pool.len() as u64) as usize])
}

pub fn region_label(b: &Blueprint) -> Option<String> {
    let homes = home_biomes(b)?;
    let mut names: Vec<&str> = homes.iter().map(|h| crate::zones::zone_name(*h)).collect();
    names.dedup();
    Some(names.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_scrolls_round_trip() {
        let ids: Vec<&str> = all().map(|b| b.id).collect();
        let set: std::collections::HashSet<&str> = ids.iter().copied().collect();
        assert_eq!(ids.len(), set.len());
        assert_eq!(ids.len(), RECIPES.len() + BUILDS.len());
        for id in ids {
            assert_eq!(scroll_of(&scroll_item(id)).map(|b| b.id), Some(id));
        }
        assert!(scroll_of("Scroll:nope").is_none());
        assert!(scroll_of("Wood").is_none());
    }

    #[test]
    fn gold_gear_scrolls_only_come_from_bosses() {
        for b in all().filter(boss_only) {
            assert!(!region_pool(60, Some(Biome::Mountain)).iter().any(|x| x.id == b.id), "{}", b.id);
        }
        assert!(!boss_pool(60).is_empty());
        assert!(boss_pool(60).iter().all(boss_only));
    }

    #[test]
    fn regional_scrolls_drop_only_in_their_biomes() {
        let iron: Vec<Blueprint> = all().filter(|b| uses(b, cr::IRON_INGOT) && !boss_only(b) && b.level() > 6).collect();
        assert!(!iron.is_empty());
        for b in &iron {
            assert!(drops_in(b, Some(Biome::Desert)), "{}", b.id);
            assert!(!drops_in(b, Some(Biome::Grass)), "{}", b.id);
        }
        let desert = region_pool(60, Some(Biome::Desert));
        let grass = region_pool(60, Some(Biome::Grass));
        assert!(desert.iter().any(|b| uses(b, cr::IRON_INGOT)));
        assert!(!grass.iter().any(|b| uses(b, cr::IRON_INGOT) && b.level() > 6));
    }

    #[test]
    fn early_recipes_drop_everywhere() {
        for b in all().filter(|b| b.level() <= 6 && !boss_only(b)) {
            for biome in [Biome::Grass, Biome::Desert, Biome::PolarIce] {
                assert!(drops_in(&b, Some(biome)), "{}", b.id);
            }
        }
    }

    #[test]
    fn every_biome_has_some_scroll_to_find() {
        for biome in [Biome::Grass, Biome::Forest, Biome::Desert, Biome::City, Biome::Taiga, Biome::Tundra, Biome::Mountain, Biome::Rainforest, Biome::PolarIce] {
            assert!(!region_pool(60, Some(biome)).is_empty(), "{biome:?}");
        }
    }

    #[test]
    fn boss_scroll_always_returns_something_and_region_label_names_zones() {
        let mut n = 0u64;
        assert!(boss_scroll(10, Some(Biome::Grass), || {
            n += 7;
            n
        })
        .is_some());
        let iron = all().find(|b| uses(b, cr::IRON_INGOT) && !boss_only(b) && b.level() > 6).unwrap();
        let label = region_label(&iron).unwrap();
        assert!(label.contains("Deserto"), "{label}");
        assert!(region_label(&get("rope").unwrap()).is_none());
    }

    #[test]
    fn builds_have_costs() {
        for b in all().filter(|b| matches!(b.kind, Kind::Build(_))) {
            assert!(!b.inputs().is_empty(), "{}", b.id);
            assert!(build_id(match b.kind { Kind::Build(d) => d.name, _ => unreachable!() }).is_some());
        }
    }

    #[test]
    fn rope_is_inspired_by_fiber_only_when_fiber_is_known() {
        let mut n = 0u64;
        let mut hits = 0;
        for _ in 0..1000 {
            let got = inspiration(cr::FIBER, 1, |i| i == cr::FIBER, |_| false, || {
                n = n.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                n >> 33
            });
            if got.is_some_and(|b| b.id == "rope") {
                hits += 1;
            }
        }
        assert!(hits > 150 && hits < 450, "{hits}");
        assert!(inspiration(cr::FIBER, 1, |_| false, |_| false, || 0).is_none());
        assert!(inspiration(cr::FIBER, 1, |_| true, |_| true, || 0).is_none());
    }

    #[test]
    fn high_tier_blueprints_wait_for_level() {
        let gold = all().find(|b| b.id.starts_with("gold")).unwrap();
        assert!(inspiration(gold.inputs()[0].0, 1, |_| true, |_| false, || 0).is_none_or(|b| b.level() <= 3));
    }

    #[test]
    fn scroll_drop_respects_chance() {
        assert!(scroll_drop(5, false, Some(Biome::Grass), || 99).is_none());
        assert!(scroll_drop(5, false, Some(Biome::Grass), || 0).is_some());
        assert!(scroll_drop(5, true, Some(Biome::Grass), || 20).is_some());
    }
}
