use std::cell::RefCell;
use std::collections::HashMap;

use crate::bridges::{area_of, wet, AREA};
use crate::grid::TILE_SIZE;
use crate::scenery::slot_noise;

pub const MAX_WIDE: i32 = 2;
pub const SEEN_WITHIN: f64 = 22.0;
pub const HEARD_WITHIN: f64 = 60.0;
pub const KIND: &str = "waterfall";
const TRIES: i32 = 220;
const REMEMBERED: usize = 4_096;
const SALT: u32 = 0xFA11_5EED;

const NAMES: [&str; 12] = [
    "Véu da Noiva", "Queda Fria", "Salto do Corvo", "Cachoeira do Eco", "Queda das Pedras", "Salto Velho", "Cachoeira Clara", "Véu de Prata", "Queda do Sussurro", "Salto da Raposa", "Cachoeira Funda", "Queda da Lua",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fall {
    pub area: (i32, i32),
    pub q: i32,
    pub r: i32,
    pub wide: i32,
}

impl Fall {
    pub fn center(&self) -> (f64, f64) {
        let (x, y) = crate::grid::tile_center_global(self.q, self.r);
        (x + f64::from(self.wide - 1) * f64::from(TILE_SIZE) * 0.5, y)
    }

    pub fn name(&self) -> &'static str {
        NAMES[slot_noise(self.area.0, self.area.1, SALT ^ 7) as usize % NAMES.len()]
    }

    pub fn key(&self) -> String {
        format!("fall:{}:{}", self.area.0, self.area.1)
    }

    pub fn distance(&self, x: f64, y: f64) -> f64 {
        let c = self.center();
        (c.0 - x).hypot(c.1 - y)
    }
}

fn find(area: (i32, i32), wet: impl Fn(i32, i32) -> bool, crossed: Option<crate::bridges::Bridge>) -> Option<Fall> {
    let (q0, r0) = (area.0 * AREA, area.1 * AREA);
    (0..TRIES).find_map(|i| {
        let roll = slot_noise(area.0 * 131 + i, area.1, SALT) as i32 & 0xFFFF;
        let (mut q, r) = (q0 + 2 + roll % (AREA - 4), r0 + 1 + roll / AREA % (AREA - 2));
        if !wet(q, r) {
            return None;
        }
        if wet(q - 1, r) {
            q -= 1;
        }
        let wide = (0..=MAX_WIDE).take_while(|i| wet(q + i, r)).count() as i32;
        let banks = !wet(q - 1, r) && !wet(q + wide, r) && wide <= MAX_WIDE;
        let flows = (0..wide).all(|i| wet(q + i, r + 1) && wet(q + i, r - 1));
        let clear = crossed.is_none_or(|b| (b.row - r).abs() > 1 || q > b.to + 1 || q + wide < b.from);
        (banks && flows && clear).then_some(Fall { area, q, r, wide })
    })
}

pub fn in_area(area: (i32, i32)) -> Option<Fall> {
    thread_local!(static KNOWN: RefCell<HashMap<(i32, i32), Option<Fall>>> = RefCell::new(HashMap::new()));
    if let Some(f) = KNOWN.with(|k| k.borrow().get(&area).copied()) {
        return f;
    }
    let f = find(area, wet, crate::bridges::in_area(area));
    KNOWN.with(|k| {
        let mut k = k.borrow_mut();
        if k.len() >= REMEMBERED {
            k.clear();
        }
        k.insert(area, f);
    });
    f
}

pub fn nearest(x: f64, y: f64, reach: f64) -> Option<(Fall, f64)> {
    let (q, r) = crate::grid::global_to_tile(x, y);
    let (ax, ay) = area_of(q, r);
    (-1..=1)
        .flat_map(|dx| (-1..=1).map(move |dy| (ax + dx, ay + dy)))
        .filter_map(in_area)
        .map(|f| (f, f.distance(x, y)))
        .filter(|f| f.1 <= reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some_falls() -> Vec<Fall> {
        crate::villages::VILLAGES
            .iter()
            .flat_map(|v| {
                let a = area_of(v.center_tile().0, v.center_tile().1);
                (-4..=4).flat_map(move |x| (-4..=4).filter_map(move |y| in_area((a.0 + x, a.1 + y))))
            })
            .collect()
    }

    #[test]
    fn falls_run_between_two_banks_and_never_under_a_bridge() {
        let all = some_falls();
        assert!(all.len() > crate::villages::VILLAGES.len(), "{}", all.len());
        for f in &all {
            assert!((1..=MAX_WIDE).contains(&f.wide));
            assert!(!wet(f.q - 1, f.r) && !wet(f.q + f.wide, f.r));
            for i in 0..f.wide {
                assert!(wet(f.q + i, f.r) && wet(f.q + i, f.r + 1) && wet(f.q + i, f.r - 1));
                assert!(crate::bridges::at_tile(f.q + i, f.r).is_none());
            }
            assert_eq!(area_of(f.q, f.r), f.area);
        }
    }

    #[test]
    fn a_fall_is_found_from_its_own_shore() {
        for f in some_falls().iter().take(20) {
            let c = f.center();
            let (near, far) = nearest(c.0 + 9.0, c.1, SEEN_WITHIN).unwrap();
            assert_eq!(near, *f);
            assert!(far < 10.0 && !near.name().is_empty() && near.key().starts_with("fall:"));
        }
    }

    #[test]
    fn a_wide_lake_has_no_fall() {
        assert_eq!(find((0, 0), |_, _| true, None), None);
        assert_eq!(find((0, 0), |_, _| false, None), None);
        assert!(find((0, 0), |q, _| q == 20, None).is_some_and(|f| f.q == 20 && f.wide == 1));
    }
}
