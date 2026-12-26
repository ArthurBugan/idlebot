# Spec 004: Farming (Till, Plant, Water, Harvest)

> **Objective:** let players till soil, plant, water and harvest crops, with every rule checked by the server.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-25

## Current behaviour

### What a player can do today

| Action | Server rule | Reachable in the Bevy client? |
|---|---|---|
| Till soil | works | Yes: equip any hoe and press T on the marked square |
| Plant, water, harvest a plot | works | Yes |
| Plant grass from fibre | works | Yes |
| Plant a tree from a seed | works | Yes: hold the seed and press T on untilled ground |

With a hoe equipped, T tills before it forages or chops.

### Rules shared by till, plant, water and harvest

- The interaction key is **T** (remappable), the touch button, or **A** on a gamepad. It acts on the slot under the cursor, or under the player when there is no usable cursor position.
- A tile is about 17.32 m wide and holds 4 x 4 slots. Each slot can be one plot.
- Range: the player's own tile or one of the 8 around it. The slot outline is green in range and grey out of range.
- Cooldown: 1 second between actions (`ACTION_COOLDOWN_SECS` in the server), measured in whole seconds. The hotbar shows a 5-second countdown instead, because the client uses a different constant in core; the server accepts the next action after 1 second.
- The server validates everything. A refused action changes nothing.
- T first serves other nearby things (reviving, chests, village places, beds, objects, forage, trees). Holding food, a scroll, a fishing rod or a tool also takes priority over harvesting.

### Farming cycle (one slot)

1. **Till.** Needs any hoe in the player's possession. Allowed on Grass, Forest, Grassland, TropicalRainforest, Tundra, Taiga and Desert. Refused on polluted tiles, buildings, villages, ancient places and soil already tilled. Costs 4 stamina (base) and gives 2 XP.
2. **Plant.** Needs tilled, empty soil and 1 seed; no gold. A named seed grows that crop. The generic `Seed` grows a random crop from the terrain's list. Costs 2 stamina (base) and gives 5 XP.
3. **Water.** Growth starts only here. In the client the player must hold the `WateringCan`; the server does not check for it. It has no water level and never runs out. No stamina cost; gives 1 XP. One watering is enough. Rain also waters planted crops, without XP ([044](../044-living-world/spec.md)). Watering a crop that is growing or already ripe is refused ("Já está pronta: colha antes de regar de novo").
4. **Harvest.** Only the player who planted can harvest. Gold and XP grow with the growth time: **1 gold per 100 s and 1 XP per 150 s**, plus 1 to "max yield" units of the crop. There is a 45% chance of getting named seeds back: 1 + half the units, rounded down. The Farming profession can double the units (chance = level x 1.5%, rounded down).

After the harvest the soil stays tilled and can be planted again without a hoe. A tilled slot blocks building. An hourly job clears empty tilled soil 3 days after it was tilled or harvested, and a ripe crop 14 days after it ripened.

XP above is the base amount; rested bonus and levels are in [017](../017-level-progression/spec.md). Till, plant, water and harvest also raise the Farming profession by 2 points per base XP. Harvests count for quests and the collection book. Stamina is owned by [037](../037-combat-rebuild/spec.md).

### Crops (`CROPS` in `farming.rs`)

| Crop | Growth after watering | Max yield | Healing when eaten raw | Gold | XP |
|---|---|---|---|---|---|
| Wheat | 15 min | 3 | not edible | 9 | 6 |
| Carrot | 20 min | 2 | 5 | 12 | 8 |
| Onion | 20 min | 2 | 3 | 12 | 8 |
| Potato | 25 min | 3 | 4 | 15 | 10 |
| Beetroot | 25 min | 2 | 4 | 15 | 10 |
| Cabbage | 30 min | 1 | 6 | 18 | 12 |
| Strawberry | 30 min | 3 | 6 | 18 | 12 |
| Rice | 30 min | 3 | not edible | 18 | 12 |
| Tomato | 35 min | 3 | 5 | 21 | 14 |
| Blueberry | 40 min | 3 | 6 | 24 | 16 |
| Corn | 40 min | 2 | 4 | 24 | 16 |
| Pumpkin | 60 min | 1 | 8 | 36 | 24 |
| Sunflower | 90 min | 2 | 6 | 54 | 36 |
| Rare herb | 180 min | 2 | 35 | 108 | 72 |

