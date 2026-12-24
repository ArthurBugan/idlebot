# Tasks 008: Teleport Mechanic

> Corrected on 2026-12-24 against the code. See [spec.md](spec.md).

## Shrine travel (current design)
- [x] Shrine rules in core: `crates/idlecore-core/src/shrines.rs`
- [x] Server travel and per-player unlock: `crates/idlecore-server/src/shrines.rs`, `sites.rs`
- [x] Map choice, price card and travel button: `crates/idlecore-client/src/places/`
- [x] Glow and sound at departure and arrival (`travel_glow`, `places/voyage.rs`)
- [x] Villages open on the first arrival (`village_log`)
- [x] Crossing with the Fisher and its journal step (`crates/idlecore-core/src/crossing.rs`)
- [x] Return scroll

## Original hex teleport
- [x] Removed from core, server and client; `place_for_test` serves the test programs
