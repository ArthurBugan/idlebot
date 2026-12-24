# Spec 048: Letters and gear trade

> **Objective:** let players sell gear to each other and know what happened while they were away.

**Status:** Implemented
**Reviewed against code:** 2026-12-24

## Current behaviour

### Letters
- The server writes a short letter for a sale, an expired offer, the weekly Depths prize and an event prize. It appears as a notice, at once or on the next login, and is then marked as read.

### Gear in the market
- Weapons, armour, tools and charms can be sold in the "Mercado" window with the rules of [011](../011-marketplace/spec.md): 1 to 1,000,000 gold, the same fee and 48 hours. Up to 10 gear offers per player.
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
- Server: `letters.rs`, `scroll_market.rs`, `depths.rs` (`settle_week`); tables `letter`, `gear_listing`; reducers `market_list_gear`, `market_buy_gear`, `market_cancel_gear`, `read_letter`
- Client: `letters.rs`, `market_ui.rs`, `net/plugin/remote.rs` (`nameplate`)

## Acceptance criteria
- [x] Refusals, sale, fee, expiry and letters checked on a local server
- [x] Prices and prize per place (tests in `gear_market.rs`, `depths.rs`)
