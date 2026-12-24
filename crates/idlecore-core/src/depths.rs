use crate::earth::Biome;
use crate::housing::{Layer, Piece};
use crate::landmarks::{Region, REGIONS};
use crate::scenery::slot_noise;
use crate::slots::SLOTS_PER_TILE;
use crate::upgrade::Grade;
use crate::zones::LEVEL_CAP;

pub const W: i32 = 44;
pub const H: i32 = 36;
pub const STRIDE_TILES: i32 = 40;
pub const STRIDE: i32 = STRIDE_TILES * SLOTS_PER_TILE;
pub const LAYOUTS: i32 = 5;
pub const BOSS_LAYOUT: i32 = 4;
pub const MAX_RUNS: i32 = 512;
pub const BOSS_EVERY: u32 = 5;
pub const BOSS_XP_MULT: u64 = 6;
pub const STAIRS: &str = "depth_stairs";
pub const REACH: f64 = 8.0;
pub const RECORD_ROWS: usize = 20;
pub const TOP_ROWS: usize = 10;
pub const EMPTY_SECS: u64 = 20;

const PACK_BIT: u64 = 1 << 59;
const MARGIN_TILES: i32 = 400;
const ENTRY_CLEAR: i32 = 11;

pub fn first_row() -> i32 {
    (crate::earth::EARTH_HALF_H_UNITS / f64::from(crate::world_gen::WorldGenConfig::TILE_SIZE)).ceil() as i32 + MARGIN_TILES
}

pub fn origin(place: i32, layout: i32) -> (i32, i32) {
    ((place - MAX_RUNS / 2) * STRIDE, (first_row() + layout * STRIDE_TILES) * SLOTS_PER_TILE)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arena {
    pub place: i32,
    pub layout: i32,
}

pub fn arena_at(sx: i32, sy: i32) -> Option<(Arena, i32, i32)> {
    let y = sy - first_row() * SLOTS_PER_TILE;
    if y < 0 {
        return None;
    }
    let layout = y / STRIDE;
    let place = sx.div_euclid(STRIDE) + MAX_RUNS / 2;
    let (lx, ly) = (sx.rem_euclid(STRIDE), y % STRIDE);
    (layout < LAYOUTS && (0..MAX_RUNS).contains(&place) && lx < W && ly < H).then_some((Arena { place, layout }, lx, ly))
}

pub fn inside_tile(q: i32, r: i32) -> bool {
    r >= first_row() && arena_at(q * SLOTS_PER_TILE, r * SLOTS_PER_TILE).is_some()
}

pub fn place_of(x: f64, y: f64) -> Option<Arena> {
    if y < crate::earth::EARTH_HALF_H_UNITS {
        return None;
    }
    let s = crate::housing::slot_at_global(x, y);
    arena_at(s.0, s.1).map(|a| a.0)
}

pub fn inside(x: f64, y: f64) -> bool {
    place_of(x, y).is_some()
}

fn ring(x: i32, y: i32, rx: f32, ry: f32) -> f32 {
    let u = (x - W / 2) as f32 / rx;
    let v = (y - H / 2) as f32 / ry;
    u * u + v * v
}

fn aisle(x: i32) -> bool {
    (x - W / 2).abs() <= 1
}

fn carved(layout: i32, x: i32, y: i32) -> bool {
    if x < 2 || y < 2 || x > W - 3 || y > H - 3 {
        return false;
    }
    let within = |x0: i32, y0: i32, x1: i32, y1: i32| (x0..=x1).contains(&x) && (y0..=y1).contains(&y);
    let ends = within(W / 2 - 4, 2, W / 2 + 4, 7) || within(W / 2 - 4, H - 9, W / 2 + 4, H - 3);
    let wobble = (slot_noise(x / 2, y / 2, 0xDE97 ^ layout as u32) % 100) as f32 / 100.0 * 0.22;
    let body = match layout {
        0 => ring(x, y, 19.0, 15.0) < 1.0 - wobble,
        1 => within(3, 5, 17, 30) || within(26, 5, 40, 30) || within(16, 14, 28, 21) || aisle(x),
        2 => within(3, 13, 40, 22) || within(15, 3, 28, 32),
        3 => {
            let d = ring(x, y, 19.0, 15.5);
            d < 1.0 - wobble && ring(x, y, 7.0, 5.0) > 1.0
        }
        _ => ring(x, y, 20.0, 16.0) < 1.0,
    };
    ends || body
}

pub fn entry_local() -> (i32, i32) {
    (W / 2, 4)
}

pub fn stairs_local() -> (i32, i32) {
    (W / 2, H - 5)
}

fn solid(layout: i32, x: i32, y: i32) -> Option<&'static str> {
    if (x, y) == stairs_local() {
        return Some(STAIRS);
    }
    let post = |a: i32, b: i32| (x - W / 2).abs() == a && (y - H / 2).abs() == b;
    let posts = match layout {
        0 => post(8, 6),
        2 => post(4, 4),
        BOSS_LAYOUT => post(11, 8),
        _ => false,
    };
    if posts {
        return Some("pillar");
    }
    let near_door = y <= 8 || y >= H - 9;
    (!near_door && !aisle(x) && slot_noise(x, y, 0xC4A5 ^ layout as u32) % 41 == 0).then_some(crate::housing::CRYSTAL)
}

