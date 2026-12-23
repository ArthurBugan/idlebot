use crate::earth::Biome;
use crate::housing::{Layer, Piece};
use crate::scenery::slot_noise;
use crate::slots::SLOTS_PER_TILE;

pub const CELL_TILES: i32 = 20;
pub const CELL_SLOTS: i32 = CELL_TILES * SLOTS_PER_TILE;
pub const MARGIN: i32 = 4;
pub const GUARD_RANGE: f64 = 80.0;
pub const GUARD_RETURN_SECS: u64 = 20 * 60;
pub const CHEST_REFRESH_SECS: u64 = 20 * 3600;
pub const CHEST_REACH: f64 = 7.0;
pub const BOSS_HP_MULT: u32 = 5;
pub const BOSS_LEVEL_BONUS: u32 = 2;
pub const BOSS_XP_MULT: u64 = 6;
pub const WANDER: i32 = 3;

const PACK_BIT: u64 = 1 << 63;
const KEY_BIAS: i32 = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SiteKind {
    Cave,
    Ruin,
    Lair,
}

impl SiteKind {
    pub fn as_str(self) -> &'static str {
        match self {
            SiteKind::Cave => "cave",
            SiteKind::Ruin => "ruin",
            SiteKind::Lair => "lair",
        }
    }

    pub fn size(self) -> (i32, i32) {
        match self {
            SiteKind::Cave => (15, 13),
            SiteKind::Ruin => (13, 11),
            SiteKind::Lair => (17, 13),
        }
    }

    pub fn relics(self) -> u64 {
        match self {
            SiteKind::Cave | SiteKind::Ruin => 1,
            SiteKind::Lair => 2,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Region {
    pub place: &'static str,
    pub of_place: &'static str,
    pub relic: &'static str,
    pub relic_label: &'static str,
    pub boss: &'static str,
    pub boss_name: &'static str,
}

const fn region(place: &'static str, of_place: &'static str, relic: &'static str, relic_label: &'static str, boss: &'static str, boss_name: &'static str) -> Region {
    Region { place, of_place, relic, relic_label, boss, boss_name }
}

pub const REGIONS: [Region; 8] = [
    region("Campos", "dos Campos", "FieldAmber", "Âmbar dos Campos", "Pink Slime", "Rei Gosma dos Campos"),
    region("Floresta", "da Floresta", "ForestEmerald", "Esmeralda da Floresta", "Myconid", "Ancião dos Cogumelos"),
    region("Deserto", "do Deserto", "DesertGlass", "Vidro do Deserto", "Bomb Goblin", "Bombardeiro das Dunas"),
    region("Taiga", "da Taiga", "TaigaQuartz", "Quartzo da Taiga", "Spear Goblin", "Caçador da Taiga"),
    region("Tundra", "da Tundra", "AncientIce", "Gelo Antigo", "Blue Sprout Slime", "Broto Glacial"),
    region("Montanhas", "das Montanhas", "MountainAmethyst", "Ametista das Montanhas", "Pupple Slime", "Colosso das Montanhas"),
    region("Selva", "da Selva", "JungleRuby", "Rubi da Selva", "Myconid Red", "Matriarca Rubra"),
    region("Gelo Eterno", "do Gelo Eterno", "EternalSapphire", "Safira Eterna", "Archer Goblin", "Arqueiro do Gelo Eterno"),
];

pub fn region_of(biome: Biome) -> Option<&'static Region> {
    let place = crate::zones::zone_name(biome);
    REGIONS.iter().find(|r| r.place == place)
}

pub fn relic_label(item: &str) -> Option<&'static str> {
    REGIONS.iter().find(|r| r.relic == item).map(|r| r.relic_label)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub cell: (i32, i32),
    pub kind: SiteKind,
    pub origin: (i32, i32),
    pub region: &'static Region,
    pub level: u32,
}

fn hash(a: i32, b: i32, salt: u32) -> u32 {
    slot_noise(a, b, 0x51E5_0000 ^ salt)
}

pub fn cell_of(sx: i32, sy: i32) -> (i32, i32) {
    (sx.div_euclid(CELL_SLOTS), sy.div_euclid(CELL_SLOTS))
}

