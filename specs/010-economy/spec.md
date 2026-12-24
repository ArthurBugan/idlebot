# Spec 010: Economy System

> **Objective:** Define where gold comes from, where it goes, and how the other balances behave.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-23

This spec owns gold flow and prices. Related topics live in their own specs: idle gains 001, planting and cleaning 004, vehicles 006, cosmetics 007, teleport 008, template marketplace 011, XP and levels 017, corruption 039, village works 041.

## Current behaviour

### Balances
- Each player has `gold`, `usdt` and `eco_points`, plus `lifetime_gold_earned` and `lifetime_gold_spent`. A new player starts with 100 gold, 0 purification points.
- All amounts are decided by the server. Balances are unsigned and every spend checks the balance first, so none can go negative.
- Gold is the only currency in normal use. Purification points appear in the "Mundo" window.

### Gold sources

| Source | Gold | Notes |
|---|---|---|
| Kill a roaming enemy | `(2 + level / 2) × mult` | integer division; mult is 1 normal, 3 elite, 6 Big Slime |
| World boss | `(2 + level / 2) × 8` | full amount to each rewarded contributor |
| Boss of an explorable site | `(2 + level / 2) × 6` | full amount to each contributor |
| Site chest | `15 + 4 × level`; Lair pays double | once every 20 h per player and site, after the guardians are defeated |
| Daily quest (3 per day) | `(2 + level / 2) × 12` | uses the level stored with the daily quests |
| Story chapter (8 in total) | `(2 + top / 2) × 40` | `top` is the highest level of the chapter's region |
| Clear a floor of the Depths | `8 + 3 × floor`; triple on boss floors | [042](../042-depths/spec.md) |
| Harvest a mature crop | growth seconds / 100 (9 to 108) | [004](../004-interactions/spec.md), on top of the produce |
| Sell a scroll to a player | price minus the fee | moves gold between players |
| Idle gains (offline) | 5 / 30 / 50 / 75 by time away | see below |

- **Party:** gold from roaming enemies is shared with living online members within 40 units. The pool grows 15% per extra member, is divided equally and rounded up. Boss gold is not split.
- **Idle gains:** a job runs every 5 minutes for offline players. Each absence pays one amount by time away (over 1 min: 5; from 1 h: 30; from 6 h: 50; from 12 h: 75), so an absence never gives more than 75 gold. Rules: [001](../001-idle-gains/spec.md). The amount drops to 90%, 75% and 50% from the 8th, 16th and 31st full day without a recorded spend. Pending gold is received only through "Claim Idle Gains" in the debug panel; login does not pay it.
- **One-time refund:** the removed Capital system pays `300 + 100 × (level - 1)` gold per capital and 40 gold per obsolete core or scroll, through `retire::run`.
- **Vehicle refund:** the vehicles removed from the game return their old price ([006](../006-vehicles/spec.md)); old whole-tile planting returns what was paid.
- Gathering, crafting, fishing, cooking and discovering places give no gold. No NPC buys items.

### Gold sinks

| Sink | Gold | Can the player reach it? |
|---|---|---|
| Upgrade gear from +n to +(n+1) | `25 × (n + 1)²` | yes. 25 for +1, 5,625 for +15; charged on failure too. 31,000 for +1 to +15 with no failures |
| Shrine travel | `5 + 4 per km`, capped at `30 + 6 × level` | yes |
| Scroll market fee | 5% of the price, down to 2% with the village Mercado ([041](../041-village-works/spec.md)), rounded up, taken from the seller | yes |
| Village works | 200 to 6,000 per stage, shared by everyone ([041](../041-village-works/spec.md)) | yes |
| Constellation reset | `200 + 50 × stars spent` ([040](../040-constellation/spec.md)) | yes |
| Village vendor: basic items | 12 to 120 per pack | yes, see below |
| Village vendor: Horse and Boat | 1,500 and 6,000; care 3 and 8 per missing point ([006](../006-vehicles/spec.md)) | yes |
| Village vendor: rare decoration | 1,500 to 25,000 | yes |
| Teleport to a map tile (`teleport_player`) | `100 × √level`, rounded down; needs 60 s since the player's last action | no. The debug panel has the button, but nothing in the client sets a destination, so it never sends the request (see 008) |
| Basic cosmetics | Hat 200, Trail 300, Aura 500 (premium: 800, 1,200, 2,000) | server only, no button |

