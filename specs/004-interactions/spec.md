# Spec 004: Basic Interactions (Plant, Harvest, Clean)

> **Objective:** let players till soil, plant, water and harvest crops, and clean polluted tiles, with every rule checked by the server.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-22

One thing keeps this from being "Implemented": the game client cannot start tilling with a crafted hoe. Cleaning pollution was removed on 2026-12-23; the mentions of it below are history (see [039](../039-corruption/spec.md)).

## Current behaviour

### What a player can do today

| Action | Server rule | Reachable in the Bevy client? |
|---|---|---|
| Till soil | works | **No** with a crafted hoe (see below) |
| Plant, water, harvest a plot | works | Yes, but only on soil that is already tilled |
| Plant grass from fibre | works | Yes |
| Plant a tree from a seed | works | Only from the debug panel (F1 or Z) |
| Plant one crop on a whole tile (old system) | works | No; only harvesting an old one |

**Why tilling does not start:** the client sends `till` only when the active hotbar item is named exactly `Hoe`. A crafted hoe is a weapon ("Wood Hoe"), stored in the hotbar as `gear:<id>`, and it leaves the hotbar while equipped. No recipe or drop gives a plain `Hoe`. The server itself accepts any owned hoe.

### Rules shared by till, plant, water, harvest and clean

- The interaction key is **T** (remappable), the touch button, or **A** on a gamepad. It acts on the slot under the cursor, or under the player when there is no usable cursor position.
- A tile is about 17.32 m wide and holds 4 x 4 slots. Each slot can be one plot.
- Range: the player's own tile or one of the 8 around it. The slot outline is green in range and grey out of range.
- Cooldown: 1 second between actions (`ACTION_COOLDOWN_SECS` in the server), measured in whole seconds. The hotbar shows a 5-second countdown instead, because the client uses a different constant in core; the server accepts the next action after 1 second.
- The server validates everything. A refused action changes nothing.
- T first serves other nearby things (reviving, chests, village places, beds, objects, forage, trees). Holding food, a scroll, a fishing rod or a tool also takes priority over harvesting.

### Farming cycle (one slot)

1. **Till.** Needs any hoe in the player's possession. Allowed on Grass, Forest, Grassland, TropicalRainforest, Tundra, Taiga and Desert. Refused on polluted tiles, buildings, villages, ancient places and soil already tilled. Costs 4 stamina (base) and gives 2 XP.
2. **Plant.** Needs tilled, empty soil and 1 seed; no gold. A named seed grows that crop. The generic `Seed` grows a random crop from the terrain's list. Costs 2 stamina (base) and gives 5 XP.
3. **Water.** Growth starts only here. In the client the player must hold the `WateringCan`; the server does not check for it. It has no water level and never runs out. No stamina cost; gives 1 XP. One watering is enough. Watering a growing crop is refused; watering a ripe one starts its growth again.
4. **Harvest.** Only the player who planted can harvest. Gives **15 gold and 10 XP** for every crop, plus 1 to "max yield" units of the crop. There is a 45% chance of getting named seeds back: 1 + half the units, rounded down. The Farming profession can double the units (chance = level x 1.5%, rounded down).

After the harvest the soil stays tilled and can be planted again without a hoe. Tilled soil never reverts, crops never wither, and a tilled slot blocks building.

XP above is the base amount; rested bonus and levels are in [017](../017-level-progression/spec.md). Till, plant, water and harvest also raise the Farming profession by 2 points per base XP. Harvests count for quests and the collection book. Stamina is owned by [037](../037-combat-rebuild/spec.md).

### Crops (`CROPS` in `farming.rs`)

| Crop | Growth after watering | Max yield | Healing when eaten raw |
|---|---|---|---|
| Wheat | 15 min | 3 | not edible |
| Carrot | 20 min | 2 | 5 |
| Onion | 20 min | 2 | 3 |
| Potato | 25 min | 3 | 4 |
| Beetroot | 25 min | 2 | 4 |
| Cabbage | 30 min | 1 | 6 |
| Strawberry | 30 min | 3 | 6 |
| Rice | 30 min | 3 | not edible |
| Tomato | 35 min | 3 | 5 |
| Blueberry | 40 min | 3 | 6 |
| Corn | 40 min | 2 | 4 |
| Pumpkin | 60 min | 1 | 8 |

