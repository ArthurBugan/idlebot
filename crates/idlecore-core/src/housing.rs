use std::collections::{HashSet, VecDeque};

use crate::slots::SLOT_SIZE;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Layer {
    Floor = 0,
    Solid = 1,
    Roof = 2,
    Hang = 3,
}

impl Layer {
    pub const ALL: [Layer; 4] = [Layer::Floor, Layer::Solid, Layer::Roof, Layer::Hang];

    pub fn from_u8(v: u8) -> Option<Layer> {
        Self::ALL.into_iter().find(|l| *l as u8 == v)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Floor,
    Wall,
    Window,
    Door,
    Fence,
    Gate,
    Roof,
    Furniture,
    Hang,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Structure,
    Cover,
    Furniture,
    Room,
    Decor,
    Yard,
    Farm,
    Rare,
}

impl Group {
    pub const ALL: [Group; 8] = [Group::Structure, Group::Cover, Group::Furniture, Group::Room, Group::Decor, Group::Yard, Group::Farm, Group::Rare];

    pub fn label(self) -> &'static str {
        match self {
            Group::Structure => "Paredes",
            Group::Cover => "Pisos",
            Group::Furniture => "Móveis",
            Group::Room => "Cômodos",
            Group::Decor => "Enfeites",
            Group::Yard => "Quintal",
            Group::Farm => "Fazenda",
            Group::Rare => "Raros",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub id: &'static str,
    pub label: &'static str,
    pub role: Role,
    pub cost: &'static [(&'static str, u32)],
    pub comfort: u32,
    pub looks: &'static [&'static str],
    pub shelf: Option<Group>,
    pub size: (i32, i32),
}

pub(crate) const fn piece(id: &'static str, label: &'static str, role: Role, cost: &'static [(&'static str, u32)], comfort: u32) -> Piece {
    Piece { id, label, role, cost, comfort, looks: &[], shelf: None, size: (1, 1) }
}

impl Piece {
    const fn on(self, shelf: Group) -> Piece {
        Piece { shelf: Some(shelf), ..self }
    }

    const fn looks(self, looks: &'static [&'static str]) -> Piece {
        Piece { looks, ..self }
    }

    const fn size(self, w: i32, d: i32) -> Piece {
        Piece { size: (w, d), ..self }
    }
}

pub const LOOK_MARK: char = '#';
pub const PART: &str = "part";
pub const PARTS_WIDE: i32 = 4;
const PART_PIECE: Piece = piece(PART, "Parte de uma construção", Role::Furniture, &[], 0);

pub const BED: &str = "bed";
pub const BEDS: [&str; 2] = [BED, "bed_double"];
pub const CHEST: &str = "StorageChest";
pub const FIREPLACE: &str = "fireplace";
pub const LAMP: &str = "lamp";
pub const CHAIR: &str = "chair";
pub const CAVE_ROOF: &str = "cave_roof";
pub const CRYSTAL: &str = "crystal";
pub const OLD_CHEST: &str = "old_chest";

mod catalog;
mod permit;
pub use catalog::PIECES;
pub use permit::{may_remove, permit, Ground, Placed, Refusal};

pub const SITE_PIECES: &[Piece] = &[
    piece("cave_wall", "Rocha", Role::Wall, &[], 0),
    piece("cave_floor", "Chão da caverna", Role::Floor, &[], 0),
    piece(CAVE_ROOF, "Teto da caverna", Role::Roof, &[], 0),
    piece(CRYSTAL, "Cristal", Role::Furniture, &[], 0),
    piece("ruin_wall", "Parede antiga", Role::Wall, &[], 0),
    piece("ruin_rubble", "Entulho", Role::Fence, &[], 0),
    piece("ruin_floor", "Piso antigo", Role::Floor, &[], 0),
    piece("pillar", "Coluna antiga", Role::Furniture, &[], 0),
    piece(OLD_CHEST, "Baú antigo", Role::Furniture, &[], 0),
    piece(crate::depths::STAIRS, "Escadaria", Role::Furniture, &[], 0),
];

