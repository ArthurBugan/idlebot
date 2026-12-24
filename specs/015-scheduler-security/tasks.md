# Tasks 015: Scheduler Security

> Reviewed against code on 2026-12-22. Ticks mean "confirmed in code", not "tests were run". Details: [spec.md](spec.md).

## Phase 1: Scheduler Infrastructure
- [x] **T1.1** `scheduled_*` tables with an interval, plus `scheduled_log`
- [x] **T1.2** Eight recurring jobs created by `init` (`register_all` is unused)
- [x] **T1.3** Server-only execution (SpacetimeDB private scheduled reducers)
- [x] **T1.4** One transaction per run

## Phase 2: Idle Gains
- [x] **T2.1** `idle_gains_tick` every 300 s
- [x] **T2.2** Offline time calculated by the server from `last_seen`
- [x] **T2.3** Pending XP and gold by time bracket (`gains_for_time`)
- [x] **T2.4** `claim_idle_gains` pays and zeroes the balance in one transaction
- [x] **T2.5** One summary row per run in `scheduled_log`

## Phase 3: Plants
- [x] **T2.6** `plant_growth_tick` every 10 s
- [ ] **T2.7** Job updates crop maturity (changed: it only counts mature one-per-tile plants; maturity is calculated on demand)
- [x] **T2.8** Job also removes regrown tree stumps

## Phase 4: Voice Cleanup
- [x] **T3.1** `voice_cleanup_tick` every 60 s
- [x] **T3.2** Empty-channel check
- [x] **T3.3** Channel deleted after 300 s without activity
- [ ] **T3.4** Notice to participants

## Phase 5: Listing Cleanup
- [x] **T3.5** `market_cleanup_tick` every 3,600 s
- [x] **T3.6** Template listings last 30 days, plus 24 h of grace
- [x] **T3.7** Expired template listings deleted; finished holds paid
- [ ] **T3.8** Notice to the seller

## Phase 6: Audit Logging
- [x] **T4.1** `scheduled_log` with function, timestamp and detail
- [x] **T4.2** `scheduler::audit` appends rows
- [x] **T4.3** Gains and losses per player in `gain_log`
- [x] **T4.4** Retention: 30 days for `gain_log`, 7 for `scheduled_log`

## Phase 7: Testing
- [x] **T5.1** Tests exist for the idle gain brackets (`idle_config.rs`)
- [x] **T5.2** Tests exist for crop maturity (`types/tests.rs`)
- [ ] **T5.3** Tests for voice cleanup
- [ ] **T5.4** Tests for listing cleanup
- [ ] **T5.5** Tests for `scheduled_log` rows
- [ ] **T5.6** Tests for jobs on their schedule, and run time under 100 ms
- [x] **T5.7** Late jobs shown to administrators (errors are not counted)

## Removed
- `raid_tick`: removed with the Capital system
