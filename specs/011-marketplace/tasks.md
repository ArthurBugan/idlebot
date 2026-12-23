# Tasks 011: Marketplace System

> **Implementation Checklist.** Corrected on 2026-12-22 to match the code. A tick means the code exists; "server only" means no player can reach it.

## Scroll market (in use)
- [x] Rules: tradeable items, price limits, fee, listing cap, expiry (`scroll_market.rs` in core)
- [x] `scroll_listing` table
- [x] List, buy and cancel reducers
- [x] Return of expired scrolls to the seller
- [x] "Mercado" tab (`K`) and village board
- [ ] Search or filter
- [ ] Sale notice to the seller

## Template market: data model (server only)
- [x] **T1.1** Categories, checked as text by `valid_category` (no enum)
- [x] **T1.2** `MarketListing` table row
- [x] **T1.3** 30-day expiry
- [x] **T1.4** `MarketplaceManager` in core; unused outside its tests

## Template market: publish and browse
- [x] **T2.1-T2.5** `publish_listing` validates, charges 50 gold and sets the expiry (server only)
- [ ] **T2.6** Browse listings in the game
- [ ] **T2.7** Search and filter in the game (title and price filters exist only in unused core code; no category filter)
- [ ] **T2.8** Client subscription to `market_listing` (removed)

## Template market: purchase
- [x] **T2.9-T2.11** `buy_listing` checks and takes the internal USDT balance (server only)
- [ ] **T2.12** Pay the seller through a smart contract (today an internal balance after 48 hours)
- [x] **T2.13** Mark as sold and store the buyer (server only)
- [x] **T2.14** `transaction` rows for gold and USDT actions (USDT rows do not store the amount)

## Template market: server jobs and contracts
- [ ] **T3.1** Connect the smart contracts to the game (not connected)
- [x] **T3.2-T3.4** Publish, buy, escrow release and dispute rules (server only)
- [x] **T3.5** Hourly cleanup job

## Template market: client
- [ ] **T4.1** Listing screen (`K` now opens the scroll market)
- [ ] **T4.2** Publish form
- [ ] **T4.3** Buy button
- [ ] **T4.4** Fee and escrow notice

## Tests present in the code
- [x] **T5.1** `test_marketplace_manager_list_insufficient_gold` (unused core code)
- [x] **T5.2** `buy_with_insufficient_usdt_fails`
- [x] **T5.3** `fee_is_five_permiumille`, `payout_is_price_minus_fee`
- [x] **T5.5** `sold_or_expired_or_own_rejected`
- [ ] **T5.4** Database test of a complete purchase
