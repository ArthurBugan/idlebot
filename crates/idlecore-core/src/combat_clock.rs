pub const COMBAT_TICK_MS: u64 = 250;

pub const DODGE_IFRAME_MS: u64 = 600;

pub const DODGE_CD_MS: u64 = 900;

pub fn weapon_commit_ms(anim: crate::player_combat::WeaponAnim) -> u64 {
    use crate::player_combat::WeaponAnim as W;
    match anim {
        W::Sword => 550,
        W::Bow => 700,
        W::Axe => 800,
        W::Sickle => 450,
        W::Pickaxe => 650,
        W::Hoe => 500,
        W::Shovel => 500,
        W::Fists => 260,
    }
}

#[inline]
pub fn due(now_ms: u64, target_ms: u64) -> bool {
    target_ms != 0 && now_ms >= target_ms
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeatPhase {
    Quiet,
    Wind,
    Strike,
}

pub const WINDUP_MS: u64 = 900;

#[inline]
pub fn beat_phase(now_ms: u64, strike_ms: u64) -> BeatPhase {
    if strike_ms == 0 {
        return BeatPhase::Quiet;
    }
    if now_ms >= strike_ms {
        return BeatPhase::Strike;
    }
    if strike_ms - now_ms <= WINDUP_MS {
        return BeatPhase::Wind;
    }
    BeatPhase::Quiet
}

#[inline]
pub fn arm_strike(now_ms: u64, period_ms: u64, mob_id: u64) -> u64 {
    let period = period_ms.max(COMBAT_TICK_MS);
    now_ms + period + (mob_id % 4) * COMBAT_TICK_MS
}

pub const BEAT_SPEEDUP: u64 = 2;
#[inline]
pub fn period_ms(strike_period_secs: u32) -> u64 {
    let ms = u64::from(strike_period_secs) * 1000 / BEAT_SPEEDUP;
    ms.max(COMBAT_TICK_MS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quanta_of_250ms_is_the_floor() {
        assert_eq!(period_ms(4), 2000, "4 s slime period doubles speed to 2 s");
        assert_eq!(period_ms(1), 500, "1 s floor beat = 500 ms fine");
        assert_eq!(period_ms(0), COMBAT_TICK_MS, "floor at one tick");
    }

    #[test]
    fn beat_phase_reads_wind_then_strike() {
        let strike = 10_000u64;
        assert_eq!(beat_phase(9_000, strike), BeatPhase::Quiet, "2 beats out: quiet");
        assert_eq!(beat_phase(9_100, strike), BeatPhase::Wind, "exactly 900 in: wind");
        assert_eq!(beat_phase(9_999, strike), BeatPhase::Wind);
        assert_eq!(beat_phase(10_000, strike), BeatPhase::Strike, "the beat");
        assert_eq!(beat_phase(11_000, strike), BeatPhase::Strike, "stale stays strike");
        assert_eq!(beat_phase(5_000, 0), BeatPhase::Quiet, "unarmed quiet");
    }

    #[test]
    fn arm_staggers_the_pack() {
        let now = 10_000u64;
        let period = 2_000u64;
        for id in 0..8u64 {
            let b = arm_strike(now, period, id);
            assert!(b >= now + period, "never before the period");
            assert!(
                b <= now + period + 3 * COMBAT_TICK_MS,
                "never past 3 stagger slots"
            );
            assert_eq!((b - now) % COMBAT_TICK_MS, 0, "tick-aligned");
        }
        let four: Vec<u64> = (0..4).map(|id| arm_strike(now, period, id)).collect();
        assert!(four.iter().any(|b| *b != four[0]), "ids 0..3 are staggered");
    }

    #[test]
    fn dodge_window_matches_the_client_burst() {
        assert_eq!(DODGE_IFRAME_MS, 600, "the client's 0.6 s step — server window mirrors it");
        assert_eq!(DODGE_CD_MS, 900, "dodge chained twice, never spammed");
        assert_eq!(COMBAT_TICK_MS, 250, "the fine clock");
    }

    #[test]
    fn weapon_commitment_is_real_but_tiny() {
        assert_eq!(weapon_commit_ms(crate::player_combat::WeaponAnim::Fists), 260);
        assert_eq!(weapon_commit_ms(crate::player_combat::WeaponAnim::Sword), 550);
        assert_eq!(weapon_commit_ms(crate::player_combat::WeaponAnim::Axe), 800);
        for anim in [
            crate::player_combat::WeaponAnim::Sword,
            crate::player_combat::WeaponAnim::Bow,
            crate::player_combat::WeaponAnim::Axe,
            crate::player_combat::WeaponAnim::Sickle,
            crate::player_combat::WeaponAnim::Pickaxe,
            crate::player_combat::WeaponAnim::Hoe,
            crate::player_combat::WeaponAnim::Shovel,
            crate::player_combat::WeaponAnim::Fists,
        ] {
            assert!(weapon_commit_ms(anim) >= 200, "commitment always real");
            assert!(weapon_commit_ms(anim) <= 800, "never a stun");
        }
    }

    #[test]
    fn due_is_truthy_only_when_armed() {
        assert!(!due(1_000, 0));
        assert!(!due(999, 1_000));
        assert!(due(1_000, 1_000));
        assert!(due(1_500, 1_000));
    }

    #[test]
    fn fine_beat_sim_30_traces_reproduce_the_fine_fsm() {
        for trace in 0..30u64 {
            let mob_id = trace * 11 + 5;
            let period_secs = 1 + (trace % 4) as u32;
            let period = period_ms(period_secs);
            let mut now: u64 = 50_000;
            let mut next = arm_strike(now, period, mob_id);
            let mut winds = 0u32;
            let mut strikes = 0u32;
            for _step in 0..30 {
                now += COMBAT_TICK_MS;
                match beat_phase(now, next) {
                    BeatPhase::Wind => {
                        winds += 1;
                        assert!(next > now, "wind is pre-beat");
                        assert!(
                            next - now <= WINDUP_MS,
                            "wind only airs within the telegraph window"
                        );
                    }
                    BeatPhase::Strike => {
                        strikes += 1;
                        assert_eq!(now, next, "strike lands exactly on the beat");
                        assert!(winds >= 1, " every strike had a wind");
                        next = arm_strike(now, period, mob_id);
                        winds = 0;
                    }
                    BeatPhase::Quiet => {}
                }
                assert_eq!(now % COMBAT_TICK_MS, 0);
            }
            assert!(strikes > 0, "trace {trace} progressed to a strike");
        }
    }
}
