# Plan 012: Smart Contracts (Solana/Anchor)

> **Implementation Plan.** Current state and open decisions are in [spec.md](spec.md). The contract source is written; testing, deployment and game integration are not done.

## Architecture

One Anchor program (`idlebot_program`) in a workspace under `contracts/solana/`:

```
contracts/solana/
├── Cargo.toml, Anchor.toml, package.json, tsconfig.json, .solana-anchor-version
├── programs/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs            # program entry points and account structs
│       ├── marketplace.rs
│       ├── subscription.rs
│       └── token_utils.rs
├── scripts/anchor-test.sh    # test run inside docker-compose
├── tests/                    # marketplace.ts, subscription.ts, token_utils.ts
└── token/USDTInterface.rs    # reference file, not part of any crate
```

1. **Token helpers:** transfers through the classic SPL Token program (not Token 2022)
2. **Marketplace module:** init, publish, purchase, withdraw, get, cleanup
3. **Subscription module:** init, purchase, refund, cancel, withdraw

## Dependencies
- 011-marketplace: the server marketplace exists but does not use these contracts
- 013-wallet-auth: no wallet is connected to these contracts
- Solana and Anchor toolchain (`Dockerfile.solana`)

## Testing strategy
Tests are written in `contracts/solana/tests/`, but the runner setup is incomplete and no result is recorded.

1. Marketplace: listing creation, duplicate id, purchase with 5% fee, withdraw
2. Subscription: init, purchase at 1 USDT, refund, cancel, withdraw
3. Program interface and PDA derivation
4. Not written: direct token transfer test, event tests, full flow on devnet

## Remaining work (depends on the answers in spec.md)
- Complete the test setup and run it on a local validator
- Full review of the contracts before any deployment
- Deployment and game integration
