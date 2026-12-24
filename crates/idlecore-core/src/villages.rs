use std::sync::OnceLock;

use crate::housing::{self as hs, Layer, Piece, Role};
use crate::works;

pub const W: i32 = 36;
pub const H: i32 = 30;
pub const SAFE_GROW: i32 = 2;
pub const BUILD_GAP: i32 = 12;
pub const REACH: f64 = 6.5;
pub const CROWD_LIMIT: usize = 12;
pub const NEIGHBORHOOD_TILES: i32 = 48;
pub const RESPAWN_TILES: i32 = 64;
const ELBOW_ROOM: f64 = 2.5;

pub const PATH: &str = "village_path";
pub const PLAZA: &str = "village_plaza";
pub const WELL: &str = "village_well";
pub const MARKET: &str = "village_market";
pub const QUESTS: &str = "village_quests";
pub const BENCH: &str = "village_bench";
pub const FIRE: &str = "village_fire";
pub const LIGHT: &str = "village_light";
pub const BARREL: &str = "village_barrel";
pub const SIGN: &str = "village_sign";
pub const VENDOR: &str = "village_vendor";
pub const SHRINE: &str = "shrine";

const fn piece(id: &'static str, label: &'static str, role: Role) -> Piece {
    Piece { id, label, role, cost: &[], comfort: 0 }
}

pub const PIECES: &[Piece] = &[
    piece(PATH, "Caminho de terra", Role::Floor),
    piece(PLAZA, "Piso da praça", Role::Floor),
    piece(WELL, "Poço", Role::Furniture),
    piece(MARKET, "Quadro do mercado", Role::Furniture),
    piece(QUESTS, "Quadro de missões", Role::Furniture),
    piece(BENCH, "Bancada da vila", Role::Furniture),
    piece(FIRE, "Fogueira da vila", Role::Furniture),
    piece(LIGHT, "Poste de luz", Role::Furniture),
    piece(BARREL, "Barril", Role::Furniture),
    piece(SIGN, "Placa", Role::Furniture),
    piece(VENDOR, "Mercador", Role::Furniture),
    piece("folk_smith", "Ferreiro", Role::Furniture),
    piece("folk_fisher", "Pescador", Role::Furniture),
    piece("folk_cook", "Cozinheiro", Role::Furniture),
    piece("folk_witch", "Bruxa", Role::Furniture),
    piece("folk_farmer", "Fazendeira", Role::Furniture),
    piece("folk_mayor", "Prefeito", Role::Furniture),
    piece(SHRINE, "Santuário", Role::Furniture),
    piece(works::FORGE_SPOT, "Forja da vila", Role::Furniture),
    piece(works::MARKET_SPOT, "Mercado da vila", Role::Furniture),
    piece(works::GREENHOUSE_SPOT, "Estufa da vila", Role::Furniture),
    piece(works::WALL_SPOT, "Muralha da vila", Role::Furniture),
    piece(works::MONUMENT_SPOT, "Monumento da vila", Role::Furniture),
];

#[derive(Debug, PartialEq)]
pub struct Style {
    wall: &'static str,
    window: &'static str,
    roofs: [&'static str; 2],
}

const TIMBER: Style = Style { wall: "wall_wood", window: "window_wood", roofs: ["roof_thatch", "roof_wood"] };
const STONEWORK: Style = Style { wall: "wall_stone", window: "window_stone", roofs: ["roof_slate", "roof_wood"] };
const BRICKWORK: Style = Style { wall: "wall_brick", window: "window_wood", roofs: ["roof_wood", "roof_thatch"] };
const STYLES: [Style; 3] = [TIMBER, STONEWORK, BRICKWORK];

#[derive(Debug, PartialEq)]
pub struct Village {
    pub id: u8,
    pub name: &'static str,
    pub land: &'static str,
    pub origin: (i32, i32),
    style: usize,
}

const fn village(id: u8, name: &'static str, land: &'static str, origin: (i32, i32), style: usize) -> Village {
    Village { id, name, land, origin, style }
}

pub const VILLAGES: [Village; 6] = [
    village(0, "Vale do Trigo", "América do Norte", (-2132040, 999968), 0),
    village(1, "Pouso da Garça", "América do Sul", (-1220104, -690156), 2),
    village(2, "Campo Sereno", "Europa", (426740, 1177496), 1),
    village(3, "Acácia Alta", "África", (733320, -590340), 0),
    village(4, "Passo do Vento", "Ásia", (2472452, 896220), 1),
    village(5, "Terra Rubra", "Oceania", (3483364, -695840), 2),
];

struct House {
    at: (i32, i32),
    size: (i32, i32),
    door: i32,
    roof: usize,
    inside: &'static [(i32, i32, &'static str)],
}