pub fn split(kind: &str) -> (&str, u8) {
    match kind.split_once(LOOK_MARK) {
        Some((id, look)) => (id, look.parse().unwrap_or(0)),
        None => (kind, 0),
    }
}

pub fn kind_of(id: &str, look: u8) -> String {
    if look == 0 { id.to_string() } else { format!("{id}{LOOK_MARK}{look}") }
}

pub fn get(kind: &str) -> Option<&'static Piece> {
    let id = split(kind).0;
    if id == PART {
        return Some(&PART_PIECE);
    }
    PIECES.iter().chain(SITE_PIECES).chain(crate::villages::PIECES).find(|p| p.id == id)
}

pub fn buildable(kind: &str) -> Option<&'static Piece> {
    let (id, look) = split(kind);
    PIECES.iter().find(|p| p.id == id && kind_of(id, look) == kind && usize::from(look) < p.looks.len().max(1))
}

pub fn part_kind(dx: i32, dy: i32) -> String {
    kind_of(PART, (dx + dy * PARTS_WIDE) as u8)
}

pub fn part_anchor(slot: (i32, i32), look: u8) -> (i32, i32) {
    (slot.0 - i32::from(look) % PARTS_WIDE, slot.1 - i32::from(look) / PARTS_WIDE)
}

impl Piece {
    pub fn layer(&self) -> Layer {
        match self.role {
            Role::Floor => Layer::Floor,
            Role::Roof => Layer::Roof,
            Role::Hang => Layer::Hang,
            _ => Layer::Solid,
        }
    }

    pub fn cells(&self, at: (i32, i32)) -> impl Iterator<Item = (i32, i32)> + use<> {
        let (w, d) = self.size;
        (0..d).flat_map(move |dy| (0..w).map(move |dx| (at.0 + dx, at.1 + dy)))
    }

    pub fn big(&self) -> bool {
        self.size != (1, 1)
    }

    pub fn is_bed(&self) -> bool {
        BEDS.contains(&self.id)
    }

    pub fn holds_hang(&self) -> bool {
        matches!(self.role, Role::Wall | Role::Window)
    }

    pub fn look_name(&self, look: u8) -> Option<&'static str> {
        self.looks.get(usize::from(look)).copied()
    }

    pub fn group(&self) -> Group {
        if let Some(g) = self.shelf {
            return g;
        }
        match self.role {
            Role::Floor | Role::Roof => Group::Cover,
            Role::Furniture if self.cost.iter().any(|c| c.0 == self.id || crate::landmarks::relic_label(c.0).is_some()) => Group::Rare,
            Role::Furniture => Group::Furniture,
            _ => Group::Structure,
        }
    }

    pub fn encloses(&self) -> bool {
        matches!(self.role, Role::Wall | Role::Window | Role::Door)
    }

    pub fn blocks_player(&self) -> bool {
        match self.role {
            Role::Wall | Role::Window | Role::Fence => true,
            Role::Furniture => ![CHAIR, "stool", "bench", "log_seat"].contains(&self.id),
            Role::Door | Role::Gate | Role::Floor | Role::Roof | Role::Hang => false,
        }
    }

    pub fn blocks_mob(&self) -> bool {
        matches!(self.role, Role::Door | Role::Gate) || self.blocks_player()
    }

    pub fn replaces(&self, old: &Piece) -> bool {
        self.id != old.id && self.fits_over(old)
    }

    fn fits_over(&self, old: &Piece) -> bool {
        let single = |p: &Piece| !p.big() && p.id != PART;
        single(self) && single(old) && self.layer() == old.layer() && (self.role == Role::Furniture) == (old.role == Role::Furniture)
    }

    pub fn swaps(&self, look: u8, old: &Piece, old_look: u8) -> bool {
        (self.id, look) != (old.id, old_look) && self.fits_over(old)
    }

    pub fn missing(&self, have: impl Fn(&str) -> u64) -> Vec<(&'static str, u64)> {
        self.cost.iter().filter_map(|(i, n)| {
            let left = u64::from(*n).saturating_sub(have(i));
            (left > 0).then_some((*i, left))
        }).collect()
    }
}

