# Spec 031 — Second weapon wave: Iron Axe + Frost Sickle

> **Objective:** two weapons that feel different from the sword, a heavy axe
> and a light sickle, each with its own attack animation and icon.

**Status:** Implemented
**Reviewed against code:** 2026-12-25

Both weapons exist and work, but as two entries of the 71-weapon table, not as
special tiers 6 and 7. Both can be crafted or found as loot. The full weapon
list belongs to [spec 033](../033-weapons-armor-matrix/spec.md); combat rules
to [spec 037](../037-combat-rebuild/spec.md).

## Current behaviour

### The two weapons

| | Iron Axe | Frost Sickle |
|---|---|---|
| Weapon id | 13 | 57 |
| Base damage | 16 | 20 |
| `cd_secs` in the table | 2 (not used by the strike) | 1 (not used by the strike) |
| Heavy | yes | no |
| `range_hexes` in the table | 1 | 2 (aim help only) |
| Strikes 1–2 | cone 5.0 long, 70° each side, ×1.0, 420 ms recovery | cone 6.2 long, 70° each side, ×0.95, 310 ms |
| Strike 3 | ring 6.0 around the player, ×1.9, 720 ms | ring 6.8, ×1.6, 540 ms |
| Material effect | none | slows the enemy |
| Ammo | none | none |
| Weapon mastery | Machado | Foice |

Every material has an axe and a sickle. Damage is `12 + 2 × material` for axes
and `8 + 2 × material` for sickles, material going from 0 (Wood) to 9
(Obsidian). At the same material the axe always hits 4 harder; the Frost Sickle
beats the Iron Axe only because frost is four materials above iron.

### How a player gets them

- **Iron Axe, crafted:** 3 Iron Ingot + 2 Stick at an Anvil. The player must
  know the recipe, be level 18 and have Smithing level 5.
- **Frost Sickle, crafted:** 3 Gold Ingot + 1 Ancient Ice (relic of the Tundra)
  + 12 SlimeGel at an Anvil. It needs level 47 and Smithing level 30, and its
  scroll comes only from bosses, ruins, lairs and quests.
- Sickles have a recipe in every material, from Wood (Workbench) to Obsidian;
  see [spec 022](../022-crafting/spec.md).
- A crafted piece has the item level and bonus damage of its material (iron 18,
  frost 47) and is equipped at once if the weapon slot is empty. Smithing raises
  the chance of a better rarity.
- **Iron Axe, loot:** can roll as gear of item level 1 to 8.
- **Frost Sickle, loot:** can roll as gear of item level 6 to 20; from level 21
  up, drops are of better materials. Dropped gear also carries bonus damage and may carry
  critical chance.
- Equipping needs item level <= player level + 2.
- Selecting the weapon in the hotbar equips it, as with any weapon.

### In combat

- Normal attacks go through the `player_strike` reducer. Every weapon kind has
  its own three-hit combo (`weapon_swing`): the first two hits are cones in
  front of the player, the last one is a ring around the player that is
  stronger and staggers. A swing hits every enemy in its area.
- **Weight:** the axe is heavy (axe, pickaxe and shovel are). Its swings recover
  more slowly, push enemies farther and break their guard 1.5 times faster.
- **Reach:** the sickle's cone is 6.2 units long against 5.0 for the axe and 4.6
  for the sword. `range_hexes` only helps the client choose which enemy the
  click or gamepad aims at.
- **Frost:** each hit of a Frost weapon, skills included, slows the enemy to 60%
  of its speed for 2 s (85% for lair and world bosses). The enemy turns blue
  while slowed. The other special materials have their own effects; see spec 033.
- Each has three skills of its own, unlocked by mastery: axe `Machadada`,
  `Redemoinho`, `Fúria do Lenhador`; sickle `Ceifar`, `Gancho`,
  `Colheita Sangrenta` (heals 10% of life).

### Outside combat

- The best axe owned, equipped or not, cuts scenery trees faster: each chop
  counts as 2 hits with Wood or Copper and 3 from Iron up (3 are needed, 1 per
  chop without an axe). It also gives a chance of +1 Wood, 10% per tier.
- The best sickle owned gives a chance of one more unit when harvesting a crop
  and of one more Fiber from grass: 25% for Wood plus 8% per tier, so 73% for
  Frost.
- The harvest action plays the sickle animation whatever the player owns.

### Art and sound

- Each of the five characters has `Axe.png` and `Sickle.png` (192×96, 6 frames
  × 3 views), played once per strike at 0.07 s per frame. Other players see
  the matching animation too.
- Icons are the left 16×16 cell of `3._Iron/Axe.png` and `7._Frost/Sickle.png`,
  loaded by the same loop as every other weapon icon.
- The axe uses the heavy swing sound, the sickle the blade sound.

## Where it lives

- `crates/idlecore-core/src/player_combat.rs`: `WeaponAnim`, `WEA_KINDS`,
  `WEA_MATERIALS`, `weapons()`, `weapon()`
- `crates/idlecore-core/src/crafting/recipes.rs`: recipes `iron_axe` and
  `frost_sickle`; `materials.rs`: levels, `Effect::Chill`, `chop_power`,
  `reap_pct`; `crafting.rs`: `required_level`;
  `professions.rs`: `requirement`
- `crates/idlecore-core/src/action_combat.rs`: `weapon_class`, `weapon_swing`, `is_heavy`,
  `roll_gear`; `zones.rs`: `gear_level_ok`