const HOUSES: [House; 5] = [
    House { at: (3, 20), size: (7, 6), door: 3, roof: 0, inside: &[(1, 4, "bed"), (5, 4, "wardrobe"), (5, 1, "table"), (1, 1, "plant")] },
    House { at: (12, 21), size: (12, 6), door: 5, roof: 1, inside: &[(2, 4, "bookshelf"), (3, 4, "bookshelf"), (5, 4, "fireplace"), (9, 4, "bed"), (8, 2, "table"), (9, 2, "chair"), (2, 2, "table"), (3, 2, "chair")] },
    House { at: (26, 20), size: (7, 6), door: 3, roof: 0, inside: &[(1, 4, "bed"), (4, 4, "fireplace"), (1, 1, "table"), (5, 1, "plant")] },
    House { at: (3, 5), size: (7, 6), door: 3, roof: 1, inside: &[(1, 4, "bookshelf"), (5, 4, "bed"), (1, 1, "chair"), (5, 1, "plant")] },
    House { at: (26, 5), size: (7, 6), door: 3, roof: 1, inside: &[(1, 4, "fireplace"), (5, 4, "bed"), (5, 1, "table"), (1, 1, "wardrobe")] },
];

const PROPS: &[(i32, i32, &str)] = &[
    (17, 14, WELL),
    (15, 17, SHRINE),
    (20, 17, QUESTS),
    (22, 16, MARKET),
    (10, 16, works::FORGE_SPOT),
    (25, 16, works::MARKET_SPOT),
    (22, 6, works::GREENHOUSE_SPOT),
    (21, 2, works::WALL_SPOT),
    (13, 7, works::MONUMENT_SPOT),
    (13, 11, BENCH),
    (17, 11, VENDOR),
    (13, 14, "folk_smith"),
    (15, 11, "folk_fisher"),
    (23, 12, "folk_cook"),
    (13, 17, "folk_witch"),
    (20, 14, "folk_farmer"),
    (18, 17, "folk_mayor"),
    (21, 12, FIRE),
    (20, 11, "chair"),
    (22, 11, "chair"),
    (12, 10, LIGHT),
    (23, 10, LIGHT),
    (12, 18, LIGHT),
    (23, 18, LIGHT),
    (15, 5, LIGHT),
    (20, 5, LIGHT),
    (8, 12, LIGHT),
    (27, 12, LIGHT),
    (8, 18, LIGHT),
    (27, 18, LIGHT),
    (15, 2, SIGN),
    (3, 16, SIGN),
    (32, 16, SIGN),
    (10, 7, BARREL),
    (10, 8, BARREL),
    (25, 7, BARREL),
    (10, 22, BARREL),
    (25, 23, BARREL),
    (4, 18, "plant"),
    (31, 18, "plant"),
    (14, 19, "plant"),
    (21, 19, "plant"),
    (16, 7, "plant"),
    (19, 7, "plant"),
];

type Layers = [Option<&'static Piece>; 3];

fn paved(x: i32, y: i32) -> Option<&'static str> {
    if (12..=23).contains(&x) && (10..=18).contains(&y) {
        return Some(PLAZA);
    }
    let within = |xs: (i32, i32), ys: (i32, i32)| (xs.0..=xs.1).contains(&x) && (ys.0..=ys.1).contains(&y);
    let road = within((17, 18), (0, 9))
        || within((0, 11), (13, 14))
        || within((24, 35), (13, 14))
        || within((6, 6), (15, 19))
        || within((29, 29), (15, 19))
        || within((17, 17), (19, 20))
        || within((6, 16), (3, 3))
        || within((19, 29), (3, 3))
        || within((6, 6), (4, 4))
        || within((29, 29), (4, 4));
    road.then_some(PATH)
}

