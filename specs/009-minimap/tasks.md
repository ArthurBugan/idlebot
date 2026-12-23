# Tasks 009: Minimap and Global Map

> Corrected on 2026-12-22 to match the code. A tick means the behaviour was confirmed by reading the code; tests were not run. See [spec.md](spec.md).

## Phase 1: Data model
- [ ] **T1.1 to T1.4** `ZoomLevel`, `Minimap`, `ObjectMarker`, `MinimapData`: not wired. The first three exist in `idlecore-core/src/minimap.rs` but nothing uses them; `MinimapData` does not exist. The client uses `MinimapState`

## Phase 2: Minimap rendering
- [x] **T1.5** Draw terrain, player and objects (`redraw_minimap`)
- [x] **T1.6** Convert world position to minimap pixel (inside `redraw_minimap`)
- [x] **T1.7** Terrain colours
- [x] **T1.8** Player marker (changed: pale arrow instead of a blue circle)

## Phase 3: Zoom
- [x] **T1.9 to T1.11** Zoom in and out, stopping at both ends (changed: four steps)
- [x] **T1.12** Wheel over the minimap and `+` / `-` keys

## Phase 4: Client integration
- [ ] **T2.1** Planted crops and pollution on the minimap: not built
- [x] **T2.2** Follow the player position (`sync_player_state`)
- [x] **T2.3** Dots for other players in range
- [x] **T2.4** HUD overlay (changed: bottom-left)

## Phase 5: Global map
- [x] **T2.5** World map (changed: opened by camera zoom, button or shrine; `M` only enlarges the minimap)
- [ ] **T2.6** 64-hex explored map: dropped, the map shows the whole Earth
- [ ] **T2.7** Player dots on the global map: not built, only the player's own icon is shown

## Phase 6: Teleport
- [ ] **T3.1** Click selects a hex: not wired, nothing sets `selected_hex`
- [ ] **T3.2, T3.3** "Teleport (hex)" button: present in the technical panel, but has no destination to use
- [x] Shrine travel from the world map (replacement, see spec 008)

## Phase 7: Testing
- [x] Unit tests for the world map, icons, marker and arrow
- [ ] Unit tests for the client minimap
