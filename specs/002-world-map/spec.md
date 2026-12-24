# Spec 002: World map

> **Objective:** Describe the ground the game is played on: a flat map of the real Earth on a square grid.

**Status:** Implemented; frame rate with a full view not measured
**Reviewed against code:** 2026-12-24

The names `hex`, `hex_id`, `hex_q` and `hex_r` survive in code and database, but they mean a square tile.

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

| Biome in the raster | Terrain |
|---|---|
| Ocean, lake | Water |
| Polar ice, tundra | Tundra |
| Taiga | Taiga |
| Forest | Forest |
| Rainforest | TropicalRainforest |
| Grassland | Grassland |
| Desert | Desert |
| Mountain | Mountain |
| Grass | Grass |
| City | City |

- Terrain never changes after generation.

### Moving over terrain
- The client does not let the player walk into Water, on foot or in any vehicle, Boat and Airplane included. A tile whose chunk is not loaded counts as walkable.
- Terrain changes speed a little, on foot and on the horse: mountain 0.9, tropical rainforest 0.92, city 1.08, any other land 1. Swimming (0.6) and the boat do not depend on it. The client predicts with `pace::at`; the server allows the fastest value along the step with `pace::best_between`, so crossing a border never pulls the player back. Mountains are flat and walkable. Elevation is stored per tile but nothing uses it in play.

### What the server stores
- Only what somebody altered. A `hex_tile` row is written when a player tills, plants or otherwise acts on the tile; a tile without a row is computed from the same core function by server and client.
- Entering a new tile, logging in, respawning or travelling by shrine rolls the natural objects of the 49 tiles (7 x 7) around the player (see [022](../022-crafting/spec.md)) and the ground decoration of the 169 tiles (13 x 13) around.
- **Tidying:** every 10 s a job looks at up to 120 tiles in id order and remembers where it stopped (`tidy_mark`, private). It deletes the rows of a tile only when rolling that tile again gives exactly the same content. It never touches: a tile within 24 tiles of an online player, planted or hit objects, tiles with plots or any past interaction (`last_interaction` other than 0), tiles waiting for decoration to regrow or for an object to respawn, and thirsty crops. Table details: [019](../019-database-schema/spec.md).
- The client subscribes to rows within 14 tiles of the player on each axis and renews this after moving more than 5 tiles.

### What the client draws
- 2D sprites, seen from above and sorted by vertical position. No 3D and no hexagon meshes.
- Terrain is computed locally in chunks: 13 x 13 chunks around the player, re-centred after moving 16 tiles on an axis; chunks more than 7 away are dropped.
- The floor is one sprite per slot, with several generated pixel-art variants per terrain. It covers a radius of 16 slots (69 units), growing with the camera view up to 260 units. At most 512 floor sprites are created per pass (160 in the browser).
- The floor sprites are hidden below a zoom of 2.5 pixels per unit. The planet map appears below 9 pixels per unit; see [009](../009-minimap/spec.md).
- Water is animated, with separate colours for ocean and lake, and gets paler toward a border of sand, ice or stone. Bridges, waterfalls and weather: [044](../044-living-world/spec.md).
- City terrain is drawn as small settlements: roads, plazas, houses, stalls, fountains and lamps. This is scenery; the real villages with services are separate.
- **Trails:** each village has up to 4 dirt trails, two slots wide, from its gates to the nearest caves, ruins and lairs within 44 tiles, in different directions. They are computed from the map, the same for everyone, stay off water, village houses and site buildings, go around most trees, and are only a drawing: no speed bonus and nothing stored. Each village is computed once, when a player first comes near.
- Trees are placed by a fixed formula per slot, densest in rainforest, forest and taiga, so both sides agree without storing them. Only felled ones are stored.
- Crops, objects and decoration are drawn over the floor. Crops are drawn within 8 tiles, but that range also uses the old hexagon formula, so it is shorter toward the north-east and south-west.

## Where it lives

