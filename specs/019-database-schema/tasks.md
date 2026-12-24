# Tasks 019: Database Schema Design

> Reviewed against code 2026-12-22. Details in `spec.md`.

## Phase 1: Core Tables
- [x] **T1.1** `player`, key `address` (no UUID)
- [x] **T1.2** `hex_tile`, key `hex_id`; plant and plots stored as JSON
- [x] **T1.3** `player_vehicle`, key `vehicle_id`
- [x] **T1.4** `player_cosmetic`, key `cosmetic_id`
- [x] **T1.5** `voice_channel`, key `hex_id` (the client never joins one)
- [x] **T1.6** `market_listing`, key `listing_id` (server only)
- [x] **T1.7** `idle_gain`, key `player`
- [x] **T1.8** `transaction`, one row per balance change
- [x] **T1.9** Nine scheduled tables plus `scheduled_log`
- [x] **T1.10** Tables of later features (63 in total)

## Phase 2: Indexes
- [x] **T2.1** `player.address` primary key; `identity` and `status` indexed
- [x] **T2.2** `hex_tile.hex_id` primary key
- [x] **T2.3** `vehicle_by_player`
- [x] **T2.4** `cosmetic_by_player`
- [x] **T2.5** `listing_by_seller`
- [x] **T2.6** `idle_gain.player` primary key

## Phase 3: Limiting what clients receive
- [x] **T3.1** Bevy client subscribes to 14 squares around the player (`region.rs`)
- [ ] **T3.2** Server-side visibility filter (never built)
- [ ] **T3.3** Voice channels limited by distance (the whole table is sent)

## Phase 4: Integration
- [x] **T4.1** Bevy client bindings and subscriptions (42 tables)
- [x] **T4.2** End-to-end program exists: `crates/idlecore-client/src/bin/e2e.rs` (not run in this review)

## Phase 5: Maintenance
- [x] **T5.1** Cleanup of `combat_event`, `ground_item`, invitations and listings
- [x] **T5.2** Retention for history tables
- [x] **T5.3** Remove leftover Capital tables (columns cannot be dropped)
- [x] **T5.5** Account deletion and abandoned homes
- [ ] **T5.4** Measure query time and 100+ connections against a target
