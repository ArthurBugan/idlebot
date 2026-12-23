# Spec 009: Minimap and Global Map

> **Objective:** show the player where they are and what is around them (minimap), and let them look at the whole Earth, mark a place and start a shrine trip (world map).

**Status:** Partially implemented (minimap and world map work; clicking the map to teleport to any hex was replaced by shrine travel)
**Reviewed against code:** 2026-12-22


## Current behaviour

There are two separate things: the **minimap**, a square on the HUD, and the **world map**, which is the game camera zoomed out until the ground is replaced by a picture of the Earth. The minimap and the world map's icons and buttons are hidden until login. North is always up.

### Minimap

- **Place:** bottom-left corner, 10 px from the edges; top-left on touch devices.
- **Size:** 180 px, or 340 px when expanded with `M` (rebindable in the options; right stick press on a gamepad). `Esc` also shrinks it.
- **Zoom:** four fixed steps. Default is the second. Change with the wheel over the minimap, or `+` / `-` (also numpad). The `+` / `-` keys change the game camera zoom at the same time.

| Step | World units per image pixel | Width shown, 180 px | Width shown, 340 px |
|---|---|---|---|
| 1 | 1.5 | about 150 m | about 280 m |
| 2 (default) | 2.5 | about 250 m | about 470 m |
| 3 | 4.0 | about 400 m | about 750 m |
| 4 | 7.0 | about 700 m | about 1,300 m |

- **Refresh:** at most once every 0.15 s (about 7 times per second). One image pixel is 2 screen pixels. The terrain is repainted only when the player moves a pixel, the zoom or size changes, or new terrain loads.
- **Frame:** the header shows the zone name and level coloured by danger, or the village name, plus an "N". The footer shows ping (left) and FPS (right).
- **Clicking it does nothing**, except on the "Mapa do mundo" button. Clicks on it do not attack or build.

What is drawn, from bottom to top:

| Item | Look |
|---|---|
| Terrain, by type; lakes and rivers lighter than sea | coloured ground, dark where terrain is not loaded |
| Village roofs, fences, plaza and floors | their own colours, in place of the terrain |
| Trees | small dots coloured by tree style |
| Undiscovered caves, ruins and lairs near the player (landmark cells around the current one, 20 tiles each) | white dot; the nearest one sticks to the edge when out of frame |
| Villages, own bed, own campfire, discovered sites | the same icons as the world map, only when in frame |
| Personal marker | flag icon, sticks to the edge when out of frame |
| Items on the ground | one yellow pixel |
| Living enemies | red; magenta when more than 4 levels above the player; larger and gold when elite |
| World boss | purple dot, sticks to the edge when out of frame |
| Other living players | light blue; green for party members. No names. Players who went offline nearby are drawn too |
| The player | pale arrow in the centre, turned to the facing direction |

Enemies and other players come only from the area the client receives, 14 tiles (about 270 m) each way from the last subscription centre; party members are received at any distance but are still drawn only when inside the frame. So the wide steps show terrain further away than they show creatures.

### World map

- **Opening:** zoom the camera out below 9 px per world unit; or press `M` and then "Mapa do mundo"; or interact (`T`) with a shrine. The last two jump to a view of the whole Earth.
- **Closing:** zoom in, "Voltar", `Esc`, or arrive from a trip. "Voltar" and arriving from a trip restore the previous camera zoom if the map was opened by button or shrine, and the default zoom if it was opened by zooming out; `Esc` always restores the default zoom.
- **Moving:** drag with the right mouse button; the wheel zooms by a factor of 1.8 per notch. The gamepad moves a cursor with the left stick and the map with the right stick.
- **Picture:** biome colours of the real Earth, drawn in 256 px tiles with detail levels 0 to 15, computed in the background (at most 6 at a time, about 384 kept). The whole Earth is visible from the start: there is no fog and no "explored" state.
- **Icons:** the 6 villages (with name), the player ("Você"), own bed, own campfire, every cave, ruin or lair the player has discovered, and the personal marker. A site whose chest is empty is grey. A green gem marks a shrine that is unlocked. At most 120 icons are shown, and one closer than 17 px to another already placed is hidden; the marker, the selected place and the player come first.
- **Not shown:** other players, party members, enemies, the world boss and undiscovered sites.
- **Card:** hovering or clicking an icon shows its name, details, distance and, for an unlocked shrine, the trip price or what is missing. A clicked place also offers "Viajar [Enter]" (only when the trip is possible), "Marcar aqui" and "Fechar".
- **Opening from a shrine** preselects the closest other unlocked shrine.
- Trip rules and prices belong to [008 Teleport](../008-teleport/spec.md); the server decides them.

### Personal marker

- One per player. A left click on an empty point of the Earth places it; clicking it again removes it. If a card is open, a click on empty ground only closes the card.
- On the ground, an arrow near the edge of the screen points to it and shows the distance. Directions wrap around the globe.
- It disappears with the message "Você chegou ao seu marcador" within 10 world units (about 11 m).
- It is saved on the device (a file in the home folder, or browser storage on the web), per player name. It is not on the server, so it does not follow the player to another device and party members cannot see it.

### Touch

`+` / `-` buttons zoom the camera, so the world map opens by zooming out. The code that places markers, selects icons and drags the map reads only the mouse, and there is no touch button that expands the minimap.

## Where it lives

