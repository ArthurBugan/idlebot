# Spec 029 — Unified UI: one tabbed "Command Panel"

> **Objective:** every big in-game window (bag, recipes, market, professions, skills, journal, collection, talents, world, friends) is a tab of one shared panel, with one frame, one look and only one tab visible at a time.

**Status:** Partially implemented (the panel, its tabs and the phone interface work; some HUD modules still define their own colours)
**Reviewed against code:** 2026-12-25

This describes the Bevy client. It is client-only: no table or reducer belongs to this spec. This spec owns windows, tabs and the keys that open them. The content of each tab belongs to the spec of its topic.

## Current behaviour

### Tabs

| Tab (on screen) | Code name | Default key | Content | Content spec |
|---|---|---|---|---|
| Mochila | `Tab::Inventory` | `Tab` or `I` | equipment, weapon mastery, upgrade box, 60 bag slots + 9 hotbar slots, "Jogar fora" (or drag out of the window) to throw items on the ground, nearby chest | [033](../033-weapons-armor-matrix/spec.md) (gear stats) |
| Receitas | `Tab::Forge` | `G` | known recipes and crafting | [022](../022-crafting/spec.md) |
| Construir | `Tab::Build` | `B` | none: it closes the panel and opens the house builder | none |
| Mercado | `Tab::Market` | `K` | recipe scroll market between players | [011](../011-marketplace/spec.md) |
| Ofícios | `Tab::Professions` | `J` | vigor and the six professions | [017](../017-level-progression/spec.md) |
| Habilidades | `Tab::Skills` | `H` | choose the Q / E / R skills | [037](../037-combat-rebuild/spec.md) |
| Diário | `Tab::Journal` | `N` | story, daily tasks | none |
| Coleção | `Tab::Collection` | `L` | collection book | none |
| Talentos | `Tab::Stars` | `U` | talents, and the constellation behind a switch | [045](../045-talents-and-unique-gear/spec.md), [040](../040-constellation/spec.md) |
| Mundo | `Tab::World` | `X` | corruption, depths and village works | [039](../039-corruption/spec.md), [041](../041-village-works/spec.md), [042](../042-depths/spec.md) |
| Amigos | `Tab::Social` | `V` | own name and character, friends, people nearby, silenced players, profiles | [014](../014-player-identity/spec.md) |

Two more pages use the same frame but have no chip in the tab row: `Tab::Shop` ("Mercador", opened at the village vendor, see [010](../010-economy/spec.md)) and `Tab::Home` (the phone menu, below).

### Opening, switching, closing

- Key of a tab: opens the panel on it; if another tab is open, switches to it; if that tab is already open, closes the panel.
- Clicking a tab chip follows the same rule, so clicking the active chip closes the panel.
- `Esc` and the red `X` close the panel.
- `T` (interact) in the world: the village market board opens Mercado; the quest board opens Diário; the vendor opens Mercador; a village work opens Mundo; a workbench or station, and the village fire, open Receitas. With Receitas open, `T` closes the panel.
- Clicking the quest tracker on the HUD can open Diário.
- Keys do nothing before login, while something is being typed (chat, a name), and while the options menu is open.
- All these keys can be rebound in Opções > Teclas, and the key badge on each chip follows the change. `Esc` is fixed. `I` is a second fixed key for Mochila unless the player gives `I` to another action.

### The Construir tab

It is a shortcut, drawn like the other chips. There is no build page inside the panel. Opening this tab, or pressing `B`, closes the panel and turns on the house builder: its own side window on the right (also layer 20), with the world still clickable. `B`, `Esc`, its "Fechar" button, or opening any other tab turns it off.

### Action bar

The bar at the bottom of the screen has two blocks, each under its own bar (`inventory/hotbar.rs`, `status_hud.rs`, `stamina_hud.rs`):

| Block | On top | Below |
| --- | --- | --- |
| Items | life: red, purple while poisoned; lost life lingers in yellow; the heart beats at 30% or less | nine quick slots, `1`-`9` |
| Abilities | stamina: green, amber when low, red with "Sem fôlego" when exhausted | `Q`, `E`, `R` and dodge, with cost and cooldown |

- Level and XP run along the bottom. The active item name, the Descansado timer and the arrow count sit above the bar.
- Slots are 52 px and shrink to as little as 38 px on narrow windows, leaving room for the minimap.
- On phones life and stamina share one line and the abilities stay on the round touch buttons.
- The bar hides while the panel window would cover it.

### Frame

