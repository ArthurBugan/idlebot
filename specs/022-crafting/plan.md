# Plan 022: Grass Regrowth, Craft Bench & Discovery Crafting

> Corrected on 2026-12-22 to match the code. [spec.md](spec.md) has the rules and numbers.

## Architecture

Server-authoritative. Placed and natural objects are `world_object` rows; items are `player_item` rows; crafted tools, weapons and armour are `gear` rows. Pure rules live in `idlecore-core`, and the server and client both use them.

### Core (`crates/idlecore-core/src`)
- `crafting.rs`: recipes, stations, yields, drops, level requirements.
- `blueprints.rs`: inspiration and scrolls.
- `gather.rs`: payment plan from bag and chests.
- `professions.rs`, `scenery.rs`, `world_deco.rs`, `fishing.rs`.

### Server (`crates/idlecore-server/src`)
- `objects/`: `gather_object`, `plant_grass`, `plant_tree`, `place_object_from_item`, natural spawn and respawn.
- `crafting.rs`: discovery, scrolls, station range, `chop_scenery`, `gather_deco`, campfire, `use_item`.
- `storage.rs`: `craft_many` and `pay`.
- Reducers in `reducers/gathering.rs` and `reducers/storage.rs`. The old `place_craft_bench` and `craft` reducers no longer exist; `place_station` and `craft_batch` replaced them.

### Client (`crates/idlecore-client/src`)
- `net/plugin/interact.rs`: what the T key does.
- `net/forge.rs`: the Receitas tab. It replaced `net/craft.rs` and the 2×2 grid.
- `inventory/interact.rs`: placing stations and picking up the workbench.

## Open work

Waiting for the answers in spec.md: decoration regrowth, station ownership and pickup, and tool rules.

## Testing

Unit tests sit next to the core rules and in `objects/tests.rs`; `crates/idlecore-core/tests/progression.rs` simulates bare hands to gold gear. The reducers themselves have no direct tests.