What the generic `Seed` can become:

| Terrain | Crops |
|---|---|
| Grass | Wheat, Carrot, Potato, Cabbage, Onion |
| Grassland | Wheat, Corn, Tomato, Pumpkin, Sunflower |
| Forest | Strawberry, Blueberry, Potato, Onion |
| TropicalRainforest | Rice, Tomato, Strawberry, Corn |
| Taiga, Tundra | Potato, Cabbage, Beetroot |
| Desert | Corn, Tomato, Onion |

Rare herb never comes from the generic seed; the village vendor sells its seeds. Where other seeds come from, tool recipes and cooking are in [022](../022-crafting/spec.md).

### Trees and grass as world objects

- **Tree:** 1 `Seed`, ripe in 600 s, 1 XP. Hold the seed and press T on untilled ground. Refused inside villages and on tilled soil. Named crop seeds need tilled soil.
- **Grass:** 1 `Fiber`, ripe in 75 s, 1 XP. Hold fibre and press T on a free slot.
- Both use the same range, cooldown and seven terrains, need a free slot, and are limited to 6 objects per tile. They cost no stamina and anyone can gather them. Gathering rules are in 022.

### Growth and feedback

- Ripeness is computed from timestamps, so crops grow while everyone is offline. The 10-second `plant_growth_tick` does not grow anything: it clears regrown stumps.
- Plots show dry or wet soil and the crop's own growth frames.
- Till, plant, water, harvest and clean each have a character animation and sounds. Errors appear as a short on-screen message, some of them still in English.

## Where it lives

- Rules and crop data: `crates/idlecore-core/src/farming.rs` (`CROPS`, `wild_pool`, `harvest_yield`, `stage_of`)
- Server logic: `crates/idlecore-server/src/interactions.rs` (`till`, `plant_plot`, `water_plot`, `harvest_plot`, `clean`, `reclaim_plots`, `retire_old_planting`)
- Reducers: `crates/idlecore-server/src/reducers/farming.rs` and `reducers/gathering.rs`
- Trees and grass: `crates/idlecore-server/src/objects/planting.rs`
- Constants: `crates/idlecore-server/src/types/mod.rs`; `HexTile`, `PlotState` in `types/world_tables.rs`
- Re-pollution: `crates/idlecore-server/src/eco.rs` (`hourly_eco_tick`)
- Client input: `crates/idlecore-client/src/net/plugin/interact.rs` (`interact_key_press`); target slot in `world_floor/action_box.rs`
- Client visuals and sound: `crates/idlecore-client/src/world_floor/plants.rs`, `skins/action.rs`, `audio/cues.rs`

## Differences from the original spec

| Original | Today |
|---|---|
| Plant costs 10 G, gives 5 XP | Changed: costs 1 seed, needs tilled soil, still 5 XP. The vendor sells seeds |
| Harvest gives 15 G + 10 XP | Changed: proportional to the growth time, plus crop items and possible seeds; only the planter can harvest |
| One plant per tile | Changed: up to 16 plots per tile |
| Range 1 tile of 10 m | Changed: same or neighbouring tile, about 17.32 m each |
| Cooldown under 100 ms | Changed: 1 second |
| Wheat 30 s, Tree 120 s, RareHerb 300 s | Changed: 14 crops, 15 min to 3 h; planted trees take 10 min |
| Different plants with different rewards | Kept: items, yield, time, gold and XP differ |
| Rare herb as a plant type | Kept: seeds from the village vendor, 3 h |
| Click or key to interact | Key, touch or gamepad button; a click does not farm |
| Plants as simple shapes | Changed: crops have growth art |

## Acceptance criteria

- [x] Plot planting validates tilled soil, empty plot and seed (`plant_plot`; no direct test)
- [x] Harvest validates ripeness and owner (`harvest_plot`; checked on a test server)
- [x] Range and cooldown are checked (`mock_adjacent_hex_passes`, `mock_non_adjacent_hex_rejected`, `mock_action_cooldown_rejected`)
- [x] Gold and XP are updated by the server on each action
- [x] Growth advances with time and is visible (`stages_cover_the_whole_growth`)
- [x] Each action has animation and sound (sound mapping tested in `audio/mod.rs` for till, plant, water and harvest)
- [x] A crafted hoe tills with T (tests in `net/plugin/interact.rs`; the whole cycle was not played by hand)
- [x] Forgotten soil and crops are cleared (limits tested in `farming.rs`; the job was checked on a test server with shorter limits)
- [ ] Automated tests cover the server functions of the plot cycle

