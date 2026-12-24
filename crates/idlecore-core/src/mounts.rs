use crate::housing::{slot_at_global, slot_center_global};

#[derive(Debug, PartialEq)]
pub struct Mount {
    pub name: &'static str,
    pub label: &'static str,
    pub speed: f32,
    pub price: u64,
    pub level: u32,
    pub units_per_point: f64,
    pub care_gold: u64,
}

pub const HORSE: &str = "Horse";
pub const BOAT: &str = "Boat";
pub const FULL: u32 = 100;
pub const REMOUNT_MS: u64 = 5_000;
pub const SHORE_REACH: f64 = 14.0;

pub const MOUNTS: [Mount; 2] = [
    Mount { name: HORSE, label: "Cavalo", speed: 2.0, price: 1_500, level: 10, units_per_point: 1_200.0, care_gold: 3 },
    Mount { name: BOAT, label: "Barco", speed: 4.0, price: 6_000, level: 20, units_per_point: 2_400.0, care_gold: 8 },
];

pub const SWIM_SPEED: f32 = 0.6;
pub const NO_SWIM_FIGHT: &str = "Não dá para lutar nadando";
pub const NO_SWIM_WORK: &str = "Saia da água para fazer isso";

const RETIRED: [(&str, u64); 3] = [("Scooter", 1_000), ("Motorcycle", 2_500), ("Airplane", 10_000)];

pub fn get(name: &str) -> Option<&'static Mount> {
    let name = if matches!(name, "Car" | "Bicycle") { HORSE } else { name };
    MOUNTS.iter().find(|m| m.name == name)
}

pub fn retired_price(name: &str) -> Option<u64> {
    RETIRED.iter().find(|r| r.0 == name).map(|r| r.1)
}

pub fn speed_of(name: &str) -> f32 {
    get(name).map_or(1.0, |m| m.speed)
}

pub fn swims(vehicle: &str, x: f64, y: f64) -> bool {
    get(vehicle).is_none() && !crate::earth::is_land_global(x, y)
}

pub fn pace(vehicle: &str, swimming: bool) -> f32 {
    if swimming { SWIM_SPEED } else { speed_of(vehicle) }
}

pub fn water_stops(vehicle: &str) -> bool {
    get(vehicle).is_some_and(|m| m.name != BOAT)
}

impl Mount {
    pub fn care_cost(&self, durability: u32) -> u64 {
        u64::from(FULL.saturating_sub(durability)) * self.care_gold
    }

    pub fn buy_refusal(&self, owned: bool, level: u32, gold: u64) -> Option<String> {
        if owned {
            Some(format!("Você já tem: {}", self.label))
        } else if level < self.level {
            Some(format!("Precisa de nível {}", self.level))
        } else if gold < self.price {
            Some(format!("Falta ouro: custa {}", self.price))
        } else {
            None
        }
    }

    pub fn ride_refusal(&self, durability: u32, ready_at_ms: u64, now_ms: u64) -> Option<String> {
        if durability == 0 {
            Some(format!("{} precisa de cuidados: fale com o mercador de uma vila", self.label))
        } else if ready_at_ms > now_ms {
            Some(format!("Espere {} s para montar de novo", (ready_at_ms - now_ms).div_ceil(1_000)))
        } else {
            None
        }
    }

    pub fn wears(&self, distance: f64, roll: f64) -> bool {
        roll < distance / self.units_per_point
    }
}

pub fn closest_slot(x: f64, y: f64, reach: f64, fits: impl Fn(i32, i32) -> bool) -> Option<(f64, f64)> {
    let (sx, sy) = slot_at_global(x, y);
    let n = (reach / f64::from(crate::slots::SLOT_SIZE)).ceil() as i32;
    (-n..=n)
        .flat_map(|dx| (-n..=n).map(move |dy| (sx + dx, sy + dy)))
        .map(|s| (slot_center_global(s.0, s.1), s))
        .map(|(c, s)| ((c.0 - x).hypot(c.1 - y), c, s))
        .filter(|(d, _, s)| *d <= reach && fits(s.0, s.1))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, c, _)| c)
}

