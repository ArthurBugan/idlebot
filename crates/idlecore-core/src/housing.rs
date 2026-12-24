use std::collections::{HashSet, VecDeque};

use crate::crafting::{COAL, FIBER, LEATHER, METAL_PART, ROPE, SEED, STICK, STONE, WOOD};
use crate::slots::SLOT_SIZE;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Layer {
    Floor = 0,
    Solid = 1,
    Roof = 2,
}

impl Layer {
    pub const ALL: [Layer; 3] = [Layer::Floor, Layer::Solid, Layer::Roof];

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
    Roof,
    Furniture,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Structure,
    Cover,
    Furniture,
    Rare,
}

impl Group {
    pub const ALL: [Group; 4] = [Group::Structure, Group::Cover, Group::Furniture, Group::Rare];

    pub fn label(self) -> &'static str {
        match self {
            Group::Structure => "Paredes",
            Group::Cover => "Pisos",
            Group::Furniture => "Móveis",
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
}

const fn piece(id: &'static str, label: &'static str, role: Role, cost: &'static [(&'static str, u32)], comfort: u32) -> Piece {
    Piece { id, label, role, cost, comfort }
}

pub const BED: &str = "bed";
pub const CHEST: &str = "StorageChest";
pub const FIREPLACE: &str = "fireplace";
pub const LAMP: &str = "lamp";
pub const CHAIR: &str = "chair";
pub const CAVE_ROOF: &str = "cave_roof";
pub const CRYSTAL: &str = "crystal";
pub const OLD_CHEST: &str = "old_chest";

pub const PIECES: &[Piece] = &[
    piece("wall_wood", "Parede de madeira", Role::Wall, &[(WOOD, 2)], 0),
    piece("wall_stone", "Parede de pedra", Role::Wall, &[(STONE, 2)], 0),
    piece("wall_brick", "Parede de tijolo", Role::Wall, &[(STONE, 2), (COAL, 1)], 0),
    piece("window_wood", "Janela de madeira", Role::Window, &[(WOOD, 2), (STONE, 1)], 0),
    piece("window_stone", "Janela de pedra", Role::Window, &[(STONE, 3)], 0),
    piece("door_wood", "Porta", Role::Door, &[(WOOD, 4)], 0),
    piece("fence_wood", "Cerca", Role::Fence, &[(STICK, 2)], 0),
    piece("floor_wood", "Piso de madeira", Role::Floor, &[(WOOD, 1)], 0),
    piece("floor_stone", "Piso de pedra", Role::Floor, &[(STONE, 1)], 0),
    piece("rug_red", "Tapete vermelho", Role::Floor, &[(FIBER, 3)], 2),
    piece("rug_blue", "Tapete azul", Role::Floor, &[(FIBER, 3)], 2),
    piece("roof_thatch", "Telhado de palha", Role::Roof, &[(FIBER, 2)], 0),
    piece("roof_wood", "Telhado de madeira", Role::Roof, &[(WOOD, 1)], 0),
    piece("roof_slate", "Telhado de ardósia", Role::Roof, &[(STONE, 1)], 0),
    piece(BED, "Cama", Role::Furniture, &[(WOOD, 6), (FIBER, 8)], 6),
    piece(CHEST, "Baú", Role::Furniture, &[(WOOD, 8), (METAL_PART, 2)], 1),
    piece("table", "Mesa", Role::Furniture, &[(WOOD, 4)], 3),
    piece(CHAIR, "Cadeira", Role::Furniture, &[(WOOD, 2)], 2),
    piece("bookshelf", "Estante de livros", Role::Furniture, &[(WOOD, 6), (LEATHER, 2)], 5),
    piece("wardrobe", "Guarda-roupa", Role::Furniture, &[(WOOD, 8), (ROPE, 1)], 4),
    piece(FIREPLACE, "Lareira", Role::Furniture, &[(STONE, 12), (COAL, 2)], 7),
    piece("plant", "Vaso de planta", Role::Furniture, &[(SEED, 2), (STONE, 1)], 3),
    piece(LAMP, "Tocha de chão", Role::Furniture, &[(STICK, 2), (COAL, 1)], 3),
    piece("clock", "Relógio de pêndulo", Role::Furniture, &[("FieldAmber", 3), (WOOD, 10)], 10),
    piece("piano", "Piano", Role::Furniture, &[("ForestEmerald", 3), (WOOD, 14)], 10),
    piece("mirror", "Espelho de corpo", Role::Furniture, &[("DesertGlass", 3), (WOOD, 6)], 10),
    piece("sword_rack", "Suporte de espadas", Role::Furniture, &[("TaigaQuartz", 3), (WOOD, 8)], 10),
    piece("winter_tree", "Árvore de inverno", Role::Furniture, &[("AncientIce", 3), (WOOD, 8)], 10),
    piece("armor_stand", "Armadura de exposição", Role::Furniture, &[("MountainAmethyst", 3), (STONE, 10)], 10),
    piece("winged_statue", "Estátua alada", Role::Furniture, &[("JungleRuby", 3), (STONE, 16)], 10),
    piece("treasure_shelf", "Estante de tesouros", Role::Furniture, &[("EternalSapphire", 3), (WOOD, 12)], 10),
    piece("armchair", "Poltrona", Role::Furniture, &[("armchair", 1)], 5),
    piece("sofa", "Sofá", Role::Furniture, &[("sofa", 1)], 7),
    piece("cat_tower", "Torre de gato", Role::Furniture, &[("cat_tower", 1)], 9),
    piece("phone_booth", "Cabine telefônica", Role::Furniture, &[("phone_booth", 1)], 11),
    piece("moai", "Cabeça de pedra", Role::Furniture, &[("moai", 1)], 13),
    piece("fountain", "Fonte de água", Role::Furniture, &[("fountain", 1)], 16),
];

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

pub fn get(id: &str) -> Option<&'static Piece> {
    PIECES.iter().chain(SITE_PIECES).chain(crate::villages::PIECES).find(|p| p.id == id)
}

pub fn buildable(id: &str) -> Option<&'static Piece> {
    PIECES.iter().find(|p| p.id == id)
}

impl Piece {
    pub fn layer(&self) -> Layer {
        match self.role {
            Role::Floor => Layer::Floor,
            Role::Roof => Layer::Roof,
            _ => Layer::Solid,
        }
    }

    pub fn group(&self) -> Group {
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
            Role::Furniture => self.id != CHAIR,
            Role::Door | Role::Floor | Role::Roof => false,
        }
    }

    pub fn blocks_mob(&self) -> bool {
        self.role == Role::Door || self.blocks_player()
    }

    pub fn replaces(&self, old: &Piece) -> bool {
        self.id != old.id && self.layer() == old.layer() && (self.role == Role::Furniture) == (old.role == Role::Furniture)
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
mod tests {
    use super::*;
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
        for g in Group::ALL {
            assert!(PIECES.iter().any(|p| p.group() == g));
        }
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
        for (i, p) in PIECES.iter().filter(|p| p.role == Role::Furniture).enumerate() {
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
