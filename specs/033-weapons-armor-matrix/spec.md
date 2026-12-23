# Spec 033 — Full weapons & armor ladder (RPG-icons matrix) + armor defense

> **Objective:** define every weapon and armour piece in the game: the
> 7 kinds × 10 materials ladder, how each piece is obtained, and how its
> numbers feed damage and defence.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-22

All 70 matrix weapons and 40 matrix armour pieces exist as items with icons and
can be owned and worn. Only the lower materials can be crafted; the rest come
from enemy drops only.

This spec owns the weapon/armour list and stats. Related topics:
[037](../037-combat-rebuild/spec.md) (swings, combo, dodge, stamina),
[022](../022-crafting/spec.md) (stations, gathering),
[025](../025-enemy-overhaul/spec.md) (enemies),
[017](../017-level-progression/spec.md) (levels, XP),
[019](../019-database-schema/spec.md) (tables),
[029](../029-ui-panel-unification/spec.md) (windows).

## Current behaviour

### Weapon ladder

Materials, tier `m` = 0..9: Wood, Copper, Iron, Gold, Platinum, Crimson, Frost,
Shadow, Fairy, Obsidian. Weapon id = `kind × 10 + m + 1`; name =
`<Material> <Kind>`. With Fists (id 0, base damage 4) there are 71 entries.

| Kind (index) | Ids | Base damage by tier | Combat class | Slow swings |
|---|---|---|---|---|
| Sword (0) | 1–10 | 8 + 2m (8…26) | Arc | no |
| Axe (1) | 11–20 | 12 + 2m (12…30) | Arc | yes |
| Pickaxe (2) | 21–30 | 9 + 2m (9…27) | Thrust | yes |
| Hoe (3) | 31–40 | 7 + 2m (7…25) | Thrust | no |
| Shovel (4) | 41–50 | 9 + 2m (9…27) | Arc | yes |
| Sickle (5) | 51–60 | 8 + 2m (8…26) | Arc | no |
| Bow (6) | 61–70 | 6 + 2m (6…24) | Ranged | yes |

- Fists are Arc, not slow. "Slow" (`cd_secs >= 2`) multiplies a normal swing's
  recovery and commitment by 1.35. Swing sizes and timings come from the class;
  see 037.
- The Bow uses 1 `Arrow` per normal shot and refuses to fire without one.
- `range_hexes` (Hoe/Sickle 2, Bow 3, others 1) does not set real reach. The
  client uses it only for click and gamepad aim assistance.
- The `cost` lists on the core weapon and armour tables, `ARROW_COST` and
  `ARROW_BATCH_CAP` are not charged anywhere; real costs are the recipes below.

### Equipment slots and gear pieces

Six slots: weapon, helmet, chestplate, leggings, boots, charm. Each owned piece
is its own row in the `gear` table, with rarity, item level and four bonuses:
damage, defence, life, critical chance. Only equipped pieces count.

- Equipping replaces the piece in that slot. It requires
  `item level <= player level + 2`.
- A crafted piece is equipped automatically if its slot is empty. A picked-up
  piece is not.
- At most 20 unequipped pieces can be held for ground pickup to work; with 20,
  gear stays on the ground. Crafting does not check this limit.
- Salvaging destroys the piece and returns `1 + 2 × rarity + item level / 4`
  Bone, plus `rarity` MetalPart when Rare or better. Locked pieces are refused.
- Dying does not drop gear. The market has no path for gear.

### Crafted pieces

34 recipes make equipment (18 weapons, 16 armour). A recipe must be known and
needs its station; levels are player levels. Crafted pieces are always Common,
item level 1, with no damage, life or critical bonus.

| Weapon | Station | Ingredients |
|---|---|---|
| Wood Sword | Hand | 4 Stick, 1 Rope |
| Wood Pickaxe / Wood Axe | Workbench | 3 Stick, 3 Pebble, 1 Rope |
| Wood Hoe | Workbench | 3 Stick, 1 Rope |
| Wood Shovel | Workbench | 3 Stick, 2 Pebble |
| Wood Bow | Workbench | 4 Stick, 2 Rope |
| Copper Sword / Pickaxe / Axe | Anvil | 3 Copper Ingot, 2 Stick |
| Copper Bow | Anvil | 2 Copper Ingot, 3 Stick, 2 Rope |
| Iron Sword | Anvil | 3 Iron Ingot, 1 Leather, 1 Stick |
| Iron Pickaxe / Axe | Anvil | 3 Iron Ingot, 2 Stick |
| Iron Bow | Anvil | 2 Iron Ingot, 3 Stick, 2 Rope, 2 Feather |
| Gold Sword | Anvil | 3 Gold Ingot, 1 Iron Ingot, 1 Leather |
| Gold Pickaxe / Axe | Anvil | 3 Gold Ingot, 1 Iron Ingot, 2 Stick |
| Gold Bow | Anvil | 2 Gold Ingot, 1 Iron Ingot, 2 Rope, 3 Feather |

