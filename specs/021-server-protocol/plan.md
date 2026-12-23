# Plan 021: Server-Client Protocol

> Reviewed against code on 2026-12-22. `spec.md` is the reference; this file only summarises the approach.

## Architecture in use
- Client to server: SpacetimeDB reducers, one per action
- Server to client: SpacetimeDB table subscriptions, selected by client queries (global, own rows, party, area of 14 tiles)
- Wire format and compression: SpacetimeDB SDK defaults (BSATN, Brotli from server to client)
- Short combat effects: rows in `combat_event`, removed after about 30 s

## Message flow
1. The client calls a reducer (`move_player` at most every 0.1 s; others when triggered)
2. The server applies it in one transaction and replies "ok" or an error text
3. Changed rows reach every client subscribed to them
4. The client calls `heartbeat` every 30 s and `ping` every 3 s

## Files
- Server: `crates/idlecore-server/src/reducers/`, `lib.rs`, `buildings.rs`
- Client: `crates/idlecore-client/src/net/plugin/`, `net/region.rs`, `net/hud.rs`, `ping.rs`, generated `net/gen/`
- Not wired: `crates/idlecore-core/src/protocol.rs`

## Dropped from the original plan
- Custom Borsh messages and `protocol/handlers.rs`: replaced by reducers
- lz4 compression: replaced by the SDK default

## Never built
- Sequence checks (types exist in core only)
- Event broadcast for level-up, voice and market
- Protocol version check

## Tests that exist
- `net/region.rs`: subscription queries
- `net/plugin/sync.rs`: movement sending rules
- `ping.rs`: smoothing and label
- `idlecore-core/src/protocol.rs`: the unwired messages
- `src/bin/e2e.rs` and `src/bin/stress/`: tools run by hand against a server
