use crate::crafting as cr;
use crate::housing::slot_center_global;
use crate::landmarks as lm;
use crate::shrines::{distance_km, next_village, village_open};
use crate::villages::{self as vl, Village};

pub const QUEST: &str = "Além do mar";
pub const FARE_ITEM: &str = cr::ROPE;
pub const FARE: u64 = 3;
pub const SHORE_SLOTS: i32 = 140;
const SPOTS: i32 = 48;
const WATER_NEAR: i32 = 10;
const NEAR_KM: f64 = 20.0;
pub const NOWHERE: u8 = u8::MAX;

fn dry(x: i32, y: i32) -> bool {
    let (q, r) = crate::slots::slot_tile(x, y);
    crate::earth::is_land_tile(q, r)
}

fn clear(x: i32, y: i32) -> bool {
    dry(x, y) && crate::scenery::tree_at_slot(x, y).is_none() && !vl::no_building(x, y) && lm::site_at(x, y, 6).is_none()
}

pub fn shore(v: &Village) -> Vec<(i32, i32)> {
    let c = (v.origin.0 + vl::W / 2, v.origin.1 + vl::H / 2);
    let mut spots: Vec<(i32, i32)> = (0..SPOTS)
        .map(|i| (f64::from(i) * std::f64::consts::TAU / f64::from(SPOTS)).sin_cos())
        .map(|(s, k)| (c.0 + (k * f64::from(SHORE_SLOTS)) as i32, c.1 + (s * f64::from(SHORE_SLOTS)) as i32))
        .filter(|p| (-1..=1).all(|x| (-1..=1).all(|y| clear(p.0 + x, p.1 + y))))
        .collect();
    let by_water = |p: &(i32, i32)| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| !dry(p.0 + d.0 * WATER_NEAR, p.1 + d.1 * WATER_NEAR));
    spots.sort_by_key(|p| !by_water(p));
    spots
}

pub fn walk_m(v: &Village) -> f64 {
    let first = shore(v).first().map_or(v.center(), |s| slot_center_global(s.0, s.1));
    distance_km(first, v.center()) * 1000.0
}

pub fn refusal(dead: bool, fighting: bool, at_fisher: bool, goal: Option<&Village>, paid: bool, ropes: u64) -> Option<String> {
    let why = if dead {
        "Morto"
    } else if !at_fisher {
        "Fale com o Pescador de uma vila"
    } else if goal.is_none() {
        "Você já conhece todas as vilas"
    } else if fighting {
        "Não dá para viajar em combate"
    } else if !paid && ropes < FARE {
        return Some(format!("O Pescador precisa de {FARE} cordas para a vela (você tem {ropes})"));
    } else {
        return None;
    };
    Some(why.to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Fare,
    Paid,
    Walk,
}

pub fn quest(open: &[u8], sailing_to: u8, at: (f64, f64)) -> Option<(&'static Village, Stage)> {
    let paid = vl::get(sailing_to).filter(|v| !village_open(open, v.id));
    match paid {
        Some(v) if distance_km(at, v.center()) < NEAR_KM => Some((v, Stage::Walk)),
        Some(v) => Some((v, Stage::Paid)),
        None => next_village(open, at).map(|v| (v, Stage::Fare)),
    }
}

pub fn step(goal: &Village, stage: Stage) -> String {
    match stage {
        Stage::Fare => format!("Leve {FARE} cordas ao Pescador e cruze até {}", goal.name),
        Stage::Paid => format!("Volte ao Pescador: a passagem para {} já está paga", goal.name),
        Stage::Walk => format!("Chegue a pé em {}", goal.name),
    }
}

pub fn hint(goal: &Village, stage: Stage) -> String {
    match stage {
        Stage::Walk => format!("Siga a seta até a vila. Ao entrar nela, o santuário de {} fica liberado para sempre", goal.name),
        _ => format!("{} fica longe demais para ir a pé ou a nado. O barco do Pescador deixa você perto dela ({})", goal.name, goal.land),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_villages_can_be_walked_between_in_a_day() {
        let units_a_day = f64::from(crate::player::BASE_SPEED) * f64::from(crate::stamina::SPRINT_MULT) * 86_400.0;
        for a in &vl::VILLAGES {
            for b in vl::VILLAGES.iter().filter(|b| b.id != a.id) {
                let units = distance_km(a.center(), b.center()) * 1000.0 / crate::earth::METERS_PER_UNIT;
                assert!(units > units_a_day, "{} {}", a.name, b.name);
            }
        }
    }

    #[test]
    fn the_boat_leaves_you_a_short_walk_from_each_village() {
        for v in &vl::VILLAGES {
            let spots = shore(v);
            assert!(spots.len() >= 4, "{} {}", v.name, spots.len());
            for s in &spots {
                assert!(!vl::safe_slot(s.0, s.1) && vl::at(s.0, s.1, vl::BUILD_GAP).is_none());
                let (q, r) = crate::slots::slot_tile(s.0, s.1);
                assert!(v.tile_gap(q, r) < vl::RESPAWN_TILES && v.tile_gap(q, r) > 15);
            }
            assert!((300.0..1_000.0).contains(&walk_m(v)), "{} {}", v.name, walk_m(v));
        }
    }

    #[test]
    fn the_fare_is_paid_once() {
        let v = Some(&vl::VILLAGES[1]);
        assert_eq!(refusal(false, false, true, v, false, FARE), None);
        assert_eq!(refusal(false, false, true, v, true, 0), None);
        assert!(refusal(false, false, true, v, false, 1).unwrap().contains("3 cordas"));
        assert!(refusal(true, false, true, v, false, 9).unwrap().contains("Morto"));
        assert!(refusal(false, true, true, v, false, 9).unwrap().contains("combate"));
        assert!(refusal(false, false, false, v, false, 9).unwrap().contains("Pescador"));
        assert!(refusal(false, false, true, None, false, 9).unwrap().contains("todas as vilas"));
    }

    #[test]
    fn the_quest_names_the_village_in_every_step() {
        for v in &vl::VILLAGES {
            for stage in [Stage::Fare, Stage::Paid, Stage::Walk] {
                assert!(step(v, stage).contains(v.name) && hint(v, stage).contains(v.name));
            }
        }
    }

    #[test]
    fn the_quest_goes_from_the_fare_to_the_walk_and_on_to_the_next_village() {
        let home = vl::VILLAGES[0].center();
        let (goal, stage) = quest(&[0], NOWHERE, home).unwrap();
        assert_eq!((stage, Some(goal)), (Stage::Fare, next_village(&[0], home)));
        assert_eq!(quest(&[0], goal.id, home), Some((goal, Stage::Paid)));
        let s = shore(goal)[0];
        assert_eq!(quest(&[0], goal.id, slot_center_global(s.0, s.1)), Some((goal, Stage::Walk)));
        let (after, stage) = quest(&[0, goal.id], goal.id, goal.center()).unwrap();
        assert!(after.id != goal.id && stage == Stage::Fare);
        assert_eq!(quest(&[0, 1, 2, 3, 4, 5], NOWHERE, home), None);
    }
}
