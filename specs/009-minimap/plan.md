# Plan 009: Minimap and Global Map

> Corrected on 2026-12-22 to match the code. Behaviour and numbers are in [spec.md](spec.md).

## Architecture

- **Minimap:** an image painted on the CPU and shown on the HUD (bottom-left; top-left on touch), 180 or 340 px, four zoom steps, repainted at most every 0.15 s.
- **World map:** the game camera zoomed out below 9 px per unit, with Earth tiles computed in the background and a UI layer for icons and the place card.
- **Dropped:** hex-radius zoom levels (5 / 20 / 64), the 64-hex global grid, and click-to-teleport on a hex (replaced by shrine travel, spec 008).

## Files

- `crates/idlecore-client/src/minimap.rs`: minimap
- `crates/idlecore-client/src/world_map.rs`: Earth tiles
- `crates/idlecore-client/src/places/`: icons, card, personal marker, arrow, trip request
- `crates/idlecore-client/src/plugins/camera.rs`: zoom and drag
- `crates/idlecore-core/src/minimap.rs`: original model, not used by the client or server

## Dependencies

- 002 (world), 008 (shrine travel), 019 (tables)

## Testing

- Unit tests exist in `places/`, `world_map.rs` and `plugins/camera.rs`.
- The client `minimap.rs` has no tests; the zoom tests in core cover the unused model.
