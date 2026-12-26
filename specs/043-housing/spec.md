# Spec 043: Housing

> **Objective:** Let the player build a home block by block, live in it and get something back from it.

**Status:** Implemented
**Reviewed against code:** 2026-12-25

## Current behaviour

### The home
- A home is a closed room with a door, a full roof and a bed. Its comfort sets one of four tiers, and the tier sets how long the rest lasts and the XP bonus while rested:

| Tier | Comfort | Rest | XP while rested |
|---|---|---|---|
| Abrigo | 0 to 9 | 15 min | +10% |
| Casa simples | 10 to 19 | 20 min | +12% |
| Casa aconchegante | 20 to 31 | 30 min | +15% |
| Casa completa | 32 or more | 45 min | +20% |

- Resting again does not add up: the rest ends at the later of the old end and the new one. A campfire gives the base +10% and unbinds the home.
- Resting in the bed (`T`) binds the home: the player wakes there after dying (order in [003](../003-player-spawn/spec.md)).
- Houses and pieces have no level and no health. Walls stop enemies and nothing damages them. Pieces cannot be rotated.
- A player who does not enter for 183 days has the house taken down: the material goes back to the bag, the land is paid at its resale price and a letter explains it. Details in [019](../019-database-schema/spec.md).
- House pieces need land that belongs to the builder or to someone in the builder's party. See "Land".

### Land

**Piece.** One piece of land is one map tile, 4 by 4 slots. Only house pieces need it: anyone may still till, plant and place stations on open ground, but not on another player's land.

**Price.** Every piece costs gold, including the first: `40 + 15n + 2n²`, where `n` is how many pieces the player already owns (40, 57, 78, 103...). A new player starts with 100 gold.

| Limit | Value |
|---|---|
| Pieces per player | 40 (`MAX_PLOTS`) |
| Separate places (pieces that touch by a side are one place) | 3 (`MAX_SITES`) |
| Pieces in one purchase | 16 (`MAX_BUY`) |
| Distance from the player | 45 units (`BUY_REACH`) |
| Free tiles between lands of players in different parties | 2 (`CLEAR_TILES`) |

Water, cities, villages, ancient places and the surroundings of the starting point are not for sale, nor is ground that holds another player's building.

**Selling.** Only an empty piece can be sold. It returns half of what was paid, and nothing if it was given for free. A sale that would leave the player with more than 3 separate places is refused.

**Who builds.** The owner of the land and the owner's party. The land owner may also remove what a former party member left there, except chests; the material goes to whoever built it.

**Houses built before land existed.** The first run of the server after the update gave each occupied tile, once and for free, to the player with most blocks on it (oldest block on a tie). That one-time step was removed in the 2026-12-26 schema cleanup.

**Buying in the game.** Build mode has two tabs, "Peças" and "Terreno". In "Terreno", borders show who owns each piece (gold: the player, blue: the party, red: others) and the label shows the price, the owner or the reason it is not for sale. Click or drag chooses pieces, `R` (Y/Triangle) or the panel button buys them, and right click on an own empty piece sells it. Both ask for confirmation. The server refuses a purchase that would cost more than the price shown.

### Build mode

**Opening.** `B` (can be remapped) or the "Construir" tab. `B`, `Esc`, the close button or opening another panel leaves it. On a gamepad, D-pad down opens it and B/Circle closes it. While it is open the player does not attack with the mouse.

**Panel.** Eight groups in two rows that stay on screen while the list scrolls: Paredes, Pisos (floors, rugs and roofs), Móveis, Cômodos (kitchen and bathroom), Enfeites, Quintal, Fazenda, Raros. `Q` and `E` change group, each group remembers its last chosen piece, and the list scrolls to the piece picked with a gamepad. Every piece shows its icon, cost against what is available (bag plus own chests in reach) and comfort. Six pieces in Raros (armchair, sofa, jewel chest, obelisk, gold pile, fountain) cost no material: each needs its own item, sold by the village vendor ([010](../010-economy/spec.md)). They give 5 to 16 comfort, and removing one returns the item.

**Looks.** Many pieces come in several colours or designs that cost the same: 13 wall colours in three patterns, 20 windows, 8 doors, 18 beds and so on. The chosen piece shows a miniature of each one. A click picks it, `R` (Y/Triangle on a gamepad) goes to the next, and each piece remembers its choice. Placing another look over the same piece swaps it and costs nothing. A window or door takes the colour of the painted wall beside it.