fn fenced(x: i32, y: i32) -> bool {
    let ring = x == 1 && (1..H - 1).contains(&y) || x == W - 2 && (1..H - 1).contains(&y) || y == 1 && (1..W - 1).contains(&x) || y == H - 2 && (1..W - 1).contains(&x);
    ring && paved(x, y).is_none()
}

fn draft(style: &'static Style, x: i32, y: i32) -> [Option<&'static str>; 3] {
    for h in &HOUSES {
        let (hx, hy) = (x - h.at.0, y - h.at.1);
        if hx < 0 || hy < 0 || hx >= h.size.0 || hy >= h.size.1 {
            continue;
        }
        let side = hx == 0 || hx == h.size.0 - 1;
        let front = hy == 0 || hy == h.size.1 - 1;
        let solid = if hy == 0 && hx == h.door {
            Some("door_wood")
        } else if side && front {
            Some(style.wall)
        } else if hy == 0 && (hx - h.door).abs() == 2 || side && hy == h.size.1 / 2 {
            Some(style.window)
        } else if side || front {
            Some(style.wall)
        } else {
            h.inside.iter().find(|i| (i.0, i.1) == (hx, hy)).map(|i| i.2)
        };
        return [Some("floor_wood"), solid, Some(style.roofs[h.roof])];
    }
    let solid = PROPS.iter().find(|p| (p.0, p.1) == (x, y)).map(|p| p.2).or(fenced(x, y).then_some("fence_wood"));
    [paved(x, y), solid, None]
}

fn plan(style: usize) -> &'static [Layers] {
    static PLANS: OnceLock<Vec<Vec<Layers>>> = OnceLock::new();
    &PLANS.get_or_init(|| {
        STYLES
            .iter()
            .map(|s| (0..W * H).map(|i| draft(s, i % W, i / W).map(|p| p.and_then(hs::get))).collect())
            .collect()
    })[style]
}

fn prop(id: &str) -> (i32, i32) {
    PROPS.iter().find(|p| p.2 == id).map_or((W / 2, H / 2), |p| (p.0, p.1))
}

impl Village {
    pub fn contains(&self, sx: i32, sy: i32, grow: i32) -> bool {
        sx >= self.origin.0 - grow && sy >= self.origin.1 - grow && sx < self.origin.0 + W + grow && sy < self.origin.1 + H + grow
    }

    pub fn layers(&self, x: i32, y: i32) -> Layers {
        if x < 0 || y < 0 || x >= W || y >= H { [None; 3] } else { plan(self.style)[(y * W + x) as usize] }
    }

    pub fn cells(&'static self) -> impl Iterator<Item = ((i32, i32), &'static Piece)> {
        (0..W).flat_map(move |x| (0..H).flat_map(move |y| self.layers(x, y).into_iter().flatten().map(move |p| ((self.origin.0 + x, self.origin.1 + y), p))))
    }

    pub fn slot_of(&self, id: &str) -> (i32, i32) {
        let p = prop(id);
        (self.origin.0 + p.0, self.origin.1 + p.1)
    }

    pub fn center(&self) -> (f64, f64) {
        hs::slot_center_global(self.origin.0 + W / 2, self.origin.1 + H / 2)
    }

    pub fn center_tile(&self) -> (i32, i32) {
        crate::slots::slot_tile(self.origin.0 + W / 2, self.origin.1 + H / 2)
    }

    pub fn tile_gap(&self, q: i32, r: i32) -> i32 {
        let lo = crate::slots::slot_tile(self.origin.0, self.origin.1);
        let hi = crate::slots::slot_tile(self.origin.0 + W - 1, self.origin.1 + H - 1);
        (lo.0 - q).max(q - hi.0).max(lo.1 - r).max(r - hi.1).max(0)
    }

