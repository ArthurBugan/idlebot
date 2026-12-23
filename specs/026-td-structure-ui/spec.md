# Spec 026 — Structure interaction: click-select, attack area, upgrade panel

> **Objective:** let the player inspect, place, upgrade and remove the structures they build.

**Status:** Superseded
**Reviewed against code:** 2026-12-22

The structures this spec was written for (towers, defence walls, traps) left the game together with the Capital and the raids. Their selection panel, attack-area overlay and upgrade button are gone from the server and from the Bevy client. What the player builds today is a house, block by block, and the screen for that is the house build mode described below. No other spec covers housing yet, so this file only describes the build **screen**, not every housing rule. Chest rules are in [024](../024-capital-progression/spec.md).

## Current behaviour

### What no longer exists

- No towers, traps or defence walls, no raids to defend against, no attack range or slow area.
- No click-to-select, selection ring, structure panel or hover label for anything built.
- No level or XP on a built piece, and no health on a house block. Enemies are stopped by walls but nothing damages them.
- No rotation, and no field that stores one.

### What replaced it: house build mode

**Opening.** `B` (can be remapped) or the "Construir" tab. `B`, `Esc`, the close button or opening another panel leaves it. On a gamepad, D-pad down opens it and B/Circle closes it. While it is open the player does not attack with the mouse.

**Panel.** Four groups: Paredes, Pisos (floors, rugs and roofs), Móveis, Raros. `Q` and `E` change group, and each group remembers its last chosen piece. Every piece shows its icon, cost against what is available (bag plus own chests in reach) and comfort.

**Preview.** The chosen piece is drawn at the slot under the cursor, green when the client sees no problem and red otherwise, with the reason in the panel. The client checks:

| Check | Rule |
|---|---|
| Distance | 24 units from the player (`REACH`) |
| Ancient places | no building there |
| Slot | must be free in that layer (floor, solid, roof), or hold a piece that can be swapped |
| Roof | needs a wall, window or door within 5 slots (`ROOF_SPAN`) |
| Material | full cost, counting what a swapped piece gives back |

If the slot already holds the same piece, the preview is red and the click does nothing, although the panel text says the piece is ready to place.

The server repeats these checks and adds others that the preview does **not** show: water, village, city and spawn area, tilled soil, uncut trees and objects on the ground, another player's building within 4 slots, a player in the way, and the limit of 1500 blocks per player. In those cases the preview can be green and the server still refuses, with a message.

**Placing.** Left click places at once; holding and dragging places a line. There is no confirmation step.

**Removing.** Right click removes at once, also by dragging, with no confirmation and no preview of what comes back. It takes the layer of the chosen piece first, then solid, floor, roof. The refund is **100%** of the cost, to the block's owner. Removing a chest also returns its contents to the owner.

**Who may edit.** The owner and members of the owner's party.

**Swapping.** Placing a different piece of the same layer over an old one replaces it and returns the old material. Furniture only swaps with furniture.

**Chests.** A chest is a house piece (`StorageChest`). Its content list opens in the inventory while the owner stands on the chest's tile; there is no click on the chest itself.

### What is left of the old system

- Table `defense_structure` is still in use, but only as the chest record. Its `level`, `total_xp`, `hp` and `capital_id` columns have no effect.
- Tables `capital`, `territory`, `raid_wave` and `scheduled_raid_tick` remain defined and nothing fills them. A `scheduled_raid_tick` row left over from the old version runs the retirement once and is then deleted.
- The retirement (`retire::run`) deletes old structures and gives the owner the full material cost plus the XP invested in them. Chests are kept and become house pieces; where a chest may not stand, its contents and price go back to the owner.

Table details: [019-database-schema](../019-database-schema/spec.md). Scheduled jobs: [015-scheduler-security](../015-scheduler-security/spec.md).

## Where it lives