fn outline(cell: (i32, i32)) -> Option<(SiteKind, (i32, i32))> {
    let kind = match hash(cell.0, cell.1, 1) % 100 {
        0..=29 => SiteKind::Cave,
        30..=59 => SiteKind::Ruin,
        60..=74 => SiteKind::Lair,
        _ => return None,
    };
    let (w, h) = kind.size();
    let place = |salt: u32, len: i32| MARGIN + (hash(cell.0, cell.1, salt) % (CELL_SLOTS - len - 2 * MARGIN) as u32) as i32;
    Some((kind, (cell.0 * CELL_SLOTS + place(2, w), cell.1 * CELL_SLOTS + place(3, h))))
}

fn settle(cell: (i32, i32), kind: SiteKind, origin: (i32, i32)) -> Option<Site> {
    let (w, h) = kind.size();
    let tile = |x: i32, y: i32| crate::slots::slot_tile(origin.0 + x, origin.1 + y);
    let middle = tile(w / 2, h / 2);
    let region = region_of(crate::earth::biome_at_tile(middle.0, middle.1)?)?;
    for (x, y) in [(0, 0), (w, 0), (0, h), (w, h), (w / 2, 0)] {
        let t = tile(x, y);
        region_of(crate::earth::biome_at_tile(t.0, t.1)?)?;
    }
    let spawn = crate::earth::spawn_tile();
    if (middle.0 - spawn.0).abs().max((middle.1 - spawn.1).abs()) < CELL_TILES / 2 {
        return None;
    }
    Some(Site { cell, kind, origin, region, level: crate::zones::zone_level(middle.0, middle.1) })
}

pub fn site_in(cell: (i32, i32)) -> Option<Site> {
    let (kind, origin) = outline(cell)?;
    settle(cell, kind, origin)
}

pub fn site_at(sx: i32, sy: i32, grow: i32) -> Option<Site> {
    let cell = cell_of(sx, sy);
    let (kind, o) = outline(cell)?;
    let (w, h) = kind.size();
    let inside = sx >= o.0 - grow && sy >= o.1 - grow && sx < o.0 + w + grow && sy < o.1 + h + grow;
    if inside { settle(cell, kind, o) } else { None }
}

pub fn covers(sx: i32, sy: i32) -> bool {
    crate::villages::covers(sx, sy) || site_at(sx, sy, 1).is_some()
}

pub fn sites_near(sx: i32, sy: i32, cells: i32) -> impl Iterator<Item = Site> {
    let c = cell_of(sx, sy);
    (-cells..=cells).flat_map(move |dx| (-cells..=cells).filter_map(move |dy| site_in((c.0 + dx, c.1 + dy))))
}

pub fn sites_within(x: f64, y: f64, range: f64) -> impl Iterator<Item = Site> {
    let c = crate::housing::slot_at_global(x, y);
    let c = cell_of(c.0, c.1);
    (-1..=1)
        .flat_map(move |dx| (-1..=1).map(move |dy| (c.0 + dx, c.1 + dy)))
        .filter_map(move |cell| {
            let (kind, o) = outline(cell)?;
            let (w, h) = kind.size();
            let (cx, cy) = crate::housing::slot_center_global(o.0 + w / 2, o.1 + h / 2);
            if (cx - x).hypot(cy - y) > range { None } else { settle(cell, kind, o) }
        })
}

pub fn piece_at(sx: i32, sy: i32, layer: Layer) -> Option<&'static Piece> {
    if crate::villages::at(sx, sy, 0).is_some() {
        return crate::villages::piece_at(sx, sy, layer);
    }
    if let Some(p) = crate::depths::piece_at(sx, sy, layer) {
        return Some(p);
    }
    let s = site_at(sx, sy, 1)?;
    if s.shrine() == (sx, sy) {
        return crate::housing::get(crate::villages::SHRINE).filter(|p| p.layer() == layer);
    }
    if site_at(sx, sy, 0).is_none() {
        return None;
    }
    s.layers(sx - s.origin.0, sy - s.origin.1)[layer as usize].and_then(crate::housing::get)
}

