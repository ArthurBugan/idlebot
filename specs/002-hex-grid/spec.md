# Spec 002: Hex Grid Generation and Rendering

> **Objective:** Define the world the game is played on: its grid, its terrain, and how the server and the client produce and draw it.

**Status:** Superseded
**Reviewed against code:** 2026-12-22

The random hexagon world of the original spec no longer exists. The world is now a flat 2D map of the real Earth on a **square** grid. The words "hex", `hex_id`, `hex_q`, `hex_r` survive in code and database, but they mean a square tile.

## Current behaviour

### Grid
| Unit | Size | Rule |
|---|---|---|
| Tile | 17.3205 world units = 19.2 m | `TileCoord { x, y }`; column = east, row = north |
| Slot | a quarter of a tile side: 4.33 units = 4.8 m | 4 x 4 = 16 slots per tile; used for floor art, trees, crops and building |
| Chunk | 32 x 32 tiles | client loading unit |

- A tile has 8 neighbours, and the distance between two tiles is the larger of the two axis differences.
- `hex_id` packs the two coordinates into a `u64`: `x << 32 | y`.
- The client keeps its drawing origin near the player and moves it once the player is 16,384 units away, so positions stay precise anywhere on the planet.

### World shape and terrain
- Real scale: 1 unit = 1.1085 m, 40,075 km around the equator. Tiles run about ±1,043,620 east-west and ±520,935 north-south.
- The world is bounded. The server clamps positions at the edges; the map does not wrap from east to west.
- Terrain comes from an 8192 x 4096 raster of the Earth built into the program (about 4.9 km per pixel), not from a seed or probabilities. Fixed noise bends the borders and adds clearings (inside forest, taiga and rainforest) and small lakes, so terrain also varies at walking scale. Server and client compute the same result from the same function.

| Biome in the raster | Terrain | Starting eco rating |
|---|---|---|
| Ocean, lake | Water | 30 |
| Polar ice, tundra | Tundra | 20 |
| Taiga | Taiga | 45 |
| Forest | Forest | 55 |
| Rainforest | TropicalRainforest | 65 |
| Grassland | Grassland | 45 |
| Desert | Desert | 12 |
| Mountain | Mountain | 25 |
| Grass | Grass | 50 |
| City | City | 10 |

- `Polluted` exists as a terrain type, but no biome produces it. Pollution is a flag on a tile, false on every new tile. Rating changes and pollution rules: [020](../020-eco-points/spec.md); cleaning: [004](../004-interactions/spec.md). On land, the starting rating does not last: the first hourly eco run drops an untouched tile to 0.
- Terrain never changes after generation.

### Moving over terrain
- The client does not let the player walk into Water, on foot or in any vehicle, Boat and Airplane included. A tile whose chunk is not loaded counts as walkable.
- An existing player who logs in on water is moved to the default spawn tile (nearest land to longitude -90, latitude 45.5).
- Every land terrain has the same walking speed, and mountains are flat and walkable. Elevation is stored per tile but nothing uses it in play.

### What the server stores
- `hex_tile` rows are created on demand, not in advance. Entering a new tile, logging in, respawning or travelling by shrine creates missing rows in a patch of 37 tiles reaching up to 3 rows away (up to 6 columns in the outermost row), and rolls natural objects for them (see [022](../022-crafting/spec.md)). Acting on a tile also creates it.
- Ground decoration is rolled in a 127-tile patch reaching 6 tiles.
- Both patches still use the old hexagon formula, so on the square grid they are slanted instead of centred squares.
- Tile rows are never removed. Table details: [019](../019-database-schema/spec.md).
- The client subscribes to rows within 14 tiles of the player on each axis and renews this after moving more than 5 tiles.

### What the client draws
- 2D sprites, seen from above and sorted by vertical position. No 3D and no hexagon meshes.
- Terrain is computed locally in chunks: 13 x 13 chunks around the player, re-centred after moving 16 tiles on an axis; chunks more than 7 away are dropped.
- The floor is one sprite per slot, with several generated pixel-art variants per terrain. It covers a radius of 16 slots (69 units), growing with the camera view up to 260 units. At most 512 floor sprites are created per pass (160 in the browser).
- The floor sprites are hidden below a zoom of 2.5 pixels per unit. The planet map appears below 9 pixels per unit; see [009](../009-minimap/spec.md).
- Water is animated, lighter next to land, with separate colours for ocean and lake.
- City terrain is drawn as small settlements: roads, plazas, houses, stalls, fountains and lamps. This is scenery; the real villages with services are separate.
- Trees are placed by a fixed formula per slot, densest in rainforest, forest and taiga, so both sides agree without storing them. Only felled ones are stored.
- Crops, objects and decoration are drawn over the floor. Crops are drawn within 8 tiles, but that range also uses the old hexagon formula, so it is shorter toward the north-east and south-west. A polluted tile shows a small diamond mark ([016](../016-assets/spec.md)).

## Where it lives

- `crates/idlecore-core/src/grid.rs`: `TileCoord`, `WorldGrid`, `tile_distance`, `render_origin`
- `crates/idlecore-core/src/slots.rs`: `SLOTS_PER_TILE`, `SLOT_SIZE`
- `crates/idlecore-core/src/earth.rs`: `Biome`, `biome_at_tile`, `eco_rating_for`, `resolve_spawn_tile`, world size
- `crates/idlecore-core/assets/earth_biomes.rle`, packed by `build.rs`; produced by `examples/earthgen.rs`
- `crates/idlecore-core/src/world_gen.rs` and `world_gen/chunks.rs`: `WorldGenConfig`, `ChunkManager`
- `crates/idlecore-core/src/scenery.rs` (trees), `world_detail.rs` (tints, city layout), `world_deco.rs`
- `crates/idlecore-server/src/world.rs`: `ensure_hex`, `ensure_tiles_around`, `ensure_deco_around`; `movement.rs`: edge clamp
- `crates/idlecore-client/src/minimap.rs`: `load_nearby_chunks`; `plugins/world.rs`: `StreamingWorldResource`
- `crates/idlecore-client/src/world_floor/`, `ground_art.rs`, `floating_origin.rs`, `net/region.rs`, and `walkable_at` in `plugins/player.rs`