What the generic `Seed` can become:

| Terrain | Crops |
|---|---|
| Grass | Wheat, Carrot, Potato, Cabbage, Onion |
| Grassland | Wheat, Corn, Tomato, Pumpkin |
| Forest | Strawberry, Blueberry, Potato, Onion |
| TropicalRainforest | Rice, Tomato, Strawberry, Corn |
| Taiga, Tundra | Potato, Cabbage, Beetroot |
| Desert | Corn, Tomato, Onion |

Where seeds come from, tool recipes and cooking are in [022](../022-crafting/spec.md).

### Trees and grass as world objects

- **Tree:** 1 `Seed`, ripe in 600 s, 1 XP.
- **Grass:** 1 `Fiber`, ripe in 75 s, 1 XP. Hold fibre and press T on a free slot.
- Both use the same range, cooldown and seven terrains, need a free slot, and are limited to 6 objects per tile. They cost no stamina and anyone can gather them. Gathering rules are in 022.

### Cleaning

- Needs a polluted tile and 20 gold. The 20 gold come back at once, so the net cost is 0.
- Gives 15 XP, 10 eco points and +10 tile eco rating (maximum 100).
- New tiles are always created clean. The hourly job can pollute only a tile that was cleaned before, has gone 48 h without interaction and has a rating below 50. No code creates the first pollution, so only tiles already polluted in the database can be cleaned.

Eco points and rating belong to [020](../020-eco-points/spec.md).

### Old whole-tile planting (legacy)

The `plant` and `harvest` reducers still exist: one plant per tile, on Grass or Forest only, paid in gold.

| Type | Cost | Growth |
|---|---|---|
| Wheat | 10 G | 1 h |
| Corn | 15 G | 1.5 h |
| Sunflower | 20 G | 2 h |
| Tree | 50 G | 6 h |
| RareHerb | 100 G | 12 h |

The other crops of the table above are accepted too, for 10 G and their normal growth time. Planting gives 5 XP and harvesting 15 G + 10 XP, with no crop item. `Tree` also gives eco points (5 on planting, 2 on harvest). The Bevy client never calls `plant`; only the `e2e` test program does. The client can still harvest such a plant with T or the debug panel.

### Growth and feedback

- Ripeness is computed from timestamps, so crops grow while everyone is offline. The 10-second `plant_growth_tick` does not grow anything: it logs a count of ripe legacy plants and clears regrown stumps.
- Plots show dry or wet soil and the crop's own growth frames. Legacy plants and polluted tiles show simple coloured shapes.
- Till, plant, water, harvest and clean each have a character animation and sounds. Errors appear as a short on-screen message, some of them still in English.

## Where it lives

- Rules and crop data: `crates/idlecore-core/src/farming.rs` (`CROPS`, `wild_pool`, `harvest_yield`, `stage_of`)
- Server logic: `crates/idlecore-server/src/interactions.rs` (`till`, `plant_plot`, `water_plot`, `harvest_plot`, `clean`, `plant_at`, `harvest`)
- Reducers: `crates/idlecore-server/src/reducers/farming.rs` and `reducers/gathering.rs`
- Trees and grass: `crates/idlecore-server/src/objects/planting.rs`
- Constants: `crates/idlecore-server/src/types/mod.rs`; `HexTile`, `Plant`, `PlotState` in `types/world_tables.rs`
- Re-pollution: `crates/idlecore-server/src/eco.rs` (`hourly_eco_tick`)
- Client input: `crates/idlecore-client/src/net/plugin/interact.rs` (`interact_key_press`); target slot in `world_floor/action_box.rs`; debug buttons in `net/hud.rs`
- Client visuals and sound: `crates/idlecore-client/src/world_floor/plants.rs`, `skins/action.rs`, `audio/cues.rs`
- Unused by the game: the plant, harvest and clean functions in `crates/idlecore-core/src/actions.rs`, and all of `plant.rs`. They have different numbers and only their own tests call them.

## Differences from the original spec

