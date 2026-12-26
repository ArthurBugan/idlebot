# Spec 011: Marketplace System

> **Objective:** Let players trade with each other. Today that means selling recipe scrolls for gold; the original market for AI agents and code templates was removed.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-25

There are two separate markets in the code. Only the first can be used by a player.

## Current behaviour

### 1. Scroll market (what players use)

**What can be sold:** recipe scrolls only (items `Scroll:<recipe id>`). Resources, food and building blocks are refused. Gear is sold in the same window, with its own rules ([048](../048-letters-and-gear-trade/spec.md)). Scrolls drop from monsters, elites and bosses, come from ruin and lair chests and story chapters, or are written by a player who already knows the recipe, for materials that rise with the recipe (see "Copying a recipe").

**Opening it:** the "Mercado" tab, with `K` (default key), from any place in the world once logged in, to see the offers, or with the interact key (`T`) at the "Quadro do mercado" in a village. The gamepad reaches it by cycling the panel tabs. The village board opens the same global market.

**Where trading works:** listing, buying and cancelling, for scrolls and gear, only work within 6.5 units of the "Quadro do mercado" of any village. The server checks the position. Away from it the window shows the offers, a notice that says where to go, and disabled buttons.

**Copying a recipe:** every copy costs `3 + level / 2` Fiber plus one more material: Stick for simple recipes, Copper Ingot (from 2) or Iron Ingot (from 5) for the middle ones, and `10 + (level - 30)` Gold Ingot from level 30 on and for every recipe that only comes from bosses, chests and chapters. Material comes from the bag and from own chests in reach.

**Selling**
- One scroll per listing. The scroll leaves the bag when listed; listing is free.
- Price: 1 to 1,000,000 gold. The window starts at the suggested price and changes it in steps of 10 (never below 1); there is no typed price.
- Suggested price: `20 + 6 x recipe level`, times 3 for recipes that use Gold Ingot. Examples: level 1 = 26, iron gear (level 18) = 128, gold gear (level 30) = 600.
- At most 10 active listings per player.
- A scroll locked in the bag cannot be listed.

**Buying**
- The buyer pays the full price in gold and receives the scroll at once. The listing is deleted.
- You cannot buy your own listing or buy without enough gold. The buy button acts immediately, without a confirmation step.
- The seller receives the price minus a 5% fee rounded up, even while offline: 100 gives 95, 21 gives 19, 1 gives 0. The fee goes to nobody, so it removes gold from the game.
- The seller receives a letter about the sale, and when an offer expires ([048](../048-letters-and-gear-trade/spec.md)).

**Cancelling and expiry**
- The seller can cancel at any time and gets the scroll back, at no cost.
- A listing expires after 48 hours and the scroll returns to the seller. This is checked every second by the `mob_tick` job (see [015](../015-scheduler-security/spec.md)).

**The window** lists all offers from cheapest to dearest, with recipe name, level, where the scroll drops and the seller's address, then the player's own scrolls with the amount they would receive. It has no search, filter, pages or price history. Server refusals appear as a toast.

Purchases and sales are written to the private ledger `gain_log` as `market_buy` and `market_sale` (kept 30 days). Gold flow is owned by [010](../010-economy/spec.md).

### 2. Template market in USDT (removed)

The original market for GitHub links, paid in USDT, was removed on 2026-12-23 with the rest of the crypto part. The empty `market_listing` table was dropped in the 2026-12-26 schema cleanup.

## Where it lives

- Scroll market rules: `crates/idlecore-core/src/scroll_market.rs`
- Scroll market server: `crates/idlecore-server/src/scroll_market.rs`; reducers `market_list_scroll`, `market_buy_scroll`, `market_cancel_scroll` in `crates/idlecore-server/src/reducers/market.rs`
- Expiry call: `tick` in `crates/idlecore-server/src/combat/tick.rs`
- Window: `MarketUiPlugin` in `crates/idlecore-client/src/market_ui.rs`; village board: `Spot::Market` in `crates/idlecore-client/src/places/mod.rs`
- Gear listings: `crates/idlecore-core/src/gear_market.rs`; reducers `market_list_gear`, `market_buy_gear`, `market_cancel_gear` (see [048](../048-letters-and-gear-trade/spec.md))
- Tables `scroll_listing`, `gear_listing`: `crates/idlecore-server/src/types/economy_tables.rs`. The template market code and `MarketplaceManager` were deleted.

## Differences from the original spec

| Original requirement | Today |
|---|---|
| Trade AI agents and code templates | Removed; players trade recipe scrolls and gear |
| FR1 Publish a template for 50 gold | Removed |
| FR2 Price in USDT | Dropped; scrolls are priced in gold |
| FR3 Browse all listings | Works for scrolls; never shown for templates |
| "Figure out pricing tier" | Never defined; scrolls have a suggested price |
| FR5 Purchase with USDT | Dropped |
| FR6 Mark as sold | The listing is deleted |
| FR7 Seller receives USDT minus fee | Dropped |
| FR8 Expire after 30 days | 48 hours |
| NFR2 Smart contract moves USDT | Dropped |
| NFR3 Search and filter by category | Never built |
| NFR4 5% platform fee | Yes, rounded up, lower with the village Mercado |
| Buyer gets GitHub access | Only the link is stored; no access is granted |
| Ratings, featured listings | Never built |

