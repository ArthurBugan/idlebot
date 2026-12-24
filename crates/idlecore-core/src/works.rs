use crate::crafting as cr;
use crate::villages as vl;

pub const GOLD: &str = "gold";
pub const MAX_STAGE: u8 = 3;
pub const WORK_COUNT: u8 = 5;
pub const GOLD_PER_POINT: u64 = 10;
pub const XP_PER_POINT: u64 = 2;
pub const TOP_DONORS: usize = 5;
pub const PRAYER_SECS: u64 = 20 * 3600;
pub const GREENHOUSE_TILES: i32 = vl::NEIGHBORHOOD_TILES;
pub const WALL_AREAS: i32 = 1;

pub const FORGE_SPOT: &str = "work_forge";
pub const MARKET_SPOT: &str = "work_market";
pub const GREENHOUSE_SPOT: &str = "work_greenhouse";
pub const WALL_SPOT: &str = "work_wall";
pub const MONUMENT_SPOT: &str = "work_monument";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Work {
    Forge = 0,
    Market = 1,
    Greenhouse = 2,
    Wall = 3,
    Monument = 4,
}

pub const ALL: [Work; WORK_COUNT as usize] = [Work::Forge, Work::Market, Work::Greenhouse, Work::Wall, Work::Monument];

pub type Need = (&'static str, u64);

impl Work {
    pub fn from_u8(v: u8) -> Option<Work> {
        ALL.get(v as usize).copied()
    }

    pub fn name(self) -> &'static str {
        match self {
            Work::Forge => "Forja",
            Work::Market => "Mercado",
            Work::Greenhouse => "Estufa",
            Work::Wall => "Muralha",
            Work::Monument => "Monumento",
        }
    }

    pub fn spot(self) -> &'static str {
        match self {
            Work::Forge => FORGE_SPOT,
            Work::Market => MARKET_SPOT,
            Work::Greenhouse => GREENHOUSE_SPOT,
            Work::Wall => WALL_SPOT,
            Work::Monument => MONUMENT_SPOT,
        }
    }

    pub fn of_spot(id: &str) -> Option<Work> {
        ALL.into_iter().find(|w| w.spot() == id)
    }

    pub fn needs(self, stage: u8) -> &'static [Need] {
        match (self, stage) {
            (Work::Forge, 0) => &[(GOLD, 600), (cr::STONE, 240), (cr::COAL, 80)],
            (Work::Forge, 1) => &[(GOLD, 2_400), (cr::IRON_INGOT, 80), (cr::WOOD, 400)],
            (Work::Forge, 2) => &[(GOLD, 8_000), (cr::GOLD_INGOT, 60), (cr::IRON_INGOT, 160)],
            (Work::Market, 0) => &[(GOLD, 600), (cr::WOOD, 300), (cr::ROPE, 40)],
            (Work::Market, 1) => &[(GOLD, 2_400), (cr::WOOD, 600), (cr::LEATHER, 120)],
            (Work::Market, 2) => &[(GOLD, 8_000), (cr::GOLD_INGOT, 60), (cr::ROPE, 200)],
            (Work::Greenhouse, 0) => &[(GOLD, 400), (cr::WOOD, 240), (cr::SEED, 120)],
            (Work::Greenhouse, 1) => &[(GOLD, 2_000), (cr::STONE, 400), (cr::FIBER, 400)],
            (Work::Greenhouse, 2) => &[(GOLD, 6_000), (cr::COPPER_INGOT, 120), (cr::IRON_INGOT, 80)],
            (Work::Wall, 0) => &[(GOLD, 600), (cr::STONE, 400), (cr::WOOD, 200)],
            (Work::Wall, 1) => &[(GOLD, 3_000), (cr::STONE, 1_000), (cr::IRON_INGOT, 80)],
            (Work::Wall, 2) => &[(GOLD, 10_000), (cr::STONE, 2_000), (cr::IRON_INGOT, 240)],
            (Work::Monument, 0) => &[(GOLD, 1_000), (cr::STONE, 300), (cr::BONE, 120)],
            (Work::Monument, 1) => &[(GOLD, 4_000), (cr::COPPER_INGOT, 120), (cr::BONE, 300)],
            (Work::Monument, 2) => &[(GOLD, 12_000), (cr::GOLD_INGOT, 100), (cr::FEATHER, 300)],
            _ => &[],
        }
    }

    pub fn perk(self, stage: u8) -> String {
        match (self, stage) {
            (_, 0) => "Ainda não construída".to_string(),
            (Work::Forge, 1) => "Fornalha para todos".to_string(),
            (Work::Forge, 2) => "Fornalha e bigorna para todos".to_string(),
            (Work::Forge, _) => format!("Fornalha, bigorna e aprimorar na vila custa {UPGRADE_CUT_PCT}% menos ouro"),
            (Work::Market, s) => format!("Taxa do mercado cai para {}%", market_fee_pct(s)),
            (Work::Greenhouse, s) => format!("Plantações perto da vila crescem {}% mais rápido", growth_cut_pct(s)),
            (Work::Wall, s) => format!("Corrupção em volta avança {}% mais devagar", wall_slow_pct(s)),
            (Work::Monument, s) => format!("Bênção diária de {} min (+{}% XP)", prayer_minutes(s), crate::corruption::BLESSING_XP_PCT),
        }
    }
}

