pub const VERSION: u32 = 1;
pub const OLDEST_CLIENT: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    pub version: u32,
    pub oldest_client: u32,
}

pub const OFFER: Offer = Offer { version: VERSION, oldest_client: OLDEST_CLIENT };

pub fn outdated(mine: u32, server: Option<Offer>) -> bool {
    server.is_some_and(|s| mine < s.oldest_client)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_client_the_server_gave_up_on_must_update() {
        let s = |version, oldest_client| Some(Offer { version, oldest_client });
        assert!(outdated(3, s(5, 4)));
        assert!(!outdated(4, s(5, 4)) && !outdated(5, s(5, 4)));
        assert!(!outdated(6, s(5, 4)), "a newer client is never locked out");
    }

    #[test]
    fn an_older_server_without_the_version_locks_nobody_out() {
        assert!(!outdated(1, None) && !outdated(0, None));
    }

    #[test]
    fn this_build_can_talk_to_itself() {
        assert!(OLDEST_CLIENT <= VERSION && !outdated(VERSION, Some(OFFER)));
    }
}
