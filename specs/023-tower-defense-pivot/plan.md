# Plan 023: Tower Defense Pivot — Land Claim, Capital City, Raids

> **Removed.** The system this plan described was built and later taken out of the game. See [spec.md](spec.md) for what replaced it. The original plan is in the git history.

## What happened to each part

| Planned part | Today |
|---|---|
| `idlecore-core/src/defense_config.rs` | Deleted; only the compensation prices remain, in `idlecore-core/src/retired.rs` |
| Server `capital.rs`, `defense.rs`, `mobs.rs` | Deleted; `idlecore-server/src/retire.rs` pays the compensation |
| `raid_tick` | Kept only to run the compensation once; `init` does not schedule it |
| `mob_tick` | Kept; it drives combat with wild enemies (see 015 and 025) |
| Tables `capital`, `territory`, `raid_wave` | Kept in the schema, unused after the compensation |
| Table `defense_structure` | Kept; holds storage chests only |
| Client territory, build mode, capital HUD, raid banner | Deleted; `idlecore-client/src/net/td/` now holds the mob view, combat effects and combat HUD |

## Remaining work

Depends on the owner's answers in spec.md: confirm the compensation on the live database, then drop the unused tables and the retirement code.
