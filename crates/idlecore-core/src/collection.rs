use std::collections::{HashMap, HashSet};

use crate::action_combat::biome_roster;
use crate::blueprints as bp;
use crate::earth::Biome;
use crate::farming::{self, CROPS};
use crate::fishing::{Water, FISH};
use crate::housing::{Group, Role, PIECES};
use crate::landmarks::{Region, SiteKind, REGIONS};
use crate::zones;

pub const PIECE_PREFIX: &str = "piece:";
pub const KILL: &str = "kill:";
pub const BOSS: &str = "boss:";
pub const FISHED: &str = "fish:";
pub const CROP: &str = "crop:";
const RECIPE: &str = "recipe:";
const ITEM: &str = "item:";
const SITE: &str = "site:";
const REGION_SET: &str = "region:";

const WILDS: [Biome; 9] = [
    Biome::Grass,
    Biome::Forest,
    Biome::Desert,
    Biome::City,
    Biome::Taiga,
    Biome::Tundra,
    Biome::Mountain,
    Biome::Rainforest,
    Biome::PolarIce,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    Monsters,
    Fish,
    Crops,
    Recipes,
    Relics,
    Furniture,
    Places,
}

impl Page {
    pub const ALL: [Page; 7] = [Page::Monsters, Page::Fish, Page::Crops, Page::Recipes, Page::Relics, Page::Furniture, Page::Places];