Present in core but not wired (used only by core code and tests):
- `world.rs` (`EarthWorld`), `hex_tile.rs`, `world_biome.rs`, `world_mesh.rs`, `world_water.rs`, `world_nav.rs`, `world_persist.rs`
- `HierarchicalGen`, `Segment`, `find_path` and `terrain_movement_cost` in `world_gen`; `TerrainType::from_random` (the original probability table); `hex_line`
- The seeded noise in `WorldGenConfig` only answers for tiles outside the Earth.
- In the client, the systems `WorldPlugin` ties to `GameState::Playing` never run, because nothing sets that state.

## Differences from the original spec

| Original | Today |
|---|---|
| FR1: hexagon grid, axial coordinates (q, r, s) | Changed: square grid (x, y); only the names remain |
| FR2: terrain by probability (Grass 50%, Forest 20%, Water 8%, City 10%, Desert 7%, Polluted 5%) | Changed: real Earth map; the table is unused code |
| FR3: 3D flat-top tiles, flat colours | Dropped: 2D pixel-art sprites |
| FR4: plants and pollution markers | Drawn, but no tile starts polluted |
| FR5: tile at a position, neighbours | Done, with 8 neighbours instead of 6 |
| NFR1: 12,480+ hexes at 60 fps | Changed: only the area near the player is drawn; no frame-rate test in this area |
| NFR2: instanced rendering | Changed: one sprite per slot, removed out of range |
| NFR3: same seed, same world | Changed: always the same world, with no seed to choose |
| NFR4: dynamic terrain updates | Never built for terrain; only crops, objects and eco state change |
| Level of detail for distant hexes | Replaced by the planet map when zoomed out |
| Grid of radius 100 | Changed: whole Earth, bounded |
| Movement cost by terrain (later addition) | Rule exists in core, not wired |

## Acceptance criteria

Checked by reading the code; the named tests were not run in this review.

- [x] Position, tile and id convert both ways, negative coordinates included (`to_id_roundtrip_all_quadrants`, `floor_division_roundtrip`)
- [x] A tile has 8 neighbours (`neighbors_count_and_reach`) and 16 slots (`each_tile_owns_exactly_sixteen_slots`)
- [x] Known places have the right terrain (`sahara_is_desert`, `amazon_is_rainforest`, `siberia_is_taiga`, `pacific_is_water`)
- [x] The world has the Earth's real size (`scale_is_thirty_centimeters_per_art_pixel`)
- [x] Server and client agree on terrain (`biome_for_hex_matches_the_streamed_tile_scale`)
- [x] Chunks load around the player and unload when far (`test_chunk_manager_streams_and_caches`, `test_chunk_manager_unloads_distant_chunks`)
- [x] Server positions stay inside the world edges (`move_player`; no dedicated test)
- [ ] Tiles are prepared evenly around the player (the patch is slanted)
- [ ] Terrain affects movement speed (not wired)
- [ ] Terrain can change during play (never built)
- [ ] Frame rate measured with a full view of floor sprites

## Dúvidas

**D1. Barco e avião devem atravessar a água?**
Mesma decisão do spec 006: responda em [006, D1](../006-vehicles/spec.md).

**D2. O tipo de terreno deve mudar a velocidade do jogador?** Hoje todo terreno em terra firme é igual e as montanhas são planas. Já existe no código uma tabela de custo por terreno, mas nada a usa.
- a) (recomendado) Efeito leve: montanha e floresta tropical um pouco mais lentas, cidade um pouco mais rápida.
- b) Manter tudo igual.
- c) Efeito forte, com montanhas intransponíveis que obrigam a contornar.

**Resposta:** _(aguardando)_

**D3. O mapa continua no tamanho real da Terra?** A volta no equador tem 40 mil km. Andando sem parar na velocidade normal, seriam cerca de mil horas, e os jogadores podem ficar muito espalhados.
- a) (recomendado) Manter o tamanho real e concentrar os jogadores em torno das vilas e dos pontos de teleporte.
- b) Encolher o planeta. Isso muda a posição de tudo o que já foi construído.

**Resposta:** _(aguardando)_

**D4. O que acontece na borda leste/oeste do mapa?** Hoje o mundo termina ali, no meio do Pacífico, e não dá a volta.
- a) (recomendado) Manter a borda enquanto ninguém cruza oceanos.
- b) Dar a volta, como num globo. Só vale a pena se D1 liberar a travessia.

**Resposta:** _(aguardando)_

**D5. O jogador poderá mudar o terreno?** O plano original previa terreno que muda. Hoje floresta é sempre floresta; só plantações, objetos e construções mudam.
- a) (recomendado) Não mudar o terreno e deixar a transformação para as construções.
- b) Permitir mudanças locais, como abrir uma clareira ou reflorestar.

**Resposta:** _(aguardando)_

**D6. Guardar para sempre todo pedaço de chão por onde alguém passou?** Hoje cada quadrado visitado vira um registro permanente, mesmo sem nada nele, e o banco cresce conforme os jogadores exploram.
- a) (recomendado) Guardar só os quadrados que alguém alterou; o resto o jogo recalcula.
- b) Manter como está e rever quando o banco pesar.

**Resposta:** _(aguardando)_
