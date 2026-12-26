# Spec 007: Cosmetics System

> **Objective:** let players change how their character looks, without any gameplay advantage.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-25

The server can sell and equip hats, auras and trails, but no client screen calls it and nothing purchased is ever drawn. What players can really do today is choose one of five characters.

## Current behaviour

### What the player can use or see

- **Character choice.** Five characters: Alex, Josh, Lyria, Manu, Tori. The choice is saved in `player.avatar` and restored at login.
  - On first entering the game, a window shows the five characters moving; a new account (no XP yet) must choose one. It is free.
  - An account that existed before this window sees it at login too, and may leave it for later ("Decidir depois"). The free choice waits for it.
  - Later changes cost **500 gold**, with the button "Personagem" in the Amigos tab (`V`), in the same window. The server checks the character, the gold and that it is a different one.
  - Arrows, `A`/`D` or `1` to `5` select, `Enter` confirms, `Esc` leaves; mouse, touch and controller also work. The `[` and `]` keys no longer change the character.
  - Until the first choice, the account shows one of the five, picked from its name. Everyone sees the same one.
  - Players nearby see a change at once.
- **Look that comes from play, not from a shop:**
  - Equipped helmet, chest, legs and boots recolour the character by material, for the player and for others (gear list: spec 033).
  - Upgraded gear glows, for the player and for others: faint from +6, strong from +9, intense from +12, radiant at +15.
  - Purification points (column `eco_points`) show a flat coloured diamond behind the player's own character, following the ranks of [039](../039-corruption/spec.md): cyan from 100 (Purificador), green from 500 (Guardião da Luz), gold from 1000 (Farol do Mundo). Other players do not see it.
  - Vehicle trails belong to spec 006; they are not cosmetics.
- **Preview key.** `F7` cycles none -> hat -> aura -> both, using flat coloured squares. It is local only, is not saved, needs no purchase and has no trail.

### What exists only on the server

The reducers `buy_cosmetic(category, tier)` and `equip_cosmetic(cosmetic_id)` are registered, but no client calls them.

| Category | Basic | Premium |
|---|---|---|
| Hat | 200 gold | 800 gold and 100 purification points |
| Aura | 500 gold | 2,000 gold and 1,000 purification points |
| Trail | 300 gold | 1,200 gold and 500 purification points |

- Purification points come from the corruption ([039](../039-corruption/spec.md)) and are not spent.
- Each category and tier can be owned once per player. The purchase is stored in `player_cosmetic`, unequipped.
- Equipping requires ownership and turns off the other item of the same category in `player_cosmetic`. It also adds `Category/Tier` to the `player.cosmetics` list, without removing the category's previous entry.
- There is no unequip reducer.
- Errors are not returned to the caller: purchase errors are logged, equip errors are discarded.
- No cosmetic changes any stat.

### Rules in core, not wired

`cosmetic.rs` in core has its own item, purchase, equip and unequip functions, and `render_*` functions that only return text. Only its unit tests use them. The six `cosmetics/*.glb` paths in core point to files that do not exist in the client assets.

## Where it lives

- Server: `crates/idlecore-server/src/cosmetics.rs` (`catalog`, `buy_cosmetic`, `equip_cosmetic`); reducers in `src/reducers/economy.rs`; `CosmeticOwned` and `Player` in `src/types/player_tables.rs` (tables: spec 019); `choose_hero` in `src/social.rs`, behind the reducers `choose_hero` (first, free) and `change_hero` (paid); `player.hero_set` records the first choice.
- Client, characters: `crates/idlecore-client/src/skins/` (`CHARACTERS`, `set_skin_by_name`, `RemoteSkin::for_player`); `src/skins/pick.rs` (the window); `src/social/tab.rs` (the button). Rules and price: `HERO_PRICE` and `hero_refusal` in `crates/idlecore-core/src/social.rs`.
- Client, effects: `src/armor_look.rs`, `src/gear_glow.rs`, `src/plugins/player.rs` (`aura_config`, `update_aura_light`), `src/assets.rs` (`CosmeticLayers`, `toggle_cosmetic_layers`).
- Client subscription to the player's own `player_cosmetic` rows: `src/net/region.rs`. The rows are received but not used.
- Core: `crates/idlecore-core/src/glow.rs` (used); `src/cosmetic.rs`, and `cosmetic_paths` and `cosmetic_shape` in `src/assets.rs` (not wired).

## Differences from the original spec