- `crates/idlecore-core/src/grid.rs`: `TileCoord`, `WorldGrid`, `tile_distance`, `render_origin`
- `crates/idlecore-core/src/slots.rs`: `SLOTS_PER_TILE`, `SLOT_SIZE`
- `crates/idlecore-core/src/earth.rs`: `Biome`, `biome_at_tile`, `eco_rating_for`, `resolve_spawn_tile`, world size
- `crates/idlecore-core/assets/earth_biomes.rle`, packed by `build.rs`; produced by `examples/earthgen.rs`
- `crates/idlecore-core/src/pace.rs` (terrain speed), `trails.rs` (dirt trails)
- `crates/idlecore-server/src/tidy.rs`: removal of untouched rows
- `crates/idlecore-core/src/world_gen.rs` and `world_gen/chunks.rs`: `WorldGenConfig`, `ChunkManager`
- `crates/idlecore-core/src/scenery.rs` (trees), `world_detail.rs` (tints, city layout), `world_deco.rs`
- `crates/idlecore-server/src/world.rs`: `tile`, `keep_tile`, `ensure_hex`, `ensure_tiles_around`, `ensure_deco_around`; `movement.rs`: edge clamp
- `crates/idlecore-client/src/minimap.rs`: `load_nearby_chunks`; `plugins/world.rs`: `StreamingWorldResource`
- `crates/idlecore-client/src/world_floor/`, `ground_art.rs`, `floating_origin.rs`, `net/region.rs`, and `walkable_at` in `plugins/player.rs`

Present in core but not wired (used only by core code and tests):
- `HierarchicalGen`, `Segment`, `find_path` and `terrain_movement_cost` in `world_gen`; `TerrainType::from_random` (the original probability table); `hex_line`
- The seeded noise in `WorldGenConfig` only answers for tiles outside the Earth.
- In the client, the systems `WorldPlugin` ties to `GameState::Playing` never run, because nothing sets that state.

## Acceptance criteria

- [x] Position, tile and id convert both ways, negative coordinates included (`to_id_roundtrip_all_quadrants`, `floor_division_roundtrip`)
- [x] A tile has 8 neighbours (`neighbors_count_and_reach`) and 16 slots (`each_tile_owns_exactly_sixteen_slots`)
- [x] Known places have the right terrain (`sahara_is_desert`, `amazon_is_rainforest`, `siberia_is_taiga`, `pacific_is_water`)
- [x] The world has the Earth's real size (`scale_is_thirty_centimeters_per_art_pixel`)
- [x] Server and client agree on terrain (`biome_for_hex_matches_the_streamed_tile_scale`)
- [x] Chunks load around the player and unload when far (`test_chunk_manager_streams_and_caches`, `test_chunk_manager_unloads_distant_chunks`)
- [x] Server positions stay inside the world edges (`move_player`; no dedicated test)
- [x] Tiles are prepared evenly around the player (`the_prepared_patch_is_an_even_square`)
- [x] Terrain changes speed a little, by the same rule on both sides (`hills_and_jungle_slow_a_little_and_cities_help_a_little`, `the_server_limit_never_drops_below_what_the_client_walked`)
- [x] A tile only walked over leaves no row and comes back the same (`a_tile_only_walked_over_is_dropped_and_comes_back_the_same`); anything a player changed stays (`anything_a_player_changed_keeps_the_tile`, `ground_cleared_for_a_house_or_a_field_stays_as_it_is`)
- [x] Every village has trails that reach a place to explore, off water and houses (`every_village_has_trails_that_reach_a_place_to_explore`, `trails_stay_off_water_houses_and_shrines`)
- [ ] Frame rate measured with a full view of floor sprites

## Dúvidas

**D1. O tipo de terreno deve mudar a velocidade do jogador?** Hoje todo terreno em terra firme é igual e as montanhas são planas. Já existe no código uma tabela de custo por terreno, mas nada a usa.
- a) (recomendado) Efeito leve: montanha e floresta tropical um pouco mais lentas, cidade um pouco mais rápida.
- b) Manter tudo igual.
- c) Efeito forte, com montanhas intransponíveis que obrigam a contornar.

**Resposta:** a). Efeito leve. _(2026-12-24)_

**D2. Guardar para sempre todo pedaço de chão por onde alguém passou?** Hoje cada quadrado visitado vira um registro permanente, mesmo sem nada nele, e o banco cresce conforme os jogadores exploram.
- a) (recomendado) Guardar só os quadrados que alguém alterou; o resto o jogo recalcula.
- b) Manter como está e rever quando o banco pesar.

**Resposta:** a). Guardar só os quadrados alterados. _(2026-12-24)_

**D3. Queremos estradas de terra no mundo aberto?**
Hoje os caminhos de terra existem só dentro das 6 vilas e acabam na borda delas.
Nada no chão guia o jogador até cavernas, ruínas ou cidades.
- **A (recomendada):** criar trilhas curtas saindo de cada vila até os pontos de
  exploração próximos, para guiar quem está começando.
- **B:** trilhas curtas que também deixam o jogador andar um pouco mais rápido.
- **C:** deixar como está; o mapa e a bússola bastam.

**Resposta:** A. Trilhas curtas de cada vila até os pontos de exploração próximos. _(2026-12-24)_
