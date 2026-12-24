use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::sync::OnceLock;

use crate::landmarks::{self as lm, Site};
use crate::slots::{slot_tile, SLOTS_PER_TILE};
use crate::villages::{Village, H, VILLAGES, W};

pub type Slot = (i32, i32);

pub const RANGE_TILES: i32 = 44;
pub const PER_VILLAGE: usize = 4;
const EDGE_TILES: i32 = 10;
const SPREAD: f64 = 0.7;
const TILE_NODES: usize = 6_000;
const SLOT_NODES: usize = 40_000;
const AROUND: [Slot; 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

pub struct Trail {
    pub site: Site,
    pub steps: Vec<Slot>,
}

pub struct Web {
    pub trails: Vec<Trail>,
    slots: HashSet<Slot>,
}

impl Web {
    pub fn has(&self, s: Slot) -> bool {
        self.slots.contains(&s)
    }

    pub fn slots(&self) -> impl Iterator<Item = Slot> + '_ {
        self.slots.iter().copied()
    }
}

fn gates(v: &Village) -> [(Slot, Slot); 3] {
    let (x, y) = v.origin;
    [((x + 17, y - 1), (0, -1)), ((x - 1, y + 13), (-1, 0)), ((x + W, y + 13), (1, 0))]
}

fn doorstep(s: &Site) -> Slot {
    (s.origin.0 + s.kind.size().0 / 2, s.origin.1 - 1)
}

fn route(from: Slot, to: Slot, max_nodes: usize, cost: impl Fn(Slot) -> Option<i32>) -> Option<Vec<Slot>> {
    let left = |a: Slot| {
        let (dx, dy) = ((a.0 - to.0).abs(), (a.1 - to.1).abs());
        10 * dx.max(dy) + 4 * dx.min(dy)
    };
    let mut best: HashMap<Slot, (Slot, i32)> = HashMap::from([(from, (from, 0))]);
    let mut open = BinaryHeap::from([Reverse((left(from), 0, from))]);
    let mut seen = 0;
    while let Some(Reverse((_, g, at))) = open.pop() {
        if best[&at].1 < g {
            continue;
        }
        if at == to {
            let mut steps = vec![to];
            let mut at = to;
            while at != from {
                at = best[&at].0;
                steps.push(at);
            }
            steps.reverse();
            return Some(steps);
        }
        seen += 1;
        if seen > max_nodes {
            return None;
        }
        for d in AROUND {
            let n = (at.0 + d.0, at.1 + d.1);
            let Some(extra) = cost(n) else { continue };
            let turn = d.0 != 0 && d.1 != 0;
            if turn && (cost((n.0, at.1)).is_none() || cost((at.0, n.1)).is_none()) {
                continue;
            }
            let g = g + if turn { 14 } else { 10 } + extra;
            if best.get(&n).is_none_or(|b| g < b.1) {
                best.insert(n, (at, g));
                open.push(Reverse((g + left(n), g, n)));
            }
        }
    }
    None
}

fn taken(s: Slot, grow: i32) -> bool {
    crate::villages::at(s.0, s.1, grow).is_some() || lm::site_at(s.0, s.1, grow).is_some()
}

fn by_tile(from: Slot, to: Slot) -> Option<Vec<Slot>> {
    let (a, b) = (slot_tile(from.0, from.1), slot_tile(to.0, to.1));
    route(a, b, TILE_NODES, |t| {
        if !crate::earth::is_land_tile(t.0, t.1) {
            return None;
        }
        let mid = (t.0 * SLOTS_PER_TILE + 2, t.1 * SLOTS_PER_TILE + 2);
        if t != a && t != b && taken(mid, 4) {
            return Some(60);
        }
        Some((crate::scenery::slot_noise(t.0, t.1, 0x7A11) % 7) as i32)
    })
}

fn brush(s: Slot) -> [Slot; 4] {
    [s, (s.0 + 1, s.1), (s.0, s.1 + 1), (s.0 + 1, s.1 + 1)]
}

pub fn paintable(s: Slot) -> bool {
    let (q, r) = slot_tile(s.0, s.1);
    crate::earth::biome_at_tile(q, r).is_some_and(|b| b.is_land()) && !taken(s, 0) && lm::site_at(s.0, s.1, 1).is_none_or(|p| p.shrine() != s)
}

fn by_slot(from: Slot, to: Slot) -> Option<Vec<Slot>> {
    let corridor: HashSet<Slot> = by_tile(from, to)?.into_iter().flat_map(|t| (-1..=1).flat_map(move |x| (-1..=1).map(move |y| (t.0 + x, t.1 + y)))).filter(|t| crate::earth::is_land_tile(t.0, t.1)).collect();
    let known: std::cell::RefCell<HashMap<Slot, Option<i32>>> = Default::default();
    let ends = |s: Slot| crate::housing::slot_gap(s, from) <= 1 || crate::housing::slot_gap(s, to) <= 1;
    let cost = |s: Slot| {
        let (q, r) = slot_tile(s.0, s.1);
        let near = |s: Slot| corridor.contains(&slot_tile(s.0, s.1));
        if !corridor.contains(&(q, r)) || !brush(s).into_iter().all(near) {
            return None;
        }
        if brush(s).into_iter().any(|b| taken(b, if ends(s) { 0 } else { 1 })) {
            return None;
        }
        let trees = brush(s).into_iter().filter(|b| crate::scenery::tree_at_slot(b.0, b.1).is_some()).count() as i32;
        Some(trees * 25 + (crate::scenery::slot_noise(s.0.div_euclid(3), s.1.div_euclid(3), 0x7A12) % 9) as i32)
    };
    route(from, to, SLOT_NODES, |s| *known.borrow_mut().entry(s).or_insert_with(|| cost(s)))
}