pub fn layers(layout: i32, x: i32, y: i32) -> [Option<&'static str>; 3] {
    if carved(layout, x, y) {
        return [Some("cave_floor"), solid(layout, x, y), None];
    }
    let edge = (-1..=1).any(|dx| (-1..=1).any(|dy| carved(layout, x + dx, y + dy)));
    if edge { [Some("cave_floor"), Some("cave_wall"), None] } else { [None; 3] }
}

pub fn piece_at(sx: i32, sy: i32, layer: Layer) -> Option<&'static Piece> {
    let (a, x, y) = arena_at(sx, sy)?;
    layers(a.layout, x, y)[layer as usize].and_then(crate::housing::get)
}

impl Arena {
    pub fn of_floor(place: i32, floor: u32) -> Arena {
        Arena { place, layout: if is_boss(floor) { BOSS_LAYOUT } else { ((floor - 1) % BOSS_EVERY) as i32 } }
    }

    pub fn slot(&self, local: (i32, i32)) -> (i32, i32) {
        let o = origin(self.place, self.layout);
        (o.0 + local.0, o.1 + local.1)
    }

    pub fn point(&self, local: (i32, i32)) -> (f64, f64) {
        let s = self.slot(local);
        crate::housing::slot_center_global(s.0, s.1)
    }

    pub fn entry(&self, nth: usize) -> (f64, f64) {
        let e = entry_local();
        self.point((e.0 + [0, 2, -2, 3, -3][nth % 5], e.1))
    }

    pub fn stairs(&self) -> (f64, f64) {
        self.point(stairs_local())
    }

    pub fn middle(&self) -> (f64, f64) {
        self.point((W / 2, H / 2))
    }

    pub fn cells(&self) -> impl Iterator<Item = ((i32, i32), &'static Piece)> {
        let a = *self;
        (0..W).flat_map(move |x| (0..H).flat_map(move |y| layers(a.layout, x, y).into_iter().flatten().filter_map(crate::housing::get).map(move |p| (a.slot((x, y)), p))))
    }

