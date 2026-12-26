pub const COMBAT_TICK_MS: u64 = 250;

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
}
