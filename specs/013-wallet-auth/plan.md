# Plan 013: Wallet Authentication

> **Status:** Not implemented. Reviewed against code on 2026-12-22. Do not start before the owner answers the questions in [spec.md](spec.md).

## What the game does today
Login is by adventurer name through the `login` reducer. The connection uses SpacetimeDB's own identity and token. There is no wallet, nonce, signature or JWT in this flow.

## Original flow (not built)
1. Client requests login; server generates a random nonce
2. Client signs the nonce with the wallet
3. Client submits nonce and signature
4. Server verifies the signature and recovers the address
5. Server creates or loads the player and opens a session (24 hours was the suggestion)

## Files involved if it is built
- `crates/idlecore-core/src/wallet_auth.rs`: prototype exists, not wired, signature and token are placeholders
- `crates/idlecore-chain/src/auth.rs`: signature check exists, not wired
- `crates/idlecore-server/src/lib.rs` and `player.rs`: current `login` reducer and account rules
- `crates/idlecore-client/src/net/login.rs`: current login page

## Dependencies
- 014-player-identity (accounts)
- `alloy` is already a dependency of `idlecore-chain`; there is no JWT library

## Testing
- Existing: unit tests of the core prototype (nonce and session)
- Missing: signature verification, full login flow, nonce reuse through the complete flow