## Acceptance criteria

Scroll market:
- [x] Only scrolls can be listed (`only_scrolls_trade`)
- [x] Price limits and the 10-listing cap are enforced (`prices_are_bounded_and_listing_count_capped`)
- [x] 5% fee is taken from the seller (`fee_is_a_small_gold_sink`)
- [x] Rarer scrolls get a higher suggested price (`rare_scrolls_suggest_higher_prices`)
- [x] Listings expire after 48 hours (`listings_expire_after_two_days_and_price_steps_clamp`) and the scroll returns to the seller (code only, no test)
- [x] Buying moves gold and scroll, and cancelling returns the scroll (code only, no test)
- [x] The village board opens the market tab (confirmed in code; `boards_open_their_panels` skips that check when the village is far from the render origin, which is the test's default)
- [ ] Search or filter in the window
- [x] Trading needs a market board near (`at_board`, checked by the server)
- [x] Copying a scroll costs more for better recipes (`copy_cost`)
- [x] The seller is told when an offer expires (letter; text in `unsold_text`)
- [x] Seller is told about a sale (letter, checked on a local server)

Template market: removed with its tests; nothing left to check.

## Dúvidas

**D1. O que fazer com o mercado antigo de agentes de IA e códigos em USDT?**
Hoje ele existe só no servidor: não há tela e nenhum jogador tem como conseguir USDT. Opções: (a) aposentar de vez, já que o jogo virou um RPG de exploração (recomendado); (b) deixar parado como está; (c) terminar, com tela e pagamento real.
**Resposta:** a). Aposentado junto com a parte de criptomoedas. _(2026-12-23)_

**D2. O mercado deve vender mais do que pergaminhos?**
Hoje só pergaminhos de receita podem ser vendidos. Opções: (a) liberar também materiais, em pilhas, e deixar equipamentos para depois (recomendado); (b) liberar tudo, inclusive armas e armaduras melhoradas; (c) manter só pergaminhos.
**Resposta:** equipamentos entraram; materiais continuam fora. _(2026-12-24)_

**D3. Quem já sabe uma receita rara deve poder copiar o pergaminho sem limite?**
Hoje quem conhece a receita escreve quantos pergaminhos quiser por 3 Fibras e 1 Graveto, inclusive os de equipamento de ouro, que só vêm de chefes, baús de ruínas e covis e capítulos da história, e têm preço sugerido de 600 de ouro. Isso tende a derrubar o preço dos raros. Opções: (a) cobrar materiais mais caros conforme o nível da receita (recomendado); (b) proibir a cópia dos pergaminhos de chefe; (c) deixar como está.
**Resposta:** a). Cobrar materiais mais caros conforme o nível da receita. _(2026-12-24)_

**D4. O mercado deve abrir em qualquer lugar ou só na vila?**
Hoje a tecla K abre o mercado em qualquer lugar, então o quadro da vila é só um atalho. Opções: (a) ver as ofertas em qualquer lugar, mas comprar e vender só no quadro da vila, para dar motivo de voltar lá (recomendado); (b) deixar tudo em qualquer lugar; (c) abrir só na vila.
**Resposta:** a). Ver as ofertas em qualquer lugar; comprar e vender só no quadro da vila. _(2026-12-24)_

**D5. O vendedor deve ser avisado quando vender?**
Hoje o ouro entra na conta sem nenhuma mensagem, mesmo se ele estiver fora do jogo. Opções: (a) avisar na hora e mostrar um resumo das vendas ao entrar (recomendado); (b) avisar só quem está jogando; (c) não avisar.
**Resposta:** a), por carta. _(2026-12-24)_

**D6. Como achar uma oferta quando o mercado encher?**
Hoje a janela mostra todas as ofertas, de pergaminhos e de equipamentos, em uma lista só, da mais barata para a mais cara, sem busca, filtro nem páginas. Com muitos jogadores, achar uma bota do seu nível vira rolar a lista inteira.
- a) (recomendado) Filtros simples: tipo (pergaminho, arma, armadura, amuleto), "só o que eu posso usar" pelo nível e ordem por preço ou nível.
- b) Uma caixa de busca por nome.
- c) Deixar como está até o mercado crescer.

**Resposta:**

**D7. A compra deve pedir confirmação?**
Hoje o botão de comprar age na hora, sem perguntar. Um equipamento pode custar dezenas de milhares de ouro, e um toque errado no celular gasta tudo sem volta.
- a) (recomendado) Pedir confirmação só acima de um valor, por exemplo 1.000 de ouro ou 10% do ouro do jogador.
- b) Pedir confirmação em toda compra.
- c) Deixar sem confirmação.

**Resposta:**
