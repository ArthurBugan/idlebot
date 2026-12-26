use std::cell::RefCell;
use std::collections::HashMap;
use std::thread::LocalKey;

use crate::earth::{biome_at_tile, Biome};
use crate::scenery::slot_noise;

pub const AREA: i32 = 48;
pub const MIN_LEN: i32 = 2;
pub const MAX_LEN: i32 = 5;
pub const LANDING_SLOTS: i32 = 3;
const TRIES: i32 = 160;
const DETOUR: i32 = 5;
const REMEMBERED: usize = 4_096;
const SALT: u32 = 0xB21D_6E01;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bridge {
    pub from: i32,
    pub to: i32,
    pub row: i32,
}

impl Bridge {
    pub fn covers(&self, q: i32, r: i32) -> bool {
        r == self.row && (self.from..=self.to).contains(&q)
    }

    pub fn len(&self) -> i32 {
        self.to - self.from + 1
    }

    pub fn is_empty(&self) -> bool {
        self.len() <= 0
    }
}

pub(crate) fn wet(q: i32, r: i32) -> bool {
    biome_at_tile(q, r).is_some_and(|b| !Biome::is_land(b))
}

pub fn area_of(q: i32, r: i32) -> (i32, i32) {
    (q.div_euclid(AREA), r.div_euclid(AREA))
}

fn find(area: (i32, i32), wet: impl Fn(i32, i32) -> bool) -> Option<Bridge> {
    let (q0, r0) = (area.0 * AREA, area.1 * AREA);
    let run = |q: i32, r: i32, dq: i32, dr: i32, most: i32| (1..=most).take_while(|i| wet(q + dq * i, r + dr * i)).count() as i32;
    (0..TRIES).find_map(|i| {
        let roll = slot_noise(area.0 * 97 + i, area.1, SALT) as i32 & 0xFFFF;
        let (q, r) = (q0 + 1 + roll % (AREA - 2), r0 + roll / AREA % AREA);
        if !wet(q, r) {
            return None;
        }
        let b = Bridge { from: q - run(q, r, -1, 0, MAX_LEN), to: q + run(q, r, 1, 0, MAX_LEN), row: r };
        let fits = (MIN_LEN..=MAX_LEN).contains(&b.len()) && b.from > q0 && b.to < q0 + AREA - 1;
        let long_way = run(q, r, 0, 1, DETOUR) + run(q, r, 0, -1, DETOUR) >= DETOUR;
        (fits && long_way).then_some(b)
    })
}

pub(crate) type Memo<T> = LocalKey<RefCell<HashMap<(i32, i32), T>>>;

pub(crate) fn remembered<T: Copy>(known: &'static Memo<T>, area: (i32, i32), make: impl FnOnce() -> T) -> T {
    if let Some(v) = known.with(|k| k.borrow().get(&area).copied()) {
        return v;
    }
    let v = make();
    known.with(|k| {
        let mut k = k.borrow_mut();
        if k.len() >= REMEMBERED {
            k.clear();
        }
        k.insert(area, v);
    });
    v
}

pub fn in_area(area: (i32, i32)) -> Option<Bridge> {
    thread_local!(static KNOWN: RefCell<HashMap<(i32, i32), Option<Bridge>>> = RefCell::new(HashMap::new()));
    remembered(&KNOWN, area, || find(area, wet))
}

pub fn at_tile(q: i32, r: i32) -> Option<Bridge> {
    in_area(area_of(q, r)).filter(|b| b.covers(q, r))
}

pub fn landing(sx: i32, sy: i32) -> bool {
    let near = |dx: i32| {
        let (q, r) = crate::slots::slot_tile(sx + dx, sy);
        at_tile(q, r).is_some()
    };
    near(0) || near(LANDING_SLOTS) || near(-LANDING_SLOTS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bridge_keeps_its_landings_free() {
        for b in some_bridges().iter().take(20) {
            let first = b.from * crate::slots::SLOTS_PER_TILE;
            let last = (b.to + 1) * crate::slots::SLOTS_PER_TILE - 1;
            let row = b.row * crate::slots::SLOTS_PER_TILE;
            for sx in first - LANDING_SLOTS..=last + LANDING_SLOTS {
                assert!(landing(sx, row));
                assert!(crate::scenery::tree_at_slot(sx, row).is_none());
                assert!(crate::villages::no_building(sx, row));
            }
            assert!(!landing(first - LANDING_SLOTS - 1, row));
        }
    }

    fn some_bridges() -> Vec<Bridge> {
        crate::villages::VILLAGES
            .iter()
            .flat_map(|v| {
                let a = area_of(v.center_tile().0, v.center_tile().1);
                (-4..=4).flat_map(move |x| (-4..=4).filter_map(move |y| in_area((a.0 + x, a.1 + y))))
            })
            .collect()
    }

    #[test]
    fn bridges_join_two_dry_sides_over_water() {
        let all = some_bridges();
        assert!(all.len() >= 20, "{}", all.len());
        for b in all {
            assert!((MIN_LEN..=MAX_LEN).contains(&b.len()) && !b.is_empty());
            assert!((b.from..=b.to).all(|q| wet(q, b.row)));
            assert!(!wet(b.from - 1, b.row) && !wet(b.to + 1, b.row));
            assert_eq!(at_tile(b.from, b.row), Some(b));
            assert_eq!(at_tile(b.from - 1, b.row), None);
        }
    }

    #[test]
    fn a_bridge_is_dry_ground_but_the_water_below_still_has_fish() {
        let b = some_bridges()[0];
        assert!(crate::earth::is_land_tile(b.from, b.row));
        assert!(crate::fishing::water_at_tile(b.from, b.row).is_some());
    }

    #[test]
    fn ponds_that_are_quick_to_walk_around_get_no_bridge() {
        assert_eq!(find((0, 0), |q, r| (10..13).contains(&q) && (10..13).contains(&r)), None);
        assert_eq!(find((0, 0), |_, _| true), None);
        let river = find((0, 0), |q, _| (20..24).contains(&q)).unwrap();
        assert_eq!((river.from, river.to), (20, 23));
    }
}