| Original | Today |
|---|---|
| Plant costs 10 G, gives 5 XP | Changed: costs 1 seed, needs tilled soil, still 5 XP. Gold cost remains only in the legacy reducer |
| Harvest gives 15 G + 10 XP | Kept, plus crop items and possible seeds; only the planter can harvest |
| Clean costs 20 G, returns 20 G, gives 15 XP | Kept in the server, but no new pollution appears |
| One plant per tile | Changed: up to 16 plots per tile |
| Range 1 tile of 10 m | Changed: same or neighbouring tile, about 17.32 m each |
| Cooldown under 100 ms | Changed: 1 second |
| Wheat 30 s, Tree 120 s, RareHerb 300 s | Changed: 12 crops, 15 to 60 min; planted trees take 10 min |
| Different plants with different rewards | Partly: items, yield and time differ; gold and XP are the same for all |
| Rare herb as a plant type | Not wired: legacy reducer only |
| Click or key to interact | Key, touch or gamepad button; a click does not farm |
| Plants as simple shapes | Changed: crops have growth art |

## Acceptance criteria

- [x] Legacy planting validates gold and tile state (`plant_at`; no direct test)
- [x] Plot planting validates tilled soil, empty plot and seed (`plant_plot`; no direct test)
- [x] Harvest validates ripeness and owner (`harvest_plot`, `harvest`; ripeness covered by `plant_maturity_window` and `mock_plant_wait_harvest_flow`)
- [x] Cleaning validates pollution and gold (`clean`; no direct test)
- [x] Range and cooldown are checked (`mock_adjacent_hex_passes`, `mock_non_adjacent_hex_rejected`, `mock_action_cooldown_rejected`)
- [x] Gold and XP are updated by the server on each action
- [x] Growth advances with time and is visible (`stages_cover_the_whole_growth`)
- [x] Each action has animation and sound (sound mapping tested in `audio/mod.rs` for till, plant, water and harvest)
- [ ] A new player can craft a hoe and complete till, plant, water and harvest in the client
- [ ] Pollution appears in the world so that cleaning can be played
- [ ] Automated tests cover the server functions of the plot cycle

## Dúvidas

**D1. Como o jogador deve arar a terra?**
Hoje a enxada fabricada não ara: o jogo não a reconhece ao apertar T. Quem não tem terra já arada não consegue começar uma plantação.
- a) Com a enxada equipada, apertar T no quadrado marcado (recomendado: é o mesmo botão de plantar, regar e colher).
- b) Arar com o clique de ataque da enxada.
- c) As duas formas.

**Resposta:** _(aguardando)_

**D2. O que fazer com a poluição?**
**Resposta:** saiu do jogo. A Corrupção ([039](../039-corruption/spec.md)) entrou no lugar. _(2026-12-23)_

**D3. Cada planta deve pagar um valor diferente?**
Hoje toda colheita dá 15 de ouro e 10 de XP, seja trigo de 15 minutos ou abóbora de 1 hora. Só mudam os itens colhidos.
- a) Ouro e XP proporcionais ao tempo de crescimento (recomendado: hoje a planta mais rápida sempre rende mais ouro por hora).
- b) Manter igual para todas.
- c) Não dar ouro na colheita; o ganho vem só de usar ou vender os itens.

**Resposta:** _(aguardando)_

**D4. Terra arada e plantação abandonada devem sumir com o tempo?**
Hoje ficam para sempre. Só quem plantou pode colher, e ninguém pode construir em cima da terra arada.
- a) Terra vazia volta ao normal depois de alguns dias; plantação madura abandonada some depois de um prazo maior (recomendado: libera espaço no mundo compartilhado).
- b) Nada some, mas o jogador ganha um jeito de desfazer a terra arada.
- c) Manter como está.

**Resposta:** _(aguardando)_

**D5. Plantar árvores deve fazer parte do jogo normal?**
Hoje só dá para plantar árvore por um botão no painel de testes (F1). Ela usa 1 semente e cresce em 10 minutos.
- a) Sim: com a semente na mão, T em terra não arada planta uma árvore (recomendado).
- b) Sim, mas com uma muda própria, separada da semente comum.
- c) Não: tirar essa opção.

**Resposta:** _(aguardando)_

**D6. Podemos aposentar o plantio antigo, pago com ouro?**
Ele ocupa a área inteira com uma planta só. O jogo atual não oferece mais essa opção, mas o servidor ainda a aceita. Girassol e erva rara só existem nele.
- a) Aposentar e trazer girassol e erva rara para o plantio atual (recomendado).
- b) Aposentar tudo, inclusive essas duas plantas.
- c) Manter os dois sistemas.

**Resposta:** _(aguardando)_
