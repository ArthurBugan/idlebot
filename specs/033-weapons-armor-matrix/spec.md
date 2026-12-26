# Spec 033 — Full weapons & armor ladder (RPG-icons matrix) + armor defense

> **Objective:** define every weapon and armour piece in the game: the
> 7 kinds × 10 materials ladder, how each piece is obtained, and how its
> numbers feed damage and defence.

**Status:** Implemented
**Reviewed against code:** 2026-12-25

All 70 matrix weapons and 40 matrix armour pieces exist as items with icons and
can be owned and worn. Every weapon and every armour piece except the Wood
armour can be crafted; all can drop from enemies.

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

| Kind (index) | Ids | Base damage by tier | Combat class | Heavy |
|---|---|---|---|---|
| Sword (0) | 1–10 | 8 + 2m (8…26) | Arc | no |
| Axe (1) | 11–20 | 12 + 2m (12…30) | Arc | yes |
| Pickaxe (2) | 21–30 | 9 + 2m (9…27) | Thrust | yes |
| Hoe (3) | 31–40 | 7 + 2m (7…25) | Thrust | no |
| Shovel (4) | 41–50 | 9 + 2m (9…27) | Arc | yes |
| Sickle (5) | 51–60 | 8 + 2m (8…26) | Reap | no |
| Bow (6) | 61–70 | 6 + 2m (6…24) | Ranged | no |

- Each kind has its own three-hit combo (`weapon_swing`): shape, reach, damage
  multiplier and recovery of each hit. The class only picks the special attack.
  See 037.
- Heavy kinds (axe, pickaxe, shovel) recover more slowly, push farther and
  break an enemy's guard 1.5 times faster. `cd_secs` is not used by the strike.
- The Bow uses 1 `Arrow` per normal shot and refuses to fire without one.
- `range_hexes` (Hoe/Sickle 2, Bow 3, others 1) does not set real reach. The
  client uses it only for click and gamepad aim assistance.
- The `cost` lists on the core weapon and armour tables, `ARROW_COST` and
  `ARROW_BATCH_CAP` are not charged anywhere; real costs are the recipes below.

### Material effects

Weapons of the last five materials have an effect, in basic strikes and skills.
The item description and the recipe show it.

| Material | Effect |
|---|---|
| Crimson | heals 4% of the damage dealt by the swing, at least 1 and at most 3% of maximum life |
| Frost | slows each enemy hit to 60% of its speed for 2 s (85% for lair and world bosses) |
| Shadow | ×1.3 damage against enemies at 30% life or less |
| Fairy | returns 3 stamina per swing that hits |
| Obsidian | 15% chance of ×1.6 damage on each enemy hit |

Wood to Platinum have no effect. Armour and charms have none.

### Equipment slots and gear pieces

Six slots: weapon, helmet, chestplate, leggings, boots, charm. Each owned piece
is its own row in the `gear` table, with rarity, item level and four bonuses:
damage, defence, life, critical chance. Only equipped pieces count.

- Equipping replaces the piece in that slot. It requires
  `item level <= player level + 2`.
- A crafted piece is equipped automatically if its slot is empty. A picked-up
  piece is not.
- At most 40 unequipped pieces (`GEAR_BAG_CAP`) can be held for ground pickup to
  work; with 40, gear stays on the ground and the client warns the player.
  Crafting does not check this limit.
- `toss_item` throws a stack or an unequipped piece on the ground, just out of
  the player's own pickup reach. It stays 10 minutes, anyone can take it at
  once, and the owner after 5 seconds. Locked, worn and upgraded pieces are
  refused, and so is a 41st tossed item on the ground. Taking a tossed item
  back gives no arrows, no recipe discovery and no rare find announcement.
- Salvaging destroys the piece and returns `1 + 2 × rarity + item level / 4`
  Bone, plus `rarity` MetalPart when Rare or better. Locked pieces are refused.
- Dying does not drop gear. Gear can be sold on the market and sent between players ([048](../048-letters-and-gear-trade/spec.md)).

### Crafted pieces

110 recipes make equipment (70 weapons, 40 armour). A recipe must be known and
needs its station; levels are player levels.

