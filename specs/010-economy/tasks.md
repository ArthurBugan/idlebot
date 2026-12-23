# Tasks 010: Economy System

> Corrected on 2026-12-22. A tick means it works in the running game, not only that code exists. Details in [spec.md](spec.md).

## Phase 1: Data Model
- [x] **T1.1** Gold, USDT and Eco Point balances on `Player` (server `types/player_tables.rs`)
- [x] **T1.2** Lifetime gold earned and spent
- [x] **T1.3** `add_gold()` and `spend_gold()` with balance check (server `economy.rs`)
- [x] **T1.4** `add_eco_points()` (server `economy.rs`)

## Phase 2: Economy Actions
- [ ] **T1.5** `EconomyAction` enum: dropped, each feature pays or charges directly
- [ ] **T1.6** `execute_action()`: dropped; the version in core `actions.rs` is not used by the server
- [x] **T1.7** Harvest pays gold and XP (server `interactions.rs`)
- [ ] **T1.8** Clean pays Eco Points: rule wired, but pollution does not appear in normal play

## Phase 3: Economy Ledger
- [x] **T1.9** `Transaction` table (server `types/economy_tables.rs`)
- [ ] **T1.10** `EconomyLedger`: core only, not used; the server writes the table directly
- [ ] **T1.11** Every change recorded: vehicle upkeep and USDT amounts are missing

## Phase 4: Integration
- [ ] **T2.1** Idle gains to gold: paid once per absence, but claimed only in the debug panel
- [x] **T2.2** Action costs charged by the server
- [ ] **T2.3** Vehicle and cosmetic purchases: horse in the debug panel only; the rest has no button
- [ ] **T2.4** Show the three currencies: gold in the game window; USDT and Eco Points in the debug panel only

## Phase 5: Testing
- [ ] **T3.1** Tests for gold on all server actions: only the shared formulas have tests
- [ ] **T3.2** Test for Eco Points on the server clean action
- [ ] **T3.3** Test for the server balance check: the existing test covers the unused core version
- [ ] **T3.4** Transaction history accessible to the player
