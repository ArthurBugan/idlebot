# Tasks 024: Capital Progression

The feature was removed. Ticked items are what exists in the code today; see `spec.md`.

## Still in the game

- [x] `chest_item` table and the `chest_deposit` / `chest_withdraw` reducers, up to 64 different items per chest
- [x] Chest area in the inventory (`crates/idlecore-client/src/inventory/chest.rs`)
- [x] Chest contents returned to the owner when the chest is removed
- [x] Item tooltip in the inventory

## Removed with the capital

- [ ] ~~Claim radius, capital spacing and capital levels~~ (removed)
- [ ] ~~Structure levels, HP and damage growth~~ (removed; the `level` and `total_xp` columns remain unused)
- [ ] ~~`transfer_building_xp` and the U key~~ (removed)
- [ ] ~~Raid effects on leveled structures~~ (removed)
- [ ] ~~Defense building menu and level mark~~ (removed; replaced by the housing build window)
- [ ] ~~Shared playtest and `review.md`~~ (cancelled)

## Retirement

- [x] Compensation rules (`crates/idlecore-core/src/retired.rs`, `crates/idlecore-server/src/retire.rs`)
- [x] Old chests moved to the housing system (`adopt_chest`)
- [ ] Return XP that was invested in chests
- [ ] Confirm the compensation ran on the live database
- [ ] Remove the unused tables