## Dúvidas

**D1. Como o jogador deve arar a terra?**
Hoje a enxada fabricada não ara: o jogo não a reconhece ao apertar T. Quem não tem terra já arada não consegue começar uma plantação.
- a) Com a enxada equipada, apertar T no quadrado marcado (recomendado: é o mesmo botão de plantar, regar e colher).
- b) Arar com o clique de ataque da enxada.
- c) As duas formas.

**Resposta:** a). Com a enxada equipada, `T` no quadrado marcado. _(2026-12-23)_

**D2. O que fazer com a poluição?**
**Resposta:** saiu do jogo. A Corrupção ([039](../039-corruption/spec.md)) entrou no lugar. _(2026-12-23)_

**D3. Cada planta deve pagar um valor diferente?**
Hoje toda colheita dá 15 de ouro e 10 de XP, seja trigo de 15 minutos ou abóbora de 1 hora. Só mudam os itens colhidos.
- a) Ouro e XP proporcionais ao tempo de crescimento (recomendado: hoje a planta mais rápida sempre rende mais ouro por hora).
- b) Manter igual para todas.
- c) Não dar ouro na colheita; o ganho vem só de usar ou vender os itens.

**Resposta:** a). Ouro e XP proporcionais ao tempo de crescimento. _(2026-12-23)_

**D4. Terra arada e plantação abandonada devem sumir com o tempo?**
Hoje ficam para sempre. Só quem plantou pode colher, e ninguém pode construir em cima da terra arada.
- a) Terra vazia volta ao normal depois de alguns dias; plantação madura abandonada some depois de um prazo maior (recomendado: libera espaço no mundo compartilhado).
- b) Nada some, mas o jogador ganha um jeito de desfazer a terra arada.
- c) Manter como está.

**Resposta:** a). Terra vazia volta ao normal em 3 dias; planta madura esquecida some em 14 dias. _(2026-12-23)_

**D5. Plantar árvores deve fazer parte do jogo normal?**
Hoje só dá para plantar árvore por um botão no painel de testes (F1). Ela usa 1 semente e cresce em 10 minutos.
- a) Sim: com a semente na mão, T em terra não arada planta uma árvore (recomendado).
- b) Sim, mas com uma muda própria, separada da semente comum.
- c) Não: tirar essa opção.

**Resposta:** a). `T` com a semente na mão, em terra não arada, planta uma árvore. _(2026-12-23)_

**D6. Podemos aposentar o plantio antigo, pago com ouro?**
Ele ocupa a área inteira com uma planta só. O jogo atual não oferece mais essa opção, mas o servidor ainda a aceita. Girassol e erva rara só existem nele.
- a) Aposentar e trazer girassol e erva rara para o plantio atual (recomendado).
- b) Aposentar tudo, inclusive essas duas plantas.
- c) Manter os dois sistemas.

**Resposta:** a). O plantio antigo sai; girassol e erva rara entram no plantio atual. _(2026-12-23)_

**D7. Dá para cuidar de uma fileira inteira sem apertar T em cada espaço?**
Hoje cada ação vale para um espaço só, com 1 segundo de espera. Um terreno cheio tem 16 espaços, então arar, plantar, regar e colher pede dezenas de toques por visita.
- a) (recomendado) Segurar T repete a ação no próximo espaço vizinho do mesmo tipo, respeitando a espera e o fôlego.
- b) Ferramentas melhores (enxada e regador de nível alto) agem em uma área de 3 por 3.
- c) Manter um espaço por toque.

**Resposta:**

**D8. Quem está no grupo pode regar e colher a plantação do outro?**
Hoje só quem plantou colhe, e o servidor não confere quem rega. Amigos que jogam juntos não podem cuidar da roça um do outro quando um falta.
- a) (recomendado) O grupo pode regar e colher; a colheita vai para quem colheu, e quem plantou recebe o XP de plantio normalmente.
- b) O grupo pode regar e colher, mas a colheita vai para a mochila de quem plantou.
- c) Manter só o dono.

**Resposta:**
