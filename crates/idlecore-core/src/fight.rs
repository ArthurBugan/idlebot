use crate::action_combat::{Swing, DODGE_CD_MS};

pub const PERFECT_MS: u64 = 250;
pub const EMPOWER_MS: u64 = 3_000;
pub const EMPOWER_MULT: f32 = 1.5;

pub const POISE_FULL: u32 = 100;
pub const POISE_FADE_MS: u64 = 6_000;
pub const ELITE_STUN_MS: u64 = 1_600;
pub const BOSS_STUN_MS: u64 = 2_500;

pub const SHOVE: f64 = 3.5;
pub const SHOVE_SECS: f64 = 0.14;

pub const PVP_LEVEL: u32 = 40;
pub const PVP_DMG_MULT: f32 = 0.5;

pub fn dodged_in_time(dodge_cd_until_ms: u64, now_ms: u64) -> bool {
    dodge_cd_until_ms >= DODGE_CD_MS && now_ms < dodge_cd_until_ms && now_ms.saturating_sub(dodge_cd_until_ms - DODGE_CD_MS) <= PERFECT_MS
}

pub fn empowered_until(dodge_cd_until_ms: u64) -> u64 {
    dodge_cd_until_ms.saturating_sub(DODGE_CD_MS) + EMPOWER_MS
}

pub fn empower(sw: Swing, until_ms: u64, now_ms: u64) -> (Swing, f32) {
    if until_ms > now_ms {
        (Swing { staggers: true, ..sw }, EMPOWER_MULT)
    } else {
        (sw, 1.0)
    }
}

pub fn poise_hit(sw: &Swing, heavy: bool, boss_foes: Option<usize>, outclassed: bool) -> u32 {
    let blow = 6.0 * sw.dmg_mult.clamp(0.5, 3.0) * if sw.staggers { 1.6 } else { 1.0 } * if heavy { 1.5 } else { 1.0 };
    let toughness = match boss_foes {
        Some(n) => 0.4 / (1.0 + 0.5 * n.saturating_sub(1) as f32),
        None => 1.3,
    };
    (blow * toughness * if outclassed { 0.5 } else { 1.0 }).round().max(1.0) as u32
}

pub fn poise_now(poise: u32, hit_ms: u64, now_ms: u64) -> u32 {
    if now_ms.saturating_sub(hit_ms) > POISE_FADE_MS { 0 } else { poise }
}

pub fn poise_after(poise: u32, hit_ms: u64, now_ms: u64, add: u32) -> Option<u32> {
    let next = poise_now(poise, hit_ms, now_ms) + add;
    (next < POISE_FULL).then_some(next)
}

pub fn shove_detail(from: (f64, f64), at: (f64, f64), who: &str) -> String {
    let (x, y) = crate::action_combat::unit(from, at);
    format!("{x:.3}|{y:.3}|@{who}")
}

pub fn parse_shove(detail: &str) -> Option<(f32, f32)> {
    let (x, y) = crate::combat_event::detail_body(detail).split_once('|')?;
    let v = (x.parse::<f32>().ok()?, y.parse::<f32>().ok()?);
    (v.0.is_finite() && v.1.is_finite()).then_some(v)
}

pub fn pvp_at(x: f64, y: f64) -> bool {
    let (q, r) = crate::grid::global_to_tile(x, y);
    !crate::villages::safe(x, y) && !crate::depths::inside(x, y) && crate::earth::is_land_tile(q, r) && crate::zones::zone_level(q, r) >= PVP_LEVEL
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action_combat::weapon_swing;
    use crate::player_combat::WeaponAnim;

    #[test]
    fn only_a_last_moment_dodge_is_perfect() {
        let start = 10_000;
        let cd = start + DODGE_CD_MS;
        assert!(dodged_in_time(cd, start) && dodged_in_time(cd, start + PERFECT_MS) && dodged_in_time(cd, start - 20));
        assert!(!dodged_in_time(cd, start + PERFECT_MS + 1) && !dodged_in_time(0, 100) && !dodged_in_time(cd, cd));
        assert_eq!(empowered_until(cd), start + EMPOWER_MS);
    }

    #[test]
    fn the_reward_strengthens_one_short_window() {
        let sw = weapon_swing(WeaponAnim::Sword, 0);
        let (strong, mult) = empower(sw, 5_000, 4_999);
        assert!(strong.staggers && mult == EMPOWER_MULT);
        assert_eq!(empower(sw, 5_000, 5_000), (sw, 1.0));
    }

    fn combos_to_break(anim: WeaponAnim, heavy: bool, boss: Option<usize>) -> u32 {
        let (mut poise, mut hits) = (0, 0u32);
        loop {
            let sw = weapon_swing(anim, (hits % 3) as u8);
            hits += 1;
            match poise_after(poise, 1_000, 1_000, poise_hit(&sw, heavy, boss, false)) {
                Some(p) => poise = p,
                None => return hits.div_ceil(3),
            }
        }
    }

    #[test]
    fn steady_blows_break_elites_soon_and_bosses_later() {
        let elite = combos_to_break(WeaponAnim::Sword, false, None);
        let boss = combos_to_break(WeaponAnim::Sword, false, Some(1));
        assert!((2..=4).contains(&elite), "{elite}");
        assert!((7..=11).contains(&boss), "{boss}");
        assert!(combos_to_break(WeaponAnim::Axe, true, Some(1)) < boss);
        assert!(combos_to_break(WeaponAnim::Sword, false, Some(4)) > boss);
        let sw = weapon_swing(WeaponAnim::Sword, 0);
        assert!(poise_hit(&sw, false, None, true) < poise_hit(&sw, false, None, false));
    }

    #[test]
    fn poise_comes_back_when_the_foe_is_left_alone() {
        assert_eq!(poise_now(60, 1_000, 1_000 + POISE_FADE_MS), 60);
        assert_eq!(poise_now(60, 1_000, 1_001 + POISE_FADE_MS), 0);
        assert_eq!(poise_after(95, 0, 1_000, 5), None);
        assert_eq!(poise_after(95, 0, 60_000, 5), Some(5));
    }

    #[test]
    fn a_shove_points_away_from_the_blow() {
        let d = shove_detail((10.0, 0.0), (4.0, 0.0), "ana");
        assert_eq!(parse_shove(&d), Some((-1.0, 0.0)));
        assert_eq!(crate::combat_event::detail_actor(&d), Some("ana"));
        assert_eq!(parse_shove("x|y"), None);
        assert_eq!(parse_shove("NaN|1"), None);
    }

    #[test]
    fn players_only_fight_in_the_hardest_lands() {
        for v in &crate::villages::VILLAGES {
            let (x, y) = v.center();
            assert!(!pvp_at(x, y), "{}", v.name);
        }
        let (mut wild, mut calm) = (0, 0);
        for lon in (-170..170).step_by(5) {
            for lat in (-70..75).step_by(5) {
                let (q, r) = crate::earth::lonlat_to_tile(lon as f64, lat as f64);
                let (x, y) = crate::grid::tile_center_global(q, r);
                if pvp_at(x, y) {
                    wild += 1;
                    assert!(crate::zones::zone_level(q, r) >= PVP_LEVEL && crate::earth::is_land_tile(q, r));
                } else {
                    calm += 1;
                }
            }
        }
        assert!(wild > 20 && calm > wild, "{wild} {calm}");
    }
}
