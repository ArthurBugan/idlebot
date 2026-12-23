# Spec 031 — Second weapon wave: Iron Axe + Frost Sickle

> **Objective:** two weapons that feel different from the sword, a heavy axe
> and a light sickle, each with its own attack animation and icon.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-22

Both weapons exist and work, but as two entries of the 71-weapon table, not as
special tiers 6 and 7. The Frost Sickle can only be found as loot, and the
"longer reach" of the sickle does not exist in real combat. The full weapon
list belongs to [spec 033](../033-weapons-armor-matrix/spec.md); combat rules
to [spec 037](../037-combat-rebuild/spec.md).

## Current behaviour

### The two weapons

| | Iron Axe | Frost Sickle |
|---|---|---|
| Weapon id | 13 | 57 |
| Base damage | 16 | 20 |
| `cd_secs` in the table | 2 (only marks the weapon as heavy) | 1 (light) |
| `range_hexes` in the table | 1 | 2 (see "Reach") |
| Ammo | none | none |
| Weapon mastery | Machado | Foice |

Every material has an axe and a sickle. Damage is `12 + 2 × material` for axes
and `8 + 2 × material` for sickles, material going from 0 (Wood) to 9
(Obsidian). At the same material the axe always hits 4 harder; the Frost Sickle
beats the Iron Axe only because frost is four materials above iron.

### How a player gets them

- **Iron Axe, crafted:** 3 Iron Ingot + 2 Stick at an Anvil. The player must
  know the recipe, be level 18 and have Smithing level 5. The crafted piece is
  common, with no bonus damage, and is equipped at once if the weapon slot is
  empty.
- **Iron Axe, loot:** can roll as gear of item level 1 to 8.
- **Frost Sickle, loot only:** no recipe exists for any sickle, of any
  material. It can roll as gear of item level 6 to 20; from level 21 up, drops
  are of better materials. Dropped gear also carries bonus damage and may carry
  critical chance.
- Equipping needs item level <= player level + 2.
- Selecting the weapon in the hotbar equips it, as with any weapon.

### In combat

- Normal attacks go through the `player_strike` reducer. Both weapons use the
  same swing: a cone in front of the player, with a three-hit combo whose last
  hit is larger, stronger and staggers. A swing hits every enemy in the cone.
- The only difference in swing between them is weight: the axe is heavy, so its
  recovery and commitment times are 1.35 times those of the sickle.
- **Reach:** the cone has the same size for both. `range_hexes` is used by the
  client to choose which enemy the click or gamepad aims at; it does not extend the sickle's hit area.
- Each has three skills of its own, unlocked by mastery: axe `Machadada`,
  `Redemoinho`, `Fúria do Lenhador`; sickle `Ceifar`, `Gancho`,
  `Colheita Sangrenta` (heals 10% of life).

### Outside combat

- Owning any axe, equipped or not, makes each chop on a scenery tree count as 2
  hits instead of 1 (3 are needed).
- The sickle gives no farming benefit. The harvest action plays the sickle
  animation whatever the player owns.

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
- `crates/idlecore-core/src/crafting.rs`: recipe `iron_axe`, `required_level`;
  `professions.rs`: `requirement`
- `crates/idlecore-core/src/action_combat.rs`: `weapon_class`, `combo_swing`,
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
| Cooldown of 2 s and 1 s | Changed: combo timing; the number only marks heavy or light |
| Sickle reaches 2 hexes, to fight at a distance | Not wired: same hit area as the axe |
| Iron Axe costs 5 Metal Part + 8 Wood | Changed: 3 Iron Ingot + 2 Stick at an Anvil, with requirements |
| Frost Sickle costs 6 Metal Part + 6 Bone + 10 Grass | Dropped: no recipe; loot only |
| First "purchase" grants the item through `equip_weapon` | Changed: `equip_weapon` only equips an owned piece |
| Forge lists every weapon automatically | Changed: it lists recipes, so no sickle appears |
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
- [ ] The Frost Sickle can be crafted
- [x] Striking plays the animation of the equipped weapon, for the player and
  for others (confirmed in code; no dedicated test)
- [x] Icon files exist for every weapon (test in `world_floor/mod.rs`)
- [x] Axe and sickle have different swing sounds (test in `audio/mod.rs`)
- [ ] The sickle hits farther than the axe

## Dúvidas

**D1. A foice deve alcançar mais longe que as outras armas?**
Hoje a ficha dela diz alcance 2, mas o golpe atinge a mesma área do machado e da
espada. O número só ajuda a mira a escolher o inimigo.
- (a) Sim: aumentar a área do golpe da foice, já que essa era a ideia original (recomendado)
- (b) Não: manter igual e tirar o alcance da ficha, para não enganar

**Resposta:** _(aguardando)_

**D2. O jogador deve poder fabricar foices?**
Hoje não há receita de foice de nenhum material; ela só aparece como item caído
de inimigos. Espada, machado, picareta e arco têm receita de madeira a ouro.
- (a) Sim, de madeira a ouro como as outras; a de gelo continua só como item encontrado (recomendado)
- (b) Sim, e também uma receita própria para a Foice de Gelo
- (c) Não: foice é só item encontrado

**Resposta:** _(aguardando)_

**D3. A foice deve ajudar na colheita da fazenda?**
Hoje ter um machado acelera o corte de árvores, mas ter uma foice não muda nada
na colheita, embora a animação de colher seja a da foice.
- (a) Sim: dar um bônus pequeno, como chance de colher uma unidade a mais (recomendado)
- (b) Não: foice é só arma

**Resposta:** _(aguardando)_

**D4. A Foice de Gelo deve ter efeito de gelo?**
Hoje "gelo" é só o nome do material, a cor do ícone e o dano maior. Vale o mesmo
para Carmesim, Sombra e Fada.
- (a) Sim: cada material especial ganha um efeito próprio, começando por gelo que deixa o inimigo lento (recomendado)
- (b) Não: material muda só o dano

**Resposta:** _(aguardando)_
