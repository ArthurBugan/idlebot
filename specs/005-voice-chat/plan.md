# Plan 005: Voice Chat System

> Reviewed against code on 2026-12-22. Only the server channel list exists; see [spec.md](spec.md) for the current state.

## Architecture

### Built (server)
- `voice_channel` table, one row per hex
- `voice_join` / `voice_leave` reducers, called explicitly; no client calls them
- Cleanup every 60 s, deleting channels empty for 5 min

### Not built
- Automatic join/leave when a player enters or leaves a hex, or disconnects
- Voice transport (str0m WebRTC was the original idea; it is not a dependency)
- Microphone permission, capture, playback, mute button and voice indicator

## Files

- `crates/idlecore-core/src/voice.rs`: in-memory `VoiceChatManager`, not wired
- `crates/idlecore-server/src/voice.rs`: join, leave, cleanup
- `crates/idlecore-server/src/reducers/social.rs`: reducers
- `crates/idlecore-server/src/scheduler.rs`: cleanup job body
- Client: only the table subscription in `crates/idlecore-client/src/net/region.rs`; no voice module exists

## Testing
- Core unit tests exist in `crates/idlecore-core/src/voice.rs`; they cover the unwired manager
- The server logic has no active tests (`tests/unused/voice_flow_test.rs` is not built)

## Next step
Waiting for the owner's answers in the "Dúvidas" section of spec.md. The original 2-3 day estimate did not account for the missing audio work.
