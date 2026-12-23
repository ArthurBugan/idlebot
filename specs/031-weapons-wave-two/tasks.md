# Spec 031 tasks — second weapon wave

State checked in code on 2026-12-22; see spec.md for current values.

- [x] T1 attack sheets `Axe.png` and `Sickle.png` (6 frames × 3 views) for each
  character, plus icon sheets
- [x] T2 core: `WeaponAnim` and the `anim` field. The original 8-weapon table
  and its values were replaced by the 71-weapon table (spec 033)
- [x] T3 server: equip and strike work for any weapon. `equip_weapon` no longer
  sells weapons
- [x] T4 `skins/`: axe and sickle sheets, `AttackAnim::of_weapon`, one-shot clip
- [x] T5 `net/td/combat_hud.rs`: strikes play the equipped weapon's clip
- [x] T6 icons for both weapons, now through the generic loop in
  `world_floor/props.rs`
- [ ] T7 forge lists both weapons: only the Iron Axe has a recipe
- [ ] T8 sickle reach of 2 hexes: value exists in core, not used by the real
  strike