pub fn site_of_pack(pack: u64) -> Option<Site> {
    if pack & PACK_BIT == 0 {
        return None;
    }
    let part = |shift: u32| ((pack >> shift) & 0x1F_FFFF) as i32 - KEY_BIAS;
    site_in((part(21), part(0)))
}

type Layers = [Option<&'static str>; 3];

impl Site {
    pub fn key(&self) -> u64 {
        (((self.cell.0 + KEY_BIAS) as u64) << 21) | (self.cell.1 + KEY_BIAS) as u64
    }

    pub fn pack(&self) -> u64 {
        PACK_BIT | self.key()
    }

    pub fn center(&self) -> (f64, f64) {
        let (w, h) = self.kind.size();
        crate::housing::slot_center_global(self.origin.0 + w / 2, self.origin.1 + h / 2)
    }

    pub fn title(&self) -> String {
        let what = match self.kind {
            SiteKind::Cave => "Caverna",
            SiteKind::Ruin => "Ruína",
            SiteKind::Lair => "Covil",
        };
        format!("{what} {}", self.region.of_place)
    }

    pub fn boss_level(&self) -> u32 {
        (self.level + BOSS_LEVEL_BONUS).min(crate::zones::LEVEL_CAP)
    }

    fn noise(&self, x: i32, y: i32, salt: u32) -> u32 {
        hash(self.origin.0 + x, self.origin.1 + y, salt)
    }

    fn chest_local(&self) -> (i32, i32) {
        let (w, h) = self.kind.size();
        (w / 2, h - 3)
    }

    pub fn chest(&self) -> (i32, i32) {
        let c = self.chest_local();
        (self.origin.0 + c.0, self.origin.1 + c.1)
    }

    pub fn shrine(&self) -> (i32, i32) {
        (self.origin.0 + self.kind.size().0 / 2 + 2, self.origin.1 - 1)
    }

    fn oval(&self, x: i32, y: i32) -> f32 {
        let (w, h) = self.kind.size();
        let u = (x - w / 2) as f32 / (w / 2) as f32;
        let v = (y - h / 2) as f32 / (h / 2) as f32;
        u * u + v * v
    }

    fn aisle(&self, x: i32, y: i32) -> bool {
        let c = self.chest_local();
        (x - c.0).abs() <= 1 && y <= c.1 + 1
    }

    fn hollow(&self, x: i32, y: i32) -> bool {
        let (w, h) = self.kind.size();
        if x == w / 2 && (0..h / 2).contains(&y) {
            return true;
        }
        if x < 1 || y < 1 || x > w - 2 || y > h - 2 {
            return false;
        }
        let d = self.oval(x, y);
        d < 0.55 || d < 0.82 && self.noise(x, y, 5) % 3 != 0 || self.aisle(x, y) && y > 1
    }

    pub fn layers(&self, x: i32, y: i32) -> Layers {
        match self.kind {
            SiteKind::Cave => self.cave(x, y),
            SiteKind::Ruin => self.ruin(x, y),
            SiteKind::Lair => self.lair(x, y),
        }
    }

    fn cave(&self, x: i32, y: i32) -> Layers {
        if self.hollow(x, y) {
            let solid = if (x, y) == self.chest_local() {
                Some("old_chest")
            } else if !self.aisle(x, y) && self.noise(x, y, 6) % 7 == 0 {
                Some("crystal")
            } else {
                None
            };
            return [Some("cave_floor"), solid, Some("cave_roof")];
        }
        let edge = (-1..=1).any(|dx| (-1..=1).any(|dy| self.hollow(x + dx, y + dy)));
        if edge { [Some("cave_floor"), Some("cave_wall"), Some("cave_roof")] } else { [None; 3] }
    }

    fn ruin(&self, x: i32, y: i32) -> Layers {
        let (w, h) = self.kind.size();
        let n = self.noise(x, y, 7) % 100;
        let floor = (n < 72 || self.aisle(x, y)).then_some("ruin_floor");
        let door = (x - w / 2).abs() <= 1 && y == 0;
        let solid = if (x, y) == self.chest_local() {
            Some("old_chest")
        } else if door {
            None
        } else if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
            match n {
                0..=57 => Some("ruin_wall"),
                58..=79 => Some("ruin_rubble"),
                _ => None,
            }
        } else if (x == 3 || x == w - 4) && (y == 3 || y == h - 4) {
            Some("pillar")
        } else {
            None
        };
        [floor, solid, None]
    }

    fn lair(&self, x: i32, y: i32) -> Layers {
        let d = self.oval(x, y);
        if d > 1.02 {
            return [None; 3];
        }
        let floor = (d < 0.6 || self.noise(x, y, 8) % 100 < 60).then_some("ruin_floor");
        let solid = if (x, y) == self.chest_local() {
            Some("old_chest")
        } else if d > 0.8 && !self.aisle(x, y) {
            match self.noise(x, y, 9) % 100 {
                0..=24 => Some("pillar"),
                25..=59 => Some("ruin_rubble"),
                _ => None,
            }
        } else {
            None
        };
        [floor, solid, None]
    }

    pub fn cells(&self) -> impl Iterator<Item = ((i32, i32), &'static Piece)> {
        let s = *self;
        let (w, h) = s.kind.size();
        (0..w).flat_map(move |x| {
            (0..h).flat_map(move |y| {
                s.layers(x, y).into_iter().flatten().filter_map(crate::housing::get).map(move |p| ((s.origin.0 + x, s.origin.1 + y), p))
            })
        })
        .chain(crate::housing::get(crate::villages::SHRINE).map(|p| (s.shrine(), p)))
    }

    pub fn guard_spots(&self, n: usize) -> Vec<(i32, i32)> {
        let (w, h) = self.kind.size();
        let mut open: Vec<(u32, (i32, i32))> = (1..w - 1)
            .flat_map(|x| (3..h - 1).map(move |y| (x, y)))
            .filter(|&(x, y)| {
                let l = self.layers(x, y);
                l[0].is_some() && l[1].is_none() && self.oval(x, y) < 0.7
            })
            .map(|(x, y)| (self.noise(x, y, 10), (self.origin.0 + x, self.origin.1 + y)))
            .collect();
        open.sort();
        open.into_iter().take(n).map(|(_, s)| s).collect()
    }

    pub fn guards(&self) -> usize {
        match self.kind {
            SiteKind::Cave => 4,
            SiteKind::Ruin => 3,
            SiteKind::Lair => 2,
        }
    }
}