    pub fn arrivals(&self) -> Vec<(i32, i32)> {
        let mut out: Vec<(i32, i32)> = (12..=23)
            .flat_map(|x| (10..=18).map(move |y| (x, y)))
            .filter(|&(x, y)| !self.layers(x, y)[Layer::Solid as usize].is_some_and(Piece::blocks_player))
            .collect();
        out.sort_by_key(|&(x, y)| (crate::scenery::slot_noise(x, y, 0x9A1C), x, y));
        out.into_iter().map(|(x, y)| (self.origin.0 + x, self.origin.1 + y)).collect()
    }

    pub fn arrival_spot(&self, taken: &[(f64, f64)]) -> (f64, f64) {
        let spots: Vec<(f64, f64)> = self.arrivals().into_iter().map(|s| hs::slot_center_global(s.0, s.1)).collect();
        let room = |s: &(f64, f64)| taken.iter().map(|t| (t.0 - s.0).hypot(t.1 - s.1)).fold(f64::MAX, f64::min);
        spots
            .iter()
            .find(|s| room(s) >= ELBOW_ROOM)
            .or_else(|| spots.iter().max_by(|a, b| room(a).total_cmp(&room(b))))
            .copied()
            .unwrap_or_else(|| self.center())
    }
}

pub fn get(id: u8) -> Option<&'static Village> {
    VILLAGES.iter().find(|v| v.id == id)
}

pub fn at(sx: i32, sy: i32, grow: i32) -> Option<&'static Village> {
    VILLAGES.iter().find(|v| v.contains(sx, sy, grow))
}

pub fn covers(sx: i32, sy: i32) -> bool {
    at(sx, sy, 1).is_some()
}

pub fn no_building(sx: i32, sy: i32) -> bool {
    at(sx, sy, BUILD_GAP).is_some() || crate::bridges::landing(sx, sy) || crate::depths::arena_at(sx, sy).is_some()
}

pub fn safe_slot(sx: i32, sy: i32) -> bool {
    at(sx, sy, SAFE_GROW).is_some()
}

pub fn safe(x: f64, y: f64) -> bool {
    let s = hs::slot_at_global(x, y);
    safe_slot(s.0, s.1)
}

pub fn here(x: f64, y: f64) -> Option<&'static Village> {
    let s = hs::slot_at_global(x, y);
    at(s.0, s.1, 0)
}

pub fn piece_at(sx: i32, sy: i32, layer: Layer) -> Option<&'static Piece> {
    let v = at(sx, sy, 0)?;
    v.layers(sx - v.origin.0, sy - v.origin.1)[layer as usize]
}

pub fn reaches(x: f64, y: f64, id: &str) -> Option<f64> {
    let s = hs::slot_at_global(x, y);
    let v = at(s.0, s.1, SAFE_GROW)?;
    let c = v.slot_of(id);
    let c = hs::slot_center_global(c.0, c.1);
    let d = (c.0 - x).hypot(c.1 - y);
    (d <= REACH).then_some(d)
}