- `crates/idlecore-core/src/skills/catalog.rs`: axe and sickle skills
- `crates/idlecore-server/src/combat/attack.rs`: `player_strike`,
  `equip_weapon`; `loot.rs`: drops and `equip`; `crafting.rs`: `check_craft`,
  `chop_scenery`
- `crates/idlecore-client/src/skins/`: `sheet_paths`, `AttackAnim::of_weapon`,
  `start_attack`, `animate_remote_skins`
- `crates/idlecore-client/src/net/td/combat_hud.rs`: `td_combat_input`,
  `fire_player_strike`; `pad/mod.rs`: gamepad aim
- `crates/idlecore-client/src/world_floor/props.rs` and `inventory/icons.rs`:
  icons; `inventory/equip.rs`: hotbar equip; `net/forge.rs`: recipe window;
  `audio/cues.rs`: `swing_cue`

## Differences from the original spec

| Original | Today |
|---|---|
| Table of 8 weapons, new tiers 6 and 7 | Changed: 71 weapons; ids 13 and 57 |
| Iron Axe 26 damage, hardest hit in the set | Changed: 16 base damage; many weapons hit harder |
| Frost Sickle 20 damage | Same value |
| Cooldown of 2 s and 1 s | Changed: each kind has its own combo timing; the number is not used |
| Sickle reaches 2 hexes, to fight at a distance | Changed: its cone is 1.2 units longer than the one of the axe |
| Iron Axe costs 5 Metal Part + 8 Wood | Changed: 3 Iron Ingot + 2 Stick at an Anvil, with requirements |
| Frost Sickle costs 6 Metal Part + 6 Bone + 10 Grass | Changed: 3 Gold Ingot + 1 Ancient Ice + 12 SlimeGel at an Anvil |
| First "purchase" grants the item through `equip_weapon` | Changed: `equip_weapon` only equips an owned piece |
| Forge lists every weapon automatically | Changed: it lists the recipes the player knows |
| Dedicated `ICON_IRON_AXE` / `ICON_FROST_SICKLE` | Changed: generic icon loop, same art |
| Bow is the only weapon with ammo | Same rule, now for all bows |

## Acceptance criteria

- [x] Axe and sickle families have their own animation, damage and weight
  (`weapon_table_matches_the_spec_sheet`)
- [x] Only bows use ammo (`weapon_table_matches_the_spec_sheet`)
- [x] The Iron Axe can be crafted, and its recipe gives the right weapon
  (`weapon_outputs_exist`)
- [x] The Frost Sickle can be obtained, as loot (`roll_gear`;
  `gear_rolls_are_valid_and_rarity_scales` covers rolls in general, not this
  weapon)
- [x] The Frost Sickle can be crafted, and its recipe can be learned
  (`weapon_outputs_exist`,
  `every_material_up_to_obsidian_can_be_learned_from_a_boss_of_its_level`)
- [x] Striking plays the animation of the equipped weapon, for the player and
  for others (confirmed in code; no dedicated test)
- [x] Icon files exist for every weapon (test in `world_floor/mod.rs`)
- [x] Axe and sickle have different swing sounds (test in `audio/mod.rs`)
- [x] The sickle hits farther than the axe
  (`the_sickle_reaches_farther_than_the_sword`; the axe uses the sword's cone)
- [x] Frost slows the enemy for a moment, and bosses resist
  (`only_special_materials_have_an_effect`, `chill_wears_off_and_bosses_resist`)
- [x] Owning a sickle increases the harvest
  (`tools_get_better_with_their_material`)

## Dúvidas

**D1. A foice deve alcançar mais longe que as outras armas?**
Hoje a ficha dela diz alcance 2, mas o golpe atinge a mesma área do machado e da
espada. O número só ajuda a mira a escolher o inimigo.
- (a) Sim: aumentar a área do golpe da foice, já que essa era a ideia original (recomendado)
- (b) Não: manter igual e tirar o alcance da ficha, para não enganar

**Resposta:** (a). Sim, a foice alcança mais longe. _(2026-12-23)_

**D2. O jogador deve poder fabricar foices?**
Hoje não há receita de foice de nenhum material; ela só aparece como item caído
de inimigos. Espada, machado, picareta e arco têm receita de madeira a ouro.
- (a) Sim, de madeira a ouro como as outras; a de gelo continua só como item encontrado (recomendado)
- (b) Sim, e também uma receita própria para a Foice de Gelo
- (c) Não: foice é só item encontrado

**Resposta:** (b). Sim, em todos os materiais, inclusive a de gelo (vale a regra de [033, D1](../033-weapons-armor-matrix/spec.md)). _(2026-12-23)_

**D3. A foice deve ajudar na colheita da fazenda?**
Hoje ter um machado acelera o corte de árvores, mas ter uma foice não muda nada
na colheita, embora a animação de colher seja a da foice.
- (a) Sim: dar um bônus pequeno, como chance de colher uma unidade a mais (recomendado)
- (b) Não: foice é só arma

**Resposta:** (a). Sim, a foice colhe mais. _(2026-12-23)_

**D4. A Foice de Gelo deve ter efeito de gelo?**
Hoje "gelo" é só o nome do material, a cor do ícone e o dano maior. Vale o mesmo
para Carmesim, Sombra e Fada.
- (a) Sim: cada material especial ganha um efeito próprio, começando por gelo que deixa o inimigo lento (recomendado)
- (b) Não: material muda só o dano

**Resposta:** (a). Sim, cada arma de material especial tem um efeito. _(2026-12-23)_
