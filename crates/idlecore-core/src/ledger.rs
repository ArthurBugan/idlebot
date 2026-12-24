pub const KEEP_SECS: u64 = 30 * 86_400;
pub const HOUR: u64 = 3_600;
pub const PRUNE_ROWS: usize = 2_000;
pub const GOLD: &str = "gold";
pub const XP: &str = "xp";
pub const PURITY: &str = "purity";
pub const GEAR: &str = "gear";

pub fn hour(now: u64) -> u64 {
    now - now % HOUR
}

pub fn key(player: &str, what: &str, why: &str, now: u64) -> String {
    format!("{player}|{}|{what}|{why}", now / HOUR)
}

pub fn too_old(at: u64, now: u64) -> bool {
    at + KEEP_SECS < now
}

pub fn oldest_kept(now: u64) -> u64 {
    now.saturating_sub(KEEP_SECS)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sum {
    pub gained: u64,
    pub lost: u64,
    pub times: u32,
}

impl Sum {
    pub fn add(self, change: i64) -> Sum {
        Sum {
            gained: self.gained.saturating_add(change.max(0) as u64),
            lost: self.lost.saturating_add(change.min(0).unsigned_abs()),
            times: self.times.saturating_add(1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_thing_in_the_same_hour_is_one_line() {
        assert_eq!(key("ana", GOLD, "sell", 7_200), key("ana", GOLD, "sell", 10_799));
        assert_ne!(key("ana", GOLD, "sell", 7_200), key("ana", GOLD, "sell", 10_800));
        assert_ne!(key("ana", GOLD, "sell", 7_200), key("bia", GOLD, "sell", 7_200));
        assert_ne!(key("ana", GOLD, "sell", 7_200), key("ana", GOLD, "shop", 7_200));
        assert_eq!(hour(10_799), 7_200);
    }

    #[test]
    fn gains_and_losses_are_kept_apart() {
        let s = Sum::default().add(50).add(-20).add(5);
        assert_eq!(s, Sum { gained: 55, lost: 20, times: 3 });
        assert_eq!(Sum::default().add(i64::MIN).lost, 1 << 63);
    }

    #[test]
    fn lines_live_for_thirty_days() {
        let now = 100 * 86_400;
        assert!(!too_old(now, now) && !too_old(now - KEEP_SECS, now));
        assert!(too_old(now - KEEP_SECS - 1, now));
        assert!(too_old(oldest_kept(now) - 1, now) && !too_old(oldest_kept(now), now));
        assert_eq!(oldest_kept(5), 0);
    }
}
