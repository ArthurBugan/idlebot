# Tasks 013: Wallet Authentication

> Reviewed against code on 2026-12-22. The wallet login is **not implemented**. A tick means the item works in the game; "prototype" means the code exists in `idlecore-core` or `idlecore-chain` but the game does not use it.

## Phase 1: Nonce Generation
- [ ] **T1.1** Generate nonce, 32 random bytes in hex (prototype)
- [ ] **T1.2** Nonce lifetime of 5 minutes (prototype)
- [ ] **T1.3** Store nonce and expiration (prototype, in memory)

## Phase 2: Signature Verification
- [ ] **T1.4** Verify signature (prototype in `idlecore-chain`; placeholder in `idlecore-core`)
- [ ] **T1.5** Parse the wallet's signature string (prototype in `idlecore-chain`)
- [ ] **T1.6** Recover the signer address (prototype in `idlecore-chain`)
- [ ] **T1.7** Test with known wallet addresses (no test exists)

## Phase 3: Session Management
- [ ] **T2.1** Session struct (prototype)
- [ ] **T2.2** Create JWT (placeholder text, not a JWT)
- [ ] **T2.3** Validate token and expiration (prototype)
- [ ] **T2.4** Create game session at login (the game uses SpacetimeDB's connection token)

## Phase 4: Server Integration
- [ ] **T2.5** Verify the wallet at login (`login` and `logout` reducers exist, by name)
- [x] **T2.6** Create the player on first login (by name)
- [x] **T2.7** Later login loads the same player (by name)
- [x] **T2.8** Network disconnection sets the player offline; heartbeat every 30 s

## Phase 5: Client Integration
- [ ] **T3.1** Wallet connection UI
- [ ] **T3.2** Show the connected wallet (only a debug text rule exists)
- [ ] **T3.3** Request login and receive the nonce
- [ ] **T3.4** Sign the message with the wallet
- [ ] **T3.5** Submit the signed login

## Phase 6: Security
- [ ] **T3.6** Limit login attempts (prototype)
- [ ] **T3.7** Secure nonce generation (prototype)
- [ ] **T3.8** Signature validated in under 100 ms (not measured)

## Phase 7: Testing
- [x] **T4.1** Nonces are unique (`test_nonce_uniqueness`, prototype only)
- [ ] **T4.2** Signature verification recovers the correct address
- [x] **T4.3** First login creates the player (`creation_from_wallet_address_works`, by name)
- [x] **T4.4** Later login loads the existing player (`regular_relogin_resets_rapid_count`, by name)
- [ ] **T4.5** Reused nonce rejected in the login flow (only `test_nonce_consumed_after_use` on the prototype)
- [ ] **T4.6** Expired token rejected (no test)