fn goals(v: &Village) -> Vec<Site> {
    let (cx, cy) = (v.origin.0 + W / 2, v.origin.1 + H / 2);
    let cells = RANGE_TILES / lm::CELL_TILES + 1;
    let far = |s: &Site| {
        let d = doorstep(s);
        (f64::from(d.0 - cx).hypot(f64::from(d.1 - cy)), f64::from(d.1 - cy).atan2(f64::from(d.0 - cx)))
    };
    let mut all: Vec<(f64, f64, Site)> = lm::sites_near(cx, cy, cells).map(|s| (far(&s).0, far(&s).1, s)).filter(|s| s.0 <= f64::from(RANGE_TILES * SLOTS_PER_TILE)).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.2.cell.cmp(&b.2.cell)));
    let mut kept: Vec<(f64, Site)> = Vec::new();
    for (_, angle, s) in all {
        let apart = |other: f64| {
            let d = (angle - other).abs() % std::f64::consts::TAU;
            d.min(std::f64::consts::TAU - d)
        };
        if kept.iter().all(|k| apart(k.0) >= SPREAD) {
            kept.push((angle, s));
        }
    }
    kept.into_iter().map(|k| k.1).collect()
}

fn build(v: &Village) -> Web {
    let mut web = Web { trails: Vec::new(), slots: HashSet::new() };
    for site in goals(v) {
        if web.trails.len() == PER_VILLAGE {
            break;
        }
        let door = doorstep(&site);
        let to = (door.0, door.1 - 1);
        let mut ways: Vec<(Slot, Slot)> = gates(v).into_iter().map(|(gate, out)| (gate, (gate.0 + out.0, gate.1 + out.1))).collect();
        ways.sort_by_key(|(_, s)| ((s.0 - to.0).pow(2) + (s.1 - to.1).pow(2), *s));
        let Some((gate, middle)) = ways.into_iter().find_map(|(gate, from)| Some((gate, by_slot(from, to)?))) else { continue };
        let steps: Vec<Slot> = [gate].into_iter().chain(middle).chain([door]).collect();
        web.slots.extend(steps.iter().flat_map(|s| brush(*s)).filter(|s| paintable(*s)));
        web.trails.push(Trail { site, steps });
    }
    web
}

pub fn of(v: &'static Village) -> &'static Web {
    static WEBS: [OnceLock<Web>; VILLAGES.len()] = [const { OnceLock::new() }; VILLAGES.len()];
    WEBS[v.id as usize].get_or_init(|| build(v))
}

pub fn near(sx: i32, sy: i32) -> Option<&'static Web> {
    crate::villages::at(sx, sy, (RANGE_TILES + EDGE_TILES) * SLOTS_PER_TILE).map(of)
}

pub fn at(sx: i32, sy: i32) -> bool {
    near(sx, sy).is_some_and(|w| w.has((sx, sy)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_village_has_trails_that_reach_a_place_to_explore() {
        for v in &VILLAGES {
            let web = of(v);
            assert!((1..=PER_VILLAGE).contains(&web.trails.len()), "{} has {}", v.name, web.trails.len());
            for t in &web.trails {
                assert_eq!(*t.steps.last().unwrap(), doorstep(&t.site));
                assert!(gates(v).iter().any(|g| g.0 == t.steps[0]));
                assert!(t.steps.windows(2).all(|w| crate::housing::slot_gap(w[0], w[1]) == 1), "{} has a gap", v.name);
                let straight = crate::housing::slot_gap(t.steps[0], doorstep(&t.site)) as usize;
                assert!(t.steps.len() < straight * 2 + 80, "{} wanders: {} for {straight}", v.name, t.steps.len());
            }
        }
    }

    #[test]
    fn trails_stay_off_water_houses_and_shrines() {
        for v in &VILLAGES {
            let web = of(v);
            assert!(web.slots.len() > 40);
            for s in web.slots() {
                let (q, r) = slot_tile(s.0, s.1);
                assert!(crate::earth::biome_at_tile(q, r).unwrap().is_land(), "{} wet at {s:?}", v.name);
                assert!(crate::villages::at(s.0, s.1, 0).is_none() && lm::site_at(s.0, s.1, 0).is_none());
                assert!(at(s.0, s.1), "{} {s:?} is outside the lookup box", v.name);
            }
            for t in &web.trails {
                assert!(!web.has(t.site.shrine()));
            }
        }
    }

    #[test]
    fn trails_are_the_same_every_time_and_absent_far_away() {
        let v = &VILLAGES[3];
        let (a, b) = (build(v), of(v));
        assert_eq!(a.slots, b.slots);
        assert!(a.trails.iter().zip(&b.trails).all(|(x, y)| x.steps == y.steps));
        assert!(!at(0, 0) && near(v.origin.0 + 4_000, v.origin.1).is_none());
    }

    #[test]
    fn few_trees_stand_on_a_trail() {
        let all: Vec<Slot> = VILLAGES.iter().flat_map(|v| of(v).slots()).collect();
        let trees = all.iter().filter(|s| crate::scenery::tree_at_slot(s.0, s.1).is_some()).count();
        assert!(trees * 100 <= all.len() * 2, "{trees} of {}", all.len());
    }
}
