# Spec 029 — Unified UI: one tabbed "Command Panel"

> **Objective:** every big in-game window (bag, recipes, market, professions, skills, journal, collection) is a tab of one shared panel, with one frame, one look and only one tab visible at a time.

**Status:** Partially implemented (the panel and its tabs work; tab icons were never built, the per-tab hint line was dropped as a shared element, and three tabs have long lists with no mouse-wheel or touch scrolling)
**Reviewed against code:** 2026-12-22

This describes the Bevy client. It is client-only: no table or reducer belongs to this spec. This spec owns windows, tabs and the keys that open them. The content of each tab belongs to the spec of its topic.

## Current behaviour

### Tabs

| Tab (on screen) | Code name | Default key | Content | Content spec |
|---|---|---|---|---|
| Mochila | `Tab::Inventory` | `Tab` or `I` | equipment, weapon mastery, upgrade box, 27 bag slots + 9 hotbar slots, nearby chest | [033](../033-weapons-armor-matrix/spec.md) (gear stats) |
| Receitas | `Tab::Forge` | `G` | known recipes and crafting | [022](../022-crafting/spec.md) |
| Construir | `Tab::Build` | `B` | none: it closes the panel and opens the house builder | none |
| Mercado | `Tab::Market` | `K` | recipe scroll market between players | [011](../011-marketplace/spec.md) |
| Ofícios | `Tab::Professions` | `J` | vigor and the six professions | [017](../017-level-progression/spec.md) |
| Habilidades | `Tab::Skills` | `H` | choose the Q / E / R skills | [037](../037-combat-rebuild/spec.md) |
| Diário | `Tab::Journal` | `N` | story, daily tasks | none |
| Coleção | `Tab::Collection` | `L` | collection book | none |

### Opening, switching, closing

- Key of a tab: opens the panel on it; if another tab is open, switches to it; if that tab is already open, closes the panel.
- Clicking a tab chip follows the same rule, so clicking the active chip closes the panel.
- `Esc` and the red `X` close the panel.
- `T` (interact) in the world: the village market board opens Mercado; the quest board opens Diário; a workbench or station, and the village fire, open Receitas. With Receitas open, `T` closes the panel.
- Clicking the quest tracker on the HUD can open Diário.
- Keys do nothing before login, while the player name is being edited, and while the options menu is open.
- All these keys can be rebound in Opções > Teclas, and the key badge on each chip follows the change. `Esc` is fixed. `I` is a second fixed key for Mochila unless the player gives `I` to another action.

### The Construir tab

There is no build page inside the panel. Opening this tab, or pressing `B`, closes the panel and turns on the house builder: its own side window on the right (also layer 20), with the world still clickable. `B`, `Esc`, its "Fechar" button, or opening any other tab turns it off.

### Frame

- Centred, 40 px from the top, at most 78% of the window height, layer 20 (`GlobalZIndex`).
- As wide as the tab row or the active tab, whichever is larger. Tab content is stretched to the panel, minimum 452 px.
- Top row: eight chips (label + key badge), the player's gold, `X`. The active chip has a brown background, gold border, bright text and a glowing gold underline; hover gives a faint gold border.
- Opening animation: 0.12 s, growing from 94% to 100%. Switching tabs slides the content 6 px.
- Sounds: one for open, one for close, one for changing tab.
- The frame has no shared hint line. Mochila, Receitas and Habilidades show their own help text.

### Scrolling

| Where | Mouse wheel | Touch drag | Gamepad right stick |
|---|---|---|---|
| Panel body, when the whole tab is too tall | yes | yes | yes |
| Receitas, Diário, Coleção lists | yes | no | yes |
| Chest list in Mochila | yes | no | yes |
| Mercado, Ofícios, Habilidades lists (limited to 50%, 50% and 46% of the window height) | **no** | **no** | yes |

There is no visible scroll bar.

### The game while the panel is open

- Blocked: left-click attack, world clicks, skills `Q` / `E` / `R` and right-click skill, party keys `P` / `Y`.
- Still works: walking, running, dodge, attack with `F`, changing weapon (`C`, `V`), hotbar keys `1`-`9`, map `M`. The game never pauses.
- Hidden: beginner tips, quest tracker, boss bar.

