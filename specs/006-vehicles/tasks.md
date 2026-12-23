# Tasks 006: Vehicles

> **Implementation Checklist** - corrected against the code on 2026-12-22; see [spec.md](spec.md).

## Phase 1: Vehicle Data & Types
- [x] **T1.1** Define `Vehicle` enum in `idlecore-core/src/lib.rs` (`Bicycle` is shown as "Horse")
- [x] **T1.2** Define speed multipliers (Bicycle: 2x, Scooter: 3x, Motorcycle: 5x, Boat: 4x, Airplane: 10x)
- [x] **T1.3** Define gold cost for each vehicle (`catalog` in `idlecore-server/src/vehicles.rs`; Horse costs 100)
- [x] **T1.4** Vehicle data as enum methods plus the server catalogue (no `Vehicle` struct)

## Phase 2: Vehicle Purchase (FR1)
- [x] **T2.1** purchase_vehicle() — buy_vehicle reducer deducts gold, inserts player_vehicle
- [x] **T2.2** Validate gold — spend_gold rejects insufficient balance
- [x] **T2.3** Mark purchased — player_vehicle row insert
- [ ] **T2.4** Return success/failure to the player (failures reach only the server log)
- [ ] **T2.5** Purchase control for every vehicle (only the Horse, in the debug panel)

## Phase 3: Vehicle Equipment (FR2)
- [x] **T3.1** Implement equip_vehicle() - set equipped flag
- [x] **T3.2** Dismount via `equip_vehicle("None")` (clears `player.vehicle`, not the `equipped` flag)
- [x] **T3.3** Track equipped vehicle per player (Player.vehicle field)
- [x] **T3.4** Inventory shows owned vehicles; debug panel lists them

## Phase 4: Speed Application (FR3)
- [x] **T4.1** Apply speed multiplier to player movement (speed_multiplier() method)
- [x] **T4.2** Multiply base_speed by vehicle speed_multiplier (`BASE_SPEED` 10.0 * multiplier)
- [x] **T4.3** Enforce maximum speed cap
- [x] **T4.4** Server validates vehicle state before applying speed

## Phase 5: Vehicle Display (FR4)
- [x] **T5.1** Vehicle rendered: Horse riding animation; colored plate for the others (own player only)
- [ ] **T5.2** Type indicator label (exists but is always hidden)
- [x] **T5.3** Equip state update — HUD vehicle stat mirrors authoritative row; speed multiplier applied

## Phase 6: Persistence (FR5)
- [x] **T6.1** Persist purchases — player_vehicle table
- [x] **T6.2** Persist equipped — `player.vehicle`
- [x] **T6.3** Restore on reconnect — `net/plugin/remote.rs` mirrors `row.vehicle` into `ClientPlayer`

## Phase 7: Testing
- [x] **T7.1** tests_pure::purchase_with_sufficient_gold
- [x] **T7.2** tests_pure::purchase_with_insufficient_gold
- [x] **T7.3** tests_pure::equip_unequip_cycle
- [x] **T7.4** tests_pure::speed_multipliers_match_catalog + movement uses shared multiplier()
- [x] **T7.5** tests_pure::persistence_row_carry_all_state (checks the row struct only, not a real login)

## Not built
- [ ] Level unlocks
- [ ] Durability effect
- [ ] Boat on water
- [ ] Vehicles drawn on other players
