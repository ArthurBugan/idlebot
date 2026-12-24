use crate::housing::slot_center_global;
use crate::landmarks::{self as lm, Site};
use crate::villages::{self as vl, Village};

const SITE_BIT: u64 = 1 << 62;
pub const REACH: f64 = vl::REACH;
pub const BASE_COST: u64 = 5;
pub const COST_PER_KM: f64 = 4.0;
pub const CAP_BASE: u64 = 30;
pub const CAP_PER_LEVEL: u64 = 6;
pub const ARRIVAL_GRACE_SECS: u64 = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shrine {
    Village(&'static Village),
    Site(Site),
}

impl Shrine {
    pub fn of_id(id: u64) -> Option<Shrine> {
        if id & SITE_BIT == 0 {
            return u8::try_from(id).ok().and_then(vl::get).map(Shrine::Village);
        }
        lm::site_of_pack(id & !SITE_BIT | 1 << 63).filter(|s| Shrine::Site(*s).id() == id).map(Shrine::Site)
    }

    pub fn id(&self) -> u64 {
        match self {
            Shrine::Village(v) => u64::from(v.id),
            Shrine::Site(s) => SITE_BIT | s.key(),
        }
    }

    pub fn title(&self) -> String {
        match self {
            Shrine::Village(v) => v.name.to_string(),
            Shrine::Site(s) => s.title(),
        }
    }

    pub fn slot(&self) -> (i32, i32) {
        match self {
            Shrine::Village(v) => v.slot_of(vl::SHRINE),
            Shrine::Site(s) => s.shrine(),
        }
    }

    pub fn position(&self) -> (f64, f64) {
        let s = self.slot();
        slot_center_global(s.0, s.1)
    }

    pub fn landings(&self) -> Vec<(i32, i32)> {
        match self {
            Shrine::Village(v) => {
                let s = self.slot();
                let mut open = v.arrivals();
                open.sort_by_key(|c| ((c.0 - s.0).pow(2) + (c.1 - s.1).pow(2), *c));
                open
            }
            Shrine::Site(s) => {
                let gate = s.origin.0 + s.kind.size().0 / 2;
                [0, 1, -1, -2, -3].into_iter().map(|dx| (gate + dx, s.origin.1 - 1)).collect()
            }
        }
    }
}

impl Shrine {
    pub fn locked_text(&self) -> String {
        match self {
            Shrine::Village(v) => village_locked(v),
            Shrine::Site(_) => "Vença os guardiões para liberar este santuário".to_string(),
        }
    }
}

pub const FIRST_VILLAGE: u8 = vl::VILLAGES[0].id;

pub fn village_locked(v: &Village) -> String {
    format!("Santuário fechado: chegue a pé em {} uma vez. O barco do Pescador deixa você perto da vila fechada mais próxima", v.name)
}

pub fn village_open(open: &[u8], village: u8) -> bool {
    open.contains(&village)
}

fn by_distance(at: (f64, f64)) -> Vec<&'static Village> {
    let mut all: Vec<&'static Village> = vl::VILLAGES.iter().collect();
    all.sort_by(|a, b| distance_km(at, a.center()).total_cmp(&distance_km(at, b.center())));
    all
}

pub fn villages_known_from(places: &[(f64, f64)]) -> Vec<u8> {
    let mut open: Vec<u8> = places.iter().filter_map(|p| by_distance(*p).first().map(|v| v.id)).chain([FIRST_VILLAGE]).collect();
    open.sort_unstable();
    open.dedup();
    open
}

pub fn next_village(open: &[u8], from: (f64, f64)) -> Option<&'static Village> {
    by_distance(from).into_iter().find(|v| !village_open(open, v.id))
}

pub fn unlocked(opened_at: u64, cleared_at: u64) -> bool {
    opened_at > 0 || cleared_at > 0
}