A crafted piece has the item level of its material and the same bonus formulas
as a dropped piece of that level (see "Dropped pieces"). Leather is item level 3.
The Common values are:

| Material | Level | Smithing | Weapon bonus damage | Defence: helmet, legs, boots / chest | Set defence | Life per armour piece |
|---|---|---|---|---|---|---|
| Leather | 3 | – | – | 2 / 4 | 10 | 11 |
| Wood | 1 | – | 3 | – | – | – |
| Copper | 8 | – | 7 | 4 / 7 | 19 | 21 |
| Iron | 18 | 5 | 13 | 7 / 13 | 34 | 41 |
| Gold | 30 | 12 | 20 | 11 / 20 | 53 | 65 |
| Platinum | 36 | 18 | 24 | 12 / 24 | 60 | 77 |
| Crimson | 42 | 24 | 27 | 15 / 28 | 73 | 89 |
| Frost | 47 | 30 | 30 | 16 / 32 | 80 | 99 |
| Shadow | 52 | 36 | 33 | 18 / 35 | 89 | 109 |
| Fairy | 56 | 42 | 36 | 19 / 38 | 95 | 117 |
| Obsidian | 60 | 48 | 38 | 21 / 41 | 104 | 125 |

The bonus damage is added to the ladder's base damage. The defence written in
each recipe is only a minimum; the values above are always higher or equal.

Rarity is rolled at each craft and depends on the Smithing level `s`:
Rare 8% + 0.7% × s, Epic 0.5% + 0.2% × s, Legendary 0.1% for every 5 levels.
At Smithing 50 that is 43%, 10.5% and 1%.

Ingredients up to Gold:

| Weapon | Station | Ingredients |
|---|---|---|
| Wood Sword | Hand | 4 Stick, 1 Rope |
| Wood Pickaxe / Wood Axe | Workbench | 3 Stick, 3 Pebble, 1 Rope |
| Wood Hoe | Workbench | 3 Stick, 1 Rope |
| Wood Shovel | Workbench | 3 Stick, 2 Pebble |
| Wood Sickle | Workbench | 3 Stick, 2 Pebble, 1 Rope |
| Wood Bow | Workbench | 4 Stick, 2 Rope |
| Copper Sword / Pickaxe / Axe | Anvil | 3 Copper Ingot, 2 Stick |
| Copper Hoe / Shovel / Sickle | Anvil | 2 Copper Ingot, 2 Stick |
| Copper Bow | Anvil | 2 Copper Ingot, 3 Stick, 2 Rope |
| Iron Sword | Anvil | 3 Iron Ingot, 1 Leather, 1 Stick |
| Iron Pickaxe / Axe | Anvil | 3 Iron Ingot, 2 Stick |
| Iron Hoe / Shovel / Sickle | Anvil | 2 Iron Ingot, 2 Stick |
| Iron Bow | Anvil | 2 Iron Ingot, 3 Stick, 2 Rope, 2 Feather |
| Gold Sword | Anvil | 3 Gold Ingot, 1 Iron Ingot, 1 Leather |
| Gold Pickaxe / Axe | Anvil | 3 Gold Ingot, 1 Iron Ingot, 2 Stick |
| Gold Hoe / Shovel / Sickle | Anvil | 2 Gold Ingot, 1 Iron Ingot, 2 Stick |
| Gold Bow | Anvil | 2 Gold Ingot, 1 Iron Ingot, 2 Rope, 3 Feather |

Armour ingredients (helmet / chest / legs / boots):

- Leather: 3 / 6 / 4 / 3 Leather and 1 / 2 / 1 / 0 Rope.
- Copper and Iron: 4 / 7 / 5 / 3 ingots and 1 / 2 / 1 / 1 Leather.
- Gold: 4 / 7 / 5 / 3 Gold Ingot, 1 / 2 / 1 / 1 Iron Ingot, 1 / 2 / 1 / 1 Leather.

Leather is made at the Workbench and metal armour at the Anvil. There is no
recipe for Wood armour.

Platinum to Obsidian are made at the Anvil with Gold Ingots, an extra material
and relics of one or two regions. Relics come from the chests of caves, ruins
and lairs, from lair and corruption bosses, from the boss floors of the Depths,
and sometimes from digging. The full costs are in
[022](../022-crafting/spec.md).