**Big pieces.** Some pieces cover several slots: dining table, stall, barrel pile, mill, silo, coop, barn, stable, greenhouse. Every slot must be free. Removing any part removes the whole piece and returns its full cost.

**Wall pieces.** Pictures, clock, mirrors, weapons and curtains hang on a wall or window that faces the camera. They hide when the wall is lowered. Removing the wall, or turning it into a door, also takes them down and returns their cost.

**Gate.** A gate opens when someone comes near. It stops enemies, not players, and does not close a room.

**Farm pieces.** The Fazenda group has machines and buildings that do something, described in [044](../044-living-world/spec.md). The panel says what each one does.

**Preview.** The chosen piece is drawn at the slot under the cursor, green when the client sees no problem and red otherwise, with the reason in the panel. Client and server call the same rule (`permit`), so the preview gives the reason for:

| Check | Rule |
|---|---|
| Land | every slot on land of the player or the party |
| Ground | no water, city, village, starting area, tilled soil, uncut tree or object in the way |
| Neighbours | another player's building within 4 slots, unless it stands on land of the player or the party; a player in the way |
| Block limit | 1500 per player (`MAX_BLOCKS`) |
| Distance | 24 units from the player (`REACH`) |
| Ancient places | no building there |
| Slot | must be free in that layer (floor, solid, roof), or hold a piece that can be swapped |
| Roof | needs a wall, window or door within 5 slots (`ROOF_SPAN`) |
| Material | full cost, counting what a swapped piece gives back |

If the slot already holds the same piece, the preview is red and says so. The server repeats every check. It can still refuse after a green preview when something changed in between, or when the client has not received that part of the map.

**Label.** In build mode, pointing at a placed piece shows its name, owner and comfort beside the cursor. On a touch screen it stays for 2.5 seconds after the tap.

**Placing.** Left click places at once; holding and dragging places a line. There is no confirmation step.

**Removing.** Right click removes at once, also by dragging. The only exception is a chest with items: removing it, or placing other furniture over it, asks first, even while dragging. It takes the layer of the chosen piece first, then what hangs on the wall, solid, floor, roof. The refund is **100%** of the cost, to the block's owner. Removing a chest also returns its contents to the owner.

**Who may edit.** The owner and members of the owner's party, except chests: only the owner opens, removes or replaces a chest. The server enforces it.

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
| Land rules | `crates/idlecore-core/src/land.rs`; server `crates/idlecore-server/src/land.rs`, table `land_plot`, reducers `buy_land` and `sell_land` |
| Land tab, label, confirmation | `crates/idlecore-client/src/housing/land.rs`, `label.rs`, `ask.rs`; what the client knows of the ground in `ground.rs` |
| Rule shared by preview and server | `crates/idlecore-core/src/housing/permit.rs` (`permit`, `may_remove`) |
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
- [x] The preview uses the same rule as the server (`permit`) and names whose land and whose house it is (`the_preview_says_whose_land_and_whose_house_it_is`).
- [x] Only a chest with items asks before it goes (`only_a_chest_with_items_asks_first`).
- [x] A built piece tells its name, owner and comfort (`a_piece_tells_its_name_owner_and_comfort`).
- [x] Pointing at land tells its price or its owner (`pointing_at_land_tells_price_and_owner`).
- [ ] Pieces can be rotated (decided: not for now).

## Dúvidas

**D1. Os móveis devem poder girar?**
Hoje toda peça tem uma única posição. Girar exige desenhos novos para cada lado do móvel e um campo novo no banco.
- a) Não por enquanto (recomendado).
- b) Só espelhar para a esquerda ou direita, que é mais simples.
- c) Girar nos quatro lados.

**Resposta:** a). Não por enquanto. _(2026-12-24)_

**D2. A prévia deve avisar todos os motivos de recusa antes do clique?**
Hoje ela pode aparecer verde e o servidor recusar, por exemplo na água, na área da vila, perto da casa de outro jogador ou sobre uma árvore.
- a) Sim, mostrar vermelho com o motivo em todos os casos que o jogo consegue ver (recomendado).
- b) Deixar como está: a mensagem aparece depois do clique.

