# Spec 015: Scheduler Security

> **Objective:** run the game's recurring work (combat, enemies, offline gains, clean-up) on the server, on a fixed clock, without depending on any client.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-22

The jobs exist and are server-only. What is missing: seller notices, any limit on the size of the job log, failure tracking, and measured run times.

## Current behaviour

### How jobs run

- Each job is a SpacetimeDB scheduled table with one interval row, linked to one reducer.
- Eight recurring jobs are created by `init`. `init` runs when the database is first created, not when an existing database is updated. Each insert first checks that the table is empty, so `init` does not duplicate a job.
- The one job that can arm itself later is `combat_tick`: if its row is missing, `mob_tick` recreates it on its next run and logs `combat_tick_bootstrap`. No other missing job is recreated.
- Intervals are fixed in the code. There is no setting per deployment.
- SpacetimeDB calls scheduled reducers on a best-effort basis: under heavy load a run can be late.

### The jobs

| Job (reducer) | Interval | What it does | Rules in |
|---|---|---|---|
| `combat_tick` | 250 ms | Detonates due blasts; runs ground hazards, enemy AI and bosses; collects or expires dropped items; moves test bots | [037](../037-combat-rebuild/spec.md), [025](../025-enemy-overhaul/spec.md) |
| `mob_tick` | 1 s | See the list below | several |
| `plant_growth_tick` | 10 s | Removes regrown tree stumps (and stump rows with no hits), then counts mature plants for the log (only the older one-per-tile plants, not farming plots). It does **not** change crops | [022](../022-crafting/spec.md), [004](../004-interactions/spec.md) |
| `combat_cleanup_tick` | 30 s | Deletes `combat_event` rows more than 30 s old | this spec |
| `voice_cleanup_tick` | 60 s | Deletes voice channels with no participants and no activity for 300 s | [005](../005-voice-chat/spec.md) |
| `idle_gains_tick` | 300 s | Adds pending XP and gold to every player whose status is offline | [001](../001-idle-gains/spec.md) |
| `market_cleanup_tick` | 3,600 s | Template market: deletes unsold listings 24 h after they expire, and pays sellers whose 48 h hold has ended without a dispute | [011](../011-marketplace/spec.md) |
| `eco_maintenance_tick` | 3,600 s | Lowers tile eco ratings, re-pollutes neglected tiles that were cleaned before (new tiles start clean, so this has no effect in a world created by the current code), and charges vehicle maintenance once per UTC day per vehicle | [020](../020-eco-points/spec.md), [006](../006-vehicles/spec.md) |

`mob_tick`, every second, in this order:

1. checks that `combat_tick` is armed;
2. spawns roaming enemies near living online players;
3. for online players only: respawns the dead whose timer ended, stores safe respawn spots, applies poison and regenerates health;
4. deletes party invitations older than 60 s;
5. spawns, expires or reschedules the world boss;
6. ends the cleared period of explored sites, registers discoveries and spawns site guards;
7. returns scrolls listed for more than 48 h to their sellers.

Crop maturity is calculated from the planting time whenever it is needed, so growth does not depend on a job.

### One-time job: `raid_tick`

`raid_tick` belonged to the removed Capital system, where it ran every 30 s. New databases never create it. In a database that still has the old row, its next run pays the Capital compensation (`retire::run`), removes the old Capital data, converts chests to the housing system and deletes its own schedule row, so it does not run again.

### Protection and consistency

- The job reducers are private in SpacetimeDB 2.19: game clients cannot call them. The database owner still can. The code has no additional caller check of its own.
- Jobs take no values from clients. Time comes from the server (`ctx.timestamp`).
- Each run is one database transaction: changes are saved together or not at all.
- Rows that no longer exist are skipped. The job reducers return no error value, and nothing counts failures, retries on purpose or alerts anyone.

### Job log

- `scheduled_log` stores `id`, `function_name`, `timestamp` (seconds) and a short `detail` text.
- Six jobs write one row per run, even when there was nothing to do: `idle_gains`, `plant_growth`, `voice_cleanup`, `market_cleanup`, `combat_cleanup`, `eco_maintenance`. At the nominal intervals that is 13,296 rows per day.
- `mob_tick` and `combat_tick` do not log their runs, except for `combat_tick_bootstrap`. `raid_tick` writes only to the server's text log.
- The rows are summaries. They do not say which player received what. `idle_gains` reports the total number of players, not the number processed.
- Nothing deletes old rows, and no game screen reads the table.

## Where it lives

- `crates/idlecore-server/src/lib.rs`: `init` (creates the jobs)
- `crates/idlecore-server/src/types/mod.rs`: `Scheduled*` tables and `*_tick` reducers
- `crates/idlecore-server/src/scheduler.rs`: `*_tick_body` functions and `audit`. `register_all` lists only five jobs and is never called
- `crates/idlecore-server/src/types/economy_tables.rs`: `ScheduledLog`
- `crates/idlecore-server/src/combat/tick.rs`: `tick` (1 s) and `combat_tick` (250 ms)
- `crates/idlecore-core/src/combat_clock.rs`: `COMBAT_TICK_MS`
- Job work: `idle.rs`, `voice.rs`, `market.rs`, `eco.rs`, `vehicles.rs`, `crafting.rs` (`clear_regrown_stumps`), `roam.rs`, `hunt/`, `loot.rs`, `world_boss.rs`, `sites.rs`, `scroll_market.rs`, `party.rs`, `bots.rs` and `retire.rs`, all in `crates/idlecore-server/src/`
- `crates/idlecore-core/src/scheduler.rs`: an older in-memory `Scheduler` with its own log and error counter. It has tests, but neither server nor client uses it
- `eco::weekly_audit` in the server: never called