The first weapon, the Wood Sword, is called "Espada de madeira" in its recipe.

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
  others; life `(5 + 2 L) ×`. The material then adds `weight × m / 2` defence,
  rounded up: from 0 for Wood to 9 on an Obsidian chest and 5 on the other
  Obsidian pieces.
- Charm: damage `(1 + 0.25 L) ×`; critical chance 5 to `10 + 4 × rarity` %.
- Epic and Legendary pieces get one of 14 effects; the name is stored with an English suffix such as "of Fury" and shown in Portuguese, "… da Fúria" ([045](../045-talents-and-unique-gear/spec.md)).

### How the numbers are used

- A hit is `(weapon base + sum of gear damage) × swing multiplier × material
  effect`, doubled on a critical, then adjusted by mastery, level gap and the rules in 037. Total
  gear critical chance is capped at 60%.
- Damage taken is `damage after level gap − total defence`, minimum 1. Defence
  is the sum of equipped pieces plus quest/collection bonuses. Poison ticks do
  not go through defence.
- Gear life is added to maximum life.
- Each piece can be enhanced from +0 to +15. Weapons and charms gain damage,
  armour gains defence: `bonus × percentage + flat`, reaching 150% + 33 at +15.
  On weapons the percentage applies to the ladder's base damage plus the bonus,
  at 80% of its value, so it reaches 120% + 33 at +15.

### Weapons as tools

Kind matters outside combat, and a better material does the job better:

- **Pickaxe:** needed for Stone and ores (Copper tier for iron, Iron tier for
  gold, in high enough zones); better ones yield more.
- **Axe:** cuts trees in fewer chops and yields more wood.
- **Sickle:** gives a chance of one more unit when harvesting crops and grass.
- **Shovel:** digs special spots on the map.
- **Hoe:** needed to till; better ones open up to 4 slots at once.

The best piece owned is used, equipped or not; only the hoe must be equipped or
in hand. Numbers are in 022; farming is in 004.

### Look and interface

- Each of the 5 characters has its own strip for every weapon kind: Sword 10
  frames, Bow 7, Axe/Sickle/Pickaxe/Hoe 6, Shovel 5, played at 0.07 s per frame.
  Fists use the throwing strip. The strip is the same for every material.
- The swing trail takes the colour of the weapon's material, from Copper to
  Obsidian. Wood and Fists keep the white trail. Bow arrows are not tinted.
- All 110 matrix icons are loaded. Leather armour reuses the Wood icons.
- Worn armour recolours the character in the piece's material, per body part,
  for the local player (all animations) and other players (idle and walk).
- The crafting tab lists only known recipes, grouped by station, with weapon
  damage and effect or minimum armour defence, and the item level. The bag has six equipment slots; right-click equips
  or removes, Shift + right-click salvages. Selecting a weapon in the hotbar
  equips it.
- `C` ("Trocar de arma") goes to the next weapon in the quick bar and starts over
  after the last one.

### Old accounts

On login, matrix weapons and armour still stored as plain item stacks become
Common gear pieces. This is the only use of the 40-row core armour table's
defence values (weight × (m+1): 5 for a Wood set, 50 for an Obsidian set).

## Where it lives

- Ladder: `crates/idlecore-core/src/player_combat.rs` — `WEA_KINDS`,
  `WEA_MATERIALS`, `ARMOR_PIECES`, `weapons()`, `armors()`.
- Slots, drops, rarity: `crates/idlecore-core/src/action_combat.rs` —
  `EQUIP_SLOTS`, `roll_gear`, `roll_rarity`, `weapon_class`, `hit_damage`.
- Materials, crafted pieces, effects: `crates/idlecore-core/src/materials.rs` —
  `CRAFT_LEVELS`, `SMITH_NEEDS`, `craft_gear`, `craft_rarity`, `armor_bonus`,
  `effect_of`.
- Recipes: `crates/idlecore-core/src/crafting/recipes.rs` — `RECIPES`;
  `crafting.rs` — `required_level`; `professions.rs` — `requirement`.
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
  `skins/`, `world_floor/props.rs`, `net/td/combat_hud.rs`,
  `net/telegraph.rs` (`material_tint`).

