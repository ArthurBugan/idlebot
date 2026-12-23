# Tasks 003: Player Spawn and WASD Movement

> **Implementation Checklist** (reviewed against code 2026-12-22; see [spec.md](spec.md))

## Phase 1: Player Data Structures
- [x] **T1.1** Create `CorePlayer` struct in idlecore-core/src/player.rs (exists, used only by tests; the live player is the server `player` table)
- [x] **T1.2** Implement `new(address, spawn_position)` constructor (tests only)
- [x] **T1.3** Implement `speed_multiplier()` — returns vehicle multiplier
- [x] **T1.4** Write unit tests for player spawn logic (core `player.rs` and `villages.rs`)

## Phase 2: Movement System
- [x] **T2.1** Create player plugin in idlecore-client/src/plugins/player.rs
- [x] **T2.2** Implement WASD input handling (W/A/S/D keys)
- [x] **T2.3** Implement movement system: direction * speed * delta_secs
- [x] **T2.4** Implement base speed: 10 units/s (`BASE_SPEED`)
- [x] **T2.5** Implement vehicle multiplier application (player.rs speed_multiplier, vehicle.rs speed values 2x-10x)
- [x] **T2.6** world→axial roundtrip tests at every hex center (radius 8)

## Phase 3: Spawn Logic
- [ ] **T3.1** `find_nearest_empty_hex` — exists in core, not wired; replaced by the village arrival spot
- [x] **T3.2** Spawn new players on a village plaza (replaced "center of world, hex 0,0")
- [x] **T3.3** Update player hex_id when crossing hex boundaries (server; the client `current_hex` changes only on login, respawn or jump)
- [x] **T3.4** Write unit tests for spawn selection

## Phase 4: Client Integration
- [x] **T4.1** Wire movement system into Bevy app main.rs (plugins)
- [x] **T4.2** Spawn player mesh (animated character sprite) at the saved position
- [x] **T4.3** Test: player moves smoothly in client window (verified visually)
- [x] **T4.4** Test: vehicle speed multiplier visible (Vehicle enum with speed_multiplier values)
- [x] **T4.5** Test: player crosses hex boundaries correctly

## Phase 5: Testing & Polish
- [x] **T5.1** Integration test: spawn → move → spawn location validation — spawn_location_tests (round-trip, expected-hex landing, far-spawn validity, no drift over 5k travels)
- [x] **T5.2** movement_loop_fits_frame_budget — 100k move computations < 250 ms
- [x] **T5.3** world_to_axial(0,0)→(0,0) plus center roundtrips cover stationary
- [x] **T5.4** max-radius hex set has unique ids; roundtrip holds at grid edge

## Verification
- [ ] All unit tests pass (not run in this review)
- [x] Player spawns in a village (confirmed in code)
- [x] WASD movement works smoothly (verified visually)
- [x] Vehicle multipliers applied correctly (Horse 2x, Scooter 3x, Boat 4x, Motorcycle 5x, Airplane 10x)
- [x] Player crosses hex boundaries smoothly
- [ ] No performance issues at 60fps (not measured)
