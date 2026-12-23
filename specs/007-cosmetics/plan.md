# Plan 007: Cosmetics System

> Current state and open decisions are in [spec.md](spec.md). This plan only maps what is built and what is missing.

## Built

- Server: `crates/idlecore-server/src/cosmetics.rs`, reducers in `src/reducers/economy.rs`, `CosmeticOwned` table in `src/types/player_tables.rs`. No client calls the reducers.
- Client: free character switching in `crates/idlecore-client/src/skins/` and `src/net/hud.rs`; local `F7` preview in `src/assets.rs`.
- Core: `crates/idlecore-core/src/cosmetic.rs`, used only by its own tests.

## Missing

- Screen to buy, equip and unequip
- Unequip reducer
- Drawing equipped cosmetics for the player and for others
- Art for hats, auras and trails
- A way to obtain USDT, if Premium items keep that price
- Rarity tiers and gifting
- Server tests for purchase and equip

## Dependencies

- 010-economy (gold and USDT), 014-player-identity (accounts), 020-eco-points (Basic hat requirement)