## Differences from the original spec

| Original | Today |
|---|---|
| All 70 weapons craftable | Kept; all 70 can also drop |
| All 40 matrix armour pieces craftable | Changed: 36 (all but Wood) plus a new 4-piece Leather set; all 40 can drop |
| Weapon cost from a formula (primary + MetalPart) | Dropped: a formula remains in core, unused; real costs are recipes |
| Armour cost in Bone and Stone | Dropped: Leather, ingots and, above Gold, relics |
| Armour defence = weight × (m+1), full set 5…25 | Changed: item level formula plus a material bonus, 10…104 per Common crafted set. The original "25" was also wrong: the formula gives 50 for Obsidian |
| Defence sums all owned pieces | Changed: only equipped pieces |
| Armour bought once, re-craft refused | Changed: pieces can be crafted repeatedly |
| `craft_armor` reducer; `equip_weapon` buys the weapon | Removed / changed: crafting goes through recipes; `equip_weapon` only equips an owned piece |
| Bow range 3, Hoe/Sickle range 2 | Changed: reach comes from each kind's combo; Hoe and Sickle reach farther |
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
- [x] Crafted pieces follow their material, and Smithing raises rarity —
  `crafted_gear_follows_its_material`,
  `smithing_raises_the_chance_of_rare_pieces`.
- [x] Armour material adds defence — `armor_material_adds_defense`.
- [x] Enhancing counts the weapon's base damage —
  `upgrading_counts_the_base_damage_of_the_weapon`.
- [x] Special materials have an effect — `only_special_materials_have_an_effect`,
  `effects_change_damage_only_when_they_should`.
- [x] The swing trail shows the material —
  `the_trail_takes_the_color_of_the_material`.
- [x] Drops are valid and rarer from bosses —
  `gear_rolls_are_valid_and_rarity_scales`.
- [x] Each armour piece has its own slot — `armor_pieces_get_their_own_slots`.
- [x] Defence is subtracted from enemy hits with a minimum of 1 — `hurt_player`
  (no dedicated test found).
- [x] All 110 matrix icon files exist —
  `every_literal_model_path_exists_with_exact_case`.
- [x] Worn armour changes the look — `armor_recolors_body_but_not_skin_or_outline`.
- [x] Every material can be crafted, up to Obsidian —
  `every_material_up_to_obsidian_can_be_learned_from_a_boss_of_its_level`.
- [x] Every weapon kind can be crafted in every material — `RECIPES`.
- [x] The weapon-swap key goes through the weapons in the quick bar —
  `the_weapon_key_walks_the_quick_bar`.

## Dúvidas

**D1. Como o jogador deve conseguir os materiais acima de Ouro (Platina, Carmesim, Gelo, Sombra, Fada e Obsidiana)?**
Hoje eles só caem de inimigos; não existe minério, barra nem receita. A fabricação termina no Ouro, no nível 30, e o jogo vai até o nível 60.
- a) **(recomendado)** Criar receitas até Obsidiana, com um material próprio de cada região, dando objetivo de fabricação do nível 30 ao 60.
- b) Manter só como drop: fabricar é o começo, caçar é o fim do jogo.
- c) Receitas só para alguns materiais, com peças dos chefes.

**Resposta:** c). Receitas até Obsidiana que pedem peças de chefes, covis e Profundezas; a coleta comum não basta. _(2026-12-23)_

**D2. Peça fabricada deve competir com peça que cai de inimigo?**
Hoje a fabricada é sempre comum, nível 1 e sem bônus. Um peitoral de Ouro fabricado dá 11 de defesa; um peitoral comum de um inimigo nível 30 dá 17, mais 65 de vida.
- a) **(recomendado)** A fabricada ganha nível de item e bônus conforme o material, com chance de raridade maior pela profissão de Ferraria.
- b) Aumentar só os números fixos das receitas.
- c) Deixar como está: a fabricada é apenas um quebra-galho.

**Resposta:** a). A peça fabricada ganha nível e bônus pelo material; Ferraria aumenta a chance de raridade. _(2026-12-23)_

