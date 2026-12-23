# 025 tasks

Checked against the code on 2026-12-22. A tick means the item exists in the code
today; tests were not run. See [spec.md](spec.md) for the behaviour.

## Species and art

- [x] Roster in `idlecore-core/src/mob_config.rs` (19 kinds)
- [x] Attack and movement profile per kind (`action_combat::mob_profile`)
- [x] Idle, walk, attack, hurt and death sheets per kind (`net/mob_anim.rs`)
- [x] Slime Gel drop

## Enemy behaviour

- [x] Ranged, area and rooted enemies
- [x] Packs spread around the target
- [x] Senses, search, return home, flee, target switching (`mob_ai.rs`)
- [x] Path around walls (`mob_path.rs`)
- [x] Enemies threaten the player directly

## Bosses

- [x] Lair bosses, one per region (`landmarks.rs`, `sites.rs`)
- [x] World boss (`world_boss.rs` in core and server)
- [x] Three-phase kits (`boss_kit.rs`, `hunt/boss.rs`)
- [x] Boss bar (`boss_hud.rs`)

## Movement on screen

- [x] Enemy entities persist between updates (`net/td/entities.rs`)
- [x] Glide, spawn pop, death animation, snap on jumps over two tiles
- [x] Walk animation only while moving; sprite faces movement or target
- [ ] Tests for persistence between updates and glide speed

## Not built

- [ ] Enemy arrows and bombs visible in flight (event kinds exist, never sent)
- [ ] Designed enemy groups
- [ ] Goblin Merchant as an NPC

## Removed with the capital and raids

- Wall bonus of the Spear Goblin and splash on structures
- Walls blocking the march
- Wave patterns, wave banner and boss every 4th wave
- Capital hit effects and the raid playtest items