    pub fn spots(&self, n: usize, salt: u32) -> Vec<(f64, f64)> {
        let e = entry_local();
        let mut open: Vec<(u32, (i32, i32))> = (2..W - 2)
            .flat_map(|x| (ENTRY_CLEAR + 2..H - 4).map(move |y| (x, y)))
            .filter(|&(x, y)| carved(self.layout, x, y) && solid(self.layout, x, y).is_none())
            .filter(|&(x, y)| (x - e.0).abs().max((y - e.1).abs()) >= ENTRY_CLEAR)
            .map(|s| (slot_noise(s.0, s.1, salt), s))
            .collect();
        open.sort();
        let mut out: Vec<(i32, i32)> = Vec::new();
        for gap in [4, 2, 0] {
            for (_, s) in &open {
                if out.len() < n && !out.contains(s) && out.iter().all(|o| (o.0 - s.0).abs().max((o.1 - s.1).abs()) >= gap) {
                    out.push(*s);
                }
            }
        }
        out.into_iter().map(|s| self.point(s)).collect()
    }
}

pub fn pack(run: u64) -> u64 {
    PACK_BIT | (run & (PACK_BIT - 1))
}

pub fn is_boss(floor: u32) -> bool {
    floor > 0 && floor % BOSS_EVERY == 0
}

pub fn level_of(floor: u32) -> u32 {
    let f = floor.max(1);
    if f <= LEVEL_CAP { f } else { LEVEL_CAP + (f - LEVEL_CAP) / 2 }
}

pub fn start_floor(site_level: u32, player_level: u32) -> u32 {
    (site_level.min(player_level).max(1) - 1) / BOSS_EVERY * BOSS_EVERY + 1
}

