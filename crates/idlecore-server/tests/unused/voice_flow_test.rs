use super::super::types::*;
use super::super::voice::*;
use spacetimedb::{ReducerContext, MockDb};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_fr1_first_player_creates_pending_channel() {
        let initial_players = vec!["PlayerA"];
        let hex_id = 100;
        let ctx = setup_test_context_with_initial_state(hex_id, initial_players);

        join_channel(&ctx, "PlayerA", hex_id);

        assert_channel_exists_for_hex(ctx, hex_id);
        assert_channel_is_inactive(ctx, hex_id);
    }

    #[test]
    fn test_fr1_second_player_activates_channel() {
        let initial_players = vec!["PlayerA"];
        let hex_id = 100;
        let ctx = setup_test_context_with_initial_state(hex_id, initial_players);

        join_channel(&ctx, "PlayerB", hex_id);

        assert_channel_exists_for_hex(ctx, hex_id);
        assert_channel_is_active(ctx, hex_id);
    }

    #[test]
    fn test_fr1_third_player_joins_active_channel() {
        let initial_players = vec!["PlayerA", "PlayerB"];
        let hex_id = 100;
        let ctx = setup_test_context_with_initial_state(hex_id, initial_players);

        join_channel(&ctx, "PlayerC", hex_id);

        assert_channel_exists_for_hex(ctx, hex_id);
        assert_channel_is_active(ctx, hex_id);
    }

    #[test]
    fn test_fr1_player_leaves_when_alone_channel_destroyed() {
        let initial_players = vec!["PlayerA"];
        let hex_id = 100;
        let ctx = setup_test_context_with_initial_state(hex_id, initial_players);

        leave_channel(&ctx, "PlayerA", hex_id);

        assert_channel_does_not_exist(ctx, hex_id);
    }
}
