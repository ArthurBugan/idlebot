# Tasks 012: Smart Contracts (Solana/Anchor)

> **Implementation Checklist.** Ticked = the source exists in `contracts/solana/`. Nothing here means tested, deployed or used by the game; see [spec.md](spec.md).

## Phase 1: Workspace Setup
- [x] **T1.1** Create contracts/solana/ directory structure
- [x] **T1.2** Create Cargo.toml (Anchor workspace manifest)
- [x] **T1.3** Create Anchor.toml (Solana devnet config)
- [x] **T1.4** Create programs/Cargo.toml (program configs)
- [ ] **T1.5** Install Anchor CLI (described in `Dockerfile.solana`; not verified)

## Phase 2: Token Utils Program (token_utils.rs)
- [ ] **T2.1** Implement USDTImpl struct (exists only in the uncompiled `token/USDTInterface.rs`)
- [x] **T2.2** Implement token transfer (`transfer_usdt`)
- [x] **T2.3** Implement withdraw from program account (`transfer_usdt_with_signer`)
- [x] **T2.4** Implement has_enough_balance(mint, balance) — check balance >= amount
- [x] **T2.5** Read a token account balance (`get_balance`)
- [x] **T2.6** Create token/USDTInterface.rs wrapper interface

## Phase 3: Marketplace Program (marketplace.rs)
- [x] **T3.1** Define MarketplaceAccount struct with PDA (program_id, market_authority, listings; no padding)
- [x] **T3.2** Define Listing struct (listing_id, seller, title, github_url, description, price_usdt, sold, buyer, published_at)
- [x] **T3.3** Implement publish_listing instruction (deduct 50 USDT, add listing, emit event)
- [x] **T3.4** Implement purchase_listing instruction (charge fee, transfer to seller, mark sold)
- [x] **T3.5** Implement withdraw_listing instruction (seller withdrawal, listing goes back on sale)
- [x] **T3.6** Implement get_listing instruction (existence check only)
- [x] **T3.7** Implement `cleanup_expired`, called by hand (mark unsold >30 days as sold)
- [x] **T3.8** Emit ListingCreated and ListingSold events
- [x] **T3.9** Add validation helpers (is_address_listed, is_duplicate_listings)

## Phase 4: Subscription Program (subscription.rs)
- [x] **T4.1** Define SubscriptionAccount struct (program_id, owner, premium_until, limit, last_transaction, padding)
- [x] **T4.2** Define constants (PREMIUM_PRICE=1_000_000, MONTH_SECONDS, FREE_LIMIT=50, PREMIUM_LIMIT=500)
- [x] **T4.3** Implement purchase_subscription (transfer 1 USDT, set premium_until)
- [x] **T4.4** Implement refund_subscription (verify active, refund 1 USDT, reset)
- [x] **T4.5** Implement cancel_subscription (verify inactive, reset to free, no refund)
- [x] **T4.6** Implement withdraw_subscription (refund remaining)
- [x] **T4.7** Emit SubscriptionPurchased and SubscriptionRefunded events

## Phase 5: Tests (ticked = written, not run)
- [ ] **T5.1** Token transfer_to test
- [x] **T5.2** Marketplace listing creation test
- [x] **T5.3** Marketplace purchase flow test (fee collection)
- [x] **T5.4** Subscription purchase with 1 USDT test
- [x] **T5.5** Subscription refund/cancel test
- [ ] **T5.6** Event emission test

## Verification
- [ ] All programs compile with Anchor (no warnings): not verified
- [ ] Tests run on a local validator or devnet: no recorded result
- [ ] Marketplace listing creation + purchase flow verified: no recorded result
- [ ] Program deployed and used by the game
