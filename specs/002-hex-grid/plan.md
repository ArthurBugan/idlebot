# Plan 002: Hex Grid Generation and Rendering

> **Superseded.** The hexagon plan was replaced by a square grid over a real Earth map. [spec.md](spec.md) describes the present; this file only maps the planned pieces to what exists.

## Architecture today
- Square tiles (`TileCoord`), 16 slots per tile, 32 x 32 tile chunks
- Terrain read from an embedded Earth raster plus fixed noise; no seed, no probability table
- Server creates `hex_tile` rows on demand around players; client computes terrain itself and draws 2D sprites

## Planned files and where they ended up
| Planned | Today |
|---|---|
| core `src/hex.rs` | `src/grid.rs`, `src/slots.rs` |
| core `src/grid.rs` (`HexGrid`) | `src/earth.rs`, `src/world_gen.rs`, `src/world_gen/chunks.rs` |
| core `src/hex_tile.rs` | exists, not wired; the table is `HexTile` in server `src/types/world_tables.rs` |
| server `src/world.rs` | exists: on-demand tile creation |
| client `src/world/map_generator.rs` | `src/plugins/world.rs`, `load_nearby_chunks` in `src/minimap.rs` |
| client `src/world/hex_renderer.rs` | `src/world_floor/`, `src/ground_art.rs` |

## Tests
Unit tests sit beside the code in `grid.rs`, `slots.rs`, `earth.rs`, `world_gen/tests.rs` and server `world.rs`. The planned tests for hex count and terrain percentages do not apply to this world.