pub const REACH: f64 = 24.0;
pub const BED_REACH: f64 = 7.0;
pub const MAX_BLOCKS: usize = 1500;
pub const NEIGHBOR_GAP: i32 = 4;
pub const BYSTANDER_GAP: i32 = 2;
pub const ROOF_SPAN: i32 = 5;
pub const MAX_ROOM: usize = 150;
pub const MAX_ROOF_PATCH: usize = 900;
pub const BODY_RADIUS: f64 = 0.8;

const KEY_BIAS: i64 = 1 << 30;

pub fn block_key(sx: i32, sy: i32, layer: Layer) -> u64 {
    let x = (sx as i64 + KEY_BIAS) as u64 & 0x7FFF_FFFF;
    let y = (sy as i64 + KEY_BIAS) as u64 & 0x7FFF_FFFF;
    (x << 33) | (y << 2) | layer as u64
}

pub fn slot_at_global(x: f64, y: f64) -> (i32, i32) {
    let s = SLOT_SIZE as f64;
    ((x / s).floor() as i32, (y / s).floor() as i32)
}

pub fn slot_center_global(sx: i32, sy: i32) -> (f64, f64) {
    let s = SLOT_SIZE as f64;
    ((sx as f64 + 0.5) * s, (sy as f64 + 0.5) * s)
}

pub fn slot_gap(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

pub fn body_free(x: f64, y: f64, blocked: impl Fn(i32, i32) -> bool) -> bool {
    let r = BODY_RADIUS;
    [(-r, -r * 0.5), (r, -r * 0.5), (-r, r * 0.5), (r, r * 0.5)].iter().all(|(ox, oy)| {
        let (sx, sy) = slot_at_global(x + ox, y + oy);
        !blocked(sx, sy)
    })
}

pub fn line_clear(a: (f64, f64), b: (f64, f64), blocked: impl Fn(i32, i32) -> bool) -> bool {
    walk_until_blocked(a, b, blocked) == b
}

pub fn step_around(a: (f64, f64), b: (f64, f64), blocked: impl Fn(i32, i32) -> bool) -> (f64, f64) {
    let end = walk_until_blocked(a, b, &blocked);
    if end == b {
        return b;
    }
    for t in [(b.0, a.1), (a.0, b.1)] {
        if t != a && line_clear(a, t, &blocked) {
            return t;
        }
    }
    end
}

pub const WAY_OUT_REACH: i32 = 16;
pub const WAY_OUT_BUDGET: usize = 4000;

pub fn way_out(from: (f64, f64), reach: i32, budget: usize, blocked: impl Fn(i32, i32) -> bool) -> Option<(f64, f64)> {
    let start = slot_at_global(from.0, from.1);
    let mut came: std::collections::HashMap<(i32, i32), (i32, i32)> = std::collections::HashMap::new();
    let mut queue = std::collections::VecDeque::from([start]);
    came.insert(start, start);
    while let Some(c) = queue.pop_front() {
        if slot_gap(start, c) >= reach {
            let mut path = vec![c];
            let mut at = c;
            while at != start {
                at = came[&at];
                path.push(at);
            }
            path.reverse();
            let far = path.iter().rev().map(|s| slot_center_global(s.0, s.1)).find(|p| line_clear(from, *p, &blocked));
            return far.or_else(|| path.get(1).map(|s| slot_center_global(s.0, s.1)));
        }
        if came.len() >= budget {
            return None;
        }
        for n in [(c.0 + 1, c.1), (c.0 - 1, c.1), (c.0, c.1 + 1), (c.0, c.1 - 1)] {
            if !came.contains_key(&n) && !blocked(n.0, n.1) {
                came.insert(n, c);
                queue.push_back(n);
            }
        }
    }
    None
}

pub fn open_spot_near(from: (f64, f64), min: i32, max: i32, blocked: impl Fn(i32, i32) -> bool) -> Option<(f64, f64)> {
    let c = slot_at_global(from.0, from.1);
    let free = |x: i32, y: i32| !blocked(x, y) && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(dx, dy)| !blocked(x + dx, y + dy));
    (min..=max).find_map(|r| {
        (-r..=r).flat_map(|d| [(c.0 + d, c.1 - r), (c.0 + d, c.1 + r), (c.0 - r, c.1 + d), (c.0 + r, c.1 + d)]).find(|s| free(s.0, s.1)).map(|s| slot_center_global(s.0, s.1))
    })
}