### Gamepad

- The Select button opens Mochila; up opens Diário; down opens the house builder.
- Inside the panel, LB / RB walk the seven tabs in a loop, skipping Construir. B or Select closes it.
- The focus ring moves with the directional pad or left stick; A confirms. Walking stops while a window is open.
- The key badges on the chips are hidden, except on Mochila, whose badge shows the Select button's name. A line of button help also appears.

### Touch

- The "Bag" button opens Mochila; the other tabs are reached by tapping their chips. "Act" works as `T` and "Menu" opens the options.
- Touch controls exist only in the web build. The touch buttons hide before login and while Mochila or the options menu is open, but stay on screen with the other tabs. The joystick is never hidden.

### Options menu (separate window)

- Opened with `O`, with `Esc` when nothing else is open, with "Menu" on touch, or with Start on a gamepad. It is not a tab: 600 px wide, centred, layer 38, dark background. Opening it closes the panel. The world does not pause.
- Pages: **Geral** (music, effects, mute, interface size 80 / 90 / 100 / 110 / 125%, screen shake, fewer effects, lighter nights and caves, FPS and ping), **Teclas** (rebinding, with a swap offer when the key is taken), **Controle** (gamepad help). `Tab` or LB / RB change page.
- Choices are saved on the device: a file in the user's home, or browser storage on the web.

### Order of `Esc`

1. Options menu: cancel a pending key change, otherwise close it.
2. Command panel or house builder: close it.
3. Expanded minimap, then world map: close it.
4. Nothing open: open the options menu.

The minimap and world map are separate from the panel: see [009](../009-minimap/spec.md). The login screen is [014](../014-player-identity/spec.md).

### Shared look

Colours, spacing, corner sizes, font sizes, buttons, cards and bars live in `ui/theme.rs`: dark brown surfaces with gold trim. `ui/panel.rs` holds a few aliases and the tab colours. Game font: Inter SemiBold. Several HUD modules still define some colours of their own; the touch controls keep the old blue-grey look.

## Where it lives

| Piece | Path (under `crates/idlecore-client/src/`) |
|---|---|
| Panel state, frame, tabs, keys, scrolling | `ui/panel.rs`: `CommandPanel`, `Tab`, `TabContent`, `on_key`, `PanelPlugin`, `scroll_area` |
| Look and shared widgets | `ui/theme.rs`, `ThemePlugin` |
| Mochila | `inventory/panel.rs`, `inventory/equip.rs` (`sync_inventory_from_panel`), `inventory/chest.rs` |
| Receitas | `net/forge.rs` |
| Construir | `housing/build.rs`: `HouseBuild::follow`, `house_keys` |
| Mercado, Ofícios, Habilidades | `market_ui.rs`, `professions_ui.rs`, `skills_ui.rs` |
| Diário, Coleção | `quests/mod.rs`, `quests/journal.rs`, `quests/book.rs` |
| Opening from the world | `places/mod.rs` (`Places::interact`), `net/plugin/interact.rs` |
| Options, key map, `Esc` order | `settings/menu.rs` (`escape_step`), `settings/keys.rs`, `settings/store.rs` |
| Gamepad | `pad/mod.rs` (`turn_tab`, `walk_menus`), `pad/bindings.rs` |
| Touch | `touch.rs` |
| Sounds | `audio/systems.rs`: `panel_cue` |

`Inventory.open` still exists, but only mirrors "panel open on Mochila".

## Differences from the original spec

| Original | Today |
|---|---|
| Three tabs: Bag, Forge, Build | Eight tabs, labels in Portuguese |
| Build tab lists tower-defence structures | Removed with that system; the tab is a shortcut to the house builder |
| Forge tab sells weapons and arrows | Replaced by recipes and crafting |
| 90 px from the top, 70% max height | 40 px, 78% |
| No scrolling, content is clipped | Body and most lists scroll; Mercado, Ofícios and Habilidades lists do not by wheel or touch |
| Blue-grey palette in `ui/panel.rs` | Brown and gold palette in `ui/theme.rs` |
| 64 x 22 px chips of equal width | 32 px high, width follows the label |
| Hint line under the tab row for every tab | Dropped; some tabs show their own help |
| Tab icons from the atlas (optional) | Never built; text and key badge only |
| Closing the Build tab keeps the build mode armed | `B` and `Esc` both turn the house builder off |
| Structure-select window adopts the same colours | Removed with that system |
| Attack and dodge keep their keys with the panel open | True for `F` and dodge; click attack and Q / E / R are blocked |

