pub const COMBAT_TICK_MS: u64 = 250;

#[inline]
pub fn due(now_ms: u64, target_ms: u64) -> bool {
    target_ms != 0 && now_ms >= target_ms
}

pub const WINDUP_MS: u64 = 900;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dodge_window_fits_the_server_clock() {
        use crate::action_combat::{DODGE_CD_MS, DODGE_IFRAME_MS};
        assert!(DODGE_IFRAME_MS > COMBAT_TICK_MS, "a dodge always covers one whole server tick");
        assert!(DODGE_CD_MS - DODGE_IFRAME_MS >= COMBAT_TICK_MS, "there is always a tick when a dodger can be hit");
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
