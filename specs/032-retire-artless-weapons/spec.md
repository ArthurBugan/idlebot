# Spec 032 — Retire art-less weapon tiers

> **Objective:** No weapon in the game may exist without its own icon and an
> attack animation for its type.
>
> **Status:** Superseded by [033 — Weapons & armor matrix](../033-weapons-armor-matrix/spec.md)
>
> **Reviewed against code:** 2026-12-22

## Current behaviour

- Wooden Club and Bone Spear, the two weapons this spec retired, do not exist.
  The short sparse list it left behind (ids 0, 3, 4, 5, 6, 7) is gone too: spec
  033 replaced it with Fists (id 0) plus 7 weapon types × 10 materials, ids
  1–70 without gaps. Names, stats and costs are in 033.
- **Ids 1 and 2 are in use again.** They now mean Wood Sword and Copper Sword.
  Any id above 70 is unknown and `equip_weapon` refuses it.
- The art rule still holds for the whole list:
  - **Icon:** each of the 70 weapons has its own image, one per material and type.
  - **Attack animation:** one sheet per *type* (Sword, Axe, Pickaxe, Hoe,
    Shovel, Sickle, Bow) for each of the 5 playable characters. Fists use the
    `Throwing_items` sheet, no longer the sword sheet.
  - The material does not change the attack animation: a Wood Sword and an
    Obsidian Sword swing with the same drawing. Only the icon differs.
- The word "club" survives in the first weapon recipe: recipe id `club`, shown
  in the crafting window and in the onboarding hint as "Porrete" (club), but the
  item it creates is a `Wood Sword`, with the sword icon and sword animation.
  The recipe itself belongs to [022](../022-crafting/spec.md).
- "Spear Goblin" is an enemy, unrelated to the retired Bone Spear.

## Where it lives

- `crates/idlecore-core/src/player_combat.rs` — `WEA_KINDS`, `WEA_MATERIALS`,
  `build_weapons`, `weapons`, `weapon`
- `crates/idlecore-core/src/crafting.rs` — `RECIPES` (recipe `club`)
- `crates/idlecore-server/src/combat/attack.rs` — `equip_weapon`
- `crates/idlecore-client/src/world_floor/props.rs` — icon loading
  (`wae_{material}_{type}`), `weapon_icons`
- `crates/idlecore-client/src/skins/mod.rs` — `sheet_paths`;
  `skins/action.rs` — `AttackAnim::of_weapon`, `frames_of`
- `crates/idlecore-client/src/onboarding.rs` — `STEPS` ("Porrete" hint)

## Differences from the original spec

| Original | Today |
|---|---|
| Remove Wooden Club and Bone Spear | Still removed |
| Six weapons with sparse ids 0, 3, 4, 5, 6, 7 | Changed: 71 entries, ids 0–70 (033) |
| Ids 1 and 2 stay unallocated, so an old saved id never picks another weapon | Dropped: ids 1–7 were reused by 033 for the first seven swords (Wood to Frost) |
| `equip_weapon(1)` and `(2)` answer "Unknown weapon tier" | Changed: both are valid ids; the player must own the weapon |
| Fists share the sword sheet | Changed: Fists use `Throwing_items` |
| Club and spear icons and hotbar entries deleted | Still true |

## Acceptance criteria

- [x] No Wooden Club or Bone Spear in the weapon list, recipes or icons.
- [x] Every weapon has an icon file (test
  `every_literal_model_path_exists_with_exact_case`).
- [x] Every weapon type has an attack sheet for all 5 characters (test
  `every_character_sheet_exists_with_exact_case`).
- [x] Every weapon a recipe creates exists in the list with the same name (test
  `weapon_outputs_exist`).
- [ ] Ids 1 and 2 stay unused — no longer true, replaced by 033.

## Dúvidas

**D1. A primeira arma do jogo é um porrete ou uma espada?**
Hoje a receita se chama "Porrete de madeira", mas o jogador recebe uma "Wood
Sword", com ícone e golpe de espada.
- a) *(recomendado)* Chamar de "Espada de madeira" na receita e na dica inicial.
  Só muda texto.
- b) Manter o porrete e criar uma arma própria, com ícone e animação novos.
- c) Deixar como está.

**Resposta:** _(aguardando)_

**D2. O material da arma deve aparecer na mão do personagem?**
Hoje todas as espadas têm o mesmo desenho no ataque, da madeira à obsidiana; o
material só aparece no ícone.
- a) *(recomendado)* Colorir a arma ou o rastro do golpe conforme o material,
  sem desenhar tudo de novo.
- b) Desenhar uma animação para cada material (muito mais arte).
- c) Deixar como está.

**Resposta:** _(aguardando)_
