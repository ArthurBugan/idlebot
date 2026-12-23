# Plan 018: Multiplayer Architecture

> **Implementation Plan**, corrected against the code on 2026-12-22. Behaviour and values are in [spec.md](spec.md).

## Architecture

### Connection flow
1. Client connects with the saved SpacetimeDB token, or anonymously.
2. Client subscribes to the global tables, then calls `login` with the character name.
3. After login it subscribes to its own row, its party and the area around it.

### State sync
- `move_player` at most every 0.1 s while moving; the server limits distance.
- The local character moves immediately and is repositioned only after large jumps.
- There is no tile occupancy or conflict resolution.

### Disconnect / reconnect
- Disconnect marks the player offline at once; the row is kept.
- A new login restores the position.
- Not built: grace period, reconnecting state, automatic reconnection.

## Files

### Server (`crates/idlecore-server/src`)
- `lib.rs`, `player.rs`: connection and presence
- `movement.rs`, `reducers/session.rs`: movement and heartbeat
- `party.rs`, `reducers/social.rs`: parties
- `voice.rs`: voice room records (not used by the client)

### Client (`crates/idlecore-client/src`)
- `net/plugin/`: connection, movement sync, other players
- `net/region.rs`: subscriptions
- `net/login.rs`, `party_hud.rs`, `ping.rs`

## Dependencies
- 014 (accounts), 013 (wallet), 005 (voice), 009 (minimap), 021 (protocol)

## Testing
- Unit tests exist for movement limits, send timing, subscriptions, login and party sharing.
- `src/bin/e2e.rs` and `src/bin/stress/` need a running server.
- Missing: reconnect tests and a recorded 100-player run.