## Acceptance criteria

- [x] Only one tab is visible at a time (`sync_panel_tabs`).
- [x] A tab key opens, switches or closes. Tests: `closed_panel_opens_onto_the_pressed_tab`, `pressing_another_tab_key_switches_without_closing`, `pressing_the_active_tab_key_closes`, `skills_tab_toggles_like_the_others`.
- [x] `Esc` only closes the panel, and never opens the options menu while the panel is open. Tests: `esc_only_closes_and_never_reopens`, `escape_closes_the_nearest_thing_before_opening_the_menu`.
- [x] The Construir tab and `B` both start the house builder. Test: `the_build_tab_and_the_key_both_open_the_house_builder`.
- [x] The village market board opens Mercado. Test: `boards_open_their_panels` (it skips the check when the board is too far from the local origin).
- [x] The gamepad walks every tab except Construir. Test: `shoulder_buttons_walk_every_tab_but_build`.
- [x] The old panel colour `0.07, 0.07, 0.10` is no longer repeated anywhere in the client.
- [ ] Every list in every tab can be scrolled with the mouse wheel and by touch.
- [ ] Every UI colour comes from the shared theme.
- [ ] Tabs have icons.

## Dúvidas

**D1. O que o jogador pode fazer com uma janela aberta?** Hoje ele anda, corre, esquiva e ataca com `F`, mas o ataque com clique e as habilidades Q, E e R ficam bloqueados.
- a) (recomendado) Bloquear também o `F` e manter andar e esquivar, para dar tempo de fugir.
- b) Liberar tudo que é tecla, inclusive Q, E e R.
- c) Bloquear tudo, inclusive andar.

**Resposta:** _(aguardando)_

**D2. As oito abas devem continuar numa fileira só?** Hoje são oito nomes escritos, sem ícones, e a fileira define a largura mínima da janela.
- a) (recomendado) Pôr um ícone em cada aba e mostrar o nome só na aba ativa. Ocupa menos espaço e ajuda no celular.
- b) Ícone e nome em todas.
- c) Deixar só texto, como hoje.

**Resposta:** _(aguardando)_

**D3. "Construir" deve continuar sendo uma aba?** Hoje ela não mostra nada: fecha a janela e abre o modo de construção na lateral. No controle, ela é pulada.
- a) (recomendado) Manter como atalho, com aparência de botão, para não parecer uma aba comum.
- b) Tirar da fileira e deixar só a tecla `B`. No celular seria preciso criar um botão novo.
- c) Deixar como está.

**Resposta:** _(aguardando)_

**D4. O celular é uma plataforma para valer?** Hoje há só um botão para abrir janelas ("Bag"), os botões estão em inglês e com visual antigo, e eles só somem da tela quando a aba aberta é a Mochila (ou o menu de opções). O direcional na tela nunca some.
- a) (recomendado) Tratar como apoio: traduzir, usar o visual novo e esconder os botões e o direcional em qualquer janela.
- b) Fazer uma tela própria para celular, com janelas em tela cheia.
- c) Não investir em celular agora.

**Resposta:** sim, o celular é uma plataforma do jogo. Falta escolher entre a) e b) para as janelas; veja D5. _(2026-12-22)_

**D5. Como devem ser as janelas no celular?**
O celular passou a ser plataforma do jogo (D4). Hoje as oito abas ficam em uma fileira só, feita para telas largas. Os botões de combate no toque são decididos em [034, D5](../034-combat-game-feel/spec.md).
- a) (recomendado) A mesma janela, adaptada: ocupa a tela toda em telas pequenas, com abas por ícone, botões maiores e tudo em português.
- b) Uma interface separada só para celular, com o dobro de trabalho a cada tela nova.

**Resposta:** _(aguardando)_