pub fn near(x: f64, y: f64) -> Option<Shrine> {
    let reach = |s: &Shrine| {
        let p = s.position();
        (p.0 - x).hypot(p.1 - y) <= REACH
    };
    let slot = crate::housing::slot_at_global(x, y);
    let village = vl::at(slot.0, slot.1, vl::SAFE_GROW).map(Shrine::Village);
    village.or_else(|| lm::site_at(slot.0, slot.1, 3).map(Shrine::Site)).filter(reach)
}

pub fn distance_km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let world = 2.0 * crate::earth::EARTH_HALF_W_UNITS;
    let dx = (a.0 - b.0).abs();
    dx.min((world - dx).abs()).hypot(a.1 - b.1) * crate::earth::METERS_PER_UNIT / 1000.0
}

pub fn cost_cap(level: u32) -> u64 {
    CAP_BASE + CAP_PER_LEVEL * u64::from(level.max(1))
}

pub fn cost(km: f64, level: u32) -> u64 {
    (BASE_COST + (km.max(0.0) * COST_PER_KM).round() as u64).min(cost_cap(level))
}

pub fn refusal(dead: bool, fighting: bool, at_shrine: bool, locked: Option<String>, same: bool, gold: u64, price: u64) -> Option<String> {
    let why = if dead {
        "Morto"
    } else if !at_shrine {
        "Chegue perto de um santuário para viajar"
    } else if same {
        "Você já está neste santuário"
    } else if locked.is_some() {
        return locked;
    } else if fighting {
        "Não dá para viajar em combate"
    } else if gold < price {
        return Some(format!("Viagem custa {price} de ouro"));
    } else {
        return None;
    };
    Some(why.to_string())
}

