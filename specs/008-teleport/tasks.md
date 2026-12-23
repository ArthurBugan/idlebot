# Tasks 008: Teleport Mechanic

> Corrected on 2026-12-22 against the code. See [spec.md](spec.md).

## Shrine travel (current design)
- [x] Shrine rules in core: `crates/idlecore-core/src/shrines.rs`
- [x] Server travel and per-player unlock: `crates/idlecore-server/src/shrines.rs`, `sites.rs`
- [x] Map choice, price card and travel button: `crates/idlecore-client/src/places/`
- [ ] Travel animation, particle effect or sound

## Original hex teleport (replaced)
- [x] **T1.1 - T1.4** `TeleportState`, `can_teleport`, `execute_teleport`, `TeleportError` exist in `crates/idlecore-core/src/teleport.rs`, but nothing in the server or client calls them
- [x] **T1.8** Server price `floor(100 × sqrt(level))` in `crates/idlecore-server/src/teleport.rs`; the core version also caps at level² and is not used
- [ ] **T1.5 - T1.7** Hex selection and confirm: `TeleportUi` in core is not used; the debug button in the Bevy client can no longer receive a hex
- [ ] **T1.9 - T1.10** `TeleportAnimation` exists in core, not wired
- [ ] **T1.11** Cooldown timer on screen: never built
- [x] **T1.12 - T1.13** New position reaches other players through the `player` table (`TeleportEvent` is not used)
- [x] **T1.14, T1.16** Unit tests exist in core, for the unused core rules
- [ ] **T1.15** The core cooldown test does not assert that a second teleport is refused
- [ ] **T1.17** No unit test covers the server function; only the `e2e` program calls it
