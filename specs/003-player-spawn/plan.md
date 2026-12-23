# Plan 003: Player Spawn and WASD Movement

> Reviewed against code: 2026-12-22. [spec.md](spec.md) describes the behaviour; this file only outlines the design.

## Architecture

### Player spawn
- The server picks a village and a free plaza spot, then saves position, tile and first respawn point
- The client places the character at the saved server position after login

### Movement system
- Keyboard, touch and gamepad input handled in a Bevy Update system
- Base speed: 10 units/s, x vehicle multiplier, x2 when sprinting
- The client moves first and reports its position; the server saves it and keeps it inside the map
- Water, trees and buildings block walking

## Main files
- `crates/idlecore-server/src/player.rs`, `movement.rs`, `villages.rs`, `combat/vitals.rs`
- `crates/idlecore-core/src/villages.rs`, `player.rs`
- `crates/idlecore-client/src/plugins/player.rs`, `net/plugin/sync.rs`, `net/plugin/remote.rs`

## Testing
1. Unit tests exist for village choice, free arrival spots, respawn choice, speed easing, sprint cap and report rate
2. Missing: an automated test of walking across tiles with other players in view

## Dependencies
- Depends on 002-hex-grid (world and tiles)
- Used by 004-interactions (the player must be near what they act on)