- Centred, 40 px from the top, layer 20 (`GlobalZIndex`).
- Always the same size: 1160 px wide (or the whole window, if narrower) and 660 px tall (never more than 86% of the window height). It does not change with the tab; content is at least 480 px tall, so on a small window the page scrolls. Longer content scrolls and returns to the top when the tab changes.
- Top row: eleven chips, the player's gold, `X`. Every chip is 74 x 48 px, with the icon, the name under it and the key in the corner. Nothing changes size when a tab opens or the mouse passes. The active chip has a brown background, gold border, bright text and a glowing gold underline; hover gives a faint gold border.
- Opening animation: 0.12 s, growing from 94% to 100%. Switching tabs has no movement.
- Sounds: one for open, one for close, one for changing tab.
- The frame has no shared hint line. Mochila, Receitas and Habilidades show their own help text.

### Tab layouts

Every tab fills the whole frame with framed panes (`ui/kit.rs`: `tab_root`, `pane_node`, `fill_list`, `fact`, `pill`, `empty_state`). Lists grow to use the free space instead of having a fixed height, and an empty list explains what to do instead of leaving a hole.

| Tab | Layout |
|---|---|
| Mochila | left: animated hero between the six worn slots, four stats, mastery, upgrade box; right: bag, quick bar, and the nearby chest (or how to get one) |
| Receitas | stations with known/total and "Aqui perto"; a grid of every recipe (known first, unknown as dark shapes with their level); details of the chosen one with materials, buttons, or how to discover it |
| Mercado | left: offers and a price guide (unknown recipes grouped by level, never named); right: your scrolls, and how to get more when you have three or fewer |
| Ofícios | stamina on top, then six cards with level, bar, bonus, how to train and what the next level gives |
| Habilidades | the three slots on top, skills in two columns |
| Diário | chapter goals and reward on the left, daily tasks on the right |
| Coleção | pages and regions in a side list, two columns of entries |
| Talentos | two buttons switch between Talentos (tiers and picks) and Constelação (level bar on top, one pane per branch, five marks per star) |
| Mundo | corruption and Depths side by side; village works below (away from a village, what each stage gives) |
| Amigos | own card, friends, people near and group tips on the left; the open profile (yours by default) on the right |
| Mercador | the vendor on top, goods in two columns |

On the phone Receitas, Mercado and Coleção keep the panes side by side and each one scrolls alone; the other tabs scroll as one page.

### Gear comparison

- Pointing at a piece of gear that is not worn shows a second card beside its description (`inventory/compare.rs`): the piece worn in that slot and, under "Se você trocar", each stat that changes, green when better and red when worse. Damage and defense include the weapon base and the upgrade level; weapons also compare hits per second. An empty slot compares against nothing. On the phone the same list appears in the item details.

### Skill slots

- On the phone the quick slots are 48 px and the skills are round buttons.
- A skill slot shows its own symbol (`skill_art.rs`), the key, the stamina cost, and the seconds left while recharging. The symbol goes dim when the weapon in hand does not serve. An empty slot shows "+".
- Pointing at a slot shows name, description and costs, or what is missing. Clicking opens Habilidades, where the same symbols are used.

### Scrolling

| Where | Mouse wheel | Touch drag | Gamepad right stick |
|---|---|---|---|
| Panel body, when the whole tab is too tall | yes | yes | yes |
| Receitas, Diário, Coleção lists | yes | yes | yes |
| Chest list in Mochila | yes | yes | yes |
| Mercado, Ofícios, Habilidades lists | yes | yes | yes |

A thin gold mark on the right edge shows the position whenever there is more to see (`scroll_cues`).

### The game while the panel is open

- With a window open the hero stands still: no walking, dodge, attack, skills or `C` weapon change. Hotbar keys `1`-`9`, `T` and the map key `M` still work. The game never pauses.
- Hidden: beginner tips, quest tracker, boss bar.

### Gamepad

- The Select button opens Mochila; up opens Diário; down opens the house builder.
- Inside the panel, LB / RB walk the ten tabs in a loop, skipping Construir. B or Select closes it.
- The focus ring moves with the directional pad or left stick; A confirms. Walking stops while a window is open.
- The key badges on the chips are hidden, except on Mochila, whose badge shows the Select button's name. A line of button help also appears.

### Phone interface

Phones and tablets have their own shell, chosen when the browser reports a touch screen (desktop builds can force it with `IDLEBOT_TOUCH=1`). It is played with the phone sideways; upright shows "Vire o celular de lado para jogar". The scale follows the screen size.

