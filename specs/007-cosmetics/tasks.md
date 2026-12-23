# Tasks 007: Cosmetics System

> Ticked only when it works in the game or on the server today. See [spec.md](spec.md).

## Phase 1: Data
- [x] **T1.1** Item, category and type definitions in `crates/idlecore-core/src/cosmetic.rs` (used only by its tests)
- [x] **T1.2** `player_cosmetic` table in `crates/idlecore-server/src/types/player_tables.rs`

## Phase 2: Server Logic
- [x] **T1.5** Buy hat: Basic 200 gold (requires 500 eco points), Premium 1.0 USDT
- [x] **T1.6** Buy aura: Basic 500 gold, Premium 2.5 USDT
- [x] **T1.7** Buy trail: Basic 300 gold, Premium 1.5 USDT
- [x] **T1.8** Refuse when the balance is short

## Phase 3: Equipment
- [x] **T1.9** `equip_cosmetic` reducer (no client calls it)
- [ ] **T1.10** Unequip (exists only in unused core code)
- [ ] **T1.11** One equipped item per category everywhere (`player_cosmetic` does this; the `player.cosmetics` list keeps old entries)

## Phase 4: Visual Rendering
- [ ] **T1.12** Draw equipped hat (only a local `F7` preview square)
- [ ] **T1.13** Draw equipped aura (only a local `F7` preview square)
- [ ] **T1.14** Draw equipped trail

## Phase 5: Inventory Management
- [ ] **T1.15** Cosmetic inventory screen
- [ ] **T1.16** Show owned and equipped status

## Phase 6: Testing
- [x] **T1.17** Core tests for purchase, equip and unequip (they cover only the unused core code)
- [ ] **T1.18** Server tests for purchase and equip
- [ ] **T1.19** Test that a purchase survives a new session (`test_purchase_persists` does not reconnect or save)