**D3. O material da armadura que cai deve valer alguma coisa?**
Hoje, em armadura que cai, "Obsidiana" ou "Cobre" muda só nome, ícone e cor; a defesa vem do nível e da raridade. Nas armas, o material aumenta o dano.
- a) **(recomendado)** O material também soma defesa, como nas armas.
- b) Cada material dá um efeito próprio (por exemplo, Gelo resiste a frio).
- c) Manter só visual.

**Resposta:** a). Na armadura, o material também soma defesa. _(2026-12-23)_

**D4. O aprimoramento de +1 a +15 deve aumentar também o dano base da arma?**
Hoje a porcentagem só vale para o bônus da peça. Uma arma fabricada, que tem bônus zero, ganha no máximo +33 de dano no +15; uma arma que caiu ganha isso mais 150% do bônus dela.
- a) **(recomendado)** Aplicar a porcentagem sobre dano base + bônus, revendo os números para não exagerar.
- b) Manter: aprimorar compensa mais em arma rara.

**Resposta:** a). A porcentagem vale para dano base e bônus, com os números revistos. _(2026-12-23)_

**D5. O que fazer com Foice, Enxada e Pá como armas?**
Hoje a Foice não tem receita e não serve de ferramenta. Enxada e Pá só são fabricadas em Madeira, mas as três caem em todos os materiais. O alcance maior previsto para Foice e Enxada também não vale no ataque atual.
- a) **(recomendado)** Dar identidade a cada uma: receitas em todos os materiais e uma função própria (Foice colhe melhor, Pá cava, Enxada ara mais rápido).
- b) Deixá-las só como ferramentas e tirá-las dos drops de arma.
- c) Manter como está.

**Resposta:** a). Receitas em todos os materiais e função própria para cada uma. _(2026-12-23)_

**D6. O que as teclas C e V devem fazer?**
Mesma decisão do spec 027: responda em [027, D1](../027-player-combat/spec.md).

**D7. A primeira arma do jogo é um porrete ou uma espada?**
Hoje a receita se chama "Porrete de madeira", mas o jogador recebe uma "Wood
Sword", com ícone e golpe de espada.
- a) *(recomendado)* Chamar de "Espada de madeira" na receita e na dica inicial.
  Só muda texto.
- b) Manter o porrete e criar uma arma própria, com ícone e animação novos.
- c) Deixar como está.

**Resposta:** adotada a recomendação, a confirmar _(2026-12-23)_

**D8. O material da arma deve aparecer na mão do personagem?**
Hoje todas as espadas têm o mesmo desenho no ataque, da madeira à obsidiana; o
material só aparece no ícone.
- a) *(recomendado)* Colorir a arma ou o rastro do golpe conforme o material,
  sem desenhar tudo de novo.
- b) Desenhar uma animação para cada material (muito mais arte).
- c) Deixar como está.

**Resposta:** adotada a recomendação, a confirmar _(2026-12-23)_

**D9. Armas pesadas devem ganhar mais com o bônus de dano?**
Hoje o bônus de dano do equipamento, que no fim do jogo passa de 100, é somado igual em todas as armas. Como machado, picareta e pá batem mais devagar, com muito bônus a espada causa quase 40% mais dano por segundo que o machado, e os 4 pontos de dano base a mais do machado deixam de contar.
- a) (recomendado) Ajustar o bônus pelo ritmo de cada arma, para todas ficarem parecidas em dano por segundo e se diferenciarem por área, alcance e quebra de guarda.
- b) Deixar: as pesadas compensam com o golpe final em círculo e a quebra de guarda.
- c) Aumentar só o dano base das pesadas.

**Resposta:**

**D10. O que desmontar equipamento deve devolver?**
Hoje desmontar dá só Osso (1 + 2 × raridade + nível / 4) e, se for rara ou melhor, Peças de metal. Com uma peça a cada 12 inimigos, a mochila enche de equipamento sem uso, e no fim do jogo Osso e Peça de metal servem pouco.
- a) (recomendado) Devolver também algo do nível da peça: Aprimoramento Arcano do grau da peça e, se for rara ou melhor, uma barra do material.
- b) O Ferreiro da vila compra equipamento por um pouco de ouro.
- c) Deixar como está.

**Resposta:**
