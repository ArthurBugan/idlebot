# Plan 004: Basic Interactions (Plant, Harvest, Clean)

> Reviewed against code on 2026-12-22. Rules, numbers and open questions are in [spec.md](spec.md); this file only records how the work is laid out.

## Architecture

- The client finds the target slot and calls a reducer; the server validates, applies and stores the result.
- Plots are stored as JSON in `HexTile.plots`, keyed by `slot_x:slot_y`. The older whole-tile plant is in `HexTile.plant`.
- Ripeness is computed from timestamps. No job advances growth.

## Files

### Core (`crates/idlecore-core`)
- `src/farming.rs`: crops, wild seeds, yield (used by server and client)
- `src/plant.rs` and the plant, harvest and clean functions of `src/actions.rs`: first version, not used by the game

### Server (`crates/idlecore-server`)
- `src/interactions.rs`: till, plant, water, harvest, clean
- `src/reducers/farming.rs`, `src/reducers/gathering.rs`: reducers (the planned single `interact_hex` was never built)
- `src/objects/planting.rs`: trees and grass
- `src/eco.rs`: re-pollution

### Client (`crates/idlecore-client`)
- `src/net/plugin/interact.rs`: T key and touch action
- `src/world_floor/action_box.rs`, `src/world_floor/plants.rs`: target slot and visuals

## Testing

- Existing: range, cooldown and maturity (`interactions.rs`, `types/tests.rs`), crop data (`farming.rs`), sounds (`audio/mod.rs`)
- Missing: server tests for the plot cycle and for cleaning, and a client test for tilling with a crafted hoe

## Dependencies

- 002 (world tiles), 003 (player position), 022 (seeds and tools)
