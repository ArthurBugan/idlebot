# Tasks 002: Hex Grid Generation and Rendering

> **Superseded.** Ticks show what exists today, after the change to a square grid over the Earth. See [spec.md](spec.md).

## Phase 1: Coordinates
- [x] **T1.1** Coordinate type: `TileCoord` in core `src/grid.rs` (was `HexCoord`)
- [x] **T1.2** `to_pixel()`: tile centre in world units
- [x] **T1.3** `to_id()` / `from_id()`: `u64` id
- [x] **T1.4** `neighbors()`: 8 tiles (was 6)
- [x] **T1.5** Unit tests for conversions in `grid.rs` and `slots.rs`

## Phase 2: Generation
- [ ] **T2.1** `HexGrid` struct: removed; `ChunkManager` in `world_gen/chunks.rs` takes its role
- [ ] **T2.2** `generate_hex_grid(seed, radius)`: replaced by `earth::biome_at_tile`; `EarthWorld::generate()` remains unused by the game
- [ ] **T2.3** Terrain by probability: replaced by the Earth raster
- [ ] **T2.4** Hex count test for radius 100: removed, does not apply
- [x] **T2.5** Terrain tests: known places in `earth.rs`
- [x] **T2.6** Determinism test: `test_generate_cell_deterministic`

## Phase 3: Server
- [x] **T3.1** `HexTile` table in server `src/types/world_tables.rs`
- [x] **T3.2** Tiles created on demand in server `src/world.rs` (no full grid at start)
- [x] **T3.3** Queries through table subscriptions, by region (client `src/net/region.rs`)

## Phase 4: Client
- [ ] **T4.1** Hex mesh generator: removed; floor sprites in client `src/world_floor/floor.rs`
- [x] **T4.2** System that draws the floor: `update_world_floor`
- [x] **T4.3** Terrain look: palettes in client `src/ground_art.rs`
- [ ] **T4.4** Visual check: not repeated in the 2026-12-22 review
- [x] **T4.5** Position to tile: `world_pos_to_tile`

## Phase 5: Testing and polish
- [ ] **T5.1** Radius-64 performance test: removed with the hex grid
- [ ] **T5.2** Visual test: not repeated in the 2026-12-22 review
- [ ] **T5.3** Radius-0 test: removed with the hex grid
- [ ] **T5.4** Radius-64 count and id tests: removed; ids are covered by `to_id_roundtrip_all_quadrants`
