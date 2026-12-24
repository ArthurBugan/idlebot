# Tasks 016: Assets (Placeholder → Low-Poly → Polish)

> Checked against the code on 2026-12-22. Client paths are inside `crates/idlecore-client/`.

## Phase 1: Base visuals
- [x] **T1.1** Terrain look per biome: generated ground in `src/ground_art.rs`
- [x] **T1.2** Player as an animated sprite, 5 characters: `src/skins/` (replaces the `.glb` character, removed)
- [x] **T1.3** Crop sprites on tilled plots: `src/world_floor/plants.rs` (replaces the cones, removed)
- [x] **T1.5** Marker on polluted hexes: `update_plant_visuals`

## Phase 2: Loading
- [x] **T2.1** Sheet cropping: `src/slice.rs`, `enqueue_model_slices`
- [ ] **T2.2** Vehicle `.glb` loading: dropped, `AssetManager` is not wired
- [ ] **T2.3** Cosmetic `.glb` loading: dropped, files never existed
- [ ] **T2.4** Plant `.glb` loading: dropped, replaced by sprites
- [x] **T2.5** Loading screen with progress and errors, in the game and on the web page

## Phase 3: Vehicles
- [x] **T3.1** Horse sprites, idle and running
- [ ] **T3.2** Art for Scooter, Motorcycle, Boat and Airplane (plain square today)
- [ ] **T3.3** Metallic and rough materials: dropped, only the trail values are used
- [ ] **T3.4** Under 500 triangles per model: dropped with the 3D plan
- [ ] **T3.5** Other players shown riding

## Phase 4: Cosmetics
- [ ] **T4.1** Hat, aura and trail art
- [ ] **T4.2** Show owned cosmetics on the character (only the local F7 preview exists)

## Phase 5: Animation
- [x] **T5.1** Character, enemy, tree and crop frames
- [ ] **T5.2** glTF clips per vehicle: dropped, `vehicle_animation_clips` is not wired

## Phase 6: Effects
- [x] **T5.4** Eco aura by eco points: `aura_config` (a sprite, not a light)
- [x] **T5.5** Vehicle trail: `update_trail_vfx` (not for the Horse)
- [x] **T5.6** Teleport ring: `BurstFx` (only for the old hex teleport; not used by shrine travel)
- [x] **T5.7** Particle system: `src/particles/`

## Phase 7: Remaining
- [ ] **T6.1** Credits screen for the art author
- [ ] **T6.2** Loading feedback and load-time measurement
