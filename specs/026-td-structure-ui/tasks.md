# Spec 026 — Tasks

> Corrected on 2026-12-22. The tower, wall and trap interface was built and later **removed** with the Capital system, so its items are not ticked. See [spec.md](spec.md).

## Removed with the Capital system

- [ ] ~~A1 to A3: click selection, deselect rules, hover label~~ (removed)
- [ ] ~~B1, B2: structure panel and stat lines~~ (removed)
- [ ] ~~C1 to C3: attack area, frost slow area, trap footprint~~ (removed)
- [ ] ~~D1: upgrade button, `transfer_building_xp`~~ (removed)
- [ ] ~~D2, D3: remove button with confirmation and 50% refund preview~~ (removed; house blocks use right click and a 100% refund)
- [ ] ~~E1: attack-area preview while placing~~ (removed)

## Never built

- [ ] Rotation while placing and a stored `rot` value

## What exists today (house build mode)

- [x] Build panel and piece preview: `crates/idlecore-client/src/housing/build.rs`
- [x] `place_block` and `remove_block`: `crates/idlecore-server/src/reducers/housing.rs`
- [x] Refund of the old structures: `crates/idlecore-server/src/retire.rs`

## Open

- [ ] Answer D1 to D5 in spec.md