- `crates/idlecore-client/src/minimap.rs`: `MinimapState`, `spawn_minimap_ui`, `handle_input`, `redraw_minimap`, `ZOOMS`
- `crates/idlecore-client/src/world_map.rs`: `WorldMapPlugin`, `SHOW_BELOW_ZOOM`, Earth tiles
- `crates/idlecore-client/src/places/`: `map.rs` (icons, card, clicks, buttons), `marks.rs` (`Places`, `refresh_marks`), `icons.rs`, `compass.rs` (arrow), `store.rs` (saved marker), `travel.rs` (shrine trip)
- `crates/idlecore-client/src/plugins/camera.rs`: `CameraZoom`, `MapPan`, `globe_fit_zoom`
- `crates/idlecore-client/src/zone_hud.rs` (header text), `housing/sites.rs` (`marker`), `net/region.rs` (`REGION_RADIUS`), `settings/keys.rs`, `settings/menu.rs` (`Esc`), `pad/` (gamepad)
- `crates/idlecore-core/src/minimap.rs`: the original model (`ZoomLevel`, `Minimap`, `ObjectMarker`, `VisionConfig` fog, `RotationMode`, `MinimapWaypoint`). It has tests but no client or server code calls it.

## Differences from the original spec

| Original requirement | Today |
|---|---|
| Overlay in the bottom-right corner | Changed: bottom-left, top-left on touch |
| Zoom levels of 5, 20 and 64 hexes | Changed: four steps in world units; the old levels exist only in unused core code |
| Show other players in range | Done, as dots |
| Show plants, pollution and hexes | Changed: terrain and scenery trees are drawn; planted crops and hex pollution have no marker |
| Marker labels | Changed: names only on the world map, for villages and the player |
| Click a hex to choose a teleport destination | Not wired: the technical panel still has a "Teleport (hex)" button, but nothing sets the destination, so it only asks for one. Shrine travel took its place |
| Global map toggle with the full 64-hex grid | Changed: the map covers the whole Earth and opens by camera zoom; `M` only enlarges the minimap |
| Update at 30 fps | Changed: about 7 times per second |
| Fog and player-up rotation (in core code) | Not wired |

## Acceptance criteria

Tests are named where they exist; they were not run in this review.

- [x] The minimap draws terrain around the player and an arrow for the facing direction (no test)
- [x] Other players, enemies, ground items and the world boss appear on the minimap (no test)
- [x] The minimap zooms in four steps and stops at both ends (no test on the client code)
- [x] Only the personal marker, among the place icons, stays at the minimap edge (`the_minimap_keeps_only_the_personal_marker_at_the_edge`)
- [x] The world map fits the whole Earth and clicks land where the icon is (`the_whole_earth_fits_and_clicks_land_where_the_icon_is`)
- [x] A click places, removes or selects (`clicking_sets_clears_and_selects`)
- [x] Every village is on the map with an open shrine (`every_village_is_on_the_map_with_an_open_shrine`)
- [x] The saved marker survives a restart (`markers_survive_a_round_trip_and_garbage_is_ignored` covers the format)
- [x] The arrow points to the marker and stops on arrival (`the_arrow_points_to_the_marker_and_stops_on_arrival`)
- [ ] Clicking a hex selects a teleport destination
- [ ] The map can be dragged and marked by touch

## Dúvidas

**D1. A tecla `M` deve abrir direto o mapa do mundo?**
Hoje `M` só aumenta o minimapa, e é preciso clicar em "Mapa do mundo" para ver o mapa grande.
- a) (recomendado) `M` abre e fecha o mapa do mundo; o minimapa fica sempre no tamanho pequeno.
- b) `M` alterna em três passos: pequeno, grande, mapa do mundo.
- c) Deixar como está.

**Resposta:** _(aguardando)_

**D2. O mapa do mundo deve esconder o que o jogador ainda não explorou?**
Hoje a Terra inteira e as 6 vilas aparecem desde o início; só cavernas, ruínas e covis precisam ser descobertos.
- a) (recomendado) Manter a Terra e as vilas visíveis, e destacar as regiões já visitadas, para dar sensação de progresso sem deixar ninguém perdido.
- b) Cobrir com névoa tudo o que não foi visitado.
- c) Deixar como está.

**Resposta:** _(aguardando)_

**D3. O grupo deve aparecer no mapa do mundo?**
Hoje os amigos do grupo são pontos verdes só no minimapa, sem nome, e somem quando saem do quadro.
- a) (recomendado) Mostrar os amigos com nome no mapa do mundo e presos à borda do minimapa quando longe.
- b) O mesmo, e também compartilhar o marcador pessoal com o grupo.
- c) Deixar como está.

**Resposta:** _(aguardando)_

**D4. O teleporte clicando em qualquer lugar do mapa acabou de vez?**
Mesma decisão do spec 008: responda em [008, D1](../008-teleport/spec.md).

**D5. O mapa precisa funcionar por toque no celular?**
Hoje dá para abrir o mapa pelo botão de afastar, mas arrastar e marcar lugares só foi programado para o mouse e o controle.
- a) (recomendado) Sim: arrastar com um dedo, tocar para marcar e um botão de mapa na tela.
- b) Não agora; o foco é computador e controle.

**Resposta:** _(aguardando)_

**D6. O minimapa deve mostrar plantações e poluição?**
O plano original pedia isso. Hoje aparecem árvores do cenário, mas não o que foi plantado nem os lugares poluídos.
- a) (recomendado) Mostrar só as plantações do próprio jogador prontas para colher.
- b) Mostrar plantações e poluição.
- c) Não mostrar, para não encher o minimapa.

**Resposta:** _(aguardando)_
