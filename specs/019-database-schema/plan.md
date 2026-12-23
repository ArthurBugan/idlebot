# Plan 019: Database Schema Design

> Reviewed 2026-12-22. The current table list and rules are in `spec.md`.

## Architecture
- 63 tables in one SpacetimeDB module: 60 public, 3 private (`mob_brain`, `boss_clock`, `deco_hex`).
- Players are keyed by `address`; other tables refer to that string. No foreign keys; reducers check links.
- 35 B-tree indexes besides primary keys, mostly by owner and by hex.
- No server-side visibility filter. The Bevy client subscribes to 14 squares around the player plus its own rows.

## Files
- `crates/idlecore-server/src/types/`: table definitions
- `crates/idlecore-server/src/lib.rs`: first-run rows
- `crates/idlecore-server/src/scheduler.rs`: cleanup jobs
- `crates/idlecore-server/src/retire.rs`: compensation for the removed Capital system
- `crates/idlecore-client/src/net/region.rs`: subscriptions
- `crates/idlecore-client/src/net/gen/`: generated bindings

The originally planned `idlecore-chain/src/schema.rs` was never created.

## Not built
- Retention for `transaction`, `eco_transaction` and `scheduled_log`
- Removal of the leftover Capital tables
- A measured target for query time and connections

## Related specs
013 (wallet), 014 (accounts), 015 (scheduled jobs), 021 (reducers).
