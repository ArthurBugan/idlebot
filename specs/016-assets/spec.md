# Spec 016: Assets (Placeholder → Low-Poly → Polish)

> **Objective:** define which art, sound and effects the game uses, where they come from, and how the client loads them.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-22

The game is 2D pixel art. The original 3D plan (tetrahedron, glTF models, triangle budgets) was replaced by sprite sheets. Hats, trails and vehicles other than the Horse still have no real art.

## Current behaviour

### Loading
- Bevy `0.20.1`, one `Camera2d`, nearest-neighbour filtering (`ImagePlugin::default_nearest`).
- Native reads `crates/idlecore-client/assets/`. The web build reads the same tree from the site root: the `Dockerfile` copies `assets/*` next to the wasm, without `.meta` checks.
- Most world art, village art and item icons are cropped from sprite sheets at startup: each crop is queued with a key and a rectangle, then stored in `SlicedAtlas` once its sheet has loaded. A crop whose sheet never loads stays queued; there is no error message or replacement image.
- Characters need all their sheets loaded before any character appears. Enemies use Bevy texture atlases.
- The light shader and the UI font (Inter SemiBold) are built into the binary. The FiraSans and Pixelify Sans files are shipped but no code uses them.
- There is no loading screen, no loading-time measurement and no level-of-detail art. Some decoration, shadows and particles are skipped when zoomed out.

### Characters
- Five playable looks: Alex, Josh, Lyria, Manu, Tori. `[` and `]` cycle through them while connected, and the choice is saved in the player's `avatar`.
- Each has 23 sheets: idle, walk, run, seven tools and weapons, throwing, two for the horse, and ten actions (watering, pick up, heal, learn, hurt, dead, four for fishing).
- Normal frames are 32x32 px; pick-up and fishing frames are 64x64; horse frames are 32x48. Sheets have down, up and side rows, and the side row is mirrored.
- Frame times: walk 0.12 s, run 0.08 s, idle 0.16 s, attack 0.07 s, horse running 0.09 s, horse idle 0.4 s.
- Worn armour recolours the character's pixels (helmet, chest, legs, boots) using 11 material palettes. Other players see it on the idle and walk animations.
- Other players are drawn with idle, walk, attack and dead frames. They are never drawn on a horse.

### Enemies
Every one of the 19 enemy kinds has idle, walk, attack, hurt and dead clips. Slimes, sprouts, Venom Bloom and Spike reuse another sheet for some of these. Species and behaviour: [025](../025-enemy-overhaul/spec.md).

### World
- **Ground:** generated in code, 25x25 px, 8 variants for each land terrain except City. Water is one generated texture with 6 frames, changed every 0.3 s and tinted by water type.
- **Villages:** flat-colour roads and plazas, 7 house sprites, an animated fountain and stall, wells, lamps, barrels, boards and seven people ([044](../044-living-world/spec.md)).
- **Shores, bridges, waterfalls, weather and animals:** [044](../044-living-world/spec.md).
- **Trees:** 16 sprites in 8 styles chosen by biome, each with a stump; those with an animation sheet also shake when hit.
- **Tilled plots:** dry or wet soil, with the crop's own growth frames. Growth rules: [004](../004-interactions/spec.md).
- **Old whole-hex plants:** still drawn as plain coloured diamonds if such data exists. The game client no longer plants them.
- **Polluted hexes:** a plain diamond 2.4 units wide, dark by default. If the eco rating is below 25 it is translucent brown; at 80 or more it is translucent green (2.2 units in both cases).
- **Housing:** block art is drawn in code, combined with crops from the sprite pack.

### Vehicles and cosmetics
- **Horse:** the only vehicle with real art (idle and running), and the only one the client offers to buy (button in the `F1` debug panel).
- **Scooter, Motorcycle, Boat, Airplane:** shown as a plain 3.6-unit square under the character, plus a trail of 0.4-unit squares while moving. The Horse has no trail. Rules: [006](../006-vehicles/spec.md).
- **Hat and aura cosmetics:** two flat-colour squares toggled with `F7`. This is a local preview: it is not linked to owned cosmetics and other players do not see it. Rules: [007](../007-cosmetics/spec.md).
- **Eco aura:** a translucent diamond behind your own character: blue from 100 eco points, green from 500, gold from 1000.

