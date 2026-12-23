# Plan 015: Scheduler Security

> Matches the code reviewed on 2026-12-22. Behaviour, intervals and open questions: [spec.md](spec.md).

## Architecture

SpacetimeDB scheduled tables, each linked to one reducer. `init` creates eight recurring jobs:

- `combat_tick` (250 ms), `mob_tick` (1 s), `plant_growth_tick` (10 s), `combat_cleanup_tick` (30 s)
- `voice_cleanup_tick` (60 s), `idle_gains_tick` (300 s), `market_cleanup_tick` and `eco_maintenance_tick` (3,600 s)

`raid_tick` is kept only to pay the Capital compensation once in old databases.

## Protection

- Clients cannot call the job reducers (SpacetimeDB rule)
- One transaction per run
- Summary rows in `scheduled_log` for six jobs
- Not built: failure tracking, log retention

## Files (crates/idlecore-server/src/)

- `lib.rs`: job creation in `init`
- `types/mod.rs`: scheduled tables and reducers
- `scheduler.rs`: job bodies and `audit`
- `combat/tick.rs`: 1 s and 250 ms passes
- `idle.rs`, `voice.rs`, `market.rs`, `eco.rs`, `vehicles.rs`, `retire.rs`: work done by the jobs

The planned `scheduler/` folder with one file per job was not created.

## Related specs

001 (idle gains), 004 (planting), 005 (voice), 011 (market), 020 (eco), 025 and 037 (enemies and combat)

## Testing

Some rules used by the jobs have unit tests. No test runs the jobs on their schedule, and run times are not measured.