pub fn discovery_xp(level: u32) -> u64 {
    30 + 10 * u64::from(level)
}

pub fn chest_gold(level: u32, kind: SiteKind) -> u64 {
    let base = 15 + 4 * u64::from(level);
    if kind == SiteKind::Lair { base * 2 } else { base }
}

pub fn chest_ore(level: u32) -> &'static str {
    match level {
        0..=11 => crate::crafting::COPPER_ORE,
        12..=29 => crate::crafting::IRON_ORE,
        _ => crate::crafting::GOLD_ORE,
    }
}

pub fn chest_ready(opened_at: u64, now: u64) -> bool {
    opened_at == 0 || now >= opened_at + CHEST_REFRESH_SECS
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn sample() -> Vec<Site> {
        let s = crate::earth::spawn_tile();
        let mid = cell_of(s.0 * SLOTS_PER_TILE, s.1 * SLOTS_PER_TILE);
        (-14..14).flat_map(|x| (-14..14).filter_map(move |y| site_in((mid.0 + x, mid.1 + y)))).collect()
    }

    #[test]
    fn the_world_has_every_kind_of_site() {
        let all = sample();
        assert!(all.len() > 100, "{}", all.len());
        for k in [SiteKind::Cave, SiteKind::Ruin, SiteKind::Lair] {
            assert!(all.iter().any(|s| s.kind == k));
        }
    }

    #[test]
    fn every_chest_can_be_reached_from_outside() {
        for s in sample() {
            let (w, h) = s.kind.size();
            let blocked = |x: i32, y: i32| s.layers(x, y)[1].and_then(crate::housing::get).is_some_and(Piece::blocks_player);
            let mut seen = HashSet::from([(w / 2, -1)]);
            let mut todo = vec![(w / 2, -1)];
            while let Some((x, y)) = todo.pop() {
                for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if (-1..=w).contains(&n.0) && (-1..=h).contains(&n.1) && !blocked(n.0, n.1) && seen.insert(n) {
                        todo.push(n);
                    }
                }
            }
            let c = s.chest_local();
            assert!(seen.contains(&(c.0, c.1 - 1)), "{s:?}");
            for g in s.guard_spots(s.guards() + 1) {
                assert!(piece_at(g.0, g.1, Layer::Solid).is_none());
            }
            assert_eq!(s.guard_spots(s.guards() + 1).len(), s.guards() + 1);
        }
    }

    #[test]
    fn caves_only_open_at_the_entrance() {
        for s in sample().iter().filter(|s| s.kind == SiteKind::Cave) {
            let (w, h) = s.kind.size();
            for x in -1..=w {
                for y in -1..=h {
                    let edge = x < 0 || y < 0 || x >= w || y >= h;
                    if edge || !s.hollow(x, y) {
                        continue;
                    }
                    for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                        let out = n.0 < 0 || n.1 < 0 || n.0 >= w || n.1 >= h || s.layers(n.0, n.1) == [None; 3];
                        assert!(!out || (x, y) == (w / 2, 0), "{s:?} leaks at {x},{y}");
                    }
                }
            }
        }
    }

    #[test]
    fn lookups_agree_and_stay_in_their_cell() {
        for s in sample() {
            assert_eq!(site_of_pack(s.pack()), Some(s));
            let c = s.chest();
            assert_eq!(piece_at(c.0, c.1, Layer::Solid).unwrap().id, "old_chest");
            assert_eq!(site_at(c.0, c.1, 0), Some(s));
            let (w, h) = s.kind.size();
            assert_eq!(cell_of(s.origin.0 - 1, s.origin.1 - 1), s.cell);
            assert_eq!(cell_of(s.origin.0 + w, s.origin.1 + h), s.cell);
            let (x, y) = s.center();
            assert!(sites_within(x, y, 5.0).any(|o| o == s));
        }
        assert_eq!(site_of_pack(12345), None);
    }

    #[test]
    fn each_region_has_its_own_relic_boss_and_furniture() {
        let relics: HashSet<_> = REGIONS.iter().map(|r| r.relic).collect();
        assert_eq!(relics.len(), REGIONS.len());
        for r in &REGIONS {
            assert!(crate::mob_config::mob_kind(r.boss).is_some(), "{}", r.boss);
            assert!(!crate::action_combat::mob_profile(r.boss).rooted);
            assert_eq!(crate::housing::PIECES.iter().filter(|p| p.cost.iter().any(|c| c.0 == r.relic)).count(), 1);
            assert!(relic_label(r.relic).is_some());
        }
        for b in [Biome::Grass, Biome::Forest, Biome::Desert, Biome::Taiga, Biome::Tundra, Biome::Mountain, Biome::Rainforest, Biome::PolarIce] {
            assert!(region_of(b).is_some());
        }
        assert!(region_of(Biome::Water).is_none() && region_of(Biome::City).is_none());
    }

    #[test]
    fn chests_refill_and_pay_more_in_harder_places() {
        assert!(chest_ready(0, 10) && !chest_ready(100, 200) && chest_ready(100, 100 + CHEST_REFRESH_SECS));
        assert!(chest_gold(40, SiteKind::Cave) > chest_gold(5, SiteKind::Cave));
        assert!(chest_gold(5, SiteKind::Lair) > chest_gold(5, SiteKind::Ruin));
        assert!(discovery_xp(20) > discovery_xp(1));
    }

    #[test]
    fn nobody_starts_inside_a_site() {
        for s in sample() {
            let c = s.chest();
            let (q, r) = crate::slots::slot_tile(c.0, c.1);
            assert!(!crate::zones::is_starter_tile(q, r));
        }
    }

    #[test]
    fn trees_never_grow_inside_a_site() {
        for s in sample().iter().take(20) {
            for (c, _) in s.cells() {
                assert!(crate::scenery::tree_at_slot(c.0, c.1).is_none());
            }
        }
    }
}
