# Plan 020: Eco Points & Hex Rating System

> **Implementation Plan** — corrected against the code on 2026-12-22. [spec.md](spec.md) is the reference for behaviour and values.

## Architecture (as built)

- EP is a column on `player`; the eco rating is a column on `hex_tile`. There are no `EcoPoints` or `HexEcoRating` types.
- The server awards EP in the hex-level clean, plant-tree and harvest-tree actions. The Bevy client's normal actions do not reach them on a new world.
- An hourly job (`eco_maintenance_tick`) lowers ratings and can re-pollute hexes that were cleaned before.
- EP is never spent. It sets the player's own aura, a rank in the debug panel, and a 500 EP condition on the Basic Hat.
- No gameplay advantage.

## Files

- Core: `crates/idlecore-core/src/earth.rs` (initial rating per terrain)
- Server: `crates/idlecore-server/src/` — `interactions.rs`, `economy.rs`, `eco.rs`, `scheduler.rs`, `cosmetics.rs`, `types/mod.rs`
- Client: `crates/idlecore-client/src/` — `net/hud.rs`, `plugins/player.rs`, `world_floor/plants.rs`

## Not built

- EP from the actions players use today
- A source of pollution in a new world
- Decay of 1 per day (today it is faster)
- Ground tint by rating, and a shop screen for the hat

## Dependencies

- 004-interactions, 007-cosmetics, 010-economy, 015-scheduler-security, 019-database-schema

## Testing

- Existing: `eco_aura_gates_by_rank` in `world_floor/plants.rs`
- Missing: EP awards, rating cap and floor, decay, re-pollution, hat condition

## Next step

Blocked until the owner answers the questions in spec.md.