| Armour set | Level | Smithing | Helmet | Chest | Legs | Boots | Set defence |
|---|---|---|---|---|---|---|---|
| Leather (Workbench) | 3 | – | 1 | 3 | 2 | 1 | 7 |
| Copper (Anvil) | 8 | – | 2 | 5 | 3 | 2 | 12 |
| Iron (Anvil) | 18 | 5 | 3 | 8 | 5 | 3 | 19 |
| Gold (Anvil) | 30 | 12 | 4 | 11 | 7 | 4 | 26 |

Armour ingredients (helmet / chest / legs / boots):

- Leather: 3 / 6 / 4 / 3 Leather and 1 / 2 / 1 / 0 Rope.
- Copper and Iron: 4 / 7 / 5 / 3 ingots and 1 / 2 / 1 / 1 Leather.
- Gold: 4 / 7 / 5 / 3 Gold Ingot, 1 / 2 / 1 / 1 Iron Ingot, 1 / 2 / 1 / 1 Leather.

Metal weapons use the level and Smithing requirements of their material; Wood
weapons require level 1. There is no recipe for any Sickle, for a Hoe or Shovel
above Wood, for Wood armour, or for anything from Platinum to Obsidian.

Arrows: 3 Stick + 1 Pebble + 1 Feather → 6, or 3 Stick + 1 Bone + 1 Feather → 8,
both at the Workbench. Picking up a bow also gives 20 arrows.

### Dropped pieces

Chance of gear per kill: 8% for a normal enemy, always 1 piece for an elite,
2 pieces for a Big Slime, 1 piece per contributor for a world or site boss.
(`GEAR_DROP_PCT = 30` in core is not used.)

- Type: 45% weapon (any of the 7 kinds), 40% armour (any of the 4 pieces),
  15% charm.
- Material tier: `item level / 3 + rarity + (0 or 1)`, capped at Obsidian.
  Item level is the enemy's level. Common Obsidian starts at item level 24.

| Rarity | Multiplier | Normal | Elite | Bosses and Big Slime |
|---|---|---|---|---|
| Common | ×1.0 | 46% | 18% | 0% |
| Rare | ×1.4 | 40% | 52% | 54% |
| Epic | ×1.9 | 12% | 24% | 36% |
| Legendary | ×2.6 | 2% | 6% | 10% |

Bonuses, with L = item level and × = rarity multiplier, rounded:

- Weapon: damage `(2 + 0.6 L) ×`, added to the ladder's base damage. Rare or
  better also gets critical chance: 3–9% Rare, 3–12% Epic, 3–15% Legendary.
- Armour: defence `weight × (1 + 0.25 L) ×`, weight 2 for chest and 1 for the
  others; life `(5 + 2 L) ×`. Material does not change these numbers: on dropped
  armour it is only the name, icon and colour.
- Charm: damage `(1 + 0.25 L) ×`; critical chance 5 to `10 + 4 × rarity` %.
- Epic and Legendary names get an English suffix such as "of Fury".

### How the numbers are used

- A hit is `(weapon base + sum of gear damage) × swing multiplier`, doubled on
  a critical, then adjusted by mastery, level gap and the rules in 037. Total
  gear critical chance is capped at 60%.
- Damage taken is `damage after level gap − total defence`, minimum 1. Defence
  is the sum of equipped pieces plus quest/collection bonuses. Poison ticks do
  not go through defence.
- Gear life is added to maximum life.
- Each piece can be enhanced from +0 to +15. Weapons and charms gain damage,
  armour gains defence: `bonus × percentage + flat`, reaching 150% + 33 at +15.
  The percentage applies to the piece's own bonus, not to the ladder's base
  damage, so a crafted weapon (bonus 0) gains only the flat part.

### Weapons as tools

