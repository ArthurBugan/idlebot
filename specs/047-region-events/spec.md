# Spec 047: Region events

> **Objective:** bring nearby players together without needing a party.

**Status:** Implemented
**Reviewed against code:** 2026-12-24

## Current behaviour
- One event at a time in the world. The first opens 10 minutes after the server has players, the next 25 minutes after one ends. It lasts up to 12 minutes.
- It opens 60 to 95 units from a random online player, on open land, away from villages and houses, at the level of the zone.

| Event | Enemies to defeat (P players near, 1 to 12) | Alive at once |
|---|---|---|
| Horda: one kind of the region | 12 + 8 × P | 5 + 2 × P |
| Chuva de ouro: golden slimes that run away | 5 + 3 × P | 3 + P |
| Capitães à solta: elites | 2 + 2 × P | 1 + P |

- Everyone who defeats at least one enemy is paid, party or not: more for each defeat up to 10, plus an upgrade stone, or two from 5 defeats. The prize also arrives as a letter ([048](../048-letters-and-gear-trade/spec.md)).
- The screen shows a bar with the count, the time left and the player's own part. The map marks the place.

## Where it lives
- Rules: `crates/idlecore-core/src/region_events.rs`
- Server: `crates/idlecore-server/src/region_events.rs`; tables `region_event`, `event_deed`, `event_clock`
- Client: `crates/idlecore-client/src/event_hud.rs`, `places/marks.rs`

## Acceptance criteria
- [x] Size grows with people and prize with deeds (tests in `region_events.rs`)
- [x] Winning pays and sends the letter, checked on a local server
- [ ] An event with several real players
