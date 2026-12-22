use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use crate::housing::{line_clear, slot_center_global, slot_gap};

pub type Slot = (i32, i32);

pub const MAX_NODES: usize = 260;
pub const MAX_REACH: i32 = 18;
pub const SEARCHES_PER_TICK: usize = 4;
pub const REPATH_MS: u64 = 1500;
pub const MAX_WAYPOINTS: usize = 10;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Route {
    pub steps: Vec<Slot>,
    pub reached: bool,
    pub visited: usize,
}

fn cost(a: Slot, b: Slot) -> i32 {
    let (dx, dy) = ((a.0 - b.0).abs(), (a.1 - b.1).abs());
    10 * dx.max(dy) + 4 * dx.min(dy)
}

const AROUND: [Slot; 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

pub fn search(start: Slot, goal: Slot, max_nodes: usize, mut blocked: impl FnMut(i32, i32) -> bool) -> Route {
    if start == goal {
        return Route { steps: Vec::new(), reached: true, visited: 0 };
    }
    let mut from: HashMap<Slot, (Slot, i32)> = HashMap::from([(start, (start, 0))]);
    let mut open = BinaryHeap::from([Reverse((cost(start, goal), 0, start))]);
    let mut best = (cost(start, goal), start);
    let mut visited = 0;
    let mut reached = false;
    while let Some(Reverse((_, g, at))) = open.pop() {
        if from.get(&at).is_some_and(|f| f.1 < g) {
            continue;
        }
        visited += 1;
        let left = cost(at, goal);
        if left < best.0 {
            best = (left, at);
        }
        if at == goal {
            reached = true;
            break;
        }
        if visited >= max_nodes {
            break;
        }
        for d in AROUND {
            let n = (at.0 + d.0, at.1 + d.1);
            if slot_gap(n, start) > MAX_REACH || blocked(n.0, n.1) {
                continue;
            }
            if d.0 != 0 && d.1 != 0 && (blocked(n.0, at.1) || blocked(at.0, n.1)) {
                continue;
            }
            let step = g + cost(at, n);
            if from.get(&n).is_none_or(|f| step < f.1) {
                from.insert(n, (at, step));
                open.push(Reverse((step + cost(n, goal), step, n)));
            }
        }
    }
    let mut steps = Vec::new();
    let mut at = best.1;
    while at != start {
        steps.push(at);
        at = from[&at].0;
    }
    steps.reverse();
    Route { steps, reached, visited }
}

pub fn straighten(from: (f64, f64), steps: &[Slot], blocked: impl Fn(i32, i32) -> bool) -> Vec<Slot> {
    let mut out: Vec<Slot> = Vec::new();
    let mut at = from;
    let mut i = 0;
    while i < steps.len() && out.len() < MAX_WAYPOINTS {
        let mut j = i;
        while j + 1 < steps.len() && line_clear(at, slot_center_global(steps[j + 1].0, steps[j + 1].1), &blocked) {
            j += 1;
        }
        out.push(steps[j]);
        at = slot_center_global(steps[j].0, steps[j].1);
        i = j + 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::landmarks::{Site, SiteKind};
    use std::cell::Cell;

    fn walls(map: &[&str]) -> impl Fn(i32, i32) -> bool {
        let m: Vec<Vec<u8>> = map.iter().map(|r| r.as_bytes().to_vec()).collect();
        move |x, y| x >= 0 && y >= 0 && m.get(y as usize).and_then(|r| r.get(x as usize)).is_some_and(|c| *c == b'#')
    }

    #[test]
    fn walks_around_a_wall_without_cutting_corners() {
        let b = walls(&[".....", ".###.", "...#.", ".###.", "....."]);
        let r = search((2, 2), (4, 2), MAX_NODES, &b);
        assert!(r.reached);
        let mut at = (2, 2);
        for s in &r.steps {
            assert!(!b(s.0, s.1));
            assert!(slot_gap(at, *s) == 1);
            assert!(s.0 == at.0 || s.1 == at.1 || !b(s.0, at.1) && !b(at.0, s.1), "cut a corner at {s:?}");
            at = *s;
        }
        let short = straighten(slot_center_global(2, 2), &r.steps, &b);
        assert!(short.len() < r.steps.len() && short.last() == Some(&(4, 2)));
        let mut p = slot_center_global(2, 2);
        for s in short {
            let c = slot_center_global(s.0, s.1);
            assert!(line_clear(p, c, &b));
            p = c;
        }
    }

    #[test]
    fn a_closed_house_is_never_entered_and_costs_a_bounded_search() {
        let b = walls(&["#####", "#...#", "#...#", "#####"]);
        let looked = Cell::new(0);
        let r = search((10, 2), (2, 2), MAX_NODES, |x, y| {
            looked.set(looked.get() + 1);
            b(x, y)
        });
        assert!(!r.reached);
        assert!(r.visited <= MAX_NODES && looked.get() <= MAX_NODES * 16);
        assert!(r.steps.iter().all(|s| !b(s.0, s.1) && !(1..4).contains(&s.0) | !(1..3).contains(&s.1)));
        assert!(r.steps.last().is_some_and(|s| slot_gap(*s, (2, 2)) <= 3), "waits right outside: {:?}", r.steps);
    }

    #[test]
    fn caves_and_ruins_are_entered_through_their_opening() {
        let s = crate::earth::spawn_tile();
        let mid = crate::landmarks::cell_of(s.0 * 4, s.1 * 4);
        let sites: Vec<Site> = (-8..8).flat_map(|x| (-8..8).filter_map(move |y| crate::landmarks::site_in((mid.0 + x, mid.1 + y)))).collect();
        let mut tried = 0;
        for s in sites.iter().filter(|s| s.kind != SiteKind::Lair) {
            let b = |x: i32, y: i32| crate::landmarks::piece_at(x, y, crate::housing::Layer::Solid).is_some_and(|p| p.blocks_mob());
            let (w, h) = s.kind.size();
            let chest = s.chest();
            let r = search((s.origin.0 + w / 2 + 3, s.origin.1 - 3), (chest.0, chest.1 - 1), MAX_NODES, b);
            assert!(r.reached, "{s:?} {} nodes", r.visited);
            let _ = h;
            tried += 1;
        }
        assert!(tried > 10);
    }
}