pub fn afloat(sx: i32, sy: i32) -> bool {
    let (q, r) = crate::slots::slot_tile(sx, sy);
    !crate::earth::is_land_tile(q, r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_people_on_foot_swim_and_only_in_water() {
        let village = crate::villages::VILLAGES[0].center();
        let sea = (0..).map(|i| (village.0 + f64::from(i) * 500.0, village.1)).find(|p| !crate::earth::is_land_global(p.0, p.1)).unwrap();
        assert!(swims("None", sea.0, sea.1) && !swims("None", village.0, village.1));
        assert!(!swims(BOAT, sea.0, sea.1) && !swims(HORSE, sea.0, sea.1));
        let arena = crate::depths::Arena { place: 4, layout: 0 }.entry(0);
        assert!(!swims("None", arena.0, arena.1));
    }

    #[test]
    fn swimming_is_the_slowest_way_and_only_the_horse_refuses_water() {
        assert!(pace("None", true) < pace("None", false) && pace(BOAT, false) > 5.0 * pace("None", true));
        assert!(water_stops(HORSE) && !water_stops(BOAT) && !water_stops("None"));
    }

    #[test]
    fn the_boat_is_a_bigger_goal_than_the_horse() {
        let (horse, boat) = (get(HORSE).unwrap(), get(BOAT).unwrap());
        assert!(boat.price > horse.price && boat.level > horse.level && boat.speed > horse.speed);
        assert_eq!((horse.price, horse.level), (1_500, 10));
        assert_eq!(get("Bicycle"), Some(horse));
        assert_eq!((speed_of("None"), speed_of("Airplane"), speed_of("Car")), (1.0, 1.0, 2.0));
        assert_eq!(retired_price("Scooter"), Some(1_000));
        assert!(MOUNTS.iter().all(|m| retired_price(m.name).is_none()));
    }

    #[test]
    fn client_speeds_match() {
        assert_eq!(crate::Vehicle::Bicycle.speed_multiplier(), speed_of(HORSE));
        assert_eq!(crate::Vehicle::Boat.speed_multiplier(), speed_of(BOAT));
    }

    #[test]
    fn buying_needs_level_and_gold_once() {
        let m = get(HORSE).unwrap();
        assert!(m.buy_refusal(true, 60, 99_999).unwrap().contains("já tem"));
        assert!(m.buy_refusal(false, 9, 99_999).unwrap().contains("nível 10"));
        assert!(m.buy_refusal(false, 10, 1_499).unwrap().contains("ouro"));
        assert_eq!(m.buy_refusal(false, 10, 1_500), None);
    }

    #[test]
    fn a_worn_mount_rests_until_cared_for() {
        let m = get(HORSE).unwrap();
        assert_eq!((m.care_cost(FULL), m.care_cost(0), m.care_cost(140)), (0, 300, 0));
        assert!(m.ride_refusal(0, 0, 10).unwrap().contains("cuidados"));
        assert!(m.ride_refusal(5, 6_000, 1_500).unwrap().contains("5 s"));
        assert_eq!(m.ride_refusal(1, 6_000, 6_000), None);
        assert!(m.wears(1_200.0, 0.99) && !m.wears(12.0, 0.02) && m.wears(12.0, 0.005) && !m.wears(0.0, 0.0));
    }

    #[test]
    fn the_shore_is_the_closest_fitting_slot() {
        let me = slot_center_global(10, 10);
        assert_eq!(closest_slot(me.0, me.1, SHORE_REACH, |x, _| x >= 12), Some(slot_center_global(12, 10)));
        assert_eq!(closest_slot(me.0, me.1, SHORE_REACH, |x, _| x >= 20), None);
        assert_eq!(closest_slot(me.0, me.1, SHORE_REACH, |_, _| true), Some(me));
    }
}
