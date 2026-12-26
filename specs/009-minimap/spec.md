# Spec 009: Minimap and Global Map

> **Objective:** show the player where they are and what is around them (minimap), and let them look at the whole Earth, mark a place and start a shrine trip (world map).

**Status:** Implemented (clicking the map to teleport to any hex was replaced by shrine travel)
**Reviewed against code:** 2026-12-24


## Current behaviour

There are two separate things: the **minimap**, a square on the HUD, and the **world map**, which is the game camera zoomed out until the ground is replaced by a picture of the Earth. The minimap and the world map's icons and buttons are hidden until login. North is always up.

### Minimap

- **Place:** bottom-left corner, 10 px from the edges; top-left on touch devices.
- **Size:** always 180 px.
- **Zoom:** four fixed steps. Default is the second. Change with the wheel over the minimap, or `+` / `-` (also numpad). The `+` / `-` keys change the game camera zoom at the same time.

| Step | World units per image pixel | Width shown |
|---|---|---|
| 1 | 1.5 | about 150 m |
| 2 (default) | 2.5 | about 250 m |
| 3 | 4.0 | about 400 m |
| 4 | 7.0 | about 700 m |

- **Refresh:** at most once every 0.15 s (about 7 times per second). One image pixel is 2 screen pixels. The terrain is repainted only when the player moves a pixel, the zoom changes, or new terrain loads.
- **Frame:** the header shows the zone name and level coloured by danger, or the village name, plus an "N". The footer shows ping (left) and FPS (right).
- **Clicking it opens the world map.** Clicks on it do not attack or build.

What is drawn, from bottom to top:

| Item | Look |
|---|---|
| Terrain, by type; lakes and rivers lighter than sea | coloured ground, dark where terrain is not loaded |
| Trails between villages and nearby places | dirt colour, in place of the terrain |
| Village roofs, fences, plaza and floors | their own colours, in place of the terrain |
| Trees | small dots coloured by tree style |
| Undiscovered caves, ruins and lairs near the player (landmark cells around the current one, 20 tiles each) | white dot; the nearest one sticks to the edge when out of frame |
| Villages, own bed, own campfire, discovered sites and waterfalls, the active region event | the same icons as the world map, only when in frame |
| Personal marker | flag icon, sticks to the edge when out of frame |
| Items on the ground | one yellow pixel |
| Living enemies | red; magenta when more than 4 levels above the player; larger and gold when elite |
| World boss | purple dot, sticks to the edge when out of frame |
| Other living players | light blue, no names. Players who went offline nearby are drawn too |
| Friends of the party who are online | larger green dot, sticks to the edge when out of frame |
| The player | pale arrow in the centre, turned to the facing direction |

Enemies and other players come only from the area the client receives, 14 tiles (about 270 m) each way from the last subscription centre; party members are received at any distance. So the wide steps show terrain further away than they show creatures.

### World map

- **Opening:** press `M` (rebindable; right stick press on a gamepad; the "Mapa" button on a touch screen), click the minimap, interact (`T`) with a shrine, or zoom the camera out below 9 px per world unit. All but the last jump to a view of the whole Earth. `M` closes an open panel first and does nothing while typing.
- **Closing:** `M` or "Voltar ao personagem [M]", `Esc`, zoom in, or arrive from a trip. The first three glide back to the hero in about a second, even after dragging the map; using the zoom on the way stops the glide. `M`, "Voltar" and arriving from a trip restore the previous camera zoom if the map was opened by button or shrine, and the default zoom if it was opened by zooming out; `Esc` always restores the default zoom.
- **Moving:** drag with the right mouse button; the wheel zooms by a factor of 1.8 per notch. The gamepad moves a cursor with the left stick and the map with the right stick.
- **Picture:** biome colours of the real Earth, drawn in 256 px tiles with detail levels 0 to 15, computed in the background (at most 6 at a time, about 384 kept). The whole Earth is visible from the start: there is no fog.
- **Visited regions:** areas of 64 by 64 tiles (about 1.2 km) where the player has been glow gold with a bright rim, and the plate at the bottom counts them ("8 regiões visitadas"). Zoomed out, neighbouring areas are joined into larger squares, never under 28 px and at most 900 at a time, so a visited place can be seen at any zoom. The rim never passes 4 px. The server keeps one bit per area, 64 areas per row, in the private table `explored`; each player receives only their own through the view `my_explored`. Discovered sites and opened villages count as visited too, so players from before this rule start with those.
- **Icons:** the 6 villages (with name; grey with a padlock on the ones whose shrine is still locked, see [008](../008-teleport/spec.md)), the player ("Você"), online friends of the party (green, with name and level), own bed, own campfire, every cave, ruin or lair the player has discovered, every waterfall discovered ([044](../044-living-world/spec.md)), the active region event ([047](../047-region-events/spec.md)), drawn with the lair icon and a card with level, count and time left, and the personal marker. A site whose chest is empty is grey. A green gem marks a shrine that is unlocked. At most 120 icons are shown, and one closer than 17 px to another already placed is hidden; the marker, the selected place, the player and the villages come first. A friend standing on another icon is drawn beside it instead of being hidden.
- **Not shown:** players outside the party, offline friends, friends in the depths while the player is outside (and the reverse), enemies, the world boss, undiscovered sites, plantations and pollution.
- **Card:** hovering or clicking an icon shows its name, details, distance and, for an unlocked shrine, the trip price or what is missing. A clicked place also offers "Viajar [Enter]" (only when the trip is possible), "Marcar aqui" and "Fechar".
- **Opening from a shrine** preselects the closest other unlocked shrine.
- Trip rules and prices belong to [008 Teleport](../008-teleport/spec.md); the server decides them.

