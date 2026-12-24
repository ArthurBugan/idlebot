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

pub const SETTLE_AFTER_SECS: u64 = 300;
pub const NOTICE_AFTER_SECS: u64 = 600;
pub const NOTICE_MIN_XP: u64 = 60;

pub fn settles_at_login(away_secs: u64) -> bool {
    away_secs >= SETTLE_AFTER_SECS
}

pub fn worth_showing(xp: u64, gold: u64, away_secs: u64) -> bool {
    (xp > 0 || gold > 0) && (away_secs >= NOTICE_AFTER_SECS || xp >= NOTICE_MIN_XP)
}

const CUTS: [(u64, u32); 3] = [(30, 50), (15, 25), (7, 10)];

pub fn saving_cut_pct(secs_without_spending: u64) -> u32 {
    let days = secs_without_spending / 86_400;
    CUTS.iter().find(|c| days > c.0).map_or(0, |c| c.1)
}

pub fn after_cut(amount: u64, pct: u32) -> u64 {
    amount * u64::from(100 - pct.min(100)) / 100
}

pub fn cut_reason(pct: u32) -> Option<String> {
    let days = CUTS.iter().find(|c| c.1 == pct)?.0;
    Some(format!("Você ficou mais de {days} dias sem gastar ouro, por isso o ganho veio {pct}% menor. Gaste ouro em qualquer compra para voltar ao valor cheio."))
}

pub fn away_text(secs: u64) -> String {
    let (days, hours, minutes) = (secs / 86_400, secs % 86_400 / 3_600, secs % 3_600 / 60);
    let day = if days == 1 { "dia" } else { "dias" };
    match (days, hours, minutes) {
        (0, 0, m) => format!("{} min", m.max(1)),
        (0, h, 0) => format!("{h} h"),
        (0, h, m) => format!("{h} h {m} min"),
        (d, 0, _) => format!("{d} {day}"),
        (d, h, _) => format!("{d} {day} e {h} h"),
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

    #[test]
    fn saving_gold_for_long_cuts_the_gain_and_says_why() {
        let day = 86_400;
        let cuts = [(0, 0), (7, 0), (8, 10), (15, 10), (16, 25), (30, 25), (31, 50), (400, 50)];
        for (days, pct) in cuts {
            assert_eq!(saving_cut_pct(days * day), pct, "{days}");
            assert_eq!(cut_reason(pct).is_some(), pct > 0);
        }
        assert_eq!((after_cut(10, 10), after_cut(5, 10), after_cut(150, 25), after_cut(75, 50), after_cut(75, 0)), (9, 4, 112, 37, 75));
        let why = cut_reason(25).unwrap();
        assert!(why.contains("15 dias") && why.contains("25%"));
    }

    #[test]
    fn the_window_only_opens_for_something_worth_collecting() {
        assert!(!worth_showing(0, 0, 90_000));
        assert!(!worth_showing(10, 5, 400));
        assert!(worth_showing(10, 5, 1_200) && worth_showing(60, 30, 0) && worth_showing(0, 9, 7_000));
        assert!(!settles_at_login(299) && settles_at_login(300));
    }

    #[test]
    fn time_away_reads_naturally() {
        let texts = [(20, "1 min"), (2_520, "42 min"), (7_200, "2 h"), (19_500, "5 h 25 min"), (86_400, "1 dia"), (270_000, "3 dias e 3 h")];
        for (secs, text) in texts {
            assert_eq!(away_text(secs), text);
        }
    }
}
