use crate::landmarks::Region;
use crate::villages::VILLAGES;
use crate::zones::REGION_TILES;

pub const AREA_TILES: i32 = REGION_TILES;
pub const FULL: u32 = 10_000;
pub const SEED_LEVEL: u32 = 1_000;
pub const STEP_SECS: u64 = 6;
pub const GROWTH_PER_STEP: u32 = 10;
pub const NEAR_AREAS: i32 = 1;
pub const MAX_NEAR: usize = 2;
pub const FORGET_SECS: u64 = 3 * 86_400;
pub const CALM_SECS: u64 = 6 * 3600;
pub const SPOT_FROM: u32 = 1_000;
pub const SPOTS_PER_AREA: usize = 2;
pub const SPOT_MIN: f64 = 45.0;
pub const SPOT_MAX: f64 = 85.0;
pub const SPOT_TTL_SECS: u64 = 15 * 60;
pub const SPOT_GUARDS: usize = 3;
pub const REACH: f64 = 7.0;
pub const BOSS_LEVEL_BONUS: u32 = 2;
pub const BOSS_XP_MULT: u64 = 8;
pub const BOSS_RETURN_SECS: u64 = 60;
pub const BLESSING_SECS: u64 = 30 * 60;
pub const BLESSING_XP_PCT: u64 = 15;
pub const MIN_HELP: u32 = 3;
pub const CLEANSE_POINTS: u32 = 10;
pub const MAX_ELITE_BONUS_PCT: u64 = 18;
pub const MAX_REWARD_BONUS_PCT: u64 = 50;

const SPOT_BIT: u64 = 1 << 61;
const BOSS_BIT: u64 = 1 << 60;
const KEY_BIAS: i32 = 1 << 20;

pub type Area = (i32, i32);

pub fn area_of(q: i32, r: i32) -> Area {
    (q.div_euclid(AREA_TILES), r.div_euclid(AREA_TILES))
}

pub fn key(a: Area) -> u64 {
    (((a.0 + KEY_BIAS) as u64) << 21) | (a.1 + KEY_BIAS) as u64
}

pub fn area_of_key(k: u64) -> Area {
    (((k >> 21) & 0x1F_FFFF) as i32 - KEY_BIAS, (k & 0x1F_FFFF) as i32 - KEY_BIAS)
}

pub fn spot_pack(spot_id: u64) -> u64 {
    SPOT_BIT | (spot_id & (BOSS_BIT - 1))
}

pub fn boss_pack(a: Area) -> u64 {
    BOSS_BIT | key(a)
}

pub fn area_of_boss_pack(pack: u64) -> Option<Area> {
    (pack >> 42 == BOSS_BIT >> 42).then(|| area_of_key(pack))
}

pub fn center_tile(a: Area) -> (i32, i32) {
    (a.0 * AREA_TILES + AREA_TILES / 2, a.1 * AREA_TILES + AREA_TILES / 2)
}

pub fn gap(a: Area, b: Area) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

pub fn neighbours(a: Area, reach: i32) -> impl Iterator<Item = Area> {
    (-reach..=reach).flat_map(move |x| (-reach..=reach).map(move |y| (a.0 + x, a.1 + y)))
}

pub fn village_areas(v: &crate::villages::Village) -> (Area, Area) {
    let lo = crate::slots::slot_tile(v.origin.0, v.origin.1);
    let hi = crate::slots::slot_tile(v.origin.0 + crate::villages::W - 1, v.origin.1 + crate::villages::H - 1);
    (area_of(lo.0, lo.1), area_of(hi.0, hi.1))
}

pub fn village_gap(v: &crate::villages::Village, a: Area) -> i32 {
    let (lo, hi) = village_areas(v);
    (lo.0 - a.0).max(a.0 - hi.0).max(lo.1 - a.1).max(a.1 - hi.1).max(0)
}

pub fn has_village(a: Area) -> bool {
    VILLAGES.iter().any(|v| village_gap(v, a) == 0)
}