### Personal marker

- One per player. A left click on an empty point of the Earth places it; clicking it again removes it. If a card is open, a click on empty ground only closes the card.
- On the ground, an arrow near the edge of the screen points to it and shows the distance. Directions wrap around the globe.
- It disappears with the message "Você chegou ao seu marcador" within 10 world units (about 11 m).
- It is saved on the device (a file in the home folder, or browser storage on the web), per player name. It is not on the server, so it does not follow the player to another device and party members cannot see it.

### Touch

The "Mapa" button on the screen, a tap on the minimap or Menu > Mapa opens the world map. On it one finger drags, a tap marks the ground or selects an icon (within 28 px), and two fingers zoom while the ground under them stays in place. The joystick and the fight buttons are hidden while the map is open.

## Where it lives

- `crates/idlecore-client/src/minimap.rs`: `MinimapState`, `spawn_minimap_ui`, `handle_input`, `redraw_minimap`, `clamp_to_edge`, `ZOOMS`
- `crates/idlecore-client/src/world_map.rs`: `WorldMapPlugin`, `SHOW_BELOW_ZOOM`, Earth tiles
- `crates/idlecore-client/src/places/`: `map.rs` (icons, card, clicks, buttons), `marks.rs` (`Places`, `refresh_marks`), `icons.rs`, `friends.rs` (party), `explored.rs` (visited regions), `compass.rs` (arrow), `store.rs` (saved marker), `travel.rs` (shrine trip)
- `crates/idlecore-client/src/plugins/camera.rs`: `CameraZoom`, `MapPan`, `globe_fit_zoom`
- `crates/idlecore-client/src/touch.rs`: `map_fingers`
- `crates/idlecore-core/src/explored.rs`, `crates/idlecore-server/src/explored.rs`, `types/map_tables.rs`: visited regions
- `crates/idlecore-client/src/zone_hud.rs` (header text), `housing/sites.rs` (`marker`), `net/region.rs` (`REGION_RADIUS`), `settings/keys.rs`, `settings/menu.rs` (`Esc`), `pad/` (gamepad)

## Differences from the original spec

| Original requirement | Today |
|---|---|
| Overlay in the bottom-right corner | Changed: bottom-left, top-left on touch |
| Zoom levels of 5, 20 and 64 hexes | Changed: four steps in world units; the old levels exist only in unused core code |
| Show other players in range | Done, as dots |
| Show plants, pollution and hexes | Changed: terrain and scenery trees are drawn; planted crops and hex pollution have no marker |
| Marker labels | Changed: names only on the world map, for villages, the player and party friends |
| Click a hex to choose a teleport destination | Removed ([008, D1](../008-teleport/spec.md)); shrine travel took its place |
| Global map toggle with the full 64-hex grid | Changed: the map covers the whole Earth and opens with `M` or by camera zoom |
| Update at 30 fps | Changed: about 7 times per second |
| Fog and player-up rotation (in core code) | Not wired; visited regions are highlighted instead of hiding the rest |

## Acceptance criteria

Tests are named where they exist.