| Original | Today |
|---|---|
| FR1 Buy hat with gold | Server only, no screen. The basic hat costs only gold; the premium one also requires 100 purification points |
| FR2, FR3 Buy aura and trail with gold or USDT | Server only, no screen; gold only |
| FR4 Equip and unequip | Equip on server only; unequip never built outside unused core code |
| FR5 Draw equipped cosmetics | Never built; `F7` is only a local preview of squares |
| FR6 Cosmetic inventory | Table exists; no screen |
| NFR1 Synced to server | Purchases are stored and sent to the owner's client; nothing shows them |
| NFR2 No competitive advantage | Kept |
| Premium items animated or with particles | Never built |
| Rare and legendary tiers (owner answered "yes") | Never built; only Basic and Premium |
| Gifting cosmetics (owner answered "yes") | Never built |
| Not in the original | Free characters, armour colours, upgrade glow and eco aura |

## Acceptance criteria

- [ ] All cosmetic categories can be bought by a player in the game
- [ ] Equipped cosmetics are displayed, to the player and to others
- [ ] Cosmetics can be equipped and unequipped without losing the purchase (no unequip)
- [x] The server charges the listed gold price and refuses when the balance is short (`spend_gold`; no server test for cosmetics)
- [x] Purchases are stored permanently in `player_cosmetic` (no server test)
- [x] Cosmetics give no stat (confirmed by reading the code; the core test `test_no_gameplay_advantage` does not actually check this)
- [x] A new account chooses its character, and later changes cost gold (`the_first_hero_is_free_and_the_next_ones_cost_gold`, `a_new_account_must_choose_and_an_old_one_may_wait`)
- [ ] Rare and legendary tiers
- [ ] Gifting cosmetics to another player

## Dúvidas

**D1. O que fazer com a loja de chapéus, auras e rastros?**
Hoje o servidor sabe vender, mas não existe tela para comprar e nada aparece no personagem.
- a) (recomendado) Terminar em versão pequena: uma tela de aparência, poucos itens com arte própria, visíveis para todos.
- b) Deixar parado e voltar ao assunto mais tarde.
- c) Remover a loja e ficar só com personagens, armaduras e brilhos.

**Resposta:** b). Deixar parado e voltar ao assunto mais tarde. _(2026-12-24)_

**D2. Como o jogador consegue os cosméticos?**
Hoje tudo custa ouro, e os premium também pedem pontos de purificação.
- a) (recomendado) Conquistar jogando (chefes, missões, coleções, profissões) e comprar alguns com ouro.
- b) Tudo por ouro.

**Resposta:** a). Conquistar jogando e comprar alguns com ouro, quando a loja for retomada. _(2026-12-24)_

**D3. Auras compradas devem existir junto com o brilho do equipamento?**
Hoje o equipamento já brilha a partir do +6 e mostra o esforço do jogador. Uma aura comprada pode ser confundida com ele.
- a) (recomendado) Não vender auras; o brilho fica só para o aprimoramento, e a loja usa chapéus e rastros.
- b) Vender auras com visual bem diferente do brilho.
- c) A aura comprada substitui o brilho do equipamento.

**Resposta:** a). Não vender auras. _(2026-12-24)_

**D4. Como deve ser a escolha do personagem?**
Hoje os cinco personagens são grátis e trocam a qualquer momento com `[` e `]`. A conta nova não escolhe nenhum, e por isso pode aparecer diferente para os outros.
- a) (recomendado) Escolher ao criar a conta e trocar de graça na tela de aparência.
- b) Escolher ao criar a conta e pagar ouro para trocar.
- c) Manter só as teclas, com um personagem padrão igual para todos verem.

**Resposta:** b). Escolher ao criar a conta e pagar ouro para trocar. _(2026-12-24)_

**D5. Como ficam as raridades e os presentes?**
Você já respondeu "sim" para itens raros e lendários e para presentear outros jogadores. Nada disso foi feito.
- a) (recomendado) Raridade já na primeira versão, indicando a dificuldade de conquistar; presentes depois, só para itens comprados.
- b) Os dois já na primeira versão.
- c) Desistir dos presentes e manter só as raridades.

**Resposta:** a). Raridade na primeira versão da loja; presentes depois. _(2026-12-24)_

**D6. O chapéu básico deve continuar exigindo 500 pontos ecológicos?**
**Resposta:** não. O básico custa só ouro; os premium pedem pontos de purificação (100, 500 ou 1.000). _(2026-12-23)_

**D7. Os outros jogadores devem ver o brilho de purificação?**
Hoje o losango colorido atrás do personagem (Purificador, Guardião da Luz, Farol do Mundo) só aparece para o próprio jogador. É uma marca conquistada jogando, mas ninguém mais sabe dela.
- a) (recomendado) Todos veem, com um desenho próprio que não se confunda com o brilho do aprimoramento.
- b) Todos veem, mas só o nível mais alto (Farol do Mundo).
- c) Manter só para o próprio jogador.

**Resposta:**
