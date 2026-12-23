# Plan 008: Teleport Mechanic

> Corrected on 2026-12-22 to match [spec.md](spec.md), which holds the rules and the open questions.

## Architecture (as built)

- Fast travel goes from shrine to shrine, through the reducer `travel_to_shrine`.
- Price by distance, capped by level; no cooldown; the server decides everything.
- Destination chosen on the world map, opened with T at a shrine.
- The first design (any hex, 60 s cooldown) remains only as the leftover reducer `teleport_player`, with no working entry in the Bevy client.

## Files

- Core: `crates/idlecore-core/src/shrines.rs` (used); `crates/idlecore-core/src/teleport.rs` (old rules, only the base cost constant is used)
- Server: `crates/idlecore-server/src/shrines.rs`, `src/sites.rs`, `src/reducers/shrines.rs`; leftover `src/teleport.rs`, `src/reducers/economy.rs`
- Client: `crates/idlecore-client/src/places/`; leftover `src/net/hud.rs`

## Testing

- Unit tests exist for price, distance, refusals, landings, map marks and the client jump.
- No unit test covers the server function `travel` itself.

## Dependencies

- 009 (map), 010 (gold), 002 (world), 037 (combat state)
