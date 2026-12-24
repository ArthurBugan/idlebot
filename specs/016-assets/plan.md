# Plan 016: Assets (Placeholder → Low-Poly → Polish)

> The 3D low-poly plan was replaced by 2D pixel art. [spec.md](spec.md) describes what exists today.

## Architecture today
- Sprite sheets under `crates/idlecore-client/assets/models/cf/`, baked by `tools/art/bake.py`, found by key through `src/art/` or read as atlases by `src/net/mob_anim.rs`.
- Ground, water and housing blocks drawn in code (`src/ground_art.rs`, `src/housing/art.rs`).
- Particles in `src/particles/`, light in `src/lighting.rs`, sound in `src/audio/`.

## Phases
- **Phase 1 (placeholders):** superseded by sprites.
- **Phase 2 (low-poly glTF):** dropped. No `.glb` file exists; the path lists in `crates/idlecore-core/src/assets.rs` are unused.
- **Phase 3 (animation and effects):** done for characters, enemies, the Horse and particles. Not built for the other 4 vehicles or for cosmetics.

## Still open
- Art for the 4 other vehicles and for cosmetics, other players shown riding, a credits screen, loading feedback. These depend on the answers in spec.md.

## Testing
- Tests check that files exist, that paths are web-safe, sprite grids, audio size and particle limits. Nothing measures loading time.
