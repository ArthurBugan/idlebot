# Plan 024: Capital Progression

**Removed.** The capital, territory, raids and structure levels were taken out of the game. This plan is closed; `spec.md` describes what exists today.

| Phase | Result |
|---|---|
| D0: level constants and columns | Constants removed with `defense_config`. Columns `level` and `total_xp` remain in `defense_structure`, without effect. `chest_item` is in use. |
| D1: XP transfer, raids, chests | XP transfer and raids removed. Chests kept, in `crates/idlecore-server/src/buildings.rs` and `crates/idlecore-server/src/storage.rs`. |
| D2: persistence | Chests persist. Contents return to the owner when the chest is removed. |
| D3: client | Level marks and the XP action removed. The chest area remains in `crates/idlecore-client/src/inventory/chest.rs`. |
| D4: tests | Level and territory tests removed. Chest and compensation tests exist. |
| D5: playtest | Cancelled. |

Remaining work depends on the answers in the "Dúvidas" section of `spec.md`.
