# Spec 016: Assets (Placeholder → Low-Poly → Polish)

> **Objective:** define which art, sound and effects the game uses, where they come from, and how the client loads them.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-25

The game is 2D pixel art. The original 3D plan (tetrahedron, glTF models, triangle budgets) was replaced by sprite sheets. Hats, auras and trails still have no real art.

## Current behaviour

### Loading
- Bevy `0.20.1`, one `Camera2d`, nearest-neighbour filtering (`ImagePlugin::default_nearest`).
- Native reads `crates/idlecore-client/assets/`. The web build reads the same tree from the site root: the `Dockerfile` copies `assets/*` next to the wasm, without `.meta` checks.
- Most world art, village art, furniture and item icons live in packed sheets. `src/art/` finds each picture by key in the baked table; `SlicedAtlas` holds the crops the world uses.
- Characters need all their sheets loaded before any character appears. Enemies use Bevy texture atlases.
- The light shader and the UI font (Inter SemiBold) are built into the binary. On the desktop build, Noto Sans (with Symbols, Symbols 2, Math and Emoji) and GNU Unifont are read from `assets/fonts` as fallbacks for any letter or symbol Inter lacks (about 15 MB, `ui/fonts.rs`); the web build does not load them. The FiraSans and Pixelify Sans files are shipped but no code uses them.
- **Loading screen** (`src/loading.rs`): covers the game until five essential sheets are ready (login scene, logo, world, items, houses). The bar and text appear only after 0.3 s. A file that fails is named, with "Tentar de novo" and "Continuar assim mesmo". After 10 s the player can go on, and after 30 s the game opens by itself.
- Any other file that fails is written to the log once and the player gets one notice.
- **Web page** (`docker/index.html`): shows the download of the game with a percentage, warns after 20 s without progress, and shows an error with "Recarregar" when it fails. The page itself is no longer cached for days.
- There is no loading-time measurement and no level-of-detail art. Some decoration, shadows and particles are skipped when zoomed out.