- **Playing:** a stick that appears where the left thumb lands (a long pull runs), and on the right Atacar (with the picture of the weapon in hand), Esquiva, the three skills with their cooldown, and Usar (same as `T`; holding it packs up a station). Several fingers work at once. Attack and skills aim at the nearest enemy in reach, otherwise ahead. Two fingers zoom. Tapping the quick bar selects the slot. Usar acts on the slot in front of the hero.
- **Menu:** opens a full-screen grid with every window plus Mapa and Opções. "Voltar" returns to the grid, and from the grid to the game. "Bolsa" goes straight to the bag.
- **Bag:** a separate screen. A tap selects an item and shows its description with the actions that fit it: Equipar, Usar, Aprender receita, Colocar no chão, Pôr na barra, Mover, Travar, Guardar no baú, Desmontar (asks twice).
- **Other windows:** full width, larger lists. A button acts when the finger lifts, so dragging a list never presses anything.
- **House builder:** tap to place, hold to remove.
- Texts name the screen buttons instead of keys.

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

Colours, spacing, corner sizes, font sizes, buttons, cards and bars live in `ui/theme.rs`: dark brown surfaces with gold trim. `ui/panel.rs` holds a few aliases and the tab colours. Game font: Inter SemiBold. Several HUD modules still define some colours of their own.

## Where it lives

| Piece | Path (under `crates/idlecore-client/src/`) |
|---|---|
| Panel state, frame, tabs, keys, scrolling | `ui/panel.rs`: `CommandPanel`, `Tab`, `TabContent`, `on_key`, `PanelPlugin`, `scroll_area` |
| Look and shared widgets | `ui/theme.rs`, `ThemePlugin`, `ui/kit.rs` |
| Mochila | `inventory/panel.rs`, `inventory/equip.rs` (`sync_inventory_from_panel`), `inventory/chest.rs` |
| Receitas | `net/forge.rs`, `net/forge/recipes.rs` |
| Construir | `housing/build.rs`: `HouseBuild::follow`, `house_keys` |
| Mercado, Ofícios, Habilidades | `market_ui.rs`, `professions_ui.rs`, `skills_ui.rs` |
| Talentos, Mundo | `themes/talents.rs`, `themes/stars.rs`, `themes/world_tab.rs`, `themes/mod.rs` (`keys`, `interact`) |
| Mercador | `shop_ui.rs` |
| Diário, Coleção | `quests/mod.rs`, `quests/journal.rs`, `quests/book.rs` |
| Opening from the world | `places/mod.rs` (`Places::interact`), `net/plugin/interact.rs` |
| Options, key map, `Esc` order | `settings/menu.rs` (`escape_step`), `settings/keys.rs`, `settings/store.rs` |
| Gamepad | `pad/mod.rs` (`turn_tab`, `walk_menus`), `pad/bindings.rs` |
| Phone controls, taps, scrolling | `touch.rs` |
| Phone grid and header | `ui/mobile.rs` |
| Phone bag | `inventory/mobile_bag.rs` |
| Sounds | `audio/systems.rs`: `panel_cue` |

`Inventory.open` still exists, but only mirrors "panel open on Mochila".

## Differences from the original spec

| Original | Today |
|---|---|
| Three tabs: Bag, Forge, Build | Eleven chips, labels in Portuguese |
| Build tab lists tower-defence structures | Removed with that system; the tab is a shortcut to the house builder |
| Forge tab sells weapons and arrows | Replaced by recipes and crafting |
| 90 px from the top, 70% max height | 40 px, 86% |
| No scrolling, content is clipped | Body and lists scroll by wheel, finger and stick |
| Blue-grey palette in `ui/panel.rs` | Brown and gold palette in `ui/theme.rs` |
| 64 x 22 px chips of equal width | 74 x 48 px, equal width |
| Hint line under the tab row for every tab | Dropped; some tabs show their own help |
| Tab icons from the atlas (optional) | Built with item icons; the name always shows under the icon |
| Closing the Build tab keeps the build mode armed | `B` and `Esc` both turn the house builder off |
| Structure-select window adopts the same colours | Removed with that system |
| Attack and dodge keep their keys with the panel open | Dropped: an open window stops the hero |

## Acceptance criteria

