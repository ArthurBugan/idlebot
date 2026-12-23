# Tasks 004: Basic Interactions (Plant, Harvest, Clean)

> Reviewed against code on 2026-12-22. A tick means the code exists, not that the tests were run. See [spec.md](spec.md).

## Phase 1: Plant system
- [x] **T1.1** `PlantType` in idlecore-core/src/plant.rs (not used by the game; live crops are in farming.rs)
- [x] **T1.2** Plant data with planting time and growth time (live version: `Plant` and `PlotState` in the server's types/world_tables.rs)
- [x] **T1.3** Maturity check
- [x] **T1.4** Remaining time (`Plant::time_remaining`)
- [x] **T1.5** Unit tests for maturity

## Phase 2: Action validation
- [x] **T2.1** idlecore-core/src/actions.rs
- [x] **T2.2** to **T2.4** `validate_plant`, `validate_harvest`, `validate_clean` in core (not called by the server, which validates in interactions.rs)
- [x] **T2.5** Unit tests for those core functions

## Phase 3: Action execution
- [x] **T3.1** to **T3.3** `execute_plant`, `execute_harvest`, `execute_clean` in core (not called by the server)
- [x] **T3.4** Growth computed from timestamps (the scheduled tick only counts ripe legacy plants)
- [x] **T3.5** Unit tests for those core functions

## Phase 4: Server integration
- [ ] **T4.1** to **T4.3** Single `interact_hex` reducer: never built; replaced by `till`, `plant_plot`, `water_plot`, `harvest_plot`, `plant`, `harvest` and `clean`
- [x] **T4.4** `interaction_checks` with tests for range and cooldown (the tile lock no longer exists: `release_lock` is empty)

## Phase 5: Client integration
- [x] **T5.1** Interaction key: T, not E, in net/plugin/interact.rs
- [x] **T5.2** Interaction system (`interact_key_press`)
- [x] **T5.3** Gold and XP come from the server's player row
- [x] **T5.4** Results shown in the log; errors shown on screen
- [x] **T5.5** Maturity and remaining time tested in the server's types/tests.rs
- [ ] **T5.6** Tilling with a crafted hoe: the client does not recognise it

## Phase 6: Testing and polish
- [ ] **T6.1** Test of the full till, plant, water, harvest cycle (only maturity is tested)
- [x] **T6.2** `many_interactions_fit_frame_budget` (range and cooldown checks only)
- [x] **T6.3** Range beyond 1 tile is refused
- [x] **T6.4** A second harvest is refused because the plant is gone
- [x] **T6.5** Visual feedback: crop growth frames, wet and dry soil

## Verification
- [x] Planting and harvesting are validated by the server
- [ ] Cleaning is playable (the rule works, but no new pollution appears)
- [x] Gold and XP updated by the server
- [x] Growth progresses over time and is visible