- Crafting, building, cooking and village services cost materials or nothing, never gold.

### Village vendors
Several people sell and buy in every village; who trades what is in [044](../044-living-world/spec.md). `T` next to them opens the window. The table below lists the goods the "Mercador" sold first; seeds are now with the Fazendeira, the rod with the Pescador and potions with the Bruxa. Prices are fixed and equal everywhere. The server checks distance, level and gold. Purchases go up to 20 packs at a time; the window offers 1 and 5.

| Item | Pack | Gold | Level |
|---|---|---|---|
| Seed | 5 | 25 | 1 |
| Bandage | 1 | 15 | 1 |
| Arrow | 10 | 20 | 1 |
| Rope | 1 | 12 | 1 |
| Fishing Rod | 1 | 120 | 1 |
| Healing Potion | 1 | 45 | 5 |
| Sunflower Seeds | 1 | 40 | 5 |
| Rare herb seeds | 1 | 80 | 12 |

| Decoration | Gold | Level |
|---|---|---|
| Armchair | 1,500 | 1 |
| Sofa | 2,500 | 1 |
| Jewel chest | 4,000 | 10 |
| Obelisk | 6,000 | 15 |
| Gold pile | 12,000 | 25 |
| Fountain | 25,000 | 35 |

Decoration arrives as an item and is placed in build mode, group Raros ([043](../043-housing/spec.md)). The vendor does not buy anything.

### Scroll market
- Only recipe scrolls can be sold, one per listing, for 1 to 1,000,000 gold, with up to 10 active listings per player.
- Listing is free. An unsold listing expires after 48 h and the scroll returns to the seller; cancelling also returns it. Locked scrolls cannot be listed.
- Suggested price: `20 + 6 × recipe level`, times 3 for boss-only recipes.

### USDT
- The `usdt` column still exists, always 0. Nothing earns, spends or shows it.

### Purification points
- They use the `eco_points` column and come from pushing back the corruption ([039](../039-corruption/spec.md)). They unlock ranks and premium cosmetics and are never spent.

### Ledger
- The `transaction` table stores one row per gold, XP or purification point change made through `economy.rs`: player, time, action, changes and gold balance after.
- Gap: the capital refund's XP is not recorded.
- Rows are never deleted. No screen shows the history and the client does not subscribe to it.
- There is no inflation control. `weekly_audit`, which would log the total gold, is never called.

## Where it lives
- Balance changes and ledger: `crates/idlecore-server/src/economy.rs` (`spend_gold`, `add_gold`, `add_eco_points`, `record`)
- Tables: `crates/idlecore-server/src/types/player_tables.rs` (`Player`), `types/economy_tables.rs` (`Transaction`, `EcoTransaction`, `IdleGain`, `ScrollListing`, `MarketListing`)
- Server prices: `crates/idlecore-server/src/types/mod.rs`, `cosmetics.rs` (`catalog`), `teleport.rs`
- Vendor: `idlecore-core/src/shop.rs` (`BASICS`, `DECOR`), `mounts.rs`; server `shop.rs`; client `shop_ui.rs`
- Shared formulas in `crates/idlecore-core/src/`: `zones.rs` (`kill_gold`), `landmarks.rs` (`chest_gold`), `quests.rs` (`reward`), `upgrade.rs` (`gold_cost`), `shrines.rs` (`cost`), `scroll_market.rs`, `party.rs` (`share_xp`), `idle_config.rs` (`gains_for_time`), `retired.rs`
- Payments: `crates/idlecore-server/src/` `loot.rs`, `sites.rs`, `quests.rs`, `interactions.rs`, `idle.rs`, `upgrade.rs`, `shrines.rs`, `scroll_market.rs`, `market.rs`, `retire.rs`
- Client: `crates/idlecore-client/src/ui/panel.rs` (`update_panel_gold`), `market_ui.rs`, `upgrade_ui.rs`, `places/travel.rs`, `net/hud.rs` (debug panel)

