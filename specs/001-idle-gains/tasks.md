# Tasks 001: Idle Gains Calculation

> Checked against the code on 2026-12-22. A tick means the code exists and is in use; tests were not run. See [spec.md](spec.md).

## Phase 1: Core Logic
- [x] **T1.1** `IdleGains` and `gains_for_time()` (`crates/idlecore-core/src/idle_config.rs`)
- [ ] **T1.2** `idle_hours()`: exists in core, not wired
- [ ] **T1.3** `is_idle_eligible()`: exists in core, not wired
- [ ] **T1.4** `validate_idle_duration()`: exists in core, not wired
- [ ] **T1.5** `format_offline_duration()`: exists in core, not wired
- [x] **T1.6** Unit tests for the brackets (`idle_config.rs`)

## Phase 2: Server Integration
- [x] **T2.1** `idle_gain` table (`crates/idlecore-server/src/types/economy_tables.rs`)
- [x] **T2.2** Accumulation and claim (`accrue`, `claim` in `crates/idlecore-server/src/idle.rs`)
- [x] **T2.3** Schedule: `idle_gains_tick` calls `idle_gains_tick_body` (`crates/idlecore-server/src/scheduler.rs`)
- [ ] **T2.4** Server unit tests: none exist for `idle.rs`
- [ ] **T2.5** Limit on the total accumulated in one absence

## Phase 3: Client Integration
- [ ] **T3.1** Pending gains window: not in the code
- [x] **T3.2** Pending line, technical panel only (`crates/idlecore-client/src/net/hud.rs`)
- [ ] **T3.3** Gains applied at login: not built
- [x] **T3.4** Claim button, technical panel only (`HudAction::ClaimIdle`)

## Phase 4: Testing & Polish
- [ ] **T4.1** Tests for repeated runs, reductions and claim
- [ ] **T4.2** Claim key: not built (`C` changes weapon)
