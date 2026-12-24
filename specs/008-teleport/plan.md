# Plan 008: Teleport Mechanic

> Corrected on 2026-12-24 to match [spec.md](spec.md), which holds the rules and the open questions.

## Architecture (as built)

- Fast travel goes from shrine to shrine, through the reducer `travel_to_shrine`.
- Price by distance, capped by level; no cooldown; the server decides everything.
- Destination chosen on the world map, opened with T at a shrine.
- Villages open per player on the first arrival; the Fisher's boat gives the first way across.
- The return scroll goes to the last village visited.
- The first design (any hex) was removed; `place_for_test` replaces it for test programs only.

## Files

- Server: `crates/idlecore-server/src/shrines.rs`, `src/sites.rs`, `src/reducers/shrines.rs`; tests only `src/teleport.rs`
- Client: `crates/idlecore-client/src/places/`

## Testing

- Unit tests exist for price, distance, refusals, landings, map marks and the client jump.
- No unit test covers the server functions `travel`, `sail` and `read_return` themselves; their rules are tested in core.

## Dependencies

- 009 (map), 010 (gold), 002 (world), 037 (combat state)