pub fn walk_until_blocked(a: (f64, f64), b: (f64, f64), blocked: impl Fn(i32, i32) -> bool) -> (f64, f64) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let steps = (dx.hypot(dy) / (SLOT_SIZE as f64 * 0.25)).ceil().max(1.0) as i32;
    let mut cell = slot_at_global(a.0, a.1);
    let mut last = a;
    for i in 1..=steps {
        let t = f64::from(i) / f64::from(steps);
        let p = if i == steps { b } else { (a.0 + dx * t, a.1 + dy * t) };
        let c = slot_at_global(p.0, p.1);
        let pinched = c.0 != cell.0 && c.1 != cell.1 && blocked(c.0, cell.1) && blocked(cell.0, c.1);
        if c != cell && (pinched || blocked(c.0, c.1)) {
            return last;
        }
        cell = c;
        last = p;
    }
    b
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Cell {
    pub solid: Option<&'static Piece>,
    pub floor: Option<&'static Piece>,
    pub roof: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Room {
    pub cells: Vec<(i32, i32)>,
    pub sealed: bool,
    pub doors: usize,
    pub unroofed: usize,
    pub unfloored: usize,
    pub comfort: u32,
}

const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

pub fn survey(start: (i32, i32), at: impl Fn(i32, i32) -> Cell) -> Option<Room> {
    if at(start.0, start.1).solid.is_some_and(Piece::encloses) {
        return None;
    }
    let mut seen: HashSet<(i32, i32)> = HashSet::from([start]);
    let mut doors: HashSet<(i32, i32)> = HashSet::new();
    let mut kinds: HashSet<&'static str> = HashSet::new();
    let mut queue = VecDeque::from([start]);
    let mut room = Room { sealed: true, ..Default::default() };
    while let Some((x, y)) = queue.pop_front() {
        if room.cells.len() >= MAX_ROOM {
            room.sealed = false;
            return Some(room);
        }
        let c = at(x, y);
        room.cells.push((x, y));
        room.unroofed += usize::from(!c.roof);
        room.unfloored += usize::from(c.floor.is_none());
        for p in [c.solid, c.floor].into_iter().flatten() {
            if kinds.insert(p.id) {
                room.comfort += p.comfort;
            }
        }
        for (dx, dy) in SIDES {
            let n = (x + dx, y + dy);
            match at(n.0, n.1).solid {
                Some(p) if p.encloses() => {
                    if p.role == Role::Door {
                        doors.insert(n);
                    }
                }
                _ => {
                    if seen.insert(n) {
                        queue.push_back(n);
                    }
                }
            }
        }
    }
    room.doors = doors.len();
    if room.unfloored == 0 {
        room.comfort += 4;
    }
    room.comfort += match room.cells.len() {
        0..=8 => 0,
        9..=19 => 2,
        _ => 4,
    };
    Some(room)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Shelter = 1,
    Simple = 2,
    Cozy = 3,
    Grand = 4,
}

impl Tier {
    pub fn of(comfort: u32) -> Tier {
        match comfort {
            0..=9 => Tier::Shelter,
            10..=19 => Tier::Simple,
            20..=31 => Tier::Cozy,
            _ => Tier::Grand,
        }
    }

    pub fn from_u8(v: u8) -> Option<Tier> {
        [Tier::Shelter, Tier::Simple, Tier::Cozy, Tier::Grand].into_iter().find(|t| *t as u8 == v)
    }

    pub fn label(self) -> &'static str {
        match self {
            Tier::Shelter => "Abrigo",
            Tier::Simple => "Casa simples",
            Tier::Cozy => "Casa aconchegante",
            Tier::Grand => "Casa completa",
        }
    }

    pub fn rest_secs(self) -> u64 {
        match self {
            Tier::Shelter => 15 * 60,
            Tier::Simple => 20 * 60,
            Tier::Cozy => 30 * 60,
            Tier::Grand => 45 * 60,
        }
    }

    pub fn xp_pct(self) -> u64 {
        match self {
            Tier::Shelter => 10,
            Tier::Simple => 12,
            Tier::Cozy => 15,
            Tier::Grand => 20,
        }
    }
}