| What | Where |
|---|---|
| Build mode: panel, keys, cursor, preview | `crates/idlecore-client/src/housing/build.rs` (`HouseBuild`, `house_keys`, `house_cursor`, `problem`, `removal_order`, `rebuild_house_ui`) |
| Plugin registration | `crates/idlecore-client/src/housing/mod.rs` (`HousingPlugin`), added in `main.rs` |
| Gamepad | `crates/idlecore-client/src/pad/bindings.rs` (`Mode::Build`), `pad/mod.rs` |
| Pieces, costs, limits | `crates/idlecore-core/src/housing.rs` (`PIECES`, `REACH`, `ROOF_SPAN`, `MAX_BLOCKS`, `NEIGHBOR_GAP`) |
| Reducers `place_block`, `remove_block` | `crates/idlecore-server/src/reducers/housing.rs`, rules in `crates/idlecore-server/src/housing.rs` |
| Chest contents | `crates/idlecore-server/src/buildings.rs`, `storage.rs`; `crates/idlecore-client/src/inventory/chest.rs` |
| Retirement and refund | `crates/idlecore-server/src/retire.rs`, `crates/idlecore-core/src/retired.rs` |
| Old tables | `crates/idlecore-server/src/types/capital_tables.rs` |

## Differences from the original spec

| Original requirement | Today |
|---|---|
| Click a structure to select it, with a ring | Removed; house pieces have nothing equivalent |
| Attack area, frost slow area, trap footprint | Removed with towers and traps |
| Panel with level, HP, damage, range, XP | Removed |
| Upgrade button (`transfer_building_xp`) | Removed; reducer no longer exists |
| Remove button, second click to confirm, 50% refund shown | Changed: right click, no confirmation, 100% refund, not shown beforehand |
| Hover label over a structure | Removed; not built for house pieces |
| Ghost preview, green or red | Exists for house pieces; some server rules are not shown |
| Rotate with `R` in 90° steps, `rot` column | Never built |
| Chest panel with item count | Changed: chest contents open in the inventory by proximity |
| No touch model for building | Still no touch control made for building (`touch.rs` has none); gamepad was added |

## Acceptance criteria

For the build mode that exists today. Tests are named where they exist; they were not run in this review.

- [x] The `B` key and the "Construir" tab both open build mode (`the_build_tab_and_the_key_both_open_the_house_builder`).
- [x] The preview explains distance, missing material and unsupported roof (`building_explains_what_is_wrong`).
- [x] Swapping counts the material that comes back (`swapping_a_wall_counts_the_material_that_comes_back`).
- [x] Each group remembers its piece (`tabs_remember_their_piece`).
- [x] Right click starts with the layer being edited (`right_click_starts_with_the_layer_being_edited`).
- [x] Only the owner and the party edit a house (`only_the_owner_and_the_party_touch_a_house`).
- [x] Old structures are refunded at full cost plus invested XP (`buildings_give_back_price_and_xp`).
- [ ] The preview turns red for every reason the server would refuse.
- [ ] Pieces can be rotated.
- [ ] A built piece can be inspected by click or hover.

## Dúvidas

**D1. Este spec pode ser encerrado e a construção de casas ganhar um spec próprio?**
Hoje nenhum spec descreve as casas (peças, custos, conforto, cama, limites). Este aqui falava de torres, que não existem mais.
- a) Sim: encerrar o 026 e criar um spec só de casas (recomendado).
- b) Transformar o 026 no spec de casas, mudando o título.

**Resposta:** _(aguardando)_

**D2. Os móveis devem poder girar?**
Hoje toda peça tem uma única posição. Girar exige desenhos novos para cada lado do móvel e um campo novo no banco.
- a) Não por enquanto (recomendado).
- b) Só espelhar para a esquerda ou direita, que é mais simples.
- c) Girar nos quatro lados.

**Resposta:** _(aguardando)_

**D3. A prévia deve avisar todos os motivos de recusa antes do clique?**
Hoje ela pode aparecer verde e o servidor recusar, por exemplo na água, na área da vila, perto da casa de outro jogador ou sobre uma árvore.
- a) Sim, mostrar vermelho com o motivo em todos os casos que o jogo consegue ver (recomendado).
- b) Deixar como está: a mensagem aparece depois do clique.

**Resposta:** _(aguardando)_

**D4. Remover deve pedir confirmação?**
Hoje o botão direito remove na hora, até arrastando, e devolve 100% do material. Remover um baú devolve tudo o que está nele para a mochila do dono.
- a) Confirmar só para baú com itens; o resto continua imediato (recomendado).
- b) Nunca confirmar, como hoje.
- c) Confirmar também para móveis raros.

**Resposta:** _(aguardando)_

**D5. Clicar ou passar o mouse em uma peça da casa deve mostrar informações?**
Hoje não mostra nada: não dá para ver o dono nem o conforto de uma peça já colocada.
- a) Sim, um rótulo simples com nome, dono e conforto, só no modo de construção (recomendado).
- b) Não precisa.

**Resposta:** _(aguardando)_