### Effects, light and sound
- **Particles:** 28 effect types, covering hits, deaths, dodging, gathering, fishing, crafting, level up, skills, fire, bosses, loot and gear upgrades. Limit: 2000 particles on native, 900 on web.
- **Teleport:** a ring of 8 squares lasting 0.6 s exists only for the old hex teleport, which the player can no longer trigger. Shrine travel has no effect of its own ([008](../008-teleport/spec.md)).
- **Light:** day and night over a 2-hour cycle, up to 48 lights on screen, with sun shadows.
- **Sound effects:** 72 cues using 265 OGG files, all made from Kenney packs by `tools/audio/kenney.py`, which levels them with plain gain only (peak at most -5 dB), so it never bends the wave. In play, sounds that overlap share one volume budget (`Voices` in `audio/playback.rs`), and the same cue does not repeat within 45 ms. Tests set a limit of 4 MB for the folder and 64 KB per file.
- **Music:** 4 looping tracks of about 2 minutes chosen by biome, with a 2.5 s fade. Each one joins loops from Kenney's Music Loops.

### Files, size and licences
- Tracked in git: 6,474 PNG (about 10 MB), 109 Aseprite source files (about 7 MB), 263 OGG (about 8 MB) and 3 fonts.
- 7 of the sheets named directly in code are larger than 512 px on one side (up to 896x128).
- `assets/models/` carries the licence text of the EmanuelleDev pack: commercial use and changes are allowed, credit is mandatory, and the files may not be resold or redistributed. The game has no credits screen.
- All sounds and music in use are CC0, listed in `assets/audio/CREDITS.md`. Inter and Pixelify Sans include their OFL licence.
- The original audio packs and `assets/audio/khron/` stay only on the developer's computer (`.gitignore`). `tools/audio/kenney.py` needs the Kenney packs in `assets/audio/`.
- **Web version:** `docker/pick_assets.py` copies only the files the code uses (about 1,480 files, 9.4 MB). The Aseprite sources and loose layers are not published.
- `tools/art/*.py` can draw original characters, enemies and props in a similar style. No build step runs these scripts.

## Where it lives

| Topic | Path |
|---|---|
| Asset root, startup order | `crates/idlecore-client/src/main.rs` |
| Cropping sheets | `src/slice.rs`; list in `src/world_floor/props.rs` (`enqueue_model_slices`), keys in `src/world_floor/atlas.rs` |
| Characters and armour | `src/skins/`, `src/armor_look.rs` |
| Enemies | `src/net/mob_anim.rs`, `src/net/td/textures.rs` |
| Ground, trees, food, villages, housing | `src/ground_art.rs`, `src/nature_art.rs`, `src/food_art.rs`, `src/village.rs`, `src/housing/art.rs` |
| Plants, plots, water | `src/world_floor/plants.rs`, `src/world_floor/water.rs` |
| Trail, teleport ring, F7 preview | `src/assets.rs` |
| Vehicle square, eco aura | `src/plugins/player.rs` (`update_vehicle_indicator`, `aura_config`) |
| Particles, light, shadows, gear glow | `src/particles/`, `src/lighting.rs`, `src/shadows.rs`, `src/gear_glow.rs` |
| Sound | `src/audio/` |
| Leftovers of the 3D plan | `crates/idlecore-core/src/assets.rs` |
| Web packaging | `Dockerfile`, `docker/server.ts`, `docker/precompress.ts` |

Paths starting with `src/` are inside `crates/idlecore-client/`.

In `idlecore-core/src/assets.rs` the client uses only `VehicleAssetType`, `CosmeticAssetType` and `vehicle_material_spec` (trail colour and timing). `AssetManager`, `TerrainColors`, the `.glb` path lists, animation clip names and 3D shapes are not wired. No `.glb` file exists in the project.

## Differences from the original spec

