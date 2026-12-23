pub const COMBAT_TICK_MS: u64 = 250;

pub const DODGE_IFRAME_MS: u64 = 600;

pub const DODGE_CD_MS: u64 = 900;

#[inline]
pub fn due(now_ms: u64, target_ms: u64) -> bool {
    target_ms != 0 && now_ms >= target_ms
}

pub const WINDUP_MS: u64 = 900;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dodge_window_matches_the_client_burst() {
        assert_eq!(DODGE_IFRAME_MS, 600, "the client's 0.6 s step — server window mirrors it");
        assert_eq!(DODGE_CD_MS, 900, "dodge chained twice, never spammed");
        assert_eq!(COMBAT_TICK_MS, 250, "the fine clock");
    }

    #[test]
    fn due_is_truthy_only_when_armed() {
        assert!(!due(1_000, 0));
        assert!(!due(999, 1_000));
        assert!(due(1_000, 1_000));
        assert!(due(1_500, 1_000));
    }

}