Kind matters outside combat. A pickaxe is needed for Stone and ores (Copper tier
for iron, Iron tier for gold, in high enough zones), an axe speeds up or enables
wood cutting, and a hoe is needed to till. The piece only has to be owned, not
equipped. Sickle and Shovel have no tool requirement attached. See 022 and 004.

### Look and interface

- Each of the 5 characters has its own strip for every weapon kind: Sword 10
  frames, Bow 7, Axe/Sickle/Pickaxe/Hoe 6, Shovel 5, played at 0.07 s per frame.
  Fists use the throwing strip.
- All 110 matrix icons are loaded. Leather armour reuses the Wood icons.
- Worn armour recolours the character in the piece's material, per body part,
  for the local player (all animations) and other players (idle and walk).
- The crafting tab lists only known recipes, grouped by station, with weapon
  damage or armour defence. The bag has six equipment slots; right-click equips
  or removes, Shift + right-click salvages. Selecting a weapon in the hotbar
  equips it.
- `C` ("Trocar de arma") and `V` ("Arma do próximo nível") still use the old
  ownership mask, which the server always creates as 0. In practice `C` removes
  the current weapon; `V` only tries weapon ids 1 to 5, the first five swords.

### Old accounts

On login, matrix weapons and armour still stored as plain item stacks become
Common gear pieces. This is the only use of the 40-row core armour table's
defence values (weight × (m+1): 5 for a Wood set, 50 for an Obsidian set).

## Where it lives

- Ladder: `crates/idlecore-core/src/player_combat.rs` — `WEA_KINDS`,
  `WEA_MATERIALS`, `ARMOR_PIECES`, `weapons()`, `armors()`.
- Slots, drops, rarity: `crates/idlecore-core/src/action_combat.rs` —
  `EQUIP_SLOTS`, `roll_gear`, `roll_rarity`, `weapon_class`, `hit_damage`.
- Recipes: `crates/idlecore-core/src/crafting.rs` — `RECIPES`,
  `required_level`; `professions.rs` — `requirement`.
- Enhancement: `crates/idlecore-core/src/upgrade.rs`,
  `crates/idlecore-server/src/upgrade.rs`.
- Server gear: `crates/idlecore-server/src/loot.rs` — `on_roamer_kill`,
  `boss_rewards`, `pickup_pass`, `equip`, `salvage`, `refresh_stats`,
  `migrate_legacy`; `crafting.rs` — `grant_piece`; `storage.rs` — `craft_many`.
- Server combat: `crates/idlecore-server/src/combat/attack.rs` —
  `player_strike`, `resolve_swing_at`, `equip_weapon`; `combat/vitals.rs` —
  `player_defense`; `roam.rs` — `hurt_player`.
- Tables `gear` and `gear_upgrade`:
  `crates/idlecore-server/src/types/player_tables.rs`.
- Client: `crates/idlecore-client/src/` — `inventory/equip.rs`,
  `inventory/icons.rs`, `net/forge.rs`, `upgrade_ui.rs`, `armor_look.rs`,
  `skins/`, `world_floor/props.rs`, `net/td/combat_hud.rs`.

## Differences from the original spec

| Original | Today |
|---|---|
| All 70 weapons craftable | Changed: 18 have a recipe; all 70 can drop |
| All 40 matrix armour pieces craftable | Changed: 12 (Copper, Iron, Gold) plus a new 4-piece Leather set; all 40 can drop |
| Weapon cost from a formula (primary + MetalPart) | Dropped: a formula remains in core, unused; real costs are recipes |
| Armour cost in Bone and Stone | Dropped: Leather and ingots |
| Armour defence = weight × (m+1), full set 5…25 | Changed: recipe values (7…26 per set) or drop formula. The original "25" was also wrong: the formula gives 50 for Obsidian |
| Defence sums all owned pieces | Changed: only equipped pieces |
| Armour bought once, re-craft refused | Changed: pieces can be crafted repeatedly |
| `craft_armor` reducer; `equip_weapon` buys the weapon | Removed / changed: crafting goes through recipes; `equip_weapon` only equips an owned piece |
| Bow range 3, Hoe/Sickle range 2 | Not wired in the live attack; reach comes from the weapon class |
| Forge lists 71 weapons and 40 armour rows | Changed: only known recipes, by station |
| Armour is passive, with no visual | Changed: worn armour recolours the character |
| No Staff, Fishing Rod or Watering Can weapons | Kept: rod and can are tools, no Staff exists |