    pub fn id(self) -> &'static str {
        match self {
            Page::Monsters => "monsters",
            Page::Fish => "fish",
            Page::Crops => "crops",
            Page::Recipes => "recipes",
            Page::Relics => "relics",
            Page::Furniture => "furniture",
            Page::Places => "places",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Page::Monsters => "Monstros",
            Page::Fish => "Peixes",
            Page::Crops => "Plantas",
            Page::Recipes => "Receitas",
            Page::Relics => "Relíquias",
            Page::Furniture => "Móveis",
            Page::Places => "Lugares",
        }
    }

    pub fn entries(self) -> Vec<Entry> {
        match self {
            Page::Monsters => monsters(),
            Page::Fish => FISH.iter().map(|f| {
                let hint = match (f.water, f.cold_only) {
                    (_, true) => "Só no mar gelado, perto dos polos",
                    (Water::River, _) => "Rios e lagos",
                    (Water::Sea, _) => "Mar aberto",
                };
                let rare = match f.weight { 0..=3 => " · muito raro", 4..=8 => " · raro", _ => "" };
                Entry::new(format!("{ITEM}{}", f.name), f.label, format!("{hint}{rare}"))
            }).collect(),
            Page::Crops => CROPS.iter().map(|c| {
                Entry::new(format!("{ITEM}{}", c.name), c.label, format!("{} · cresce em {} min", seed_source(c.name), c.growth_secs / 60))
            }).collect(),
            Page::Recipes => bp::all().map(|b| {
                let hint = if bp::boss_only(&b) {
                    "Pergaminho de chefe".to_string()
                } else {
                    match bp::region_label(&b) {
                        Some(r) => format!("Junte os materiais ou ache o pergaminho em: {r}"),
                        None => "Junte os materiais da receita".to_string(),
                    }
                };
                Entry::new(format!("{RECIPE}{}", b.id), b.label, format!("{hint} · nível {}", b.level()))
            }).collect(),
            Page::Relics => REGIONS.iter().map(relic).collect(),
            Page::Furniture => PIECES.iter().filter(|p| p.role == Role::Furniture).map(|p| {
                let hint = if crate::shop::decor(p.id).is_some() { "À venda com o mercador das vilas" } else if p.group() == Group::Rare { "Construa em [B] com relíquias" } else { "Construa em [B]" };
                Entry::new(format!("{ITEM}{PIECE_PREFIX}{}", p.id), p.label, format!("{hint} · conforto +{}", p.comfort))
            }).collect(),
            Page::Places => REGIONS.iter().flat_map(|r| [SiteKind::Cave, SiteKind::Ruin, SiteKind::Lair].map(|k| place(r, k))).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub key: String,
    pub label: String,
    pub info: String,
}

impl Entry {
    fn new(key: String, label: impl Into<String>, info: String) -> Entry {
        Entry { key, label: label.into(), info }
    }

    pub fn item(&self) -> Option<&str> {
        self.key.strip_prefix(ITEM).filter(|i| !i.starts_with(PIECE_PREFIX))
    }

    pub fn piece(&self) -> Option<&str> {
        self.key.strip_prefix(ITEM)?.strip_prefix(PIECE_PREFIX)
    }

    pub fn mob(&self) -> Option<&str> {
        if let Some(place) = self.key.strip_prefix(BOSS) {
            return REGIONS.iter().find(|r| r.place == place).map(|r| r.boss);
        }
        self.key.strip_prefix(KILL)
    }

    pub fn recipe(&self) -> Option<&str> {
        self.key.strip_prefix(RECIPE)
    }

    pub fn is_boss(&self) -> bool {
        self.key.starts_with(BOSS)
    }

    pub fn tally_key(&self) -> Option<String> {
        if self.key.starts_with(KILL) || self.is_boss() {
            return Some(self.key.clone());
        }
        let item = self.item()?;
        if crate::fishing::is_fish(item) {
            Some(format!("{FISHED}{item}"))
        } else {
            farming::crop(item).map(|c| format!("{CROP}{}", c.name))
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub items: HashSet<String>,
    pub recipes: HashSet<String>,
    pub tallies: HashMap<String, (u64, u64)>,
    pub sites: HashSet<(SiteKind, &'static str)>,
}

impl Seen {
    pub fn has(&self, key: &str) -> bool {
        if let Some(i) = key.strip_prefix(ITEM) {
            self.items.contains(i)
        } else if let Some(r) = key.strip_prefix(RECIPE) {
            self.recipes.contains(r)
        } else if let Some(s) = key.strip_prefix(SITE) {
            self.sites.iter().any(|(k, place)| s.split_once(':') == Some((k.as_str(), *place)))
        } else {
            self.tallies.get(key).is_some_and(|t| t.0 > 0)
        }
    }

    pub fn count(&self, set: &[Entry]) -> usize {
        set.iter().filter(|e| self.has(&e.key)).count()
    }

    pub fn complete(&self, set: &[Entry]) -> bool {
        !set.is_empty() && self.count(set) == set.len()
    }
}

fn homes(kind: &str) -> Vec<&'static str> {
    WILDS.into_iter().filter(|b| biome_roster(*b).contains(&kind)).map(zones::zone_name).collect()
}

fn level_span(kind: &str) -> (u32, u32) {
    let bands: Vec<(u32, u32)> = WILDS.into_iter().filter(|b| biome_roster(*b).contains(&kind)).map(zones::band).collect();
    let lo = bands.iter().map(|b| b.0).min().unwrap_or(1);
    let hi = bands.iter().map(|b| b.1).max().unwrap_or(zones::LEVEL_CAP);
    (lo, hi)
}

pub fn mob_label(kind: &str) -> &str {
    match kind {
        "Slime" => "Gosma verde",
        "Blue Slime" => "Gosma azul",
        "Pink Slime" => "Gosma rosa",
        "Pupple Slime" => "Gosma roxa",
        "Black Slime" => "Gosma negra",
        "Big Slime" => "Slime Colossal",
        "Giant Slime" => "Gosma gigante",
        "Spear Goblin" => "Goblin lanceiro",
        "Archer Goblin" => "Goblin arqueiro",
        "Bomb Goblin" => "Goblin bombardeiro",
        "Myconid" => "Micônide",
        "Myconid Blue" => "Micônide azul",
        "Myconid Pink" => "Micônide rosa",
        "Myconid Purple" => "Micônide roxo",
        "Myconid Red" => "Micônide vermelho",
        "Venom Bloom" => "Cogumelo venenoso",
        "Blue Sprout Slime" => "Broto azul",
        "Pink Sprout Slime" => "Broto rosa",
        "Purple Sprout Slime" => "Broto roxo",
        "Spike" => "Caracol cuspidor",
        "Wolf" => "Esqueleto errante",
        "Boar" => "Javali",
        "Hippo" => "Orc bruto",
        "Crow" => "Abutre agourento",
        "Pirate" => "Saqueador",
        "Goblin Shaman" => "Goblin xamã",
        "Golden Slime" => "Gosma dourada",
        k => k,
    }
}

fn monster(kind: &str) -> Entry {
    let info = if kind == crate::world_boss::KIND {
        "Chefe de mundo: ponto roxo no minimapa".to_string()
    } else if kind == crate::action_combat::GIANT_SLIME {
        format!("Rara, em qualquer região de nível {} ou mais", zones::STARTER_MAX_LEVEL + 1)
    } else {
        let (lo, hi) = level_span(kind);
        format!("{} · nível {lo}–{hi}", homes(kind).join(", "))
    };
    Entry::new(format!("{KILL}{kind}"), mob_label(kind), info)
}

fn boss(r: &Region) -> Entry {
    let (lo, hi) = crate::quests::place_band(r.place);
    Entry::new(format!("{BOSS}{}", r.place), r.boss_name, format!("Covil {} · nível {lo}–{hi}", r.of_place))
}

fn relic(r: &Region) -> Entry {
    let (lo, hi) = crate::quests::place_band(r.place);
    Entry::new(format!("{ITEM}{}", r.relic), r.relic_label, format!("Baús e chefe da região {} · nível {lo}–{hi}", r.of_place))
}

fn place(r: &Region, k: SiteKind) -> Entry {
    let (lo, hi) = crate::quests::place_band(r.place);
    let (name, prize) = match k {
        SiteKind::Cave => ("Caverna", "minério e carvão"),
        SiteKind::Ruin => ("Ruína", "pergaminhos"),
        SiteKind::Lair => ("Covil", "chefe e pergaminhos"),
    };
    Entry::new(format!("{SITE}{}:{}", k.as_str(), r.place), format!("{name} {}", r.of_place), format!("{} · nível {lo}–{hi} · {prize}", r.place))
}

fn monsters() -> Vec<Entry> {
    crate::mob_config::MOB_KINDS
        .iter()
        .filter(|k| k.name == crate::world_boss::KIND || !homes(k.name).is_empty())
        .map(|k| monster(k.name))
        .chain(REGIONS.iter().map(boss))
        .collect()
}

fn seed_source(name: &str) -> String {
    let lands = crop_lands(name);
    if lands.is_empty() { "Sementes com o mercador das vilas".to_string() } else { format!("Sementes silvestres em: {}", lands.join(", ")) }
}

fn crop_lands(name: &str) -> Vec<&'static str> {
    [
        ("Grass", "Campos"),
        ("Grassland", "Campos"),
        ("Forest", "Floresta"),
        ("Desert", "Deserto"),
        ("Taiga", "Taiga"),
        ("Tundra", "Tundra"),
        ("TropicalRainforest", "Selva"),
    ]
    .into_iter()
    .filter(|(t, _)| farming::wild_pool(t).contains(&name))
    .map(|(_, l)| l)
    .fold(Vec::new(), |mut v, l| {
        if !v.contains(&l) {
            v.push(l);
        }
        v
    })
}

fn region_entries(r: &Region) -> Vec<Entry> {
    let mut kinds: Vec<&str> = Vec::new();
    for b in WILDS.into_iter().filter(|b| zones::zone_name(*b) == r.place) {
        for k in biome_roster(b) {
            if !kinds.contains(k) {
                kinds.push(k);
            }
        }
    }
    [SiteKind::Cave, SiteKind::Ruin, SiteKind::Lair]
        .into_iter()
        .map(|k| place(r, k))
        .chain([boss(r), relic(r)])
        .chain(kinds.into_iter().map(monster))
        .collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Perk {
    pub hp: u32,
    pub dmg: u32,
    pub def: u32,
    pub crit: u32,
}

pub const PERK_CAP: Perk = Perk { hp: 50, dmg: 5, def: 5, crit: 2 };

const fn hp(n: u32) -> Perk {
    Perk { hp: n, dmg: 0, def: 0, crit: 0 }
}
const fn dmg(n: u32) -> Perk {
    Perk { hp: 0, dmg: n, def: 0, crit: 0 }
}
const fn def(n: u32) -> Perk {
    Perk { hp: 0, dmg: 0, def: n, crit: 0 }
}
const fn crit(n: u32) -> Perk {
    Perk { hp: 0, dmg: 0, def: 0, crit: n }
}

impl Perk {
    pub fn label(&self) -> String {
        [(self.hp, "de vida"), (self.dmg, "de dano"), (self.def, "de defesa")]
            .iter()
            .filter(|(n, _)| *n > 0)
            .map(|(n, what)| format!("+{n} {what}"))
            .chain((self.crit > 0).then(|| format!("+{}% de crítico", self.crit)))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Set {
    pub id: String,
    pub label: &'static str,
    pub perk: Perk,
    pub entries: Vec<Entry>,
}

fn region_perk(place: &str) -> Perk {
    match place {
        "Campos" | "Taiga" | "Selva" => hp(5),
        "Floresta" | "Tundra" => def(1),
        "Deserto" | "Montanhas" => dmg(1),
        _ => crit(1),
    }
}

fn page_perk(p: Page) -> Perk {
    match p {
        Page::Monsters => dmg(2),
        Page::Recipes => dmg(1),
        Page::Places => def(2),
        Page::Relics => crit(1),
        Page::Fish | Page::Crops | Page::Furniture => hp(10),
    }
}

pub fn page_set(p: Page) -> Set {
    Set { id: p.id().to_string(), label: p.label(), perk: page_perk(p), entries: p.entries() }
}

pub fn region_set(r: &'static Region) -> Set {
    Set { id: format!("{REGION_SET}{}", r.place), label: r.place, perk: region_perk(r.place), entries: region_entries(r) }
}

pub fn set(id: &str) -> Option<Set> {
    if let Some(place) = id.strip_prefix(REGION_SET) {
        return REGIONS.iter().find(|r| r.place == place).map(region_set);
    }
    Page::ALL.into_iter().find(|p| p.id() == id).map(page_set)
}

fn perk_of(id: &str) -> Option<Perk> {
    match id.strip_prefix(REGION_SET) {
        Some(place) => REGIONS.iter().any(|r| r.place == place).then(|| region_perk(place)),
        None => Page::ALL.into_iter().find(|p| p.id() == id).map(page_perk),
    }
}

pub fn total_perk<'a>(claimed: impl Iterator<Item = &'a str>) -> Perk {
    let mut seen = HashSet::new();
    let sum = claimed.filter(|id| seen.insert(*id)).filter_map(perk_of).fold(Perk::default(), |a, b| Perk {
        hp: a.hp + b.hp,
        dmg: a.dmg + b.dmg,
        def: a.def + b.def,
        crit: a.crit + b.crit,
    });
    Perk { hp: sum.hp.min(PERK_CAP.hp), dmg: sum.dmg.min(PERK_CAP.dmg), def: sum.def.min(PERK_CAP.def), crit: sum.crit.min(PERK_CAP.crit) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_sets() -> Vec<Set> {
        Page::ALL.into_iter().map(page_set).chain(REGIONS.iter().map(region_set)).collect()
    }

    fn everything() -> Seen {
        let mut s = Seen::default();
        for e in all_sets().into_iter().flat_map(|s| s.entries) {
            if let Some(i) = e.key.strip_prefix(ITEM) {
                s.items.insert(i.to_string());
            } else if let Some(r) = e.recipe() {
                s.recipes.insert(r.to_string());
            } else if e.mob().is_some() {
                s.tallies.insert(e.key.clone(), (1, 0));
            }
        }
        for r in &REGIONS {
            for k in [SiteKind::Cave, SiteKind::Ruin, SiteKind::Lair] {
                s.sites.insert((k, r.place));
            }
        }
        s
    }

    #[test]
    fn every_set_starts_empty_and_can_be_completed() {
        let full = everything();
        for s in all_sets() {
            assert!(!s.entries.is_empty(), "{}", s.id);
            assert_eq!(Seen::default().count(&s.entries), 0, "{}", s.id);
            assert!(full.complete(&s.entries), "{}", s.id);
            assert_eq!(set(&s.id).as_ref(), Some(&s));
            let keys: HashSet<&str> = s.entries.iter().map(|e| e.key.as_str()).collect();
            assert_eq!(keys.len(), s.entries.len(), "{}", s.id);
            assert!(s.entries.iter().all(|e| !e.label.is_empty() && !e.info.is_empty()));
        }
        assert!(set("region:Lua").is_none() && set("nada").is_none());
        assert!(!Seen::default().complete(&[]));
    }

    #[test]
    fn one_missing_entry_keeps_a_set_open() {
        let mut s = everything();
        s.items.remove("Carp");
        assert!(!s.complete(&Page::Fish.entries()));
        s.tallies.remove("boss:Campos");
        assert!(!s.complete(&region_set(&REGIONS[0]).entries));
        assert!(s.complete(&region_set(&REGIONS[1]).entries));
    }

    #[test]
    fn permanent_bonuses_are_small_and_capped() {
        let ids: Vec<String> = all_sets().into_iter().map(|s| s.id).collect();
        let all = total_perk(ids.iter().map(String::as_str));
        assert!(all.hp <= PERK_CAP.hp && all.dmg <= PERK_CAP.dmg && all.def <= PERK_CAP.def && all.crit <= PERK_CAP.crit);
        assert_eq!(all, Perk { hp: 45, dmg: 5, def: 4, crit: 2 });
        assert!(PERK_CAP.hp * 100 <= crate::player_combat::player_max_hp(zones::LEVEL_CAP) * 8);
        let twice = total_perk(ids.iter().chain(&ids).map(String::as_str));
        assert_eq!(all, twice);
        assert_eq!(total_perk(["nada"].into_iter()), Perk::default());
        assert!(all_sets().iter().all(|s| s.perk != Perk::default() && !s.perk.label().is_empty()));
    }

    #[test]
    fn every_wild_monster_has_a_page_entry_and_a_name() {
        let keys: Vec<String> = Page::Monsters.entries().into_iter().map(|e| e.key).collect();
        for b in WILDS {
            for k in biome_roster(b) {
                assert!(keys.contains(&format!("{KILL}{k}")), "{k}");
                assert_ne!(mob_label(k), *k);
            }
        }
        assert_eq!(keys.iter().filter(|k| k.starts_with(BOSS)).count(), REGIONS.len());
    }

    #[test]
    fn counts_are_read_from_the_matching_tally() {
        let key = |p: Page, i: usize| p.entries()[i].tally_key();
        assert_eq!(key(Page::Fish, 0).as_deref(), Some("fish:Carp"));
        assert_eq!(key(Page::Crops, 0).as_deref(), Some("crop:Wheat"));
        assert_eq!(key(Page::Monsters, 0).as_deref(), Some("kill:Slime"));
        assert_eq!(key(Page::Relics, 0), None);
        assert_eq!(key(Page::Furniture, 0), None);
    }

    #[test]
    fn crops_tell_where_their_seeds_grow() {
        for c in CROPS {
            assert!(!crop_lands(c.name).is_empty() || crate::shop::get(c.seed).is_some(), "{}", c.name);
        }
    }

    #[test]
    fn building_hints_name_the_house_key() {
        for source in [include_str!("collection.rs"), include_str!("quests.rs")] {
            assert!(source.contains("Construa em [B]"));
            assert!(!source.contains(concat!("Construa em [", "X]")));
        }
    }
}
