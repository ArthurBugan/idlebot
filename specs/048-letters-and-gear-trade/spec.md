# Spec 048: Letters and gear trade

> **Objective:** let players sell gear to each other and know what happened while they were away.

**Status:** Implemented
**Reviewed against code:** 2026-12-25

## Current behaviour

### Letters
- The server writes a short letter for a sale, an expired offer, the weekly Depths prize, a region event prize, talent choices given back after the talent change, and a home taken down after 183 days away. It appears as a notice, at once or on the next login, and is then deleted: there is no screen to read it again. At most 30 letters wait per player; older ones are dropped.

### Gear in the market
- Weapons, armour, tools and charms can be sold in the "Mercado" window with the rules of [011](../011-marketplace/spec.md): 1 to 1,000,000 gold, the same fee and 48 hours. Up to 10 offers per player, counting scrolls and gear together. Listing and buying need the player at a village market board; the buyer needs room in the gear bag.
- Equipped or locked gear is refused. While on sale the item belongs to the market, keeping its upgrade.
- Suggested price: `(15 + 5 × item level) × 1, 3, 8 or 20 by rarity`, plus 10% per upgrade.

### Weekly prize of the Depths
- On Monday (UTC) the 10 deepest of the week receive stones of their floor's level and `(8 + 3 × floor) × N` gold:

| Place | Stones | N |
|---|---|---|
| 1 | 6, and a relic | 40 |
| 2 | 4 | 25 |
| 3 | 3 | 18 |
| 4 to 10 | 1 | 10 |

### Seeing others
- Other players show "Nome · Nv N" over the character.

## Where it lives
- Rules: `crates/idlecore-core/src/gear_market.rs`, `depths.rs` (`prize`)
- Server: `letters.rs`, `scroll_market.rs`, `depths.rs` (`settle_week`), `region_events.rs`, `powers.rs`, `account.rs` (letters); tables `letter`, `gear_listing`; reducers `market_list_gear`, `market_buy_gear`, `market_cancel_gear`, `read_letter`
- Client: `letters.rs`, `market_ui.rs`, `net/plugin/remote.rs` (`nameplate`)

## Acceptance criteria
- [x] Refusals, sale, fee, expiry and letters checked on a local server
- [x] Prices and prize per place (tests in `gear_market.rs`, `depths.rs`)

## Dúvidas

**D1. As cartas devem ficar guardadas para ler de novo?**
Hoje a carta aparece uma vez como aviso e é apagada. Se o jogador entra no meio de uma luta ou não vê o aviso, perde a notícia da venda ou do prêmio.
- a) (recomendado) Uma aba "Cartas" com as últimas 30, marcando as novas; o aviso continua aparecendo.
- b) Manter só o aviso.

**Resposta:**

**D2. Jogadores podem mandar itens ou ouro uns aos outros sem passar pelo mercado?**
Hoje a única troca é o mercado, com taxa e preço mínimo de 1 ouro. Dar uma arma a um amigo novo exige anunciar e torcer para ele comprar antes de outro. Troca direta é social, mas facilita contas falsas que passam ouro para a conta principal.
- a) (recomendado) Troca cara a cara, com os dois confirmando, só entre amigos e a partir de um nível mínimo.
- b) Mandar itens por carta para amigos, com a taxa do mercado.
- c) Manter só o mercado.

**Resposta:**

**D3. O mercado deve mostrar quanto as coisas foram vendidas?**
Hoje o preço sugerido vem de uma fórmula (nível, raridade, aprimoramento) e ignora os atributos do item. Não há como saber por quanto um item parecido foi vendido.
- a) (recomendado) Mostrar, ao anunciar, o preço das últimas vendas do mesmo item base.
- b) Ajustar a fórmula para contar os atributos.
- c) Manter como está.

**Resposta:**