pub const UPGRADE_CUT_PCT: u32 = 10;

pub fn market_fee_pct(stage: u8) -> u64 {
    crate::scroll_market::FEE_PCT - u64::from(stage.min(MAX_STAGE))
}

pub fn growth_cut_pct(stage: u8) -> u32 {
    10 * u32::from(stage.min(MAX_STAGE))
}

pub fn wall_slow_pct(stage: u8) -> u32 {
    25 * u32::from(stage.min(MAX_STAGE))
}

pub fn prayer_minutes(stage: u8) -> u64 {
    10 * u64::from(stage.min(MAX_STAGE))
}

pub fn gives_station(stage: u8, station: cr::Station) -> bool {
    match station {
        cr::Station::Furnace => stage >= 1,
        cr::Station::Anvil => stage >= 2,
        _ => false,
    }
}

pub fn key(village: u8, work: Work) -> u32 {
    u32::from(village) * 16 + work as u32
}

pub fn left(work: Work, stage: u8, given: &[u64], item: &str) -> u64 {
    work.needs(stage).iter().position(|n| n.0 == item).map_or(0, |i| work.needs(stage)[i].1.saturating_sub(given.get(i).copied().unwrap_or(0)))
}

pub fn done(work: Work, stage: u8, given: &[u64]) -> bool {
    let needs = work.needs(stage);
    !needs.is_empty() && needs.iter().enumerate().all(|(i, n)| given.get(i).copied().unwrap_or(0) >= n.1)
}

pub fn progress(work: Work, stage: u8, given: &[u64]) -> f32 {
    let needs = work.needs(stage);
    if needs.is_empty() {
        return 1.0;
    }
    needs.iter().enumerate().map(|(i, n)| (given.get(i).copied().unwrap_or(0).min(n.1)) as f32 / n.1 as f32).sum::<f32>() / needs.len() as f32
}

pub fn give(work: Work, stage: u8, given: &[u64], item: &str, qty: u64) -> (Vec<u64>, u64) {
    let needs = work.needs(stage);
    let mut next = given.to_vec();
    next.resize(needs.len(), 0);
    let took = qty.min(left(work, stage, given, item));
    if let Some(i) = needs.iter().position(|n| n.0 == item) {
        next[i] += took;
    }
    (next, took)
}

fn worth(item: &str) -> u64 {
    match item {
        cr::GOLD_INGOT => 15,
        cr::IRON_INGOT => 8,
        cr::COPPER_INGOT => 6,
        cr::ROPE | cr::LEATHER => 3,
        cr::COAL | cr::FEATHER | cr::BONE => 2,
        _ => 1,
    }
}

pub fn points(item: &str, qty: u64) -> u64 {
    if item == GOLD { qty / GOLD_PER_POINT } else { worth(item) * qty }
}

pub fn thanks_xp(item: &str, qty: u64) -> u64 {
    if item == GOLD { 0 } else { points(item, qty) * XP_PER_POINT }
}

pub fn steps(item: &str) -> [u64; 2] {
    if item == GOLD { [50, 500] } else { [5, 50] }
}

