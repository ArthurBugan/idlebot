pub const MAX_MEMBERS: usize = 4;
pub const SHARE_RADIUS: f64 = 40.0;
pub const BONUS_PCT_PER_EXTRA: u64 = 15;
pub const INVITE_REACH: f64 = 6.0;
pub const INVITE_TTL_SECS: u64 = 60;
pub const REVIVE_REACH: f64 = 2.6;
pub const REVIVE_HP_PCT: u32 = 35;
pub const DOWNED_SECS: u64 = 25;

pub fn share_xp(xp: u64, members: usize) -> u64 {
    if members <= 1 {
        return xp;
    }
    let pool = xp * (100 + BONUS_PCT_PER_EXTRA * (members as u64 - 1)) / 100;
    pool.div_ceil(members as u64)
}

pub fn revive_hp(max_hp: u32) -> u32 {
    (max_hp * REVIVE_HP_PCT / 100).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sharing_gives_group_a_bonus_pool() {
        assert_eq!(share_xp(100, 1), 100);
        assert_eq!(share_xp(100, 2), 58);
        assert_eq!(share_xp(100, 4), 37);
        assert!(share_xp(100, 4) * 4 > 100);
    }

    #[test]
    fn revive_restores_a_slice_of_health() {
        assert_eq!(revive_hp(200), 70);
        assert_eq!(revive_hp(1), 1);
    }
}