impl Room {
    pub fn is_home(&self) -> bool {
        self.sealed && self.doors > 0 && self.unroofed == 0
    }

    pub fn tier(&self) -> Option<Tier> {
        self.is_home().then(|| Tier::of(self.comfort))
    }

    pub fn status(&self) -> String {
        if !self.sealed {
            return "Área aberta: feche as paredes".to_string();
        }
        if self.doors == 0 {
            return "Falta uma porta".to_string();
        }
        if self.unroofed > 0 {
            return format!("Falta telhado em {} blocos", self.unroofed);
        }
        let t = Tier::of(self.comfort);
        format!("{} · conforto {} · descanso {} min · +{}% XP", t.label(), self.comfort, t.rest_secs() / 60, t.xp_pct())
    }
}

pub fn rested_xp_pct(tier: Option<Tier>) -> u64 {
    tier.map_or(crate::crafting::RESTED_XP_PCT, Tier::xp_pct)
}

pub fn roof_patch(start: (i32, i32), roofed: impl Fn(i32, i32) -> bool) -> HashSet<(i32, i32)> {
    let mut seen = HashSet::new();
    if !roofed(start.0, start.1) {
        return seen;
    }
    seen.insert(start);
    let mut queue = VecDeque::from([start]);
    while let Some((x, y)) = queue.pop_front() {
        if seen.len() >= MAX_ROOF_PATCH {
            break;
        }
        for (dx, dy) in SIDES {
            let n = (x + dx, y + dy);
            if !seen.contains(&n) && roofed(n.0, n.1) {
                seen.insert(n);
                queue.push_back(n);
            }
        }
    }
    seen
}

pub fn roof_supported(sx: i32, sy: i32, holds: impl Fn(i32, i32) -> bool) -> bool {
    (-ROOF_SPAN..=ROOF_SPAN).any(|dx| (-ROOF_SPAN..=ROOF_SPAN).any(|dy| holds(sx + dx, sy + dy)))
}

#[cfg(test)]
mod way_out_tests {
    use super::*;

    fn walled(x: i32, y: i32) -> bool {
        let ring = x.abs().max(y.abs()) == 5;
        ring && !(x == 5 && y == 3)
    }

    #[test]
    fn a_character_inside_walls_finds_the_gap() {
        let from = slot_center_global(0, 0);
        let out = way_out(from, 8, 4000, walled).unwrap();
        assert!(line_clear(from, out, walled));
        let mut at = from;
        for _ in 0..20 {
            match way_out(at, 8, 4000, walled) {
                Some(p) if slot_gap(slot_at_global(p.0, p.1), (0, 0)) >= 8 && line_clear(at, p, walled) => {
                    at = p;
                    break;
                }
                Some(p) => at = p,
                None => break,
            }
        }
        assert!(slot_gap(slot_at_global(at.0, at.1), (0, 0)) >= 8, "it walks out through the gap");
    }

