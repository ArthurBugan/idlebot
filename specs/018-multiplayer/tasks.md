# Tasks 018: Multiplayer Architecture

> **Implementation Checklist**, corrected against the code on 2026-12-22. A tick means the code exists, not that tests were run.

## Phase 1: Connection Flow
- [x] **T1.1** Connect and log in by character name (`Net::connect`, `request_login`)
- [x] **T1.2** Player subscription: own row, party and area (`net/region.rs`)
- [x] **T1.3** `hex_tile` subscription by area
- [x] **T1.4** `voice_channel` subscription (global; the client does not use the data)
- [ ] **T1.5** `market_listing` subscription: not subscribed; scroll sales use `scroll_listing`

## Phase 2: Player State Sync
- [x] **T2.1** Player row carries address, tile, position, vehicle, status and last login
- [x] **T2.2** `sync_remote_players` creates and moves other characters
- [x] **T2.3** `move_player` sent at most every 0.1 s while moving
- [ ] **T2.4** 3-tile view: limits creation only; existing characters are not removed beyond it

## Phase 3: Movement Prediction
- [x] **T3.1** Local player moves immediately
- [x] **T3.2** Sending is limited to one update per 0.1 s
- [x] **T3.3** `sync_player_position` sends `move_player` with the intended speed
- [ ] **T3.4** Server limits distance and recomputes the tile, but the client is corrected only after large jumps

## Phase 4: Conflict Resolution (not in the code; tiles are shared)
- [ ] **T4.1** Occupancy check in `move_player`
- [ ] **T4.2** Closest to centre wins
- [ ] **T4.3** Tie-break by earlier login

## Phase 5: Disconnect Handling
- [x] **T5.1** `client_disconnected` and `logout` mark the player offline
- [x] **T5.2** Voice cleanup removes rooms empty for 5 minutes
- [ ] **T5.3** Leave the voice room on disconnect
- [x] **T5.4** Login restores stored position and vehicle
- [ ] **T5.5** Automatic reconnection with growing delay
- [ ] **T5.6** Remove the character on screen when its player goes offline

## Phase 6: Testing
- [ ] **T6.1** Wallet authentication (login is by character name)
- [ ] **T6.2** 100 ms position latency: `e2e` measures a teleport round trip, not movement; no recorded result
- [x] **T6.3** Movement limit unit tests
- [ ] **T6.4** Occupancy rule (rule does not exist)
- [ ] **T6.5** Voice cleanup on disconnect
- [x] **T6.6** Position persists on the player row
- [ ] **T6.7** 100-player run with a recorded result
