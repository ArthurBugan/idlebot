# Plan 011: Marketplace System

> **Implementation Plan.** Corrected on 2026-12-22 to match the code. Rules and values are in [spec.md](spec.md).

## Architecture

### Scroll market (in use)
- Pure rules in core, checked by the server; gold and scrolls move in one reducer call.
- `scroll_listing` holds active listings only: a sale, cancellation or expiry deletes the row.
- The client subscribes to the whole table and draws the "Mercado" tab.

### Template market (server only)
- `market_listing` table with publish, buy, renew, escrow release and dispute reducers.
- No client screen. USDT is an internal balance; the smart contracts are not connected.

## Files

- `crates/idlecore-core/src/scroll_market.rs`
- `crates/idlecore-server/src/scroll_market.rs`, `crates/idlecore-server/src/reducers/market.rs`
- `crates/idlecore-server/src/market.rs`, `crates/idlecore-server/src/reducers/economy.rs`
- `crates/idlecore-client/src/market_ui.rs`
- `contracts/solana/programs/src/marketplace.rs`, `contracts/solidity/TemplateMarket.sol` (not connected, see 012)

## Dependencies
- 010-economy (gold), 022-crafting (scrolls), 019-database-schema (tables), 015-scheduler-security (expiry jobs)
- 012-smart-contracts-anchor, only if the USDT market is resumed

## Testing
- Unit tests exist for the pure rules of both markets and for the window's price and subtitle helpers.
- There is no test of a full list, buy, cancel or expiry flow against the database.

## Next steps
Waiting for the answers in the "Dúvidas" section of spec.md.