pub fn checkpoint_after(floor: u32, old: u32) -> u32 {
    if is_boss(floor) { old.max(floor + 1) } else { old }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crew {
    pub mobs: usize,
    pub elites: usize,
    pub boss: bool,
}

pub fn crew(floor: u32, people: usize) -> Crew {
    let extra = people.saturating_sub(1).min(4) * 2;
    let boss = is_boss(floor);
    let mobs = if boss { 2 } else { 4 + (floor / 12).min(5) as usize } + extra;
    let elites = if floor < 3 { 0 } else { 1 + (floor / 15).min(4) as usize };
    Crew { mobs, elites: elites.min(mobs), boss }
}

const LANDS: [Biome; 8] = [Biome::Grass, Biome::Forest, Biome::Desert, Biome::Taiga, Biome::Tundra, Biome::Mountain, Biome::Rainforest, Biome::PolarIce];

fn stretch(floor: u32) -> usize {
    ((floor.max(1) - 1) / BOSS_EVERY) as usize % LANDS.len()
}

pub fn land(floor: u32) -> Biome {
    LANDS[stretch(floor)]
}

pub fn region(floor: u32) -> &'static Region {
    &REGIONS[stretch(floor)]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reward {
    pub grade: Grade,
    pub stones: u32,
    pub gold: u64,
    pub relics: u64,
}

pub fn reward(floor: u32) -> Reward {
    let boss = is_boss(floor);
    let gold = 8 + 3 * u64::from(floor);
    Reward {
        grade: crate::upgrade::drop_grade(level_of(floor)),
        stones: if boss { 3 } else { 1 },
        gold: if boss { gold * 3 } else { gold },
        relics: u64::from(boss),
    }
}

pub fn prize(rank: usize, floor: u32) -> Option<Reward> {
    let (stones, times) = match rank {
        1 => (6, 40),
        2 => (4, 25),
        3 => (3, 18),
        4..=TOP_ROWS => (1, 10),
        _ => return None,
    };
    Some(Reward { grade: crate::upgrade::drop_grade(level_of(floor)), stones, gold: (8 + 3 * u64::from(floor)) * times, relics: u64::from(rank == 1) })
}

pub fn week_of(now: u64) -> u64 {
    (now / 86_400 + 3) / 7
}

pub fn enter_refusal(dead: bool, fighting: bool, in_cave: bool, cleared: bool, already: bool) -> Option<&'static str> {
    if dead {
        Some("Morto")
    } else if already {
        Some("Você já está nas profundezas")
    } else if !in_cave {
        Some("Entre em uma caverna para descer")
    } else if !cleared {
        Some("Derrote os guardiões da caverna primeiro")
    } else if fighting {
        Some("Não dá para descer em combate")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_weekly_board_pays_the_top_ten_best_first() {
        let paid: Vec<u64> = (1..=TOP_ROWS).map(|r| prize(r, 20).unwrap().gold).collect();
        assert!(paid.windows(2).all(|w| w[0] >= w[1]) && paid[0] > paid[1] && paid[2] > paid[3]);
        assert!(prize(0, 20).is_none() && prize(TOP_ROWS + 1, 20).is_none());
        assert!(prize(1, 40).unwrap().gold > prize(1, 10).unwrap().gold);
    }
    use crate::housing as hs;
    use std::collections::HashSet;

    #[test]
    fn arenas_live_off_the_map_and_never_overlap() {
        let mut seen = HashSet::new();
        for place in [0, 1, 255, 256, MAX_RUNS - 1] {
            for layout in 0..LAYOUTS {
                let a = Arena { place, layout };
                let s = a.slot((3, 3));
                assert_eq!(arena_at(s.0, s.1), Some((a, 3, 3)));
                assert!(seen.insert(s));
                let p = a.entry(0);
                assert!(p.1 > crate::earth::EARTH_HALF_H_UNITS && p.0.abs() < crate::earth::EARTH_HALF_W_UNITS);
                assert!(inside(p.0, p.1) && crate::earth::is_land_global(p.0, p.1));
                assert!(crate::earth::biome_at_tile(s.0 / 4, s.1 / 4).is_none());
                let out = a.slot((W + 5, 3));
                assert!(arena_at(out.0, out.1).is_none());
            }
        }
        let v = crate::villages::VILLAGES[0].center();
        assert!(!inside(v.0, v.1));
        assert!(arena_at(0, 0).is_none());
    }

    #[test]
    fn neighbouring_arenas_are_out_of_sight() {
        let a = Arena { place: 5, layout: 0 }.middle();
        for b in [Arena { place: 6, layout: 0 }.middle(), Arena { place: 5, layout: 1 }.middle()] {
            assert!((a.0 - b.0).hypot(a.1 - b.1) >= 350.0);
        }
    }

    #[test]
    fn every_floor_can_be_walked_from_the_door_to_the_stairs() {
        for layout in 0..LAYOUTS {
            let free = |x: i32, y: i32| carved(layout, x, y) && !solid(layout, x, y).and_then(hs::get).is_some_and(Piece::blocks_player);
            let e = entry_local();
            assert!(free(e.0, e.1));
            let mut seen = HashSet::from([e]);
            let mut todo = vec![e];
            while let Some((x, y)) = todo.pop() {
                for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if free(n.0, n.1) && seen.insert(n) {
                        todo.push(n);
                    }
                }
            }
            let s = stairs_local();
            assert!(seen.contains(&(s.0, s.1 - 1)), "layout {layout}");
            let all = (0..W).flat_map(|x| (0..H).map(move |y| (x, y))).filter(|c| free(c.0, c.1)).count();
            assert!(seen.len() * 100 >= all * 97, "layout {layout}: {} of {all}", seen.len());
        }
    }

    #[test]
    fn rock_closes_every_floor() {
        for layout in 0..LAYOUTS {
            for x in 0..W {
                for y in 0..H {
                    if carved(layout, x, y) {
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            assert!(carved(layout, x + dx, y + dy) || layers(layout, x + dx, y + dy)[1] == Some("cave_wall"));
                        }
                    }
                }
            }
            assert!(layers(layout, 0, 0).iter().all(Option::is_none) || layers(layout, 0, 0)[1] == Some("cave_wall"));
        }
    }

    #[test]
    fn landmarks_and_collision_see_the_arena() {
        let a = Arena { place: 9, layout: 2 };
        let s = a.slot(stairs_local());
        assert_eq!(crate::landmarks::piece_at(s.0, s.1, Layer::Solid).unwrap().id, STAIRS);
        assert_eq!(a.cells().filter(|(_, p)| p.id == STAIRS).count(), 1);
        for n in 0..5 {
            let e = a.entry(n);
            assert!(hs::body_free(e.0, e.1, |x, y| piece_at(x, y, Layer::Solid).is_some_and(Piece::blocks_player)));
        }
    }

    #[test]
    fn monsters_wait_far_from_the_door_and_apart() {
        for floor in 1..=10 {
            let a = Arena::of_floor(3, floor);
            let spots = a.spots(20, floor);
            assert_eq!(spots.len(), 20);
            let e = a.entry(0);
            assert!(spots.iter().all(|s| (s.0 - e.0).hypot(s.1 - e.1) > 25.0));
            let unique: HashSet<_> = spots.iter().map(|s| (s.0 as i64, s.1 as i64)).collect();
            assert_eq!(unique.len(), 20);
        }
    }

    #[test]
    fn each_floor_changes_place_so_nobody_steps_on_leftovers() {
        for floor in 1..40 {
            assert_ne!(Arena::of_floor(0, floor), Arena::of_floor(0, floor + 1));
        }
        assert_eq!(Arena::of_floor(0, 10).layout, BOSS_LAYOUT);
    }

    #[test]
    fn deeper_is_always_harder_and_never_ends() {
        assert_eq!((level_of(0), level_of(1), level_of(60), level_of(62)), (1, 1, 60, 61));
        assert!((1..400).all(|f| level_of(f + 1) >= level_of(f)) && level_of(200) > level_of(100));
        assert!((1..200).filter(|f| !is_boss(*f) && !is_boss(f + 1)).all(|f| crew(f + 1, 1).mobs >= crew(f, 1).mobs));
        assert!(crew(30, 5).mobs > crew(30, 1).mobs);
        assert!(crew(5, 1).boss && !crew(4, 1).boss && crew(1, 1).elites == 0);
        assert!((1..300).all(|f| crew(f, 9).elites <= crew(f, 9).mobs && crew(f, 9).mobs <= 20));
    }

    #[test]
    fn starts_and_checkpoints_follow_bosses() {
        assert_eq!(start_floor(1, 60), 1);
        assert_eq!(start_floor(58, 23), 21);
        assert_eq!(start_floor(60, 60), 56);
        assert_eq!((checkpoint_after(4, 1), checkpoint_after(5, 1), checkpoint_after(5, 21)), (1, 6, 21));
    }

    #[test]
    fn rewards_climb_and_bosses_pay_more() {
        assert!(reward(10).gold > reward(9).gold && reward(10).stones > reward(9).stones);
        assert_eq!((reward(10).relics, reward(9).relics), (1, 0));
        assert_eq!(reward(1).grade, Grade::Baixo);
        assert_eq!(reward(90).grade, Grade::Altissimo);
        assert_ne!(region(1).boss_name, region(6).boss_name);
        assert_eq!(region(1), region(41));
    }

    #[test]
    fn packs_belong_to_the_depths_only() {
        assert!(crate::landmarks::site_of_pack(pack(4)).is_none());
        assert!(crate::corruption::area_of_boss_pack(pack(4)).is_none());
        assert_ne!(pack(4), pack(5));
    }

    #[test]
    fn weeks_turn_on_monday() {
        let monday = 1_767_571_200;
        assert_eq!(week_of(monday), week_of(monday + 6 * 86_400));
        assert_eq!(week_of(monday - 1) + 1, week_of(monday));
    }

    #[test]
    fn entering_needs_a_cleared_cave() {
        assert_eq!(enter_refusal(false, false, true, true, false), None);
        for bad in [(true, false, true, true, false), (false, true, true, true, false), (false, false, false, true, false), (false, false, true, false, false), (false, false, true, true, true)] {
            assert!(enter_refusal(bad.0, bad.1, bad.2, bad.3, bad.4).is_some());
        }
    }
}
