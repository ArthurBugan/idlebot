# Tasks 014: Player Identity Management

> **Implementation Checklist.** Reviewed against code on 2026-12-22; details in [spec.md](spec.md).

## Phase 1: Data Model
- [x] **T1.1** Avatar on the player row (five drawn characters replaced the geometric shapes)
- [x] **T1.2** Player table with identity, profile, position and dates
- [x] **T1.3** Action counter fields on the player row
- [ ] **T1.5** Counters fed by today's farming plots (`plant_plot`, `harvest_plot` do not update them)
- [ ] **T1.4** Correct `total_play_time` (field exists; adds only the time since the last movement or heartbeat)

## Phase 2: Player Management
- [x] **T2.1** `player` table is the authority; the client caches subscribed rows (`PlayerManager` in core is not wired)
- [x] **T2.2** `login` creates the row with defaults when missing
- [x] **T2.3** `update_profile` accepts up to 20 letters and digits for the display name
- [ ] **T2.4** Refused profile changes reported to the client
- [x] **T2.5** Lookup by account name on the server

## Phase 3: Database
- [x] **T3.1** Player schema in `types/player_tables.rs` (`address` is the primary key)
- [x] **T3.2** Profile saved by the `update_profile` reducer
- [ ] **T3.3** Index on `display_name` and player search (never built)

## Phase 4: Client
- [x] **T4.1** Debug panel shows name, level, XP, eco points and vehicle
- [x] **T4.2** "Edit Name" in the debug panel
- [x] **T4.3** Change avatar with `[` and `]` or in the debug panel
- [ ] **T4.4** Normal screen for name, avatar and bio
- [ ] **T4.5** Statistics shown to the player
- [ ] **T4.6** Default avatar that looks the same to everyone

## Phase 5: Testing
- [x] **T5.1** Player creation and later login (`login_tests` in `player.rs`)
- [ ] **T5.2** Test for `update_profile` validation
- [ ] **T5.3** Tests for the counters and the rapid-login block
- [x] **T5.4** Avatar persistence after reconnecting (`e2e` binary; needs a server)

## Verification
- [x] Player row has all identity fields
- [ ] Unique UUID per player (dropped: the account name is the key)