pub fn nearest(x: f64, y: f64, ids: &[&'static str]) -> Option<&'static str> {
    ids.iter().filter_map(|id| Some((reaches(x, y, id)?, *id))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, id)| id)
}

pub fn choose_start(crowds: &[usize]) -> usize {
    let open = crowds.iter().enumerate().filter(|(_, n)| **n < CROWD_LIMIT).max_by_key(|(i, n)| (**n, std::cmp::Reverse(*i)));
    open.or_else(|| crowds.iter().enumerate().min_by_key(|(i, n)| (**n, *i))).map_or(0, |(i, _)| i)
}

pub fn crowds(people: impl Iterator<Item = (i32, i32)>) -> [usize; VILLAGES.len()] {
    let mut out = [0; VILLAGES.len()];
    for (q, r) in people {
        if let Some(i) = VILLAGES.iter().position(|v| v.tile_gap(q, r) <= NEIGHBORHOOD_TILES) {
            out[i] += 1;
        }
    }
    out
}

pub fn respawn_village(died: (i32, i32), safe_spot: (i32, i32)) -> Option<&'static Village> {
    if let Some(v) = VILLAGES.iter().find(|v| v.tile_gap(safe_spot.0, safe_spot.1) == 0) {
        return Some(v);
    }
    let walk = (died.0 - safe_spot.0).abs().max((died.1 - safe_spot.1).abs());
    VILLAGES.iter().find(|v| {
        let gap = v.tile_gap(died.0, died.1);
        gap <= RESPAWN_TILES && gap < walk
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting as cr;
    use crate::earth::Biome;
    use std::collections::HashSet;

    fn tiles_around(v: &Village, ring: i32) -> impl Iterator<Item = (i32, i32)> {
        let (q, r) = crate::slots::slot_tile(v.origin.0, v.origin.1);
        (-ring..=W / 4 + ring).flat_map(move |x| (-ring..=H / 4 + ring).map(move |y| (q + x, r + y)))
    }

    #[test]
    fn villages_stand_on_starter_land_on_six_continents() {
        let names: HashSet<_> = VILLAGES.iter().map(|v| v.name).collect();
        let lands: HashSet<_> = VILLAGES.iter().map(|v| v.land).collect();
        assert_eq!((names.len(), lands.len()), (VILLAGES.len(), VILLAGES.len()));
        for (i, v) in VILLAGES.iter().enumerate() {
            assert_eq!(v.id as usize, i);
            for (q, r) in tiles_around(v, 1) {
                let b = crate::earth::biome_at_tile(q, r).unwrap();
                assert!(matches!(b, Biome::Grass | Biome::Grassland), "{} {b:?}", v.name);
                assert!(crate::earth::is_land_tile(q, r));
                assert!(crate::zones::zone_level(q, r) <= crate::zones::STARTER_MAX_LEVEL, "{}", v.name);
            }
            assert!(tiles_around(v, 12).all(|(q, r)| crate::earth::biome_at_tile(q, r) != Some(Biome::City)), "{}", v.name);
        }
    }

    #[test]
    fn villages_never_touch_ancient_sites() {
        for v in &VILLAGES {
            for x in -8..W + 8 {
                for y in -8..H + 8 {
                    assert!(crate::landmarks::site_at(v.origin.0 + x, v.origin.1 + y, 1).is_none(), "{}", v.name);
                }
            }
        }
    }

    #[test]
    fn everything_in_a_village_is_reachable_on_foot() {
        for v in &VILLAGES {
            let blocked = |x: i32, y: i32| v.layers(x, y)[1].is_some_and(Piece::blocks_player);
            let mut seen = HashSet::from([(17, -1)]);
            let mut todo = vec![(17, -1)];
            while let Some((x, y)) = todo.pop() {
                for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if (-1..=W).contains(&n.0) && (-1..=H).contains(&n.1) && !blocked(n.0, n.1) && seen.insert(n) {
                        todo.push(n);
                    }
                }
            }
            for x in 0..W {
                for y in 0..H {
                    assert!(blocked(x, y) || seen.contains(&(x, y)), "{} {x},{y} is walled off", v.name);
                }
            }
            for (x, y, id) in PROPS {
                assert!([(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| seen.contains(&(x + d.0, y + d.1))), "{id}");
            }
        }
    }

    #[test]
    fn houses_are_complete_and_props_stay_outside() {
        let v = &VILLAGES[0];
        for h in &HOUSES {
            let room = hs::survey((h.at.0 + 2, h.at.1 + 2), |x, y| {
                let l = v.layers(x, y);
                hs::Cell { floor: l[0], solid: l[1], roof: l[2].is_some() }
            })
            .unwrap();
            assert!(room.is_home(), "{:?} {}", h.at, room.status());
        }
        for (x, y, id) in PROPS {
            assert_eq!(v.layers(*x, *y)[1].unwrap().id, *id);
            assert!(!fenced(*x, *y));
        }
        assert!(PIECES.iter().all(|p| hs::buildable(p.id).is_none() && hs::get(p.id).is_some()));
    }

    #[test]
    fn the_first_steps_have_everything_nearby() {
        for v in &VILLAGES {
            let mut have = std::collections::HashMap::new();
            let mut trees = 0;
            for (q, r) in tiles_around(v, 8) {
                let t = crate::earth::terrain_at_tile(q, r).unwrap();
                for d in crate::world_deco::roll_tile(q, r, t).iter().filter(|d| !covers(d.slot_x, d.slot_y)) {
                    for (item, n) in cr::deco_yield(d.kind).unwrap_or(&[]) {
                        *have.entry(*item).or_insert(0) += n;
                    }
                }
                trees += crate::slots::tile_slots(q, r).filter(|c| crate::scenery::tree_at_slot(c.0, c.1).is_some()).count();
            }
            for (item, n) in [(cr::FIBER, 12), (cr::STICK, 8), (cr::PEBBLE, 6)] {
                assert!(have.get(item).copied().unwrap_or(0) >= n, "{} lacks {item}: {have:?}", v.name);
            }
            assert!(trees >= 20, "{} has {trees} trees", v.name);
        }
    }

    #[test]
    fn nothing_grows_or_gets_built_in_a_village() {
        for v in &VILLAGES {
            for ((x, y), _) in v.cells() {
                assert!(crate::landmarks::covers(x, y));
                assert!(crate::scenery::tree_at_slot(x, y).is_none());
                assert!(no_building(x, y) && safe_slot(x, y));
            }
            assert!(!safe_slot(v.origin.0 - SAFE_GROW - 1, v.origin.1));
        }
    }

    #[test]
    fn lookups_agree_with_the_drawing() {
        let v = &VILLAGES[2];
        let m = v.slot_of(MARKET);
        assert_eq!(piece_at(m.0, m.1, Layer::Solid).unwrap().id, MARKET);
        assert_eq!(crate::landmarks::piece_at(m.0, m.1, Layer::Solid).unwrap().id, MARKET);
        let at = hs::slot_center_global(m.0, m.1 - 1);
        assert_eq!(nearest(at.0, at.1, &[MARKET, QUESTS, SHRINE, BENCH]), Some(MARKET));
        assert!(reaches(at.0, at.1, BENCH).is_none());
        assert!(here(at.0, at.1) == Some(v) && here(0.0, 0.0).is_none());
    }

    #[test]
    fn newcomers_gather_until_a_village_is_crowded() {
        assert_eq!(choose_start(&[0; 6]), 0);
        assert_eq!(choose_start(&[1, 3, 0, 0, 0, 0]), 1);
        assert_eq!(choose_start(&[CROWD_LIMIT, 0, 0, 0, 0, 0]), 1);
        assert_eq!(choose_start(&[CROWD_LIMIT, 2, 5, 0, 0, 0]), 2);
        assert_eq!(choose_start(&[20, 13, 15, 14, 16, 17]), 1);
        let c = VILLAGES[3].center_tile();
        assert_eq!(crowds([c, (c.0 + 30, c.1), (c.0 + 900, c.1)].into_iter()), [0, 0, 0, 2, 0, 0]);
    }

    #[test]
    fn arrivals_are_free_and_apart() {
        for v in &VILLAGES {
            let mut taken = Vec::new();
            for _ in 0..40 {
                let s = v.arrival_spot(&taken);
                assert!(hs::body_free(s.0, s.1, |x, y| piece_at(x, y, Layer::Solid).is_some_and(Piece::blocks_player)));
                assert!(taken.iter().all(|t: &(f64, f64)| (t.0 - s.0).hypot(t.1 - s.1) >= ELBOW_ROOM));
                taken.push(s);
            }
            for _ in 0..200 {
                taken.push(v.arrival_spot(&taken));
            }
        }
    }

    #[test]
    fn a_village_takes_over_the_respawn_only_when_it_is_closer() {
        let v = &VILLAGES[1];
        let c = v.center_tile();
        assert_eq!(respawn_village((c.0 + 500, c.1), c), Some(v));
        assert_eq!(respawn_village((c.0 + 30, c.1), (c.0 + 34, c.1)), None);
        assert_eq!(respawn_village((c.0 + 30, c.1), (c.0 + 90, c.1)), Some(v));
        assert_eq!(respawn_village((c.0 + 300, c.1), (c.0 + 900, c.1)), None);
    }
}