## Acceptance criteria

Confirmed by reading the code; tests are named but were not run in this review.

- [x] 71 weapons with the damage ladder above —
  `weapon_table_matches_the_spec_sheet`.
- [x] 40 matrix armour pieces with unique names —
  `armor_table_grants_flat_defense`.
- [x] Every weapon recipe matches a ladder weapon — `weapon_outputs_exist`.
- [x] Every recipe ingredient can be obtained — `every_input_is_obtainable`.
- [x] Leather-to-Gold progression is reachable — `bare_hands_to_gold_gear`.
- [x] Drops are valid and rarer from bosses —
  `gear_rolls_are_valid_and_rarity_scales`.
- [x] Each armour piece has its own slot — `armor_pieces_get_their_own_slots`.
- [x] Defence is subtracted from enemy hits with a minimum of 1 — `hurt_player`
  (no dedicated test found).
- [x] All 110 matrix icon files exist —
  `every_literal_model_path_exists_with_exact_case`.
- [x] Worn armour changes the look — `armor_recolors_body_but_not_skin_or_outline`.
- [ ] Every material can be crafted (stops at Gold).
- [ ] Every weapon kind can be crafted (no Sickle; Hoe and Shovel only in Wood).
- [ ] The weapon-swap keys cycle through owned weapons.

## Dúvidas

**D1. Como o jogador deve conseguir os materiais acima de Ouro (Platina, Carmesim, Gelo, Sombra, Fada e Obsidiana)?**
Hoje eles só caem de inimigos; não existe minério, barra nem receita. A fabricação termina no Ouro, no nível 30, e o jogo vai até o nível 60.
- a) **(recomendado)** Criar receitas até Obsidiana, com um material próprio de cada região, dando objetivo de fabricação do nível 30 ao 60.
- b) Manter só como drop: fabricar é o começo, caçar é o fim do jogo.
- c) Receitas só para alguns materiais, com peças dos chefes.

**Resposta:** _(aguardando)_

**D2. Peça fabricada deve competir com peça que cai de inimigo?**
Hoje a fabricada é sempre comum, nível 1 e sem bônus. Um peitoral de Ouro fabricado dá 11 de defesa; um peitoral comum de um inimigo nível 30 dá 17, mais 65 de vida.
- a) **(recomendado)** A fabricada ganha nível de item e bônus conforme o material, com chance de raridade maior pela profissão de Ferraria.
- b) Aumentar só os números fixos das receitas.
- c) Deixar como está: a fabricada é apenas um quebra-galho.

**Resposta:** _(aguardando)_

**D3. O material da armadura que cai deve valer alguma coisa?**
Hoje, em armadura que cai, "Obsidiana" ou "Cobre" muda só nome, ícone e cor; a defesa vem do nível e da raridade. Nas armas, o material aumenta o dano.
- a) **(recomendado)** O material também soma defesa, como nas armas.
- b) Cada material dá um efeito próprio (por exemplo, Gelo resiste a frio).
- c) Manter só visual.

**Resposta:** _(aguardando)_

**D4. O aprimoramento de +1 a +15 deve aumentar também o dano base da arma?**
Hoje a porcentagem só vale para o bônus da peça. Uma arma fabricada, que tem bônus zero, ganha no máximo +33 de dano no +15; uma arma que caiu ganha isso mais 150% do bônus dela.
- a) **(recomendado)** Aplicar a porcentagem sobre dano base + bônus, revendo os números para não exagerar.
- b) Manter: aprimorar compensa mais em arma rara.

**Resposta:** _(aguardando)_

**D5. O que fazer com Foice, Enxada e Pá como armas?**
Hoje a Foice não tem receita e não serve de ferramenta. Enxada e Pá só são fabricadas em Madeira, mas as três caem em todos os materiais. O alcance maior previsto para Foice e Enxada também não vale no ataque atual.
- a) **(recomendado)** Dar identidade a cada uma: receitas em todos os materiais e uma função própria (Foice colhe melhor, Pá cava, Enxada ara mais rápido).
- b) Deixá-las só como ferramentas e tirá-las dos drops de arma.
- c) Manter como está.

**Resposta:** _(aguardando)_

**D6. O que as teclas C e V devem fazer?**
Mesma decisão do spec 027: responda em [027, D1](../027-player-combat/spec.md).
