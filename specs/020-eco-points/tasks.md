# Tasks 020: Eco Points & Hex Rating System

> **Implementation Checklist** — corrected against the code on 2026-12-22. A tick means the code exists and does what the line says; see [spec.md](spec.md) for what players can reach.

## Phase 1: Data Model
- [x] **T1.1** Server awards EP by action (`ECO_FOR_*`, `interactions.rs`)
- [x] **T1.2** Balance — `player.eco_points` u32, clamped at 0
- [x] **T1.3** `economy::add_eco_points`
- [ ] **T1.4** Spending EP — `economy::spend_eco_points` exists but nothing calls it

## Phase 2: Hex Eco Rating
- [x] **T2.1** `hex_tile.eco_rating` column
- [x] **T2.2** Hex-level clean, plant and harvest raise the rating (cap 100)
- [ ] **T2.3** Decay of 1 per day — an hourly job exists but lowers the rating faster, and untouched hexes drop to 0
- [ ] **T2.4** Ground tint by rating — only a text label in the debug panel
- [x] **T2.5** Rank by EP — `eco_rank()` in `net/hud.rs`

## Phase 3: Cosmetic Unlocks
- [x] **T3.1** Server requires 500 EP to buy the Basic Hat (`cosmetics.rs`)
- [ ] **T3.2** Buying and equipping the hat in the client — no screen calls the reducers

## Phase 4: Scheduler Integration
- [x] **T4.1** `hourly_eco_tick` runs every hour
- [ ] **T4.2** `weekly_audit` — exists in `eco.rs`, not scheduled
- [x] **T4.3** Each run writes one `scheduled_log` line

## Phase 5: Transaction Logging
- [x] **T5.1** `eco_transaction` row per EP award
- [x] **T5.2** `transaction` row per EP change
- [ ] **T5.3** History visible to the player

## Phase 6: Client Display
- [x] **T6.1** EP, rank and hex rating in the debug panel (F1 or Z)
- [x] **T6.2** Own aura by EP rank
- [ ] **T6.3** Rating marker on all hexes — only on hexes with a hex-level plant or pollution
- [x] **T6.4** "(Eco-Friendly)" label at rating 100, debug panel only

## Phase 7: Reachability
- [ ] **T7.1** EP from actions the player can do in the client
- [ ] **T7.2** A source of pollution in a new world

## Phase 8: Testing
- [x] **T8.1** Aura thresholds — `eco_aura_gates_by_rank`
- [ ] **T8.2** EP awards, rating cap and floor, decay, re-pollution, hat condition