- [x] Only one tab is visible at a time (`sync_panel_tabs`).
- [x] A tab key opens, switches or closes. Tests: `closed_panel_opens_onto_the_pressed_tab`, `pressing_another_tab_key_switches_without_closing`, `pressing_the_active_tab_key_closes`, `skills_tab_toggles_like_the_others`.
- [x] `Esc` only closes the panel, and never opens the options menu while the panel is open. Tests: `esc_only_closes_and_never_reopens`, `escape_closes_the_nearest_thing_before_opening_the_menu`.
- [x] The Construir tab and `B` both start the house builder. Test: `the_build_tab_and_the_key_both_open_the_house_builder`.
- [x] The village market board opens Mercado. Test: `boards_open_their_panels` (it skips the check when the board is too far from the local origin).
- [x] The gamepad walks every tab except Construir. Test: `shoulder_buttons_walk_every_tab_but_build`.
- [x] The old panel colour `0.07, 0.07, 0.10` is no longer repeated anywhere in the client.
- [x] Every list in every tab can be scrolled with the mouse wheel and by touch.
- [x] Every window can be reached on a phone (`the_home_screen_reaches_every_window_once`).
- [x] Fighting works with two thumbs (tests in `touch.rs`; seen in a phone-sized window, not on a real phone).
- [ ] Every UI colour comes from the shared theme.
- [x] Every tab has its own icon and its name, at a fixed width (`every_tab_has_its_own_picture`, `every_tab_name_fits_a_fixed_width_and_the_row_fits_the_window`).

## Dúvidas

**D1. O que o jogador pode fazer com uma janela aberta?** Hoje ele anda, corre, esquiva e ataca com `F`, mas o ataque com clique e as habilidades Q, E e R ficam bloqueados.
- a) (recomendado) Bloquear também o `F` e manter andar e esquivar, para dar tempo de fugir.
- b) Liberar tudo que é tecla, inclusive Q, E e R.
- c) Bloquear tudo, inclusive andar.

**Resposta:** c). Com uma janela aberta o herói fica parado: não anda, não esquiva e não ataca. _(2026-12-23)_

**D2. As oito abas devem continuar numa fileira só?** Hoje são oito nomes escritos, sem ícones, e a fileira define a largura mínima da janela.
- a) (recomendado) Pôr um ícone em cada aba e mostrar o nome só na aba ativa. Ocupa menos espaço e ajuda no celular.
- b) Ícone e nome em todas.
- c) Deixar só texto, como hoje.

**Resposta:** b). Ícone e nome em todas, com largura fixa. O nome que aparecia só na aba ativa fazia as abas crescerem e foi rejeitado. _(2026-12-24)_

**D3. "Construir" deve continuar sendo uma aba?** Hoje ela não mostra nada: fecha a janela e abre o modo de construção na lateral. No controle, ela é pulada.
- a) (recomendado) Manter como atalho, com aparência de botão, para não parecer uma aba comum.
- b) Tirar da fileira e deixar só a tecla `B`. No celular seria preciso criar um botão novo.
- c) Deixar como está.

**Resposta:** a). Continua como atalho, com cara de botão. _(2026-12-23)_

**D4. O celular é uma plataforma para valer?** Hoje há só um botão para abrir janelas ("Bag"), os botões estão em inglês e com visual antigo, e eles só somem da tela quando a aba aberta é a Mochila (ou o menu de opções). O direcional na tela nunca some.
- a) (recomendado) Tratar como apoio: traduzir, usar o visual novo e esconder os botões e o direcional em qualquer janela.
- b) Fazer uma tela própria para celular, com janelas em tela cheia.
- c) Não investir em celular agora.

**Resposta:** sim, o celular é uma plataforma do jogo. Falta escolher entre a) e b) para as janelas; veja D5. _(2026-12-22)_

**D5. Como devem ser as janelas no celular?**
O celular passou a ser plataforma do jogo (D4). Hoje as oito abas ficam em uma fileira só, feita para telas largas. Os botões de combate no toque são decididos em [034, D5](../034-combat-game-feel/spec.md).
- a) (recomendado) A mesma janela, adaptada: ocupa a tela toda em telas pequenas, com abas por ícone, botões maiores e tudo em português.
- b) Uma interface separada só para celular, com o dobro de trabalho a cada tela nova.

**Resposta:** b). Uma interface separada só para o celular. _(2026-12-23)_

**D6. O que fazer quando o herói apanha com uma janela aberta?**
Com uma janela aberta o herói fica parado (D1), mas o jogo não pausa: um inimigo pode bater nele enquanto o jogador olha a mochila, sem poder fugir.
- a) (recomendado) Fechar a janela sozinha no primeiro golpe recebido, com o som de fechar, para o jogador reagir.
- b) Só avisar: a borda da janela pisca em vermelho e o herói continua parado.
- c) Deixar como está.

**Resposta:**