## Differences from the original spec

| Original | Today |
|---|---|
| Show all three currencies | Changed: gold in the game window, purification points in the "Mundo" window |
| Gold mainly from idle gains and harvesting | Changed: also enemies, bosses, chests, quests and scroll sales |
| Plant for 10 gold | Changed: planting uses a seed, which the village vendor sells |
| Clean: pay 20, earn 15 | Changed: earn 20, net 0; pollution does not appear in normal play |
| Teleport for 100 gold | Changed: grows with level on the server, but the client button does not work (no way to choose a destination). Shrines are the fast travel |
| Buy vehicles and cosmetics | Partly wired: Horse and Boat at the village vendor; cosmetics server only |
| USDT for the marketplace | Dropped |
| Eco Points affect the hex rating | Changed: actions raise points and rating separately; points do not drive the rating |
| One `execute_action` with an `EconomyAction` enum | Dropped: each server feature charges or pays through `economy.rs` |
| Ledger for audit | Built, with the gaps listed above |
| Transaction history available to the player | Never built |
| Inflation monitoring | Never built (`weekly_audit` is not called) |

## Acceptance criteria
- [x] Amounts are calculated by the server
- [x] No balance can go negative
- [x] Gold is shown in the game window
- [x] Kill gold is shared in a party (`sharing_gives_group_a_bonus_pool`)
- [x] Upgrade cost grows with each level (`gold_cost_scales`)
- [x] Shrine price is capped by level (`short_trips_are_cheap_and_long_ones_are_capped`)
- [x] The scroll market keeps a 5% fee (`fee_is_a_small_gold_sink`)
- [x] Daily hunt gold stays small next to normal play (`quests_help_but_do_not_replace_play`)
- [x] The vendor checks distance, level and gold (`every_good_says_what_it_does_or_what_is_missing`; checked on a test server)
- [ ] All three currencies are shown outside the debug panel
- [ ] Idle gains pay one bracket per absence
- [ ] Eco Points can be earned in normal play
- [ ] Players can obtain and spend USDT
- [ ] Every gold change is in the ledger
- [ ] The player can see their transaction history

## Dúvidas

**D1. Quanto ouro o jogador deve ganhar enquanto está fora do jogo?**
Mesma decisão do spec 001: responda em [001, D1](../001-idle-gains/spec.md).

**D2. O que fazer com o USDT?**
Hoje é só um número no banco: ninguém consegue obter e não há tela para gastar.
- a) (recomendado) Tirar do jogo por enquanto e manter só o ouro.
- b) Deixar guardado, sem mostrar, até decidir sobre a carteira.
- c) Ligar a dinheiro real, com depósito e loja.

**Resposta:** b). Fica guardado, sem mostrar, porque a blockchain ficou para depois. _(2026-12-22)_

**D3. Em que o jogador deve gastar ouro, no dia a dia e a longo prazo?**
Hoje os gastos normais são melhorar equipamento, viajar entre santuários e a taxa do mercado. Quem não melhora equipamento, ou já melhorou tudo, só acumula.
- a) (recomendado) Os dois: um vendedor nas vilas com itens básicos e cavalo, e gastos opcionais de longo prazo, como cosméticos e decoração rara para a casa.
- b) Só o vendedor nas vilas.
- c) Só cosméticos e decoração rara.
- d) Cobrar ouro também para fabricar e construir.
- e) Deixar como está.

**Resposta:** a). Vendedor nas vilas com itens básicos e cavalo, mais decoração rara para a casa. _(2026-12-23)_

**D4. A manutenção de veículos deve continuar?**
Mesma decisão do spec 006: responda em [006, D3](../006-vehicles/spec.md).

**D5. O mercado entre jogadores deve vender só pergaminhos?**
Mesma decisão do spec 011: responda em [011, D2](../011-marketplace/spec.md).

**D6. O jogador deve ver o histórico de ganhos e gastos?**
Hoje o servidor guarda quase tudo, sem apagar nada, mas nenhuma tela mostra.
- a) (recomendado) Não mostrar; guardar 30 dias para conferência e apagar o resto.
- b) Criar uma tela com os últimos movimentos.

**Resposta:** _(aguardando)_
