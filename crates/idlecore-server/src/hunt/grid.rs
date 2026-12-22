use std::cell::RefCell;
use std::collections::HashMap;

use idlecore_core::action_combat::dist;
use idlecore_core::housing::{self as hs, Piece};
use spacetimedb::{ReducerContext, Table};

use crate::types::{house_block, Player};

const SOLID: u8 = 1;
const SHUT: u8 = 2;
const WATER: u8 = 4;
const NEAR: f64 = 100.0;
const CLOSE: f64 = 6.0;
const SEPARATION: f64 = 2.6;

pub struct Grid<'a> {
    ctx: &'a ReducerContext,
    built: bool,
    cells: RefCell<HashMap<(i32, i32), u8>>,
}

impl<'a> Grid<'a> {
    pub fn new(ctx: &'a ReducerContext) -> Self {
        Grid { ctx, built: ctx.db.house_block().count() > 0, cells: RefCell::default() }
    }

    fn cell(&self, x: i32, y: i32) -> u8 {
        if let Some(c) = self.cells.borrow().get(&(x, y)) {
            return *c;
        }
        let piece = if self.built {
            crate::housing::solid_at(self.ctx, x, y)
        } else {
            idlecore_core::landmarks::piece_at(x, y, hs::Layer::Solid)
        };
        let at = hs::slot_center_global(x, y);
        let mut c = 0;
        if piece.is_some_and(Piece::blocks_mob) || idlecore_core::villages::safe_slot(x, y) {
            c |= SOLID;
        }
        if piece.is_some_and(Piece::encloses) {
            c |= SHUT;
        }
        if !idlecore_core::earth::is_land_global(at.0, at.1) {
            c |= WATER;
        }
        self.cells.borrow_mut().insert((x, y), c);
        c
    }

    pub fn stops(&self, x: i32, y: i32) -> bool {
        self.cell(x, y) & (SOLID | WATER) != 0
    }

    pub fn sees(&self, a: (f64, f64), b: (f64, f64)) -> bool {
        hs::line_clear(a, b, |x, y| self.cell(x, y) & SHUT != 0)
    }

    pub fn open_walk(&self, a: (f64, f64), b: (f64, f64)) -> bool {
        hs::line_clear(a, b, |x, y| self.stops(x, y))
    }

    pub fn step(&self, a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
        hs::step_around(a, b, |x, y| self.stops(x, y))
    }

    pub fn throw(&self, a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
        hs::walk_until_blocked(a, b, |x, y| self.stops(x, y))
    }
}

#[derive(Clone, Debug)]
pub struct Quarry {
    pub address: String,
    pub at: (f64, f64),
    pub hex_id: u64,
    pub level: u32,
    pub noisy: bool,
    pub grace: bool,
}

#[derive(Default)]
pub struct Crowd {
    pub all: Vec<Quarry>,
    by_name: HashMap<String, usize>,
    near: HashMap<(i32, i32), Vec<usize>>,
    present: HashMap<(i32, i32), Vec<(f64, f64)>>,
}

fn bucket(p: (f64, f64), size: f64) -> (i32, i32) {
    ((p.0 / size).floor() as i32, (p.1 / size).floor() as i32)
}

fn around(b: (i32, i32), r: i32) -> impl Iterator<Item = (i32, i32)> {
    (-r..=r).flat_map(move |x| (-r..=r).map(move |y| (b.0 + x, b.1 + y)))
}

impl Crowd {
    pub fn read(ctx: &ReducerContext, now_ms: u64) -> Self {
        Self::of(crate::player::online_players(ctx), now_ms)
    }

    pub fn of(players: impl Iterator<Item = Player>, now_ms: u64) -> Self {
        let now_s = now_ms / 1000;
        let mut c = Crowd::default();
        for p in players {
            let at = (p.position_x, p.position_y);
            c.present.entry(bucket(at, NEAR)).or_default().push(at);
            if !crate::combat::is_alive(&p, now_s) {
                continue;
            }
            let i = c.all.len();
            c.near.entry(bucket(at, NEAR)).or_default().push(i);
            c.by_name.insert(p.address.clone(), i);
            c.all.push(Quarry {
                address: p.address,
                at,
                hex_id: p.hex_id,
                level: p.level.max(1),
                noisy: p.combo_until_ms > now_ms,
                grace: p.grace_until > now_s || idlecore_core::villages::safe(at.0, at.1),
            });
        }
        c
    }

