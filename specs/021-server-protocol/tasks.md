# Tasks 021: Server-Client Protocol

> Reviewed against code on 2026-12-22. Ticked means confirmed in the code. See `spec.md` for the current protocol.

## Phase 1: Data Model
- [ ] **T1.1** `InputMessage`: defined in `idlecore-core/src/protocol.rs`, not wired (replaced by reducers)
- [ ] **T1.2** `ActionResult`: defined there, not wired (replaced by "ok" or error text)
- [ ] **T1.3** `ServerEvent`: defined there, not wired
- [ ] **T1.4** Borsh serialization: dropped (the unwired types use JSON; the real wire format is BSATN)

## Phase 2: Sequence Numbering
- [ ] **T2.1** `MessageSequence`: defined in core, not wired
- [ ] **T2.2** `next_client()`: defined in core, not wired
- [ ] **T2.3** `check_order()`: defined in core, not wired

## Phase 3: Server Handlers
- [x] **T3.1** Route actions to handlers: done with `reducers/`
- [ ] **T3.2** Check message sequence
- [x] **T3.3** Limit movement by speed and world bounds (`movement.rs`); tile conflicts are not checked
- [x] **T3.4** Check costs before an action (`economy.rs`: `spend_gold`, `spend_usdt`)
- [x] **T3.5** `heartbeat` reducer; no acknowledgement is used
- [ ] **T3.6** Return an error from every reducer that can refuse an action

## Phase 4: Client Side
- [x] **T4.1** Send actions: done with generated bindings and `send_reducer`
- [x] **T4.2** Read results: done with `reducer_report`
- [ ] **T4.3** Read server events: no event channel exists
- [ ] **T4.4** Handle protocol version mismatch

## Phase 5: Message Compression
- [ ] **T5.1** lz4 compression: dropped (SDK default is used)
- [ ] **T5.2** lz4 decompression: dropped
- [ ] **T5.3** Measure compression ratio

## Phase 6: Replication Filter
- [x] **T6.1** Players by area: 14 tiles, not 3 (`net/region.rs`)
- [x] **T6.2** Map tiles by area: 14 tiles, not 5
- [ ] **T6.3** Voice channels by area: the whole table is subscribed

## Phase 7: Testing
- [x] **T7.1** Subscription queries have unit tests (`net/region.rs`)
- [x] **T7.2** Movement sending rules have unit tests (`net/plugin/sync.rs`)
- [ ] **T7.3** Event broadcast
- [ ] **T7.4** Correction of small position differences
- [ ] **T7.5** Compression above 50%
- [ ] **T7.6** Versioning

## Verification
- [ ] Message types use Borsh: dropped
- [ ] Sequence numbers order messages: not wired
- [x] Heartbeat keeps the player marked online
