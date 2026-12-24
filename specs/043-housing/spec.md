# Spec 043: Housing

> **Objective:** Let the player build a home block by block, live in it and get something back from it.

**Status:** Implemented
**Reviewed against code:** 2026-12-24

## Current behaviour

### The home
- A home is a closed room with a door, a full roof and a bed. Its comfort sets one of four tiers: Abrigo, Casa simples, Casa aconchegante, Casa completa. The tier sets how long the rest lasts and the XP bonus while rested.
- Resting in the bed (`T`) binds the home: the player wakes there after dying (order in [003](../003-player-spawn/spec.md)).
- Houses and pieces have no level and no health. Walls stop enemies and nothing damages them. Pieces cannot be rotated.
- There is no land claim. What protects a house is the minimum distance between buildings of players who are not in the same party.

### Build mode

**Opening.** `B` (can be remapped) or the "Construir" tab. `B`, `Esc`, the close button or opening another panel leaves it. On a gamepad, D-pad down opens it and B/Circle closes it. While it is open the player does not attack with the mouse.

**Panel.** Eight groups in two rows that stay on screen while the list scrolls: Paredes, Pisos (floors, rugs and roofs), Móveis, Cômodos (kitchen and bathroom), Enfeites, Quintal, Fazenda, Raros. `Q` and `E` change group, each group remembers its last chosen piece, and the list scrolls to the piece picked with a gamepad. Every piece shows its icon, cost against what is available (bag plus own chests in reach) and comfort. Six pieces in Raros (armchair, sofa, cat tower, phone booth, moai, fountain) cost no material: each needs its own item, sold by the village vendor ([010](../010-economy/spec.md)). They give 5 to 16 comfort, and removing one returns the item.

**Looks.** Many pieces come in several colours or designs that cost the same: 13 wall colours in three patterns, 20 windows, 8 doors, 18 beds and so on. The chosen piece shows a miniature of each one. A click picks it, `R` (Y/Triangle on a gamepad) goes to the next, and each piece remembers its choice. Placing another look over the same piece swaps it and costs nothing. A window or door takes the colour of the painted wall beside it.

**Big pieces.** Some pieces cover several slots: dining table, swing, stall, barrel pile, mill, silo, coop, barn, stable, greenhouse. Every slot must be free. Removing any part removes the whole piece and returns its full cost.

**Wall pieces.** Pictures, clock, mirrors, weapons and curtains hang on a wall or window that faces the camera. They hide when the wall is lowered. Removing the wall, or turning it into a door, also takes them down and returns their cost.

**Gate.** A gate opens when someone comes near. It stops enemies, not players, and does not close a room.

**Farm pieces.** The Fazenda group has machines and buildings that do something, described in [044](../044-living-world/spec.md). The panel says what each one does.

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

**Removing.** Right click removes at once, also by dragging, with no confirmation and no preview of what comes back. It takes the layer of the chosen piece first, then what hangs on the wall, solid, floor, roof. The refund is **100%** of the cost, to the block's owner. Removing a chest also returns its contents to the owner.

**Who may edit.** The owner and members of the owner's party.

**Swapping.** Placing a different piece of the same layer over an old one replaces it and returns the old material. Furniture only swaps with furniture.

**Chests.** A chest is a house piece (`StorageChest`). Its content list opens in the inventory while the owner stands on the chest's tile; there is no click on the chest itself.

A block is stored as one row per slot. The `kind` column holds the piece id and, for a look other than the first, `#` and its number (`bed#3`). The extra slots of a big piece are rows of kind `part#n`, where `n` gives the distance to the first slot.

The chest record is the table `defense_structure`; its `level`, `total_xp`, `hp` and `capital_id` columns have no effect. Tables: [019](../019-database-schema/spec.md).

## Where it lives

| What | Where |
|---|---|
| Build mode: panel, keys, cursor, preview | `crates/idlecore-client/src/housing/build.rs` (`HouseBuild`, `house_keys`, `house_cursor`, `problem`, `removal_order`, `rebuild_house_ui`) |
| Plugin registration | `crates/idlecore-client/src/housing/mod.rs` (`HousingPlugin`), added in `main.rs` |
| Gamepad | `crates/idlecore-client/src/pad/bindings.rs` (`Mode::Build`), `pad/mod.rs` |
| Pieces, looks, costs | `crates/idlecore-core/src/housing/catalog.rs` (`PIECES`) |
| Art of each look | `crates/idlecore-client/src/housing/looks.rs`, `art.rs` |
| Rules and limits | `crates/idlecore-core/src/housing.rs` (`split`, `buildable`, `swaps`, `REACH`, `ROOF_SPAN`, `MAX_BLOCKS`, `NEIGHBOR_GAP`) |
| Reducers `place_block`, `remove_block` | `crates/idlecore-server/src/reducers/housing.rs`, rules in `crates/idlecore-server/src/housing.rs` |
| Chest contents | `crates/idlecore-server/src/buildings.rs`, `storage.rs`; `crates/idlecore-client/src/inventory/chest.rs` |