### Characters
- Five playable looks: Alex, Josh, Lyria, Manu, Tori. The player chooses one on first entering and pays to change it later ([007](../007-cosmetics/spec.md)), and the choice is saved in the player's `avatar`.
- Each character is put together from layers in `assets/models/cf/Hero/`: its own body, hands and hair, plus shared horse, tools and plate armour sheets. The clips are idle, walk, the tools and weapons (sword, bow, axe, sickle, pickaxe, hoe, fists and more), two for the horse, and actions (watering, pick up, cheer, hurt, dead, casting, waiting and reeling a fishing line, swimming).
- Idle, walk, hurt, dead and swim frames are 32x32 px; tool, weapon and most action frames are 64x64; horse frames are 32x48. Sheets have down, up and side rows, and the side row is mirrored.
- Frame times: walk 0.11 s, run 0.08 s, idle 0.16 s, attack 0.07 s (or the weapon's swing time spread over its frames).
- Worn helmet, chest, legs and boots add plate layers coloured with one of 11 material palettes; a helmet replaces the hair. Other players' armour is baked a few characters per frame.
- Other players are drawn with idle, walk, attack, fishing and dead frames, on the horse or in the boat when they ride.

### Enemies
Every one of the 19 enemy kinds has idle, walk, attack, hurt and dead clips. Species and behaviour: [025](../025-enemy-overhaul/spec.md).

### World
- **Ground:** generated in code, 25x25 px, 8 variants for each land terrain except City. Water is one generated texture with 6 frames, changed every 0.3 s and tinted by water type.
- **Villages:** flat-colour roads and plazas, 7 house sprites, an animated fountain and stall, wells, lamps, barrels, boards and seven people ([044](../044-living-world/spec.md)).
- **Shores, bridges, waterfalls, weather and animals:** [044](../044-living-world/spec.md).
- **Trees:** 17 sprites chosen by biome, each with a stump; those with an animation sheet also shake when hit.
- **Tilled plots:** dry or wet soil, with the crop's own growth frames. Growth rules: [004](../004-interactions/spec.md).
- **Old whole-hex plants:** still drawn as plain coloured diamonds if such data exists. The game client no longer plants them.
- **Polluted hexes:** a plain diamond 2.4 units wide, dark by default. If the eco rating is below 25 it is translucent brown; at 80 or more it is translucent green (2.2 units in both cases).
- **Housing:** walls, floors and roofs are drawn in code; furniture comes from the baked House sheet.

### Vehicles and cosmetics
- **Horse:** idle and running clips in the character sheets. **Boat:** an animated canoe (`Boat.png`, 4 frames) drawn under the sailor. Both are bought at the village vendor. Rules: [006](../006-vehicles/spec.md).
- **Hat and aura cosmetics:** two flat-colour squares toggled with `F7`. This is a local preview: it is not linked to owned cosmetics and other players do not see it. Rules: [007](../007-cosmetics/spec.md).
- **Eco aura:** a translucent diamond behind your own character: blue from 100 eco points, green from 500, gold from 1000.

### Effects, light and sound
- **Particles:** 30 effect types, covering hits, deaths, dodging, gathering, fishing, crafting, level up, skills, fire, bosses, loot and gear upgrades. Limit: 2000 particles on native, 900 on web.
- **Teleport:** a ring of 8 squares lasting 0.6 s exists only for the old hex teleport, which the player can no longer trigger. Shrine travel has no effect of its own ([008](../008-teleport/spec.md)).
- **Light:** day and night over a 2-hour cycle, up to 48 lights on screen, with sun shadows.
- **Sound effects:** 101 cues using 353 OGG files, all made from Kenney packs by `tools/audio/kenney.py`, which levels them with a peak of at most -5 dB. Most use plain gain only; crackly or quiet voices (slime, snail, bone, orc, mushroom) also pass a soft limiter, and creature voices get growl and drive on purpose. In play, sounds that overlap share one volume budget (`Voices` in `audio/playback.rs`), and the same cue does not repeat within 45 ms (220 ms for enemy pain and wind-up cries). Tests set a limit of 4 MB for the folder and 64 KB per file.
- **Music:** 4 looping tracks of about 2 minutes chosen by biome, with a 2.5 s fade. Each one joins loops from Kenney's Music Loops.
- **Ambience:** rain and waterfall loops (`assets/audio/ambience/`), played near rain and waterfalls.

### Files, size and licences
- The game reads 250 PNG files from `assets/models/cf/`. They are baked from the Cute Fantasy packs in `assets/models/v2/` by `python3 tools/art/bake.py`, which also writes the crop table `src/art/table.rs`.
- `cf/` is in git, so a fresh clone runs and builds for the web. The source packs in `v2/` stay on the developer's computer and are only needed to bake again.
- Cute Fantasy licence: commercial use and changes are allowed; the files may not be redistributed or resold, even modified. The pack author gave the project owner permission to publish the art on the web and on GitHub (reported by the owner on 2026-12-24).
- All sounds and music in use are CC0, listed in `assets/audio/CREDITS.md`. Inter and Pixelify Sans include their OFL licence.
- The original audio packs and `assets/audio/khron/` stay only on the developer's computer (`.gitignore`). `tools/audio/kenney.py` needs the Kenney packs in `assets/audio/`.
- **Web version:** `docker/pick_assets.py` copies only the files the code uses (609 files, 8.8 MB, sound included). The source packs are not published.

## Where it lives

| Topic | Path |
|---|---|
| Asset root, startup order | `crates/idlecore-client/src/main.rs` |
| Baking the art | `tools/art/bake.py` |
| Picture table and lookup | `src/art/` |
| Characters and armour | `src/skins/`, `src/armor_look.rs` |
| Enemies | `src/net/mob_anim.rs`, `src/net/td/textures.rs` |
| Ground, trees, food, villages, housing | `src/ground_art.rs`, `src/nature_art.rs`, `src/food_art.rs`, `src/village.rs`, `src/housing/art.rs` |
| Plants, plots, water | `src/world_floor/plants.rs`, `src/world_floor/water.rs` |
| Teleport ring, F7 preview | `src/assets.rs` |
| Boat, horse choice | `src/mounts.rs` |
| Eco aura | `src/plugins/player.rs` (`aura_config`) |
| Fallback fonts | `src/ui/fonts.rs` |
| Particles, light, shadows, gear glow | `src/particles/`, `src/lighting.rs`, `src/shadows.rs`, `src/gear_glow.rs` |
| Sound | `src/audio/` |
| Leftovers of the 3D plan | `crates/idlecore-core/src/assets.rs` |
| Web packaging | `Dockerfile`, `docker/server.ts`, `docker/precompress.ts` |

Paths starting with `src/` are inside `crates/idlecore-client/`.

In `idlecore-core/src/assets.rs` the client uses only `CosmeticAssetType`. `VehicleAssetType`, `vehicle_material_spec`, `AssetManager`, `TerrainColors`, the `.glb` path lists, animation clip names and 3D shapes are not wired. No `.glb` file exists in the project.

## Differences from the original spec

| Original | Today |
|---|---|
| Procedural 3D placeholders, player as tetrahedron | Changed: 2D sprites, 5 characters |
| Low-poly glTF import, under 500 triangles per model | Dropped: no 3D models. The triangle test checks unused shapes in core |
| 5 vehicle models with animations | Changed: two mounts, the Horse and the Boat, both with art and animation |
| Hat, aura and trail models | Never built; only the local F7 preview |
| Animated aura and trail for bought cosmetics | Never built |
| Wheat, Tree and RareHerb models | Changed: crop sprites with growth frames and 17 tree sprites |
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
- [x] Every mount has art and animation (Horse and Boat)
- [ ] Other players are seen riding (in the code; not yet checked in play)
- [ ] Bought hats, auras and trails appear on the character
- [x] Loading shows progress, names a broken file and never waits forever (tests in `loading.rs`; tried with a damaged file)
- [ ] Loading time is measured
- [ ] The art author is credited in the game

## Dúvidas

**D1. O que fazer com a arte que tem licença restrita?**
A arte agora vem dos pacotes Cute Fantasy, cuja licença proíbe redistribuir os arquivos.

**Resposta:** o autor do pacote autorizou publicar a arte na web e no GitHub (2026-12-24, informado pelo dono do projeto). As folhas geradas entram no git; os pacotes originais ficam só no computador do desenvolvedor.

**D2. Os sons da pasta `khron` vão entrar no jogo?**
Hoje são 17 arquivos que o jogo não usa, e a pasta ainda não foi enviada ao git. Os sons em uso são todos livres (CC0).
- a) (recomendado) Continuar só com sons livres e deixar essa pasta fora do git e da versão web.
- b) Usar esses sons, depois de conferir se a licença permite publicá-los na web.

