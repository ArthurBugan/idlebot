# Tasks 005: Voice Chat System

> Reviewed against code on 2026-12-22. A tick means the code exists; "not wired" means the game does not use it. See [spec.md](spec.md).

## Phase 1: Core Voice Channel
- [x] **T1.1** `VoiceChannel` struct in `crates/idlecore-core/src/voice.rs` (not wired)
- [ ] **T1.2** Detect players in same hex (only in core `VoiceChatManager`, not wired)
- [ ] **T1.3** Create the channel automatically at 2+ players (the server creates it on the first explicit join)
- [ ] **T1.4** Join/leave automatically on hex change (only in core `init_player`, `process_move`, not wired)
- [x] **T1.5** Unit tests for the core manager (5 tests in core `voice.rs`)

## Phase 2: Server Integration
- [x] **T2.1** `voice_join` reducer in `crates/idlecore-server/src/reducers/social.rs`
- [x] **T2.2** `voice_leave` reducer in the same file
- [x] **T2.3** Cleanup schedule (every 1 minute)
- [x] **T2.4** `voice_cleanup_tick` reducer in `crates/idlecore-server/src/types/mod.rs`

## Phase 3: Client Integration
- [ ] **T3.1** Use channel data on the client (the table is subscribed but never read)
- [ ] **T3.2** Visual voice indicator
- [ ] **T3.3** Voice audio (WebRTC), microphone and mute button

## Phase 4: Testing & Polish
- [ ] **T4.1** Active server test: channel becomes active with 2 players
- [ ] **T4.2** Active server test: channel stays inactive with 1 player
- [ ] **T4.3** Player who disconnects leaves the channel (not wired)

## Verification
- [x] Server marks the channel active on the second join
- [x] Players are tracked in a JSON list
- [x] Empty channels are deleted after 5 min, not at the moment the last player leaves
- [ ] Audio latency < 100 ms (no audio exists)
