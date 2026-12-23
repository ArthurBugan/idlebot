# Plan 014: Player Identity Management

> **Status:** Partially implemented. Reviewed against code on 2026-12-22. Current behaviour and open questions are in [spec.md](spec.md).

## Architecture today
- Account key: the typed adventurer name, lower case, in `player.address` (primary key). No wallet address and no UUID.
- Indexes: `identity` and `status`. There is none on `display_name`.
- Profile fields: display name (up to 20 letters and digits), avatar (free text on the server; five characters in the Bevy client), bio (up to 200 characters, no screen).
- Action counters are kept on the player row and are not shown. None normally rises in play: farming plots are not counted and new worlds have no polluted tiles.

## Files
- `crates/idlecore-server/src/types/player_tables.rs`: `Player` table
- `crates/idlecore-server/src/player.rs`: account rules and `update_profile`
- `crates/idlecore-server/src/lib.rs`, `reducers/session.rs`: reducers
- `crates/idlecore-client/src/net/login.rs`, `net/plugin/`, `net/hud.rs`, `skins/`: login, session, debug panel, characters
- `crates/idlecore-core/src/player_identity.rs`: prototype, not wired

## Not built
- Normal screen for name, avatar and statistics
- Correct play time, and planting and harvesting counted on farming plots
- Player search

## Dependencies
- 013-wallet-auth holds the open decision on how players log in; the game does not depend on it today

## Testing
- Existing: unit tests of login rules in `player.rs` and of the offline rule in `movement.rs`; avatar persistence in the `e2e` binary
- Missing: `update_profile` validation, rapid-login block, play time, counters