- [x] The minimap draws terrain around the player and an arrow for the facing direction (no test)
- [x] Other players, enemies, ground items and the world boss appear on the minimap (no test)
- [x] The minimap zooms in four steps and stops at both ends (no test on the client code)
- [x] Only the personal marker, among the place icons, stays at the minimap edge (`the_minimap_keeps_only_the_personal_marker_at_the_edge`)
- [x] The world map fits the whole Earth and clicks land where the icon is (`the_whole_earth_fits_and_clicks_land_where_the_icon_is`)
- [x] A click places, removes or selects (`clicking_sets_clears_and_selects`)
- [x] Every village is on the map (`every_village_is_on_the_map_with_an_open_shrine`); one never reached shows a lock and how to open it (`a_village_never_reached_shows_a_lock_and_how_to_open_it`)
- [x] `M` opens and closes the world map, but not while typing (`m_opens_and_closes_the_map_but_not_while_typing`)
- [x] Visited regions stay visible at every zoom without flooding the screen (`visited_places_light_up_at_any_zoom_without_flooding_the_screen`)
- [x] Only online party friends in the same world are shown (`only_friends_who_are_playing_in_the_same_world_show_up`) and names stay readable when close (`friends_beside_me_step_aside_and_stay_readable`)
- [x] The saved marker survives a restart (`markers_survive_a_round_trip_and_garbage_is_ignored` covers the format)
- [x] The arrow points to the marker and stops on arrival (`the_arrow_points_to_the_marker_and_stops_on_arrival`)
- [x] The map can be dragged, zoomed and marked by touch (`one_finger_taps_or_drags_the_map`, `a_tap_marks_the_ground_and_reaches_icons_with_a_finger`, `a_pinch_on_the_map_keeps_the_ground_under_the_fingers`)

## Dúvidas

**D1. A tecla `M` deve abrir direto o mapa do mundo?**
Hoje `M` só aumenta o minimapa, e é preciso clicar em "Mapa do mundo" para ver o mapa grande.
- a) (recomendado) `M` abre e fecha o mapa do mundo; o minimapa fica sempre no tamanho pequeno.
- b) `M` alterna em três passos: pequeno, grande, mapa do mundo.
- c) Deixar como está.

**Resposta:** a). `M` abre e fecha o mapa do mundo. _(2026-12-24)_

**D2. O mapa do mundo deve esconder o que o jogador ainda não explorou?**
Hoje a Terra inteira e as 6 vilas aparecem desde o início; só cavernas, ruínas e covis precisam ser descobertos.
- a) (recomendado) Manter a Terra e as vilas visíveis, e destacar as regiões já visitadas, para dar sensação de progresso sem deixar ninguém perdido.
- b) Cobrir com névoa tudo o que não foi visitado.
- c) Deixar como está.

**Resposta:** a). Destacar as regiões visitadas. _(2026-12-24)_

**D3. O grupo deve aparecer no mapa do mundo?**
Hoje os amigos do grupo são pontos verdes só no minimapa, sem nome, e somem quando saem do quadro.
- a) (recomendado) Mostrar os amigos com nome no mapa do mundo e presos à borda do minimapa quando longe.
- b) O mesmo, e também compartilhar o marcador pessoal com o grupo.
- c) Deixar como está.

**Resposta:** a). Amigos com nome no mapa do mundo e presos à borda do minimapa. _(2026-12-24)_

**D4. O teleporte clicando em qualquer lugar do mapa acabou de vez?**
Mesma decisão do spec 008: responda em [008, D1](../008-teleport/spec.md).

**D5. O mapa precisa funcionar por toque no celular?**
Hoje dá para abrir o mapa pelo botão de afastar, mas arrastar e marcar lugares só foi programado para o mouse e o controle.
- a) (recomendado) Sim: arrastar com um dedo, tocar para marcar e um botão de mapa na tela.
- b) Não agora; o foco é computador e controle.

**Resposta:** a). Mapa por toque no celular. _(2026-12-24)_

**D6. O minimapa deve mostrar plantações e poluição?**
O plano original pedia isso. Hoje aparecem árvores do cenário, mas não o que foi plantado nem os lugares poluídos.
- a) (recomendado) Mostrar só as plantações do próprio jogador prontas para colher.
- b) Mostrar plantações e poluição.
- c) Não mostrar, para não encher o minimapa.

**Resposta:** c). Não mostrar. _(2026-12-24)_

**D7. O mapa do mundo deve mostrar o nível de cada região?**
Hoje o mapa pinta os biomas da Terra, mas não diz que Campos é nível 1 a 12 e Gelo Eterno 54 a 60. Num jogo de exploração, quem sobe de nível não sabe para onde ir sem andar até lá.
- a) (recomendado) Uma legenda com cores e faixas de nível, e o nível da região no card ao passar o mouse sobre o chão.
- b) Só a legenda.
- c) Deixar como está, para o jogador descobrir andando.

**Resposta:**

**D8. Chefe do mundo e evento de região devem ter ícones próprios no mapa do mundo?**
Hoje o chefe do mundo aparece só no minimapa, como ponto roxo, e o evento de região usa o mesmo ícone de um covil, o que confunde.
- a) (recomendado) Ícones próprios para os dois, com o chefe visível no mapa do mundo enquanto estiver vivo.
- b) Ícone próprio só para o evento; o chefe continua só no minimapa.
- c) Deixar como está.

**Resposta:**