    #[test]
    fn a_sealed_room_has_no_way_out_but_an_open_spot_nearby() {
        let sealed = |x: i32, y: i32| x.abs().max(y.abs()) == 5;
        assert_eq!(way_out(slot_center_global(0, 0), 8, 4000, sealed), None);
        let spot = open_spot_near(slot_center_global(0, 0), 6, 12, sealed).unwrap();
        let s = slot_at_global(spot.0, spot.1);
        assert!(s.0.abs().max(s.1.abs()) >= 6);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting::{FIBER, WOOD};
    use std::collections::HashMap;

    type Plan = HashMap<(i32, i32), Cell>;

    fn house(w: i32, h: i32) -> Plan {
        let mut m = Plan::new();
        for x in 0..w {
            for y in 0..h {
                let edge = x == 0 || y == 0 || x == w - 1 || y == h - 1;
                let solid = edge.then(|| get(if (x, y) == (1, 0) { "door_wood" } else { "wall_wood" }).unwrap());
                m.insert((x, y), Cell { solid, floor: get("floor_wood"), roof: true });
            }
        }
        m
    }

    fn look(m: &Plan, s: (i32, i32)) -> Option<Room> {
        survey(s, |x, y| m.get(&(x, y)).copied().unwrap_or_default())
    }

    #[test]
    fn piece_ids_are_unique_and_costed() {
        let ids: HashSet<_> = PIECES.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), PIECES.len());
        for p in PIECES {
            assert!(!p.cost.is_empty() && p.cost.iter().all(|(_, n)| *n > 0), "{}", p.id);
            assert_eq!(get(p.id), Some(p));
        }
        for p in PIECES {
            assert!(p.looks.len() < 64 && p.looks.iter().collect::<HashSet<_>>().len() == p.looks.len(), "{}", p.id);
            assert!(p.size.0 <= PARTS_WIDE && p.size.1 <= PARTS_WIDE && !p.id.contains(LOOK_MARK));
            assert!(!p.big() || p.role == Role::Furniture);
        }
        for g in Group::ALL {
            assert!(PIECES.iter().any(|p| p.group() == g));
        }
    }

    #[test]
    fn a_kind_carries_its_look() {
        assert_eq!(split("bed"), ("bed", 0));
        assert_eq!(split("bed#7"), ("bed", 7));
        assert_eq!((kind_of(BED, 0).as_str(), kind_of(BED, 3).as_str()), ("bed", "bed#3"));
        assert_eq!(get("bed#3").unwrap().id, BED);
        assert!(buildable("bed#3").is_some());
        for bad in ["bed#0", "bed#99", "bed#x", "bed#03", "part#1", "StorageChest#1"] {
            assert!(buildable(bad).is_none(), "{bad}");
        }
        let bed = get(BED).unwrap();
        assert!(bed.swaps(2, bed, 0) && !bed.swaps(2, bed, 2));
    }

    #[test]
    fn a_big_piece_covers_its_slots_and_parts_point_home() {
        let barn = get("barn").unwrap();
        let cells: Vec<_> = barn.cells((-5, 9)).collect();
        assert_eq!(cells.len() as i32, barn.size.0 * barn.size.1);
        for c in cells {
            let part = part_kind(c.0 + 5, c.1 - 9);
            assert_eq!(part_anchor(c, split(&part).1), (-5, 9));
        }
        let chair = get(CHAIR).unwrap();
        assert!(!chair.replaces(barn) && !barn.replaces(chair) && !chair.replaces(get("part#1").unwrap()));
        assert!(get("part#1").unwrap().blocks_player() && buildable(PART).is_none());
    }

    #[test]
    fn a_gate_opens_for_people_and_not_for_monsters() {
        let gate = get("gate").unwrap();
        assert!(!gate.blocks_player() && gate.blocks_mob() && !gate.encloses());
        assert_eq!(get("curtain").unwrap().layer(), Layer::Hang);
        assert!(get("window_wood").unwrap().holds_hang() && !gate.holds_hang());
    }

    #[test]
    fn site_pieces_exist_but_cannot_be_built() {
        for p in SITE_PIECES {
            assert_eq!(get(p.id), Some(p));
            assert!(buildable(p.id).is_none());
        }
    }

    #[test]
    fn keys_are_unique_across_the_whole_planet() {
        let mut seen = HashSet::new();
        for x in [-4_200_000, -1, 0, 1, 4_200_000] {
            for y in [-2_100_000, -1, 0, 1, 2_100_000] {
                for l in Layer::ALL {
                    assert!(seen.insert(block_key(x, y, l)));
                }
            }
        }
    }

    #[test]
    fn slots_round_trip_through_global_positions() {
        for s in [(0, 0), (-1, -1), (4_000_000, -2_000_000), (17, -33)] {
            let (x, y) = slot_center_global(s.0, s.1);
            assert_eq!(slot_at_global(x, y), s);
            let (q, r) = crate::grid::global_to_tile(x, y);
            assert_eq!(crate::slots::slot_tile(s.0, s.1), (q, r));
        }
    }

    #[test]
    fn closed_house_is_a_home() {
        let room = look(&house(6, 5), (2, 2)).unwrap();
        assert_eq!(room.cells.len(), 12);
        assert_eq!(room.doors, 1);
        assert!(room.is_home());
        assert_eq!(room.tier(), Some(Tier::Shelter));
        assert!(look(&house(6, 5), (0, 0)).is_none());
    }

    #[test]
    fn missing_wall_door_or_roof_is_not_a_home() {
        let mut open = house(6, 5);
        open.remove(&(0, 2));
        let r = look(&open, (2, 2)).unwrap();
        assert!(!r.sealed && r.tier().is_none());
        assert!(r.cells.len() <= MAX_ROOM);

        let mut no_door = house(6, 5);
        no_door.get_mut(&(1, 0)).unwrap().solid = get("wall_wood");
        assert_eq!(look(&no_door, (2, 2)).unwrap().status(), "Falta uma porta");

        let mut leaky = house(6, 5);
        leaky.get_mut(&(2, 2)).unwrap().roof = false;
        assert_eq!(look(&leaky, (3, 3)).unwrap().status(), "Falta telhado em 1 blocos");
    }

    #[test]
    fn fences_do_not_seal_a_room() {
        let mut m = house(6, 5);
        m.get_mut(&(0, 2)).unwrap().solid = get("fence_wood");
        assert!(!look(&m, (2, 2)).unwrap().sealed);
    }

    #[test]
    fn variety_of_furniture_raises_the_tier_and_repeats_do_not() {
        let mut m = house(8, 10);
        let base = look(&m, (2, 2)).unwrap().comfort;
        m.get_mut(&(2, 3)).unwrap().solid = get("chair");
        m.get_mut(&(3, 3)).unwrap().solid = get("chair");
        assert_eq!(look(&m, (2, 2)).unwrap().comfort, base + 2);
        for (i, p) in PIECES.iter().filter(|p| p.role == Role::Furniture).take(20).enumerate() {
            m.get_mut(&(1 + i as i32 % 6, 3 + i as i32 / 6)).unwrap().solid = Some(p);
        }
        assert_eq!(look(&m, (2, 2)).unwrap().tier(), Some(Tier::Grand));
    }

    #[test]
    fn better_tiers_give_better_rest() {
        let t = [Tier::Shelter, Tier::Simple, Tier::Cozy, Tier::Grand];
        for w in t.windows(2) {
            assert!(w[1].rest_secs() > w[0].rest_secs() && w[1].xp_pct() > w[0].xp_pct());
        }
        assert!(t[0].rest_secs() > crate::crafting::CAMPFIRE_REST_SECS);
        assert_eq!(rested_xp_pct(None), crate::crafting::RESTED_XP_PCT);
        for x in t {
            assert_eq!(Tier::from_u8(x as u8), Some(x));
        }
        assert_eq!(Tier::from_u8(0), None);
    }

    #[test]
    fn doors_stop_monsters_but_not_players() {
        let d = get("door_wood").unwrap();
        assert!(!d.blocks_player() && d.blocks_mob());
        let w = get("wall_wood").unwrap();
        assert!(w.blocks_player() && w.blocks_mob());
        assert!(!get(CHAIR).unwrap().blocks_player());
    }

    #[test]
    fn walls_swap_with_walls_but_never_with_furniture() {
        let (wall, window, bed) = (get("wall_wood").unwrap(), get("window_wood").unwrap(), get(BED).unwrap());
        assert!(window.replaces(wall) && !wall.replaces(wall));
        assert!(!bed.replaces(wall) && !wall.replaces(bed));
        assert!(!get("floor_wood").unwrap().replaces(wall));
    }

    #[test]
    fn fast_steps_cannot_tunnel_through_a_wall() {
        let wall = |x: i32, _: i32| x == 3;
        let a = slot_center_global(1, 0);
        let b = slot_center_global(6, 0);
        let end = walk_until_blocked(a, b, wall);
        assert_eq!(slot_at_global(end.0, end.1), (2, 0));
        assert!(!line_clear(a, b, wall));
        assert!(line_clear(a, slot_center_global(2, 0), wall));
        let inside = slot_center_global(3, 0);
        assert!(line_clear(inside, b, wall));
    }

    #[test]
    fn diagonal_corners_are_sealed_and_walls_can_be_slid_along() {
        let corner = |x: i32, y: i32| (x, y) == (1, 0) || (x, y) == (0, 1);
        assert!(!line_clear(slot_center_global(0, 0), slot_center_global(1, 1), corner));
        let wall = |x: i32, _: i32| x == 1;
        let a = slot_center_global(0, 0);
        let end = step_around(a, (a.0 + 3.0, a.1 + 1.0), wall);
        assert_eq!(end, (a.0, a.1 + 1.0));
        assert_eq!(step_around(a, (a.0, a.1 + 1.0), wall), (a.0, a.1 + 1.0));
    }

    #[test]
    fn body_keeps_its_width_from_walls() {
        let wall = |x: i32, _: i32| x == 1;
        let (x, y) = slot_center_global(0, 0);
        assert!(body_free(x, y, wall));
        assert!(!body_free(SLOT_SIZE as f64 - 0.1, y, wall));
    }

    #[test]
    fn roof_patch_follows_connected_tiles_only() {
        let roofed = |x: i32, y: i32| (0..3).contains(&x) && (0..2).contains(&y) || (10..12).contains(&x) && y == 0;
        assert_eq!(roof_patch((0, 0), roofed).len(), 6);
        assert_eq!(roof_patch((10, 0), roofed).len(), 2);
        assert!(roof_patch((5, 5), roofed).is_empty());
    }

    #[test]
    fn roof_needs_a_wall_nearby() {
        let holds = |x: i32, y: i32| (x, y) == (0, 0);
        assert!(roof_supported(ROOF_SPAN, 0, holds));
        assert!(!roof_supported(ROOF_SPAN + 1, 0, holds));
    }

    #[test]
    fn missing_reports_only_what_is_short() {
        let bed = get(BED).unwrap();
        assert_eq!(bed.missing(|i| if i == WOOD { 6 } else { 3 }), vec![(FIBER, 5)]);
        assert!(bed.missing(|_| 99).is_empty());
    }
}