    pub fn find(&self, address: &str) -> Option<usize> {
        self.by_name.get(address).copied()
    }

    pub fn within(&self, at: (f64, f64), range: f64) -> impl Iterator<Item = usize> + '_ {
        debug_assert!(range <= NEAR);
        around(bucket(at, NEAR), 1)
            .filter_map(|b| self.near.get(&b))
            .flatten()
            .copied()
            .filter(move |i| !self.all[*i].grace && dist(at, self.all[*i].at) <= range)
    }

    pub fn anyone_within(&self, at: (f64, f64), range: f64) -> bool {
        let r = (range / NEAR).ceil() as i32;
        around(bucket(at, NEAR), r).filter_map(|b| self.present.get(&b)).flatten().any(|p| dist(at, *p) <= range)
    }
}

#[derive(Default)]
pub struct Herd(HashMap<(i32, i32), Vec<(u64, f64, f64)>>);

impl Herd {
    pub fn add(&mut self, id: u64, at: (f64, f64)) {
        self.0.entry(bucket(at, CLOSE)).or_default().push((id, at.0, at.1));
    }

    pub fn apart(&self, at: (f64, f64), me: u64) -> (f64, f64) {
        let mut push = (0.0, 0.0);
        for &(id, x, y) in around(bucket(at, CLOSE), 1).filter_map(|b| self.0.get(&b)).flatten() {
            let d = dist(at, (x, y));
            if id == me || d >= SEPARATION {
                continue;
            }
            let k = (SEPARATION - d) / SEPARATION * 0.6;
            let dir = if d > 1e-6 { ((at.0 - x) / d, (at.1 - y) / d) } else { ((me as f64).cos(), (me as f64).sin()) };
            push.0 += dir.0 * k;
            push.1 += dir.1 * k;
        }
        (at.0 + push.0, at.1 + push.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn someone(name: &str, at: (f64, f64)) -> Player {
        let mut p = crate::player::resolve_login(None, name, "x", 10).unwrap().player;
        (p.position_x, p.position_y) = at;
        p
    }

    #[test]
    fn crowd_finds_players_across_bucket_edges() {
        let mut dead = someone("dead", (-3.0, 0.0));
        dead.death_until = 500;
        let mut safe = someone("safe", (3.0, 0.0));
        safe.grace_until = 500;
        let c = Crowd::of([someone("a", (99.0, 99.0)), someone("b", (101.0, 101.0)), someone("c", (400.0, 0.0)), dead, safe].into_iter(), 100_000);
        let mut near: Vec<&str> = c.within((100.0, 100.0), 20.0).map(|i| c.all[i].address.as_str()).collect();
        near.sort();
        assert_eq!(near, ["a", "b"]);
        assert!(c.find("dead").is_none() && c.find("safe").is_some());
        assert_eq!(c.within((0.0, 0.0), 10.0).count(), 0);
        assert!(c.anyone_within((-10.0, 0.0), 20.0), "someone downed still keeps the area alive");
        assert!(c.anyone_within((590.0, 0.0), 200.0) && !c.anyone_within((610.0, 0.0), 200.0));
    }

    #[test]
    fn enemies_never_target_someone_inside_a_village() {
        let v = &idlecore_core::villages::VILLAGES[0];
        let inside = v.arrival_spot(&[]);
        let c = Crowd::of([someone("in", inside), someone("out", (inside.0 + 400.0, inside.1))].into_iter(), 100_000);
        assert!(c.all[c.find("in").unwrap()].grace);
        assert!(!c.all[c.find("out").unwrap()].grace);
    }

    #[test]
    fn enemies_push_apart_even_from_the_same_spot() {
        let mut h = Herd::default();
        h.add(1, (5.9, 0.0));
        h.add(2, (6.1, 0.0));
        assert!(h.apart((6.1, 0.0), 2).0 > 6.1);
        assert!(h.apart((5.9, 0.0), 1).0 < 5.9);
        h.add(3, (50.0, 50.0));
        h.add(4, (50.0, 50.0));
        assert_ne!(h.apart((50.0, 50.0), 3), h.apart((50.0, 50.0), 4));
        assert_eq!(h.apart((90.0, 0.0), 9), (90.0, 0.0));
    }
}