pub fn can_pray(last: u64, now: u64) -> bool {
    last == 0 || now >= last + PRAYER_SECS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_work_has_three_stages_that_cost_more_each_time() {
        for w in ALL {
            assert_eq!(Work::from_u8(w as u8), Some(w));
            assert_eq!(Work::of_spot(w.spot()), Some(w));
            let cost: Vec<u64> = (0..MAX_STAGE).map(|s| w.needs(s).iter().map(|n| points(n.0, n.1)).sum()).collect();
            assert!(cost[0] > 0 && cost[0] * 2 <= cost[1] && cost[1] * 3 <= cost[2] * 2, "{} {cost:?}", w.name());
            assert!(w.needs(MAX_STAGE).is_empty());
            for s in 0..MAX_STAGE {
                assert!(w.needs(s).iter().any(|n| n.0 == GOLD));
                assert_ne!(w.perk(s), w.perk(s + 1));
            }
        }
        assert_eq!(Work::from_u8(WORK_COUNT), None);
    }

    #[test]
    fn donations_stop_at_what_is_missing() {
        let (given, took) = give(Work::Forge, 0, &[], cr::STONE, 100);
        assert_eq!((given.clone(), took), (vec![0, 100, 0], 100));
        let (given, took) = give(Work::Forge, 0, &given, cr::STONE, 200);
        assert_eq!((given[1], took), (240, 140));
        assert_eq!(give(Work::Forge, 0, &given, "Feather", 9).1, 0);
        assert_eq!(left(Work::Forge, 0, &given, cr::COAL), 80);
        assert!(!done(Work::Forge, 0, &given));
        assert!(done(Work::Forge, 0, &[600, 240, 80]));
        assert!(!done(Work::Forge, MAX_STAGE, &[]));
    }

    #[test]
    fn gifts_from_before_the_price_rise_still_count() {
        let (given, took) = give(Work::Forge, 0, &[300, 119, 40], GOLD, 1_000);
        assert_eq!((given, took), (vec![600, 119, 40], 300));
        assert_eq!(left(Work::Monument, 2, &[6_000, 50, 150], GOLD), 6_000);
        assert!(ALL.iter().all(|w| (2_400..=12_000).contains(&w.needs(2)[0].1)));
    }

    #[test]
    fn progress_is_the_average_of_the_needs() {
        assert_eq!(progress(Work::Wall, 0, &[]), 0.0);
        assert!((progress(Work::Wall, 0, &[600, 200, 0]) - 0.5).abs() < 1e-6);
        assert_eq!(progress(Work::Wall, MAX_STAGE, &[]), 1.0);
    }

    #[test]
    fn gold_never_buys_experience() {
        assert_eq!(thanks_xp(GOLD, 100_000), 0);
        assert!(thanks_xp(cr::STONE, 10) > 0);
        assert_eq!(points(GOLD, 95), 9);
        assert!(points(cr::GOLD_INGOT, 1) > points(cr::STONE, 1));
    }

    #[test]
    fn perks_grow_with_the_stage() {
        assert_eq!([0, 1, 2, 3, 9].map(market_fee_pct), [5, 4, 3, 2, 2]);
        assert_eq!([0, 3].map(growth_cut_pct), [0, 30]);
        assert_eq!([0, 3].map(wall_slow_pct), [0, 75]);
        assert!(!gives_station(0, cr::Station::Furnace) && gives_station(1, cr::Station::Furnace));
        assert!(!gives_station(1, cr::Station::Anvil) && gives_station(2, cr::Station::Anvil));
        assert!(!gives_station(3, cr::Station::Workbench));
    }

    #[test]
    fn keys_are_unique_and_prayers_are_daily() {
        let keys: std::collections::HashSet<u32> = vl::VILLAGES.iter().flat_map(|v| ALL.map(|w| key(v.id, w))).collect();
        assert_eq!(keys.len(), vl::VILLAGES.len() * ALL.len());
        assert!(can_pray(0, 5) && !can_pray(100, 101) && can_pray(100, 100 + PRAYER_SECS));
    }

    #[test]
    fn every_work_stands_inside_every_village() {
        for v in &vl::VILLAGES {
            for w in ALL {
                let s = v.slot_of(w.spot());
                assert_eq!(vl::piece_at(s.0, s.1, crate::housing::Layer::Solid).map(|p| p.id), Some(w.spot()));
            }
        }
    }
}