pub fn can_corrupt(a: Area) -> bool {
    if has_village(a) {
        return false;
    }
    let step = AREA_TILES / 4;
    let land = (0..4)
        .flat_map(|x| (0..4).map(move |y| (a.0 * AREA_TILES + step / 2 + x * step, a.1 * AREA_TILES + step / 2 + y * step)))
        .filter(|t| crate::earth::is_spawnable_tile(t.0, t.1))
        .count();
    land >= 8
}

pub fn region(a: Area) -> &'static Region {
    let c = center_tile(a);
    crate::earth::biome_at_tile(c.0, c.1).and_then(crate::landmarks::region_of).unwrap_or(&crate::landmarks::REGIONS[0])
}

pub fn seed_choice(home: Area, taken: impl Fn(Area) -> bool, roll: u64) -> Option<Area> {
    let open: Vec<Area> = neighbours(home, NEAR_AREAS).filter(|a| !taken(*a) && can_corrupt(*a)).collect();
    (!open.is_empty()).then(|| open[(roll % open.len() as u64) as usize])
}

pub fn grown(level: u32, steps: u64, slow_pct: u32) -> u32 {
    let raw = u64::from(GROWTH_PER_STEP) * steps * u64::from(100 - slow_pct.min(90)) / 100;
    (u64::from(level) + raw).min(u64::from(FULL)) as u32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Kill,
    Elite,
    Spot,
    Site,
}

impl Deed {
    pub fn relief(self) -> u32 {
        match self {
            Deed::Kill => 50,
            Deed::Elite => 200,
            Deed::Spot => 500,
            Deed::Site => 1_000,
        }
    }

    pub fn help(self) -> u32 {
        match self {
            Deed::Kill => 1,
            Deed::Elite => 3,
            Deed::Spot => 5,
            Deed::Site => 6,
        }
    }
}

pub fn relief(deed: Deed, people: usize, bonus_pct: u32) -> u32 {
    let share = f64::from(deed.relief()) / (people.max(1) as f64).sqrt();
    ((share * f64::from(100 + bonus_pct) / 100.0).round() as u32).max(1)
}

pub fn percent(level: u32) -> u32 {
    if level == 0 { 0 } else { (level / 100).max(1) }
}

pub fn elite_bonus_pct(level: u32) -> u64 {
    u64::from(level.min(FULL)) * MAX_ELITE_BONUS_PCT / u64::from(FULL)
}

pub fn reward_pct(level: u32) -> u64 {
    100 + u64::from(level.min(FULL)) * MAX_REWARD_BONUS_PCT / u64::from(FULL)
}

pub fn blessed(xp: u64, until: u64, now: u64) -> u64 {
    if until > now { xp + (xp * BLESSING_XP_PCT).div_ceil(100) } else { xp }
}

pub const RANKS: [(u32, &str); 4] = [(0, "Aprendiz"), (100, "Purificador"), (500, "Guardião da Luz"), (1_000, "Farol do Mundo")];

pub fn rank(points: u32) -> usize {
    RANKS.iter().rposition(|r| points >= r.0).unwrap_or(0)
}

pub fn next_rank(points: u32) -> Option<(u32, &'static str)> {
    RANKS.get(rank(points) + 1).copied()
}

pub fn mood(level: u32) -> &'static str {
    match percent(level) {
        0 => "Terra limpa",
        1..=24 => "Sinais de corrupção",
        25..=59 => "Corrupção se espalhando",
        60..=99 => "Terra tomada",
        _ => "Coração da corrupção desperto",
    }
}

