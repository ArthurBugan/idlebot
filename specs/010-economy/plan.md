# Plan 010: Economy System

> Corrected on 2026-12-22 to match the code. Values and rules are in [spec.md](spec.md).

## Architecture
- Gold is the currency in use. USDT and Eco Points exist as balances but cannot be obtained in normal play.
- The server decides every amount. Each feature charges or pays through `crates/idlecore-server/src/economy.rs`.
- Ledger: `transaction` table. Vehicle upkeep is not recorded in it.
- Spends check the balance first, so no balance goes negative.

## Files
- Core formulas: `zones.rs`, `landmarks.rs`, `quests.rs`, `upgrade.rs`, `shrines.rs`, `scroll_market.rs`, `party.rs`, `idle_config.rs` in `crates/idlecore-core/src/`
- Server: `economy.rs`, the feature modules that pay or charge, and `types/economy_tables.rs` in `crates/idlecore-server/src/`
- Client: `ui/panel.rs`, `market_ui.rs`, `upgrade_ui.rs`, `net/hud.rs` in `crates/idlecore-client/src/`
- `crates/idlecore-core/src/economy.rs` (`PlayerEconomy`, `EconomyLedger`) and `actions.rs` are not used by the server.

## Dependencies
- 001-idle-gains, 004-interactions, 014-player-identity

## Not built
- Transaction history for the player
- A way to obtain USDT
- Inflation monitoring
- Integration tests for the full earn and spend cycle
