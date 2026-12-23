# Spec 034 tasks — combat game feel

Reviewed against code: 2026-12-22. Current behaviour is in [spec.md](spec.md).

- [x] T1 (S1) Strikes ignore the shared action cooldown. Now through `player_strike`
  with combo recovery; `player_attack` is no longer called by the client.
- [x] T2 (S2) Shorter dash cooldown. The 3 s value was replaced by 0.75 s (spec 037).
- [x] T3 (S3) `player_hit` carries weapon and damage, plus critical mark and player.
- [x] T4 (S4) `mob_fell` emitted by `kill_or_wound`. Raiders no longer exist.
- [ ] T5 (C1) Hold to swing: built, then removed after playtest. `last_attack_sent` is gone too.
- [x] T6 (C2) `F` strikes the facing direction.
- [x] T7a (C3) Lunge, as a movement impulse (`LUNGE_IMPULSE`).
- [ ] T7b (C4) Slow weapons hold the last frame: never built.
- [x] T8 (C5) Slow motion on hits, kills and wounds. Lasts longer than the planned 70 ms.
- [x] T9 (C6) Camera shake (`CameraShake`, applied in `follow_camera`), with an on/off option.
- [x] T10 (C7) Dodge trail (`dash_ghosts`).
- [x] T11a (C8) Damage numbers, now in `net/telegraph.rs`.
- [ ] T11b (C9) Bloom pushed toward the strike: only on non-critical bow hits.
- [x] T12a Tests for event text, event-to-effect coverage and the combo.
- [ ] T12b No automated test covers slow motion, shake, dodge trail, lunge or the remembered press.
- [ ] T13 Limit slow motion, shake and wound reactions to the local player's own events (D1 in spec.md).

## Technical notes still valid

- Two Bevy queries that change the same component need a `Without` filter between them;
  the bolt, impact and number queries rely on this.
- Slow motion is `Time<Virtual>::set_relative_speed(0.3)` in `combat_fx_tick`. Movement
  limits each frame to 0.05 s, so the slowdown is safe for walking.