pub fn drop_out(updated_at: u64, now: u64) -> bool {
    now >= updated_at + FORGET_SECS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_keys_round_trip_everywhere() {
        for a in [(0, 0), (-9000, 4500), (8999, -4501), (-1, -1)] {
            assert_eq!(area_of_key(key(a)), a);
            assert_eq!(area_of_boss_pack(boss_pack(a)), Some(a));
        }
        assert_eq!(area_of(-1, 64), (-1, 1));
        assert_ne!(key((1, 0)), key((0, 1)));
    }

    #[test]
    fn packs_never_mix_with_sites_or_each_other() {
        let site = crate::landmarks::sites_near(crate::earth::spawn_tile().0 * 4, crate::earth::spawn_tile().1 * 4, 4).next().unwrap();
        assert_eq!(area_of_boss_pack(site.pack()), None);
        assert_eq!(area_of_boss_pack(spot_pack(77)), None);
        assert_eq!(area_of_boss_pack(123_456_789), None);
        assert!(crate::landmarks::site_of_pack(spot_pack(77)).is_none());
        assert!(crate::landmarks::site_of_pack(boss_pack((3, 4))).is_none());
        assert_ne!(spot_pack(1), spot_pack(2));
    }

    #[test]
    fn villages_and_the_sea_stay_clean() {
        for v in &VILLAGES {
            let (lo, hi) = village_areas(v);
            assert!(!can_corrupt(lo) && !can_corrupt(hi), "{}", v.name);
            assert_eq!(village_gap(v, lo), 0);
            assert!(neighbours(lo, 1).any(can_corrupt), "{} has nothing to purify nearby", v.name);
        }
        let sea = crate::earth::lonlat_to_tile(-30.0, 0.0);
        assert!(!can_corrupt(area_of(sea.0, sea.1)));
    }

    #[test]
    fn seeds_land_next_to_the_player_and_skip_taken_areas() {
        let c = VILLAGES[0].center_tile();
        let home = area_of(c.0, c.1);
        let first = seed_choice(home, |_| false, 5).unwrap();
        assert!(gap(first, home) <= NEAR_AREAS && can_corrupt(first));
        assert_ne!(seed_choice(home, |a| a == first, 5), Some(first));
        assert_eq!(seed_choice(home, |_| true, 5), None);
    }

    #[test]
    fn corruption_takes_a_hundred_minutes_to_fill_and_walls_slow_it() {
        let per_minute = 60 / STEP_SECS;
        assert_eq!(grown(0, per_minute, 0), 100);
        assert_eq!(grown(0, per_minute * 100, 0), FULL);
        assert_eq!(grown(FULL, 5, 0), FULL);
        assert_eq!(grown(0, per_minute, 50), 50);
        assert!(grown(0, 100, 200) > 0);
    }

    #[test]
    fn one_player_can_win_and_a_crowd_does_not_trivialise_it() {
        let alone = relief(Deed::Kill, 1, 0);
        assert_eq!(alone, 50);
        let crowd = relief(Deed::Kill, 9, 0);
        assert!(crowd < alone && crowd * 9 > alone);
        assert!(relief(Deed::Site, 1, 0) > relief(Deed::Spot, 1, 0));
        assert_eq!(relief(Deed::Elite, 1, 50), 300);
        assert!(relief(Deed::Kill, 1_000_000, 0) >= 1);
    }

    #[test]
    fn danger_and_rewards_rise_together_and_are_capped() {
        assert_eq!((elite_bonus_pct(0), reward_pct(0)), (0, 100));
        assert_eq!((elite_bonus_pct(FULL), reward_pct(FULL)), (MAX_ELITE_BONUS_PCT, 150));
        assert_eq!(reward_pct(FULL * 9), 150);
        assert!((0..FULL).step_by(500).all(|l| reward_pct(l) <= reward_pct(l + 500)));
    }

    #[test]
    fn the_blessing_only_counts_while_it_lasts() {
        assert_eq!(blessed(100, 50, 40), 115);
        assert_eq!(blessed(100, 50, 50), 100);
        assert_eq!(blessed(1, 50, 0), 2);
    }

    #[test]
    fn ranks_climb_with_purification_points() {
        assert_eq!([0, 99, 100, 499, 500, 1_000, 9_999].map(rank), [0, 0, 1, 1, 2, 3, 3]);
        assert_eq!(next_rank(20), Some((100, "Purificador")));
        assert_eq!(next_rank(1_000), None);
    }

    #[test]
    fn small_levels_still_show_as_one_percent() {
        assert_eq!([0, 1, 100, 5_050, FULL].map(percent), [0, 1, 1, 50, 100]);
        assert_ne!(mood(0), mood(10));
        assert_eq!(mood(FULL), "Coração da corrupção desperto");
    }
}
