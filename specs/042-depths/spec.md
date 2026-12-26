# Spec 042: The Depths

> **Objective:** An endless challenge for any level: caves that get harder at each floor.

**Status:** Implemented
**Reviewed against code:** 2026-12-25

## Current behaviour

- Clear a cave's guardians and open the "Mundo" window (X) inside it to go down. It is refused when dead or in combat.
- **First floor:** the lower of the cave's and the player's level, rounded down to a group of 5 (1, 6, 11…).
- **Floor level:** equal to the floor number up to 60, then 1 level per 2 floors.
- **Enemies:** 4 per floor, +1 every 12 floors (up to +5); boss floors have 2 plus the boss, +2 for each extra member (up to 4 extras). Elites from floor 3: 1, +1 every 15 floors (up to 5). Every 5 floors the land changes, going round the 8 regions, and the boss is that region's lair boss, 1 level above the floor.
- **Going on:** defeat every enemy, then press T at the stairs. The whole group goes together.
- **Boss** every 5 floors. Defeating it saves a checkpoint at the next floor, offered in the next descent.
- **Reward per floor:** upgrade stones of the floor's level and `8 + 3 × floor` gold; boss floors give 3 stones, triple gold and a relic.
- **Group:** a party member who enters a cleared cave joins the group's run. More people mean more enemies.
- **Death or leaving:** the player returns to the cave where they entered, with full health. Dying there drops nothing. Whoever died cannot rejoin that run.
- The window shows the personal record and the week's 10 deepest players. Ties go to whoever reached the floor first. The weekly ranking restarts on Mondays (UTC) and pays the first 10 ([048](../048-letters-and-gear-trade/spec.md)).
- The rooms lie beyond the north edge of the map, in 5 layouts; 512 groups can be inside at once. Walking in or out of them is refused by the server.

## Where it lives

- Rules and rooms: `crates/idlecore-core/src/depths.rs`
- Server: `crates/idlecore-server/src/depths.rs`, `movement.rs` (`kept_in_world`); tables `depth_run`, `depth_diver`, `depth_best`, `depth_record`
- Client: `crates/idlecore-client/src/themes/`, `housing/mod.rs` (`sync_blocks`), `minimap.rs`, `plugins/camera.rs`

## Acceptance criteria

- [x] Every layout can be walked from the entrance to the stairs (tests in `depths.rs`)
- [x] Floors 1 to 6, boss, checkpoint, record and death checked on a local server
- [x] Camera and minimap show the room (`camera_follows_the_player_into_the_depths`, `the_depths_draw_walls_floor_and_stairs`)
- [x] A descent with two players checked on a local server
- [ ] A descent with two or more real players

## Dúvidas

**D1. O ranking semanal deve dar prêmio?**
Hoje só mostra os nomes.
- a) (recomendado) Um item visual para os primeiros, sem vantagem em combate.
- b) Ouro e pedras de aprimoramento.
- c) Só os nomes.

**Resposta:** b), escolhida no pedido "ajuste todos os pontos"; ver [048](../048-letters-and-gear-trade/spec.md). _(2026-12-24)_

**D2. As profundezas devem mudar a cada semana?**
Hoje os andares usam sempre os mesmos 5 salões e a mesma ordem de regiões. Para quem desce toda semana atrás do ranking, a corrida se repete igual.
- a) (recomendado) Uma "maldição da semana", igual para todos: por exemplo inimigos mais rápidos, mais elites ou comida curando menos.
- b) Mais salões, sem mudar as regras.
- c) Deixar como está.

**Resposta:**

**D3. Como desempatar o ranking semanal?**
Acima do andar 60 o nível sobe sem limite e vira um muro, então os melhores tendem a parar no mesmo andar. Hoje ganha quem chegou primeiro na semana, o que favorece quem joga logo na segunda-feira.
- a) (recomendado) Desempatar pelo tempo gasto na descida, do primeiro andar da corrida até o último.
- b) Desempatar por quem desceu com menos gente no grupo.
- c) Deixar como está.

**Resposta:**
