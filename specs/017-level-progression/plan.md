# Plan 017: Level Progression System

> **Implementation Plan.** Current behaviour and values are in [spec.md](spec.md); this file only lists the structure.

## Architecture

- XP for the next level: `100 * level^2`, with the saved level capped at 60.
- The server is authoritative: gameplay XP goes through `economy::add_xp`, which updates `total_xp` and `level` in one player row.
- The level is computed with a loop and stored in the player row, so reads need no calculation.
- The hotbar computes progress from `total_xp` with `level_progress`.
- Professions, weapon mastery and vigor have their own XP and curves.

## Files

- Core: `crates/idlecore-core/src/progression.rs`, `zones.rs`, `professions.rs`, `mastery.rs`, `stamina.rs`
- Server: `crates/idlecore-server/src/economy.rs`, `professions.rs`, `mastery.rs`, `stamina.rs`, `loot.rs`
- Client: `crates/idlecore-client/src/inventory/hotbar.rs`, `net/plugin/remote.rs`, `professions_ui.rs`, `mastery_hud.rs`, `stamina_hud.rs`

## Dependencies

- 001-idle-gains (offline XP)
- 014-player-identity (player state)

## Testing

- Unit tests exist in core for the formula, thresholds, kill XP, pace, party share and the secondary curves.
- Not covered: `economy::add_xp` on the server (cap, rested bonus, level-up record).

## Not built

- Level shown on other players, level-up notice to nearby players, cap shown correctly in the hotbar.