Tables: [019](../019-database-schema/spec.md). Reducers: [021](../021-server-protocol/spec.md).

## Differences from the original spec

| Original requirement | Today |
|---|---|
| Four jobs | Changed: eight recurring jobs, plus one one-time job for old databases |
| FR1 idle gains every 5 min | Works; counts from `last_seen`, not `last_login` |
| FR2 plant growth every 10 s, marking crops ready | Changed: the job runs, but maturity is calculated on demand and no "ready" state is stored |
| FR3 voice clean-up every minute, 5 min empty | Works on the server; no participant notice |
| FR4 listing clean-up every hour | Works for templates, with 24 h of grace. Scrolls are checked every second |
| Notify the seller when a listing expires | Never built |
| FR5 server-authoritative | Works |
| FR6 audit log for all scheduled actions | Partial: six jobs log a summary; no player id, action type or structured data |
| NFR1 not callable externally | Works through SpacetimeDB; `validate_context` exists only in core, not wired |
| NFR2 atomic updates | Works through SpacetimeDB transactions; no custom commit or rollback code |
| NFR3 error handling, `error_count`, `last_run`, `is_running` | Not wired: these fields exist only in the core `Scheduler` |
| NFR4 under 100 ms per job | Never measured |
| Rate limiting | Never built for jobs; the interval is the only limit |
| Separate thread (Q1) | Not applicable: SpacetimeDB runs the schedule |
| Several servers (Q2) | Never built: one database runs all jobs |
| Intervals per deployment (Q3) | Never built: fixed in code |

## Acceptance criteria

Confirmed by reading the code. Unless a test is named, there is no automated test.

- [x] The eight recurring jobs are created by `init` with the intervals above
- [x] The fine clock is 250 ms (`dodge_window_matches_the_client_burst` checks the constant)
- [x] Clients cannot call the job reducers (SpacetimeDB 2.19 rule)
- [x] Jobs use only server data and server time
- [x] Each run is a single transaction
- [x] Voice channels empty for 5 min are deleted
- [x] Expired template listings are deleted after the 24 h grace, and finished holds are paid
- [x] `raid_tick` removes its own schedule after paying the compensation (amounts: `starter_land_was_free_and_claimed_land_is_paid_back`, `buildings_give_back_price_and_xp`, `capital_and_leftover_items_become_gold`)
- [ ] Idle gains are correct for the whole absence (open question on the total in spec 001)
- [ ] The plant job updates crop state (replaced by calculation on demand)
- [ ] Every job is recorded in the log
- [ ] The log has a size or age limit
- [ ] A missing job is recreated after a server update (only `combat_tick`)
- [ ] Failures are counted and reported
- [ ] Each job runs in under 100 ms (not measured)
- [ ] Automated tests of the jobs running on their schedule

## Dúvidas

**D1. Por quanto tempo guardar o registro dos trabalhos automáticos?**
Mesma decisão do spec 019: responda em [019, D1](../019-database-schema/spec.md).

**D2. O registro deve dizer o que cada jogador ganhou ou perdeu?**
Hoje ele só tem um resumo, como "20 players checked". Se alguém reclamar de um ganho offline, esse registro não mostra o que aconteceu.
- a) Sim, mas só quando mexe com ouro, XP ou itens (recomendado)
- b) Não, o resumo basta
- c) Sim, para tudo, inclusive combate (o volume seria muito grande)

**Resposta:** _(aguardando)_

**D3. Ao atualizar o servidor, os trabalhos que faltam devem ligar sozinhos?**
Hoje eles são criados só quando o banco nasce. Um trabalho novo não começaria a rodar no banco que já existe; só o relógio do combate se religa sozinho.
- a) Sim, o servidor confere e religa todos (recomendado: evita que algo fique parado sem ninguém perceber)
- b) Não, ligar à mão a cada atualização

**Resposta:** _(aguardando)_

**D4. Como você quer saber que um trabalho falhou ou parou?**
Hoje não há aviso nem contagem de falhas.
- a) Guardar a última execução de cada trabalho e mostrar as atrasadas em uma tela só para administradores (recomendado)
- b) Receber um aviso fora do jogo, por exemplo por mensagem
- c) Deixar como está

**Resposta:** _(aguardando)_

**D5. O vendedor deve ser avisado quando um anúncio expira?**
Hoje o pergaminho volta para a mochila depois de 48 horas sem nenhum aviso.
- a) Sim, com um aviso no jogo, ou no próximo login se ele estiver fora (recomendado)
- b) Não, voltar em silêncio

**Resposta:** _(aguardando)_

**D6. Quando apagar o que sobrou da compensação da Capital?**
Mesma decisão do spec 023: responda em [023, D3](../023-tower-defense-pivot/spec.md).