pub fn scroll_refusal(dead: bool, diving: bool, fighting: bool, goal: &Village, there: bool, scrolls: u64) -> Option<String> {
    let why = if dead {
        "Morto"
    } else if scrolls == 0 {
        "Você não tem um pergaminho de retorno"
    } else if diving {
        "Saia das profundezas primeiro"
    } else if there {
        return Some(format!("Você já está em {}", goal.name));
    } else if fighting {
        "Não dá para viajar em combate"
    } else {
        return None;
    };
    Some(why.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::housing::{Layer, Piece};

    fn sites() -> Vec<Site> {
        let s = crate::earth::spawn_tile();
        lm::sites_near(s.0 * 4, s.1 * 4, 12).collect()
    }

    #[test]
    fn ids_round_trip_for_villages_and_sites() {
        for v in &vl::VILLAGES {
            let s = Shrine::Village(v);
            assert_eq!(Shrine::of_id(s.id()), Some(s));
        }
        for site in sites() {
            let s = Shrine::Site(site);
            assert_eq!(Shrine::of_id(s.id()), Some(s));
            assert_eq!(lm::piece_at(s.slot().0, s.slot().1, Layer::Solid).unwrap().id, vl::SHRINE);
        }
        assert_eq!(Shrine::of_id(99), None);
        assert_eq!(Shrine::of_id(u64::MAX), None);
    }

    #[test]
    fn landings_are_free_near_the_shrine_and_outside() {
        let blocked = |x: i32, y: i32| lm::piece_at(x, y, Layer::Solid).is_some_and(Piece::blocks_player);
        for s in sites().into_iter().map(Shrine::Site).chain(vl::VILLAGES.iter().map(Shrine::Village)) {
            let l = s.landings()[0];
            let at = slot_center_global(l.0, l.1);
            assert!(crate::housing::body_free(at.0, at.1, blocked));
            assert_eq!(near(at.0, at.1).map(|o| o.id()), if matches!(s, Shrine::Site(_)) && !within(&s, at) { None } else { Some(s.id()) });
            if let Shrine::Site(site) = s {
                assert!(lm::site_at(l.0, l.1, 0).is_none());
                for g in site.guard_spots(5) {
                    let g = slot_center_global(g.0, g.1);
                    assert!((g.0 - at.0).hypot(g.1 - at.1) > 10.0);
                }
            }
        }
    }

    fn within(s: &Shrine, at: (f64, f64)) -> bool {
        let p = s.position();
        (p.0 - at.0).hypot(p.1 - at.1) <= REACH
    }

    #[test]
    fn short_trips_are_cheap_and_long_ones_are_capped() {
        assert!(cost(0.4, 1) <= 10);
        assert!(cost(3.0, 1) <= 20);
        assert_eq!(cost(9_000.0, 1), cost_cap(1));
        assert!(cost_cap(1) <= 40 && cost_cap(40) > cost_cap(5));
        assert!(cost(1.0, 60) < cost(8.0, 60));
    }

    #[test]
    fn distance_wraps_around_the_globe() {
        let w = crate::earth::EARTH_HALF_W_UNITS;
        assert!(distance_km((w - 100.0, 0.0), (-w + 100.0, 0.0)) < 1.0);
        let k = distance_km((0.0, 0.0), (1000.0 / crate::earth::METERS_PER_UNIT, 0.0));
        assert!((k - 1.0).abs() < 1e-9);
    }

    #[test]
    fn travel_is_refused_for_the_right_reason() {
        let ask = |dead, fighting, near, open: bool, same, gold| refusal(dead, fighting, near, (!open).then(|| Shrine::Village(&vl::VILLAGES[1]).locked_text()), same, gold, 20);
        assert_eq!(ask(false, false, true, true, false, 20), None);
        assert!(ask(true, false, true, true, false, 99).unwrap().contains("Morto"));
        assert!(ask(false, true, true, true, false, 99).unwrap().contains("combate"));
        assert!(ask(false, false, false, true, false, 99).unwrap().contains("Chegue"));
        assert!(ask(false, false, true, false, false, 99).unwrap().contains("a pé em Pouso da Garça"));
        assert!(ask(false, false, true, true, true, 99).is_some());
        assert!(ask(false, false, true, true, false, 19).unwrap().contains("20"));
        assert!(unlocked(1, 0) && unlocked(0, 1) && !unlocked(0, 0));
    }

    #[test]
    fn the_scroll_is_refused_like_any_trip() {
        let v = &vl::VILLAGES[2];
        assert_eq!(scroll_refusal(false, false, false, v, false, 1), None);
        let cases = [
            (scroll_refusal(true, false, false, v, false, 1), "Morto"),
            (scroll_refusal(false, false, false, v, false, 0), "não tem"),
            (scroll_refusal(false, true, false, v, false, 1), "profundezas"),
            (scroll_refusal(false, false, false, v, true, 1), "Campo Sereno"),
            (scroll_refusal(false, false, true, v, false, 1), "combate"),
        ];
        for (why, part) in cases {
            assert!(why.unwrap().contains(part), "{part}");
        }
    }

    #[test]
    fn a_village_opens_only_for_who_got_there() {
        assert!(village_open(&[0, 3], 3) && !village_open(&[0, 3], 1) && !village_open(&[], 0));
        assert!(vl::VILLAGES.iter().all(|v| village_locked(v).contains(v.name)));
    }

    #[test]
    fn old_players_keep_every_land_they_left_a_trace_in() {
        let near = |i: usize| {
            let c = vl::VILLAGES[i].center();
            (c.0 + 9_000.0, c.1 - 4_000.0)
        };
        assert_eq!(villages_known_from(&[]), vec![0]);
        assert_eq!(villages_known_from(&[near(4), near(2), near(4)]), vec![0, 2, 4]);
    }

    #[test]
    fn the_next_village_is_the_closest_one_still_closed() {
        let here = vl::VILLAGES[0].center();
        let first = next_village(&[0], here).unwrap();
        assert!(vl::VILLAGES[1..].iter().all(|v| distance_km(here, first.center()) <= distance_km(here, v.center())));
        assert_ne!(next_village(&[0, first.id], here).unwrap().id, first.id);
        assert_eq!(next_village(&[0, 1, 2, 3, 4, 5], here), None);
    }
}