**Resposta:** Resolvida: a pasta não existe mais; o jogo continua só com sons livres. _(2026-12-24)_

**D3. O que fazer com Scooter, Motorcycle, Boat e Airplane?**
Mesma decisão do spec 006: responda em [006, D1](../006-vehicles/spec.md).

**D4. Chapéus, auras e rastros comprados devem aparecer no personagem?**
Mesma decisão do spec 007: responda em [007, D1](../007-cosmetics/spec.md).

**D5. Os outros jogadores devem ver você montado no cavalo?**
Hoje só você se vê montado; para os outros, seu personagem aparece andando a pé.
- a) (recomendado) Sim, mostrar o cavalo para todos.
- b) Não, deixar como está.

**Resposta:** a). Já é assim no código: os outros jogadores aparecem montados. Falta conferir em jogo. _(2026-12-24)_

**D6. Quer uma tela de carregamento?**
Hoje o jogo abre direto e as imagens vão aparecendo. Se um arquivo falhar, nada avisa.
- a) (recomendado) Sim, uma tela simples com progresso e aviso de erro.
- b) Não, manter a entrada direta.

**Resposta:** a). Tela simples com progresso e aviso de erro. _(2026-12-24)_

**D7. Onde dar crédito ao autor da arte?**
A arte vem dos pacotes Cute Fantasy e os sons de pacotes Kenney, mas o jogo não mostra o nome de nenhum autor; os créditos estão só em arquivos do repositório.
- a) (recomendado) Uma página "Créditos" nas Opções, com arte, sons, músicas e fontes.
- b) Uma linha pequena na tela de carregamento.
- c) Só nos arquivos, como hoje.

**Resposta:**

**D8. A versão web deve carregar as fontes extras?**
No computador, nomes com símbolos, emojis ou outras escritas aparecem graças a fontes extras (cerca de 15 MB). Na web elas não são baixadas, então esses nomes viram quadradinhos, mas o download continua em cerca de 9 MB.
- a) (recomendado) Levar para a web só a Noto Sans e a Noto Emoji (cerca de 2,5 MB), que cobrem quase todos os nomes, baixadas depois que o jogo abre.
- b) Levar todas, mesmo quase dobrando o download.
- c) Deixar a web sem elas.

**Resposta:**
