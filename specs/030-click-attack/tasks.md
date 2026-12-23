# Spec 030 tasks — click-to-strike polish

Reviewed against code: 2026-12-22. See `spec.md` for current behaviour. Paths are under `crates/idlecore-client/src/`.

- [x] T1 `minimap.rs`: world-floor click select / double-click teleport deleted; `cursor_on_minimap` helper exported
- [x] T2 `net/td/combat_hud.rs` `td_combat_input`: world click = strike; minimap, panel and build-mode guards; `F` strikes too. (The rule that skipped buildings was removed with them.)
- [x] T3 `skins/`: one-shot attack clip and `start_attack`; now one sheet per weapon kind, not only sword and bow
- [x] T4 weapon-in-hand overlay: superseded by T10, the sprite was removed
- T5 building level pip and nameplate: removed with the tower-defence buildings
- T6 building selection click: removed with the tower-defence buildings
- [x] T8 other players play the attack clip (driven by `attack_cd_until_ms`, not by `combat_event`)
- [x] T9 fists have their own clip (`Throwing_items.png`)
- [x] T10 weapon-in-hand sprite removed; hotbar weapon selection equips. (The building label restyle was removed with the buildings.)
- [ ] T11 stop clicks on the open world map from striking
- [ ] T12 other players' attack clip faces the strike direction (depends on D5)
- [ ] T13 `C` / `V` weapon keys follow the current gear system (depends on D3)
