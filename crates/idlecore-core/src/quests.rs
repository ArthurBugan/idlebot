use crate::crafting::{self as cr, Output, Recipe, RECIPES};
use crate::landmarks::SiteKind;
use crate::zones;

pub const DAY_OFFSET_SECS: u64 = 3 * 3600;
pub const DAY_LABEL: &str = "horário de Brasília";
pub const DAILY_COUNT: usize = 3;
pub const DAILY_KILLS_WORTH: u64 = 12;
pub const CHAPTER_LEVEL_PCT: u64 = 25;
pub const CHAPTER_KILLS_WORTH: u64 = 40;
pub const TRACKED_MAX: usize = 3;
pub const HOE_ITEM: &str = cr::HOE;

pub fn day_of(now_secs: u64) -> u32 {
    (now_secs.saturating_sub(DAY_OFFSET_SECS) / 86_400) as u32
}

pub fn secs_to_reset(now_secs: u64) -> u64 {
    86_400 - now_secs.saturating_sub(DAY_OFFSET_SECS) % 86_400
}

#[derive(Clone, Copy, Debug)]
pub enum Event<'a> {
    Killed { kind: &'a str, elite: bool, level: u32, place: Option<&'static str> },
    BossDown { place: &'static str },
    Found { kind: SiteKind, place: &'static str },
    Opened { kind: SiteKind, place: &'static str },
    Crafted { recipe: &'a Recipe, times: u32 },
    Upgraded { level: u8 },
    Rested { tier: u8 },
    Fished { fish: &'a str },
    Harvested { crop: &'a str },
    Chopped,
    Mined,
    Foraged,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    Kills,
    Elites,
    Boss,
    Discover(SiteKind),
    Open(SiteKind),
    Make(&'static str),
    Gear(&'static str),
    Upgrade(u8),
    Home(u8),
    Fish,
    Harvest,
    Cook,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Objective {
    pub goal: Goal,
    pub need: u32,
}

const fn o(goal: Goal, need: u32) -> Objective {
    Objective { goal, need }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chapter {
    pub place: &'static str,
    pub title: &'static str,
    pub intro: &'static str,
    pub goals: &'static [Objective],
    pub scrolls: &'static [&'static str],
}

use Goal::*;
use SiteKind::{Cave, Lair, Ruin};

pub const CHAPTERS: [Chapter; 8] = [
    Chapter {
        place: "Campos",
        title: "Um lar nos Campos",
        intro: "Conheça os Campos, erga sua primeira casa e desafie o Rei Gosma.",
        goals: &[o(Kills, 30), o(Discover(Cave), 1), o(Discover(Ruin), 1), o(Fish, 3), o(Home(1), 1), o(Boss, 1)],
        scrolls: &["furnace", "copper_ingot"],
    },
    Chapter {
        place: "Floresta",
        title: "Sombras da Floresta",
        intro: "A mata esconde cavernas ricas em minério. Aprenda a fundir o cobre.",
        goals: &[o(Kills, 60), o(Open(Cave), 2), o(Make("copper_ingot"), 5), o(Harvest, 5), o(Upgrade(2), 1), o(Boss, 1)],
        scrolls: &["anvil", "copper_sword"],
    },
    Chapter {
        place: "Deserto",
        title: "Segredos na areia",
        intro: "Ruínas antigas guardam receitas esquecidas entre as dunas.",
        goals: &[o(Kills, 90), o(Open(Ruin), 2), o(Gear("copper"), 1), o(Cook, 5), o(Upgrade(3), 1), o(Boss, 1)],
        scrolls: &["iron_ingot", "iron_sword"],
    },
    Chapter {
        place: "Taiga",
        title: "Caçada na Taiga",
        intro: "O frio chegou. Só o ferro aguenta os caçadores do norte.",
        goals: &[o(Kills, 120), o(Elites, 5), o(Open(Cave), 3), o(Gear("iron"), 1), o(Fish, 20), o(Boss, 1)],
        scrolls: &["gold_ingot", "iron_chest"],
    },
    Chapter {
        place: "Tundra",
        title: "O coração do gelo",
        intro: "Uma casa aconchegante é o melhor descanso depois de um covil gelado.",
        goals: &[o(Kills, 150), o(Open(Lair), 2), o(Make("gold_ingot"), 3), o(Home(3), 1), o(Upgrade(5), 1), o(Boss, 1)],
        scrolls: &["gold_boots", "gold_helmet"],
    },
    Chapter {
        place: "Montanhas",
        title: "Forja das alturas",
        intro: "Nas montanhas, só ouro bem forjado segura o Colosso.",
        goals: &[o(Kills, 180), o(Elites, 15), o(Open(Ruin), 4), o(Gear("gold"), 1), o(Upgrade(7), 1), o(Boss, 1)],
        scrolls: &["gold_sword", "gold_legs"],
    },
    Chapter {
        place: "Selva",
        title: "A Matriarca da Selva",
        intro: "A selva dá tudo a quem planta e cozinha, e cobra caro dos distraídos.",
        goals: &[o(Kills, 220), o(Elites, 20), o(Open(Lair), 3), o(Harvest, 60), o(Cook, 20), o(Boss, 1)],
        scrolls: &["gold_chest", "gold_bow"],
    },
    Chapter {
        place: "Gelo Eterno",
        title: "O fim do mundo",
        intro: "Além do último vento está o Arqueiro. Leve o melhor que você já fez.",
        goals: &[o(Kills, 300), o(Elites, 30), o(Open(Lair), 5), o(Home(4), 1), o(Upgrade(10), 1), o(Boss, 1)],
        scrolls: &[],
    },
];

pub fn chapter(i: u8) -> Option<&'static Chapter> {
    CHAPTERS.get(i as usize)
}

impl Chapter {
    pub fn region(&self) -> &'static crate::landmarks::Region {
        crate::landmarks::REGIONS.iter().find(|r| r.place == self.place).unwrap_or(&crate::landmarks::REGIONS[0])
    }

    pub fn band(&self) -> (u32, u32) {
        place_band(self.place)
    }

    pub fn reward(&self) -> Reward {
        let top = self.band().1;
        let mut items: Vec<(String, u64)> = self.scrolls.iter().map(|s| (crate::blueprints::scroll_item(s), 1)).collect();
        let arcane = if self.scrolls.is_empty() { 6 } else { 3 };
        items.push((crate::upgrade::drop_grade(top).item(), arcane));
        Reward {
            xp: crate::progression::xp_for_next_level(top) * CHAPTER_LEVEL_PCT / 100,
            gold: zones::kill_gold(top, CHAPTER_KILLS_WORTH),
            items,
        }
    }
}

pub fn place_band(place: &str) -> (u32, u32) {
    use crate::earth::Biome::*;
    [Grass, Forest, Desert, City, Taiga, Tundra, Mountain, Rainforest, PolarIce]
        .into_iter()
        .find(|b| zones::zone_name(*b) == place)
        .map(zones::band)
        .unwrap_or((1, 1))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reward {
    pub xp: u64,
    pub gold: u64,
    pub items: Vec<(String, u64)>,
}

fn is_gear(r: &Recipe) -> bool {
    !matches!(r.output, Output::Item(..))
}

impl Goal {
    fn gain(self, place: &str, ev: &Event) -> u32 {
        let hit = match (self, ev) {
            (Kills, Event::Killed { place: at, .. }) => *at == Some(place),
            (Elites, Event::Killed { place: at, elite, .. }) => *elite && *at == Some(place),
            (Boss, Event::BossDown { place: at }) => *at == place,
            (Discover(k), Event::Found { kind, place: at }) | (Open(k), Event::Opened { kind, place: at }) => k == *kind && *at == place,
            (Make(id), Event::Crafted { recipe, times }) => return if recipe.id == id { *times } else { 0 },
            (Gear(tier), Event::Crafted { recipe, .. }) => is_gear(recipe) && recipe.id.starts_with(tier),
            (Cook, Event::Crafted { recipe, times }) => return if recipe.station.is_cooking() { *times } else { 0 },
            (Upgrade(n), Event::Upgraded { level }) => *level >= n,
            (Home(t), Event::Rested { tier }) => *tier >= t,
            (Fish, Event::Fished { .. }) | (Harvest, Event::Harvested { .. }) => true,
            _ => false,
        };
        u32::from(hit)
    }
}

impl Objective {
    pub fn label(&self, c: &Chapter) -> String {
        let r = c.region();
        let n = self.need;
        let site = |k: SiteKind| match (k, n) {
            (Cave, 1) => "caverna",
            (Cave, _) => "cavernas",
            (Ruin, 1) => "ruína",
            (Ruin, _) => "ruínas",
            (Lair, 1) => "covil",
            (Lair, _) => "covis",
        };
        match self.goal {
            Kills => format!("Derrote {n} inimigos ({})", r.place),
            Elites => format!("Derrote {n} inimigos de elite ({})", r.place),
            Boss => format!("Vença {} no covil", r.boss_name),
            Discover(k) => format!("Descubra {n} {} ({})", site(k), r.place),
            Open(k) => format!("Limpe {n} {} e abra o baú ({})", site(k), r.place),
            Make(id) => format!("Faça {n} × {}", cr::recipe(id).map(|x| x.label).unwrap_or(id)),
            Gear(tier) => format!("Forje uma arma ou armadura de {}", tier_label(tier)),
            Upgrade(l) => format!("Aprimore um equipamento até +{l}"),
            Home(1) => "Descanse numa cama, em casa com telhado e porta".to_string(),
            Home(t) => format!("Descanse numa {}", crate::housing::Tier::from_u8(t).map(|t| t.label().to_lowercase()).unwrap_or_default()),
            Fish => format!("Pesque {n} peixes"),
            Harvest => format!("Colha {n} plantações"),
            Cook => format!("Cozinhe {n} pratos"),
        }
    }

    pub fn hint(&self, c: &Chapter) -> String {
        let (lo, hi) = c.band();
        match self.goal {
            Kills | Elites | Boss | Discover(_) | Open(_) => format!("Região {}, nível {lo}–{hi}. Veja o mapa [M]", c.region().of_place),
            Make(id) => match cr::recipe(id) {
                Some(r) => format!("Receitas [G], perto de uma {}", r.station.label()),
                None => String::new(),
            },
            Gear(_) => "Receitas [G], perto de uma Bigorna".to_string(),
            Upgrade(_) => "Clique no equipamento na mochila e use Aprimoramento Arcano".to_string(),
            Home(_) => "Construa em [B], depois de comprar um terreno ali mesmo, e use [T] na cama. Móveis aumentam o conforto".to_string(),
            Fish => "Faça uma Vara de pesca e use perto da água".to_string(),
            Harvest => "Are com a enxada, plante, regue e espere crescer".to_string(),
            Cook => "Use uma Fogueira ou uma Panela em Receitas [G]".to_string(),
        }
    }
}

fn tier_label(tier: &str) -> &str {
    match tier {
        "copper" => "cobre",
        "iron" => "ferro",
        "gold" => "ouro",
        t => t,
    }
}

pub fn advance_chapter(chapter_at: u8, counts: &[u32], ev: &Event) -> Option<Vec<u32>> {
    let c = chapter(chapter_at)?;
    advance(counts, c.goals.iter().map(|g| (g.goal.gain(c.place, ev), g.need)))
}

fn advance(counts: &[u32], gains: impl Iterator<Item = (u32, u32)>) -> Option<Vec<u32>> {
    let mut out: Option<Vec<u32>> = None;
    for (i, (gain, need)) in gains.enumerate() {
        let have = counts.get(i).copied().unwrap_or(0);
        if gain == 0 || have >= need {
            continue;
        }
        let v = out.get_or_insert_with(|| counts.to_vec());
        if v.len() <= i {
            v.resize(i + 1, 0);
        }
        v[i] = have.saturating_add(gain).min(need);
    }
    out
}

pub fn chapter_done(chapter_at: u8, counts: &[u32]) -> bool {
    chapter(chapter_at).is_some_and(|c| c.goals.iter().enumerate().all(|(i, g)| counts.get(i).copied().unwrap_or(0) >= g.need))
}

pub struct Facts<'a> {
    pub knows: &'a dyn Fn(&str) -> bool,
    pub sites: &'a [(SiteKind, &'static str, bool)],
    pub bosses: &'a dyn Fn(&str) -> u64,
    pub fish: u64,
    pub crops: u64,
    pub best_upgrade: u8,
    pub home_tier: u8,
}

pub fn seed_counts(c: &Chapter, f: &Facts) -> Vec<u32> {
    let known = |want: &dyn Fn(&Recipe) -> bool| RECIPES.iter().filter(|r| want(r) && (f.knows)(r.name)).count() as u64;
    let sites = |k: SiteKind, opened: bool| f.sites.iter().filter(|s| s.0 == k && s.1 == c.place && (s.2 || !opened)).count() as u64;
    c.goals
        .iter()
        .map(|g| {
            let have = match g.goal {
                Kills | Elites => 0,
                Boss => (f.bosses)(c.place),
                Discover(k) => sites(k, false),
                Open(k) => sites(k, true),
                Make(id) => known(&|r| r.id == id),
                Gear(tier) => known(&|r| is_gear(r) && r.id.starts_with(tier)),
                Upgrade(n) => u64::from(f.best_upgrade >= n),
                Home(t) => u64::from(f.home_tier >= t),
                Fish => f.fish.max(known_in(crate::fishing::FISH.iter().map(|x| x.name), f.knows)),
                Harvest => f.crops.max(known_in(crate::farming::CROPS.iter().map(|x| x.name), f.knows)),
                Cook => known(&|r| r.station.is_cooking()),
            };
            have.min(u64::from(g.need)) as u32
        })
        .collect()
}

fn known_in<'a>(names: impl Iterator<Item = &'a str>, knows: &dyn Fn(&str) -> bool) -> u64 {
    names.filter(|n| knows(n)).count() as u64
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Task {
    Hunt = 0,
    Elite = 1,
    Forage = 2,
    Chop = 3,
    Mine = 4,
    Explore = 5,
    Chest = 6,
    Fish = 7,
    Harvest = 8,
    Cook = 9,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Caps {
    pub level: u32,
    pub fish: bool,
    pub farm: bool,
    pub cook: bool,
}

pub const EXPLORE_MIN_LEVEL: u32 = 4;
pub const CHEST_MIN_LEVEL: u32 = 6;

impl Task {
    pub const ALL: [Task; 10] =
        [Task::Hunt, Task::Elite, Task::Forage, Task::Chop, Task::Mine, Task::Explore, Task::Chest, Task::Fish, Task::Harvest, Task::Cook];

    pub fn from_u8(v: u8) -> Option<Task> {
        Self::ALL.into_iter().find(|t| *t as u8 == v)
    }

    pub fn adventure(self) -> bool {
        matches!(self, Task::Hunt | Task::Elite | Task::Explore | Task::Chest)
    }

    pub fn possible(self, c: &Caps) -> bool {
        match self {
            Task::Hunt | Task::Elite | Task::Forage | Task::Chop | Task::Mine => true,
            Task::Explore => c.level >= EXPLORE_MIN_LEVEL,
            Task::Chest => c.level >= CHEST_MIN_LEVEL,
            Task::Fish => c.fish,
            Task::Harvest => c.farm,
            Task::Cook => c.cook,
        }
    }

    pub fn need(self, level: u32) -> u32 {
        let l = level.clamp(1, zones::LEVEL_CAP);
        match self {
            Task::Hunt => 15 + l / 2,
            Task::Elite => 1 + l / 20,
            Task::Forage => 12 + l / 6,
            Task::Chop => 4 + l / 12,
            Task::Mine => 5 + l / 10,
            Task::Explore => 1 + l / 40,
            Task::Chest => 1 + l / 40,
            Task::Fish => 4 + l / 15,
            Task::Harvest => 3 + l / 15,
            Task::Cook => 3 + l / 20,
        }
    }

    pub fn min_mob_level(level: u32) -> u32 {
        (level.max(1) / 2).max(1)
    }

    pub fn label(self, level: u32) -> String {
        let n = self.need(level);
        let s = if n == 1 { "" } else { "s" };
        let floor = Self::min_mob_level(level);
        let at = if floor > 1 { format!(" de nível {floor}+") } else { String::new() };
        match self {
            Task::Hunt => format!("Derrote {n} inimigo{s}{at}"),
            Task::Elite => format!("Derrote {n} inimigo{s} de elite{at}"),
            Task::Forage => format!("Colete {n} plantas ou pedrinhas do chão"),
            Task::Chop => format!("Derrube {n} árvores"),
            Task::Mine => format!("Quebre {n} rochas"),
            Task::Explore => format!("Descubra {n} luga{} antigo{s}", if n == 1 { "r" } else { "res" }),
            Task::Chest => format!("Abra {n} baú{s} de lugar antigo"),
            Task::Fish => format!("Pesque {n} peixes"),
            Task::Harvest => format!("Colha {n} plantações"),
            Task::Cook => format!("Cozinhe {n} pratos"),
        }
    }

    fn gain(self, level: u32, ev: &Event) -> u32 {
        let strong = |l: &u32| *l >= Self::min_mob_level(level);
        let hit = match (self, ev) {
            (Task::Hunt, Event::Killed { level, .. }) => strong(level),
            (Task::Elite, Event::Killed { level, elite, .. }) => *elite && strong(level),
            (Task::Cook, Event::Crafted { recipe, times }) => return if recipe.station.is_cooking() { *times } else { 0 },
            (Task::Forage, Event::Foraged)
            | (Task::Chop, Event::Chopped)
            | (Task::Mine, Event::Mined)
            | (Task::Explore, Event::Found { .. })
            | (Task::Chest, Event::Opened { .. })
            | (Task::Fish, Event::Fished { .. })
            | (Task::Harvest, Event::Harvested { .. }) => true,
            _ => false,
        };
        u32::from(hit)
    }

    pub fn reward(self, level: u32) -> Reward {
        let l = level.clamp(1, zones::LEVEL_CAP);
        let item = match self {
            Task::Hunt | Task::Elite => (crate::upgrade::drop_grade(l).item(), 1),
            Task::Explore | Task::Chest | Task::Mine => (crate::landmarks::chest_ore(l).to_string(), 3),
            Task::Chop => (cr::COAL.to_string(), 3),
            Task::Forage | Task::Fish | Task::Harvest | Task::Cook => (cr::POTION.to_string(), 1),
        };
        Reward {
            xp: if l >= zones::LEVEL_CAP { 0 } else { zones::base_kill_xp(l) * DAILY_KILLS_WORTH },
            gold: zones::kill_gold(l, DAILY_KILLS_WORTH),
            items: vec![item],
        }
    }
}

fn mix(player: &str, day: u32, task: Task) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for b in player.bytes().chain(day.to_le_bytes()).chain([task as u8]) {
        h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01B3);
    }
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

fn ranked(player: &str, day: u32, caps: &Caps) -> Vec<Task> {
    let mut all: Vec<Task> = Task::ALL.into_iter().filter(|t| t.possible(caps)).collect();
    all.sort_by_key(|t| mix(player, day, *t));
    all
}

pub fn daily(player: &str, day: u32, caps: &Caps) -> [Task; DAILY_COUNT] {
    let all = ranked(player, day, caps);
    let first = all.iter().copied().find(|t| t.adventure()).unwrap_or(Task::Hunt);
    let second = all.iter().copied().find(|t| !t.adventure()).unwrap_or(Task::Forage);
    let third = all.iter().copied().find(|t| *t != first && *t != second).unwrap_or(Task::Mine);
    [first, second, third]
}

pub fn reroll(player: &str, day: u32, caps: &Caps, current: &[u8]) -> Option<Task> {
    ranked(player, day, caps).into_iter().find(|t| !current.contains(&(*t as u8)))
}

pub fn advance_daily(tasks: &[u8], counts: &[u32], level: u32, ev: &Event) -> Option<Vec<u32>> {
    advance(counts, tasks.iter().map(|t| Task::from_u8(*t).map_or((0, 0), |t| (t.gain(level, ev), t.need(level)))))
}

pub fn daily_done(tasks: &[u8], counts: &[u32], level: u32, slot: usize) -> bool {
    let Some(t) = tasks.get(slot).and_then(|t| Task::from_u8(*t)) else { return false };
    counts.get(slot).copied().unwrap_or(0) >= t.need(level)
}

pub fn can_cook(knows_recipe: impl Fn(&str) -> bool, level: u32, farm: bool, fish: bool) -> bool {
    RECIPES.iter().any(|r| {
        r.station.is_cooking()
            && crate::professions::requirement(r).is_none()
            && cr::required_level(r) <= level.max(1)
            && knows_recipe(r.id)
            && r.inputs.iter().all(|(i, _)| match *i {
                cr::ANY_FISH => fish,
                i => farm || crate::farming::crop(i).is_none(),
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caps(level: u32) -> Caps {
        Caps { level, ..Caps::default() }
    }

    fn kill(place: &'static str, level: u32, elite: bool) -> Event<'static> {
        Event::Killed { kind: "Slime", elite, level, place: Some(place) }
    }

    #[test]
    fn day_turns_at_midnight_in_brasilia() {
        let midnight_brt = 1_766_286_000;
        assert_eq!(midnight_brt % 86_400, DAY_OFFSET_SECS);
        assert_eq!(day_of(midnight_brt), day_of(midnight_brt - 1) + 1);
        assert_eq!(day_of(midnight_brt), day_of(midnight_brt + 86_399));
        assert_eq!(secs_to_reset(midnight_brt - 1), 1);
        assert_eq!(secs_to_reset(midnight_brt), 86_400);
    }

    #[test]
    fn chapters_visit_every_region_from_the_weakest_up() {
        let mut places: Vec<&str> = CHAPTERS.iter().map(|c| c.place).collect();
        for w in CHAPTERS.windows(2) {
            assert!(w[1].band().0 >= w[0].band().0);
        }
        places.sort();
        places.dedup();
        assert_eq!(places.len(), crate::landmarks::REGIONS.len());
        for c in &CHAPTERS {
            assert_eq!(c.region().place, c.place);
            assert!(c.goals.iter().any(|g| g.goal == Boss));
            assert!(c.goals.iter().all(|g| g.need > 0 && !g.label(c).is_empty() && !g.hint(c).is_empty()));
        }
    }

    #[test]
    fn every_region_has_the_places_its_chapter_asks_for() {
        let (w, h) = crate::earth::world_tile_extent();
        let span = crate::landmarks::CELL_TILES;
        let mut missing: std::collections::HashSet<(&str, SiteKind)> =
            CHAPTERS.iter().flat_map(|c| [Cave, Ruin, Lair].map(|k| (c.place, k))).collect();
        let mut roll = crate::action_combat::Roller::new(7);
        for _ in 0..200_000 {
            let q = roll.below(2 * w as u64) as i32 - w;
            let r = roll.below(2 * h as u64) as i32 - h;
            if let Some(s) = crate::landmarks::site_in((q.div_euclid(span), r.div_euclid(span))) {
                missing.remove(&(s.region.place, s.kind));
                if missing.is_empty() {
                    return;
                }
            }
        }
        panic!("{missing:?}");
    }

    #[test]
    fn a_craft_goal_never_waits_for_a_lucky_recipe() {
        let mut taught: Vec<&str> = Vec::new();
        for c in &CHAPTERS {
            for g in c.goals {
                match g.goal {
                    Make(id) => assert!(taught.contains(&id), "{id}"),
                    Gear(tier) => assert!(taught.iter().any(|t| t.starts_with(tier) && is_gear(cr::recipe(t).unwrap())), "{tier}"),
                    _ => {}
                }
            }
            for s in c.scrolls {
                assert!(crate::blueprints::get(s).is_some(), "{s}");
            }
            taught.extend(c.scrolls);
        }
    }

    #[test]
    fn chapter_progress_only_moves_for_matching_events() {
        let zero = vec![0; 6];
        assert_eq!(advance_chapter(0, &zero, &kill("Floresta", 10, false)), None);
        assert_eq!(advance_chapter(0, &zero, &Event::Mined), None);
        assert_eq!(advance_chapter(0, &zero, &kill("Campos", 3, false)), Some(vec![1, 0, 0, 0, 0, 0]));
        assert_eq!(advance_chapter(0, &[30, 0, 0, 0, 0, 0], &kill("Campos", 3, false)), None);
        assert_eq!(advance_chapter(0, &zero, &Event::BossDown { place: "Campos" }), Some(vec![0, 0, 0, 0, 0, 1]));
        assert_eq!(advance_chapter(9, &[], &Event::Mined), None);
        let bar = cr::recipe("copper_ingot").unwrap();
        assert_eq!(advance_chapter(1, &zero, &Event::Crafted { recipe: bar, times: 20 }), Some(vec![0, 0, 5, 0, 0, 0]));
        assert_eq!(advance_chapter(2, &zero, &Event::Crafted { recipe: bar, times: 1 }), None);
    }

    #[test]
    fn a_chapter_is_done_only_with_every_goal() {
        let full: Vec<u32> = CHAPTERS[0].goals.iter().map(|g| g.need).collect();
        assert!(chapter_done(0, &full));
        let mut short = full.clone();
        short[5] = 0;
        assert!(!chapter_done(0, &short));
        assert!(!chapter_done(0, &[]));
        assert!(!chapter_done(CHAPTERS.len() as u8, &full));
    }

    #[test]
    fn old_feats_count_when_a_chapter_starts() {
        let sites = [(Cave, "Campos", false), (Ruin, "Floresta", true), (Cave, "Floresta", true), (Cave, "Floresta", false)];
        let knows = |i: &str| ["Copper Ingot", "Carp", "Tuna", "Wheat"].contains(&i);
        let f = Facts { knows: &knows, sites: &sites, bosses: &|p| u64::from(p == "Campos"), fish: 0, crops: 9, best_upgrade: 4, home_tier: 2 };
        assert_eq!(seed_counts(&CHAPTERS[0], &f), vec![0, 1, 0, 2, 1, 1]);
        assert_eq!(seed_counts(&CHAPTERS[1], &f), vec![0, 1, 1, 5, 1, 0]);
        assert_eq!(seed_counts(&CHAPTERS[4], &f), vec![0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn dailies_are_stable_distinct_and_possible() {
        let mut seen = std::collections::HashSet::new();
        for day in 0..400 {
            for level in [1, 5, 30, 60] {
                let c = caps(level);
                let t = daily("ana", day, &c);
                assert_eq!(t, daily("ana", day, &c));
                assert!(t[0] != t[1] && t[1] != t[2] && t[0] != t[2]);
                assert!(t.iter().all(|t| t.possible(&c)));
                assert!(!t.contains(&Task::Fish) && !t.contains(&Task::Harvest) && !t.contains(&Task::Cook));
                seen.extend(t);
            }
        }
        assert_eq!(seen.len(), 7);
        assert!((0..50).any(|d| daily("ana", d, &caps(9)) != daily("bia", d, &caps(9))));
        assert!((0..50).any(|d| daily("ana", d, &caps(9)) != daily("ana", d + 1, &caps(9))));
    }

    #[test]
    fn a_reroll_always_finds_a_new_possible_task() {
        for day in 0..200 {
            let c = caps(1);
            let now: Vec<u8> = daily("ana", day, &c).iter().map(|t| *t as u8).collect();
            let fresh = reroll("ana", day, &c, &now).expect("a replacement");
            assert!(!now.contains(&(fresh as u8)) && fresh.possible(&c));
        }
    }

    #[test]
    fn daily_progress_respects_the_mob_level_floor() {
        let tasks = [Task::Hunt as u8, Task::Forage as u8, Task::Elite as u8];
        assert_eq!(advance_daily(&tasks, &[0; 3], 40, &kill("Campos", 5, true)), None);
        assert_eq!(advance_daily(&tasks, &[0; 3], 40, &kill("Taiga", 30, true)), Some(vec![1, 0, 1]));
        assert_eq!(advance_daily(&tasks, &[0; 3], 40, &Event::Chopped), None);
        assert!(daily_done(&tasks, &[35, 0, 0], 40, 0));
        assert!(!daily_done(&tasks, &[34, 0, 0], 40, 0));
        assert!(!daily_done(&tasks, &[99; 3], 40, 7));
    }

    #[test]
    fn cooking_needs_a_known_recipe_with_reachable_food() {
        assert!(!can_cook(|_| false, 60, true, true));
        assert!(can_cook(|r| r == "fried_mushrooms", 1, false, false));
        assert!(!can_cook(|r| r == "baked_fish", 1, false, false));
        assert!(can_cook(|r| r == "baked_fish", 1, false, true));
        assert!(!can_cook(|r| r == "bread", 1, false, true));
        assert!(!can_cook(|r| r == "salad", 60, true, true));
    }

    #[test]
    fn quests_help_but_do_not_replace_play() {
        for l in 1..zones::LEVEL_CAP {
            let hunt = Task::Hunt.reward(l);
            let two_hours_xp = 280 * zones::kill_xp(l, l, 1);
            let two_hours_gold = 280 * zones::kill_gold(l, 1);
            assert!(hunt.xp * 3 * 100 <= two_hours_xp * 15, "level {l}");
            assert!(hunt.gold * 3 * 100 <= two_hours_gold * 15, "level {l}");
        }
        assert_eq!(Task::Hunt.reward(zones::LEVEL_CAP).xp, 0);
        let to_cap: u64 = (1..zones::LEVEL_CAP).map(crate::progression::xp_for_next_level).sum();
        let chapters: u64 = CHAPTERS.iter().map(|c| c.reward().xp).sum();
        assert!(chapters * 100 <= to_cap * 6, "{chapters} of {to_cap}");
    }

    #[test]
    fn rewards_only_hold_real_items() {
        let real = |i: &str| {
            crate::blueprints::scroll_of(i).is_some()
                || crate::upgrade::grade_of_item(i).is_some()
                || i == cr::POTION
                || i == cr::COAL
                || [cr::COPPER_ORE, cr::IRON_ORE, cr::GOLD_ORE].contains(&i)
        };
        for r in CHAPTERS.iter().map(Chapter::reward).chain(Task::ALL.iter().flat_map(|t| [1, 25, 60].map(|l| t.reward(l)))) {
            assert!(r.gold > 0 && !r.items.is_empty());
            assert!(r.items.iter().all(|(i, n)| real(i) && *n > 0));
        }
    }

    #[test]
    fn task_ids_round_trip() {
        for t in Task::ALL {
            assert_eq!(Task::from_u8(t as u8), Some(t));
            assert!(t.need(1) >= 1 && t.need(60) >= t.need(1));
            assert!(!t.label(1).contains("nível") && !t.label(30).is_empty());
        }
        assert_eq!(Task::from_u8(200), None);
    }
}