**Resposta:** a). Vermelho com o motivo. _(2026-12-24)_

**D3. Remover deve pedir confirmação?**
Hoje o botão direito remove na hora, até arrastando, e devolve 100% do material. Remover um baú devolve tudo o que está nele para a mochila do dono.
- a) Confirmar só para baú com itens; o resto continua imediato (recomendado).
- b) Nunca confirmar, como hoje.
- c) Confirmar também para móveis raros.

**Resposta:** a). Confirmar só para baú com itens. _(2026-12-24)_

**D4. Clicar ou passar o mouse em uma peça da casa deve mostrar informações?**
Hoje não mostra nada: não dá para ver o dono nem o conforto de uma peça já colocada.
- a) Sim, um rótulo simples com nome, dono e conforto, só no modo de construção (recomendado).
- b) Não precisa.

**Resposta:** a). Rótulo com nome, dono e conforto no modo de construção. _(2026-12-24)_

**D5. Quem está no seu grupo deve poder usar o seu baú?**
Hoje só o dono abre o baú. Mesmo assim, alguém do grupo pode remover o baú ou colocar outro móvel no lugar dele; o conteúdo volta para a mochila do dono.
- a) O grupo não abre nem remove baús dos outros (recomendado: evita surpresas).
- b) O dono escolhe, em cada baú, se o grupo pode abrir.
- c) Deixar como está.

**Resposta:** a). O grupo não abre nem remove baús dos outros. _(2026-12-24)_

**D6. A casa do jogador deve poder ser atacada por inimigos?**
Hoje não: os blocos não têm vida, e o inimigo barrado por uma parede desiste depois de 8 segundos.
- a) Manter a casa sempre segura (recomendado: combina com um jogo de exploração de longo prazo, e ninguém perde a construção enquanto está fora).
- b) Criar um evento de invasão opcional, que só começa quando o dono está online e aceita.
- c) Permitir que inimigos quebrem blocos a qualquer momento.

**Resposta:** a). Casa sempre segura. _(2026-12-24)_

**D7. O jogador deve poder reservar um terreno antes de construir?**
Hoje não existe posse de terra. O que protege a casa é a distância mínima de 4 espaços entre blocos de jogadores que não são do mesmo grupo. Um vizinho pode, portanto, cercar uma casa e impedir que ela cresça.
- a) Deixar como está por enquanto (recomendado: é simples, e dá para rever se houver reclamações).
- b) Reservar automaticamente uma área maior em volta da cama do jogador.
- c) Trazer de volta a compra de terreno, pedaço por pedaço.

**Resposta:** c). Trazer de volta a compra de terreno, pedaço por pedaço. Todo pedaço custa ouro, até o primeiro; só o dono e o grupo constroem ali; casas que já existem ganham o terreno que ocupam. _(2026-12-24)_

**D8. O que a casa dá para quem já chegou na Casa completa?**
Hoje conforto acima de 32 não dá nada a mais, e o descanso dura no máximo 45 minutos, renovado só voltando à cama. Para quem joga todo dia, a casa para de crescer cedo.
- a) (recomendado) O descanso vai se acumulando enquanto o jogador está fora do jogo com a casa ligada, até algumas horas, e casas mais confortáveis guardam mais.
- b) Novos níveis acima da Casa completa, com mais tempo de descanso e mais XP.
- c) Manter como está.

**Resposta:**

**D9. Outros jogadores devem poder visitar a sua casa?**
Hoje ninguém sabe onde fica a casa de um amigo, e ela não aparece no perfil. Construir é muito trabalho, e quase ninguém vê o resultado.
- a) (recomendado) O perfil mostra o nível da casa e, para amigos, um botão que marca a casa no mapa.
- b) Além disso, viajar direto até a casa de um amigo, pagando como uma viagem normal.
- c) Manter como está.

**Resposta:**

**D10. Um amigo pode construir na sua terra sem estar no grupo?**
Hoje só o dono e quem está no grupo dele constroem ali. Para ajudar, o amigo precisa entrar no grupo, e ao sair do grupo perde o acesso.
- a) (recomendado) O dono dá permissão de construir a amigos escolhidos, que vale até ele tirar. Baús continuam só do dono.
- b) Manter só o grupo.

**Resposta:**
