# Spec 027 — Tasks

Checked against the code on 2026-12-22. `spec.md` describes how things work
today; this list only tracks what is in place.

## Combat state
- [x] Combat columns on `Player` and `player_max_hp`
      (`crates/idlecore-core/src/player_combat.rs`).
- [x] Out-of-combat regeneration, death wait, respawn and 60 s protection
      (`crates/idlecore-server/src/combat/vitals.rs`).
- [ ] Same HP recovery rate online and offline (spec.md, D3).

## Attack and dodge
- [x] `player_strike` with free aim, combo and arrows
      (`crates/idlecore-server/src/combat/attack.rs`). It replaced
      the removed `player_attack`.
- [x] An enemy turns on whoever hits it for 20 s
      (`provoke` in `crates/idlecore-server/src/hunt/mod.rs`).
- [x] `player_dash` with invulnerability, stamina cost and ghost trail.

## Weapons
- [x] Weapons as `gear` items, equipped from the backpack or hotbar
      (`crates/idlecore-server/src/loot.rs`). Replaced the `weapons_owned`
      bitmask and buy-on-equip.
- [x] Attack animation per weapon family.
- [ ] `C` and `V` switch between owned weapons (spec.md, D1).
- [ ] Bow draw and release pose tuned to its range.

## Enemies in the world
- [x] Enemies spawn around players by biome and level
      (`spawner_pass` in `crates/idlecore-server/src/roam.rs`). Replaced the
      Slime packs.
- [x] Ground loot, XP and gold for kills, shared with the party.

## Removed or replaced
- `craft_arrows` and the Weapon Forge: arrows are Workbench recipes and `G`
  opens the recipes window.
- Raider threat, tower and trap kill credit, capital XP and capital respawn:
  removed with the Capital system.
