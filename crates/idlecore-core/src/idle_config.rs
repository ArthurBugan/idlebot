use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct IdleGains {
    pub xp: u64,
    pub gold: u64,
}

impl IdleGains {
    pub fn new(xp: u64, gold: u64) -> Self {
        Self { xp, gold }
    }
}

pub fn gains_for_time(elapsed: Duration) -> IdleGains {
    let seconds = elapsed.as_secs();

    if seconds <= 60 {
        return IdleGains { xp: 0, gold: 0 };
    }

    if seconds < 3600 {
        IdleGains { xp: 10, gold: 5 }
    } else if seconds < 21600 {
        IdleGains { xp: 60, gold: 30 }
    } else if seconds < 43200 {
        IdleGains { xp: 100, gold: 50 }
    } else {
        IdleGains { xp: 150, gold: 75 }
    }
}

pub fn accrued_since(last_seen: u64, last_calculated_at: u64, now: u64) -> IdleGains {
    let total = gains_for_time(Duration::from_secs(now.saturating_sub(last_seen)));
    let paid = gains_for_time(Duration::from_secs(last_calculated_at.min(now).saturating_sub(last_seen)));
    IdleGains { xp: total.xp.saturating_sub(paid.xp), gold: total.gold.saturating_sub(paid.gold) }
}

pub const MAX_IDLE_SECONDS: u64 = 86400;

pub const MIN_IDLE_SECONDS: u64 = 60;

pub fn idle_hours(elapsed: Duration) -> f64 {
    elapsed.as_secs_f64() / 3600.0
}

pub fn is_idle_eligible(elapsed: Duration) -> bool {
    elapsed.as_secs() > 60
}

pub fn validate_idle_duration(elapsed: Duration) -> Result<Duration, String> {
    if elapsed.is_zero() {
        return Err("elapsed time is zero -- player was just logged in".to_string());
    }
    if elapsed.as_secs() > MAX_IDLE_SECONDS {
        return Err(format!(
            "elapsed time ({}) exceeds maximum cap of {} seconds (24h)",
            elapsed.as_secs(),
            MAX_IDLE_SECONDS
        ));
    }
    if elapsed.as_secs() < MIN_IDLE_SECONDS {
        return Ok(elapsed);
    }
    Ok(elapsed)
}

pub fn format_offline_duration(seconds: u64) -> String {
    if seconds == 0 {
        return "0 min".to_string();
    }
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else {
        format!("{}m", minutes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gains(secs: u64) -> IdleGains {
        gains_for_time(Duration::from_secs(secs))
    }

    fn away(last_seen: u64, first_tick: u64, secs: u64) -> (u64, u64) {
        let (mut xp, mut gold, mut calculated) = (0, 0, last_seen.saturating_sub(40));
        let mut now = last_seen + first_tick;
        while now <= last_seen + secs {
            let g = accrued_since(last_seen, calculated, now);
            xp += g.xp;
            gold += g.gold;
            calculated = now;
            now += 300;
        }
        (xp, gold)
    }

    #[test]
    fn one_absence_pays_the_table_once() {
        for first_tick in [1, 61, 299] {
            assert_eq!(away(1_000_000, first_tick, 3_000), (10, 5));
            assert_eq!(away(1_000_000, first_tick, 5 * 3600), (60, 30));
            assert_eq!(away(1_000_000, first_tick, 24 * 3600), (150, 75));
            assert_eq!(away(1_000_000, first_tick, 30 * 24 * 3600), (150, 75));
        }
    }

    #[test]
    fn a_new_absence_starts_from_zero() {
        let g = accrued_since(1_000_000, 900_000, 1_000_000 + 7200);
        assert_eq!((g.xp, g.gold), (60, 30));
        let g = accrued_since(1_000_000, 1_000_000 + 7200, 1_000_000 + 7500);
        assert_eq!((g.xp, g.gold), (0, 0));
    }

    #[test]
    fn a_clock_going_back_pays_nothing() {
        let g = accrued_since(1_000_000, 1_100_000, 999_000);
        assert_eq!((g.xp, g.gold), (0, 0));
    }

    #[test]
    fn nothing_before_one_minute() {
        let g = gains(60);
        assert_eq!((g.xp, g.gold), (0, 0));
        let g = gains(0);
        assert_eq!((g.xp, g.gold), (0, 0));
    }

    #[test]
    fn bracket_one_hour() {
        let g = gains(61);
        assert_eq!((g.xp, g.gold), (10, 5));
    }

    #[test]
    fn bracket_six_hours() {
        let g = gains(3600);
        assert_eq!((g.xp, g.gold), (60, 30));
        let g = gains(21_599);
        assert_eq!((g.xp, g.gold), (60, 30));
    }

    #[test]
    fn bracket_twelve_hours() {
        let g = gains(21_600);
        assert_eq!((g.xp, g.gold), (100, 50));
        let g = gains(43_199);
        assert_eq!((g.xp, g.gold), (100, 50));
    }

    #[test]
    fn bracket_twenty_four_hours() {
        let g = gains(43_200);
        assert_eq!((g.xp, g.gold), (150, 75));
    }

    #[test]
    fn capped_after_24h() {
        let at_cap = gains(MAX_IDLE_SECONDS);
        let beyond = gains(MAX_IDLE_SECONDS + 10 * 24 * 3600);
        assert_eq!((at_cap.xp, at_cap.gold), (150, 75));
        assert_eq!((beyond.xp, beyond.gold), (at_cap.xp, at_cap.gold));
    }
}