## Acceptance criteria

- [x] The `B` key and the "Construir" tab both open build mode (`the_build_tab_and_the_key_both_open_the_house_builder`).
- [x] The preview explains distance, missing material and unsupported roof (`building_explains_what_is_wrong`).
- [x] Swapping counts the material that comes back (`swapping_a_wall_counts_the_material_that_comes_back`).
- [x] Each group remembers its piece (`tabs_remember_their_piece`).
- [x] Right click starts with the layer being edited (`right_click_starts_with_the_layer_being_edited`).
- [x] Only the owner and the party edit a house (`only_the_owner_and_the_party_touch_a_house`).
- [x] Every look of every piece has its own picture (`every_look_of_every_piece_is_its_own_picture`).
- [x] Each piece remembers its colour (`each_piece_remembers_its_colour`).
- [x] Big pieces need room and wall pieces need a wall (`big_pieces_need_room_and_wall_pieces_need_a_wall`).
- [x] A gate opens for people and not for monsters (`a_gate_opens_for_people_and_not_for_monsters`).
- [ ] The preview turns red for every reason the server would refuse.
- [ ] Pieces can be rotated.
- [ ] A built piece can be inspected by click or hover.

## Dúvidas

**D1. Os móveis devem poder girar?**
Hoje toda peça tem uma única posição. Girar exige desenhos novos para cada lado do móvel e um campo novo no banco.
- a) Não por enquanto (recomendado).
- b) Só espelhar para a esquerda ou direita, que é mais simples.
- c) Girar nos quatro lados.

**Resposta:** _(aguardando)_

**D2. A prévia deve avisar todos os motivos de recusa antes do clique?**
Hoje ela pode aparecer verde e o servidor recusar, por exemplo na água, na área da vila, perto da casa de outro jogador ou sobre uma árvore.
- a) Sim, mostrar vermelho com o motivo em todos os casos que o jogo consegue ver (recomendado).
- b) Deixar como está: a mensagem aparece depois do clique.

**Resposta:** _(aguardando)_

**D3. Remover deve pedir confirmação?**
Hoje o botão direito remove na hora, até arrastando, e devolve 100% do material. Remover um baú devolve tudo o que está nele para a mochila do dono.
- a) Confirmar só para baú com itens; o resto continua imediato (recomendado).
- b) Nunca confirmar, como hoje.
- c) Confirmar também para móveis raros.

**Resposta:** _(aguardando)_

**D4. Clicar ou passar o mouse em uma peça da casa deve mostrar informações?**
Hoje não mostra nada: não dá para ver o dono nem o conforto de uma peça já colocada.
- a) Sim, um rótulo simples com nome, dono e conforto, só no modo de construção (recomendado).
- b) Não precisa.

**Resposta:** _(aguardando)_

**D5. Quem está no seu grupo deve poder usar o seu baú?**
Hoje só o dono abre o baú. Mesmo assim, alguém do grupo pode remover o baú ou colocar outro móvel no lugar dele; o conteúdo volta para a mochila do dono.
- a) O grupo não abre nem remove baús dos outros (recomendado: evita surpresas).
- b) O dono escolhe, em cada baú, se o grupo pode abrir.
- c) Deixar como está.

**Resposta:** _(aguardando)_

**D6. A casa do jogador deve poder ser atacada por inimigos?**
Hoje não: os blocos não têm vida, e o inimigo barrado por uma parede desiste depois de 8 segundos.
- a) Manter a casa sempre segura (recomendado: combina com um jogo de exploração de longo prazo, e ninguém perde a construção enquanto está fora).
- b) Criar um evento de invasão opcional, que só começa quando o dono está online e aceita.
- c) Permitir que inimigos quebrem blocos a qualquer momento.

**Resposta:** _(aguardando)_

**D7. O jogador deve poder reservar um terreno antes de construir?**
Hoje não existe posse de terra. O que protege a casa é a distância mínima de 4 espaços entre blocos de jogadores que não são do mesmo grupo. Um vizinho pode, portanto, cercar uma casa e impedir que ela cresça.
- a) Deixar como está por enquanto (recomendado: é simples, e dá para rever se houver reclamações).
- b) Reservar automaticamente uma área maior em volta da cama do jogador.
- c) Trazer de volta a compra de terreno, pedaço por pedaço.

**Resposta:** _(aguardando)_
