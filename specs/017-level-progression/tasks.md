# Tasks 017: Level Progression System

> **Implementation Checklist.** Checked against the code on 2026-12-22; see [spec.md](spec.md).

## Phase 1: Data Model
- [x] **T1.1** `player.level` and `player.total_xp` columns
- [x] **T1.2** XP per action: plant 5, harvest 10, clean 15, plus the other sources in spec.md
- [x] **T1.3** Offline XP: `idle_gain.pending_xp`, by time offline (not by level bracket)

## Phase 2: Level Calculation
- [x] **T2.1** `xp_for_next_level(level)` = `100 * level^2` in core `progression.rs`
- [x] **T2.2** Server `add_xp` uses `calculate_level`, capped at `LEVEL_CAP` (60)
- [x] **T2.3** Unit tests for the thresholds
- [x] **T2.4** Client copies the saved level from the player row

## Phase 3: XP Bar
- [x] **T3.1** Hotbar shows XP inside the level (`level_progress`)
- [ ] **T3.2** Show remaining XP (`xp_remaining_for_next_level` exists in core, not wired)
- [ ] **T3.3** "X / Y XP to Level N" text: only in the technical panel, with wrong progress from level 2 on
- [ ] **T3.4** Hotbar respects the level cap

## Phase 4: Server Authority
- [x] **T4.1** Level calculated and saved by the server
- [x] **T4.2** `economy::add_xp` applies all gameplay XP

## Phase 5: Level-Up Event
- [x] **T5.1** Particle effect and sound for the player who levelled up
- [ ] **T5.2** Notice to other players (they receive the changed row, but nothing is shown)
- [x] **T5.3** Visible level-up text (3.5 s notice above the hotbar, in English)

## Phase 6: Persistence
- [x] **T5.4** `total_xp` and `level` saved in one row update
- [ ] **T5.5** Level recalculated at login (not done; the saved level is used)

## Phase 7: Testing
- [x] **T6.1** Formula tests in `progression.rs`
- [ ] **T6.2** Level on the player label (never built)
- [ ] **T6.3** Server test for `add_xp` (cap, rested bonus, level-up record)
