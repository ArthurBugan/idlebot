# Spec 033 tasks — weapons & armor matrix

Reviewed against code: 2026-12-22. `spec.md` describes the current behaviour.

- [x] T1 art audit: every weapon kind has a strip for each character; armour
  icons exist in all 10 material folders
- [x] T2 core: 70 matrix weapons + Fists, 40 matrix armour pieces, tests (the
  formula costs in these tables are no longer used)
- [x] T3 server: weapons and armour are `gear` rows; only equipped pieces count;
  defence reduces enemy hits with a minimum of 1. `craft_armor` was removed and
  `equip_weapon` only equips an owned piece
- [x] T4 skins: one attack animation per weapon kind (`AttackAnim::of_weapon`)
- [x] T5 icons: all 110 matrix icons loaded and used by the bag
- [x] T6 crafting tab: known recipes grouped by station (replaced the 71 weapon
  rows + Armor section)
- [ ] T7 recipes for Platinum to Obsidian, any Sickle, and Hoe/Shovel above Wood
  (not built; see D1 and D5)
- [ ] T8 weapon-swap keys `C` / `V` based on owned gear (still use the old
  ownership mask; see D6)
