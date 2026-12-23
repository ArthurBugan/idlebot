# Spec 032 tasks — retire art-less weapons

Superseded by spec 033; see [spec.md](spec.md) for today's behaviour.
Reviewed against code: 2026-12-22.

- [x] T1 art audit: Wooden Club and Bone Spear had no attack sheet of their own
- [x] T2 core: both weapons removed (`crates/idlecore-core/src/player_combat.rs`)
- [ ] ~~T2b ids 1 and 2 stay unallocated~~ — replaced: 033 reuses them for Wood
  Sword and Copper Sword
- [x] T3 client: club and spear icons and hotbar entries removed
- [ ] ~~T4 `equip_weapon(1|2)` refuses as unknown~~ — replaced: both ids are
  valid since 033
