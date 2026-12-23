# Spec 035 — Classic TD path: fixed dirt trace from the frontier to the capital

> **Objective:** originally, make raid enemies walk one fixed dirt path from
> the frontier to the player's capital, so defenses could pinch it.
>
> **Status:** Removed
>
> **Reviewed against code:** 2026-12-22

The capital, territory, raid and tower-defense system was retired, and this
path went with it. No player can place a capital, no raid is spawned and no
raid lane is generated or drawn.

## Current behaviour

**What replaced it**

- Enemies live in the open world and chase players freely. When a straight
  walk is blocked, the server searches for a way around walls and buildings;
  there is no fixed lane. Enemy behaviour is owned by
  [spec 025](../025-enemy-overhaul/spec.md).
- Players build homes block by block, not defenses along a lane.

**Dirt paths that exist today (unrelated to raids)**

- Each of the 6 fixed villages has dirt paths ("Caminho de terra") linking its
  entrances, plaza and houses. The layout is the same in every village and is
  fixed in code, not random and not stored in the database.
- These paths are only a floor drawing. They give no speed bonus, do not steer
  enemies, end at the village edge, and cannot be built by players.
- Villages are safe ground, so enemies do not walk on these paths.
- City terrain has paved streets, also only visual. No path or road joins
  villages, cities and exploration sites.

**What is left in code and database**

- Table `capital` keeps the columns `spawn_q`, `spawn_r` and `path_hexes`.
  Nothing creates capital rows or reads these three columns.
- Column `mob.path_idx` is always written as 0 and never read.
- The scheduled reducer `raid_tick` no longer runs raids. If an older database
  still has its timer, it runs the retirement once: it compensates owners,
  deletes capital, territory and raid rows plus raid mobs, and then deletes the
  timer. New databases never create that timer.
- `hex_line` (straight line between two tiles) is called only by its own tests.
- The `prop_path_tile` sprite is still registered in the client but never drawn.
- The desktop/web Bevy client does not subscribe to `capital`.

## Where it lives

| What | Where |
|---|---|
| Leftover tables and columns | `crates/idlecore-server/src/types/capital_tables.rs` (`Capital`, `Mob`) |
| Retirement and compensation | `crates/idlecore-server/src/retire.rs` (`run`), called by `raid_tick_body` in `scheduler.rs`; values in `crates/idlecore-core/src/retired.rs` |
| Unused line helper | `crates/idlecore-core/src/grid.rs` (`hex_line`) |
| Unused path sprite | `crates/idlecore-client/src/world_floor/atlas.rs` (`PROP_PATH_TILE`), `props.rs`; `assets/models/Tileset/Path_tiles.png` |
| Enemy route search | `crates/idlecore-core/src/mob_path.rs` (`search`, `straighten`), used by `crates/idlecore-server/src/hunt/mod.rs` (`route`) |
| Village paths | `crates/idlecore-core/src/villages.rs` (`PATH`, `paved`); drawn by `crates/idlecore-client/src/housing/art.rs` (`dirt`) and `view.rs` |

## Differences from the original spec

| Original requirement | Today |
|---|---|
| Random curved path of 6–9 tiles with 2–5 bends, stamped when a capital is placed | Removed; only the empty columns remain |
| Raiders walk the stored path tile by tile, returning to it after a chase | Removed; enemies route freely |
| Every raid wave starts at one stored spawn point | Removed with the raids |
| Enemies must touch the capital to damage it | Removed with the capital |
| Walls on the path block raiders; towers shoot along it | Removed. Player-built walls still block enemies in general |
| Dirt ribbon on the ground with a darker spawn pad | Removed; village paths are a separate drawing |
| Path repainted when the capital moves | Removed |

## Acceptance criteria

- [x] No reducer creates a capital, a raid wave or a raid path.
- [x] The Bevy client draws no raid lane or spawn pad.
- [x] Retirement deletes capital, territory and raid rows and the raid timer
  (`retire::run`). Tests in `retire.rs` cover the compensation sums, not the
  deletion.
- [x] Enemies find a way around obstacles without a fixed lane
  (`walks_around_a_wall_without_cutting_corners` in `mob_path.rs`).
- [ ] Leftover columns, helper and sprite removed (not done; see D2).

## Dúvidas

**D1. Queremos estradas de terra no mundo aberto?**
Hoje os caminhos de terra existem só dentro das 6 vilas e acabam na borda delas.
Nada no chão guia o jogador até cavernas, ruínas ou cidades.
- **A (recomendada):** criar trilhas curtas saindo de cada vila até os pontos de
  exploração próximos, para guiar quem está começando.
- **B:** trilhas curtas que também deixam o jogador andar um pouco mais rápido.
- **C:** deixar como está; o mapa e a bússola bastam.

**Resposta:** _(aguardando)_

**D2. Podemos apagar as sobras do antigo caminho de ataque?**
Mesma decisão do spec 023: responda em [023, D3](../023-tower-defense-pivot/spec.md).