| Original | Today |
|---|---|
| Procedural 3D placeholders, player as tetrahedron | Changed: 2D sprites, 5 characters |
| Low-poly glTF import, under 500 triangles per model | Dropped: no 3D models. The triangle test checks unused shapes in core |
| 5 vehicle models with animations | Only the Horse has art and animation; the other 4 were never built |
| Hat, aura and trail models | Never built; only the local F7 preview |
| Animated aura and trail for bought cosmetics | Never built |
| Wheat, Tree and RareHerb models | Changed: crop sprites with growth frames and 16 tree sprites |
| 6 terrain materials | Changed: generated ground for 9 land terrains, plus water and villages |
| Particle effects | Built, and wider than planned |
| Textures up to 512x512 | Not enforced; 7 directly named sheets are larger |
| Animation at 30 fps minimum | Not applicable: pixel art uses the frame times above |
| Loading under 100 ms per asset | Never measured |
| `scripts/prepare_assets.sh`, Blender conversion | Never built |

## Acceptance criteria

Tests were read, not run.

- [x] Every terrain has its own ground look (`biomes_read_as_distinct_colors`)
- [x] The player is drawn as an animated character (`every_character_sheet_exists_with_exact_case`)
- [x] Every enemy kind has animations (`every_roster_kind_has_an_animation_set`, `sheet_files_exist_with_the_declared_grid`)
- [x] Crops show growth stages (`plot_stage`)
- [x] Polluted hexes have a marker (`update_plant_visuals`)
- [x] Asset paths written in code exist and are safe for the web (`every_literal_asset_path_in_code_exists_with_exact_case`)
- [x] Every sound cue has its files, within the size limits (`every_cue_variant_file_exists`, `web_audio_budget_stays_small`)
- [x] Particles have a global limit (`global_cap_holds_under_a_storm_of_requests`)
- [ ] All 5 vehicles have art and animation (only the Horse)
- [ ] Other players are seen riding
- [ ] Bought hats, auras and trails appear on the character
- [ ] Loading time is measured
- [ ] The art author is credited in the game

## Dúvidas

**D1. O que fazer com a arte que tem licença restrita?**
Hoje quase toda a arte vem do pacote EmanuelleDev. A licença permite usar no jogo, mas exige crédito e proíbe redistribuir os arquivos. O repositório é público e inclui o pacote, até os arquivos-fonte. O jogo não mostra crédito.
- a) (recomendado) Tirar o pacote do repositório público, guardá-lo em local privado e criar uma tela de créditos.
- b) Pedir autorização por escrito ao autor e criar a tela de créditos.
- c) Trocar tudo por arte própria, partindo dos scripts em `tools/art`. É o caminho mais demorado.

**Resposta:** _(aguardando)_

**D2. Os sons da pasta `khron` vão entrar no jogo?**
Hoje são 17 arquivos que o jogo não usa, e a pasta ainda não foi enviada ao git. Os sons em uso são todos livres (CC0).
- a) (recomendado) Continuar só com sons livres e deixar essa pasta fora do git e da versão web.
- b) Usar esses sons, depois de conferir se a licença permite publicá-los na web.

**Resposta:** _(aguardando)_

**D3. O que fazer com Scooter, Motorcycle, Boat e Airplane?**
Mesma decisão do spec 006: responda em [006, D1](../006-vehicles/spec.md).

**D4. Chapéus, auras e rastros comprados devem aparecer no personagem?**
Mesma decisão do spec 007: responda em [007, D1](../007-cosmetics/spec.md).

**D5. Os outros jogadores devem ver você montado no cavalo?**
Hoje só você se vê montado; para os outros, seu personagem aparece andando a pé.
- a) (recomendado) Sim, mostrar o cavalo para todos.
- b) Não, deixar como está.

**Resposta:** _(aguardando)_

**D6. Quer uma tela de carregamento?**
Hoje o jogo abre direto e as imagens vão aparecendo. Se um arquivo falhar, nada avisa.
- a) (recomendado) Sim, uma tela simples com progresso e aviso de erro.
- b) Não, manter a entrada direta.

**Resposta:** _(aguardando)_
