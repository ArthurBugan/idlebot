# Spec 036 — Tasks

> **Reviewed against code:** 2026-12-22. This spec is superseded by Spec 037
> (player combat, timing, dodge) and Spec 025 (enemies, bosses). A tick means
> the item is true in today's code; "replaced" means it was built and later
> removed or rewritten.

## T1 — The beat, server core
- [ ] `MobKind.strike_period_secs` per species — replaced by `mob_profile`
  timings in `crates/idlecore-core/src/action_combat.rs`
- [ ] `mob.next_strike_at` drives strikes — replaced by `ai_state` /
  `state_until_ms`; the column remains and is always 0
- [x] `mob.beat_count` (now times summons)
- [x] Events `mob_wind` and `player_dodge`
- [ ] `beat_phase` / `strike_burst` state machine — replaced by
  `crates/idlecore-server/src/hunt/mod.rs`
- [x] Dodged strikes emit `player_dodge` (`roam.rs`, `hurt_player`)

## T2 — Telegraph, client
- [x] `mob_wind` pose and Big Slime swell (`net/td/fx.rs`), plus the danger area
  on the ground (`net/telegraph.rs`)
- [x] "DODGED!" text
- [ ] `mob_whiff` visual — never built
- [ ] Dodge button on touch screens — never built

## T3 — Dodge, client
- [x] Space → `player_dash`, with ghosts and a HUD chip (values in Spec 037)
- [x] Gamepad B

## T4 — Strike honesty
- [ ] At most 3 victims, half side damage — dropped
- [ ] Only heavy weapons push — same

## T5 — Archetypes and boss
- [ ] Skirmisher step after each strike — replaced by the archer family AI
- [ ] Bomber splash on structures — removed with the structures
- [x] Big Slime enrage at 30% life and summons, at most 2 alive
- [ ] Slam ×3 / ×4 damage — replaced; enrage changes area and speed

## T6 — Balance and validation
- [ ] `beat_sim_25_traces` — removed with the old state machine
- [ ] Playtest checklist with the owner — no result recorded

## T7 — Collision and strike honesty
- [ ] `shot` / `melee` / `bomb` events on enemy strikes — the client still
  handles them, the server no longer emits them
- [ ] Player cannot step into an enemy tile — not in `move_player` today
- [ ] Enemies cannot step into a player tile — old march code removed
