# Spec 015: Scheduler Security

> **Objective:** run the game's recurring work (combat, enemies, offline gains, clean-up) on the server, on a fixed clock, without depending on any client.

**Status:** Implemented
**Reviewed against code:** 2026-12-24

Not covered: measured run times per job.

## Current behaviour

### How jobs run

- Each job is a SpacetimeDB scheduled table with one interval row, linked to one reducer.
- Eight recurring jobs are listed in `idlecore-core/src/jobs.rs`. `jobs::ensure` arms the missing ones and removes repeated rows. It runs in `init`, on every client connection, and whenever a job records its run. SpacetimeDB 2.19 has no usable "after update" hook, so this is how an updated database heals: any job that still runs, or the first player to connect, arms the rest.
- Intervals are fixed in the code. There is no setting per deployment.
- SpacetimeDB calls scheduled reducers on a best-effort basis: under heavy load a run can be late.

### The jobs

| Job (reducer) | Interval | What it does | Rules in |
|---|---|---|---|
| `combat_tick` | 250 ms | Detonates due blasts; runs ground hazards, enemy AI and bosses; collects or expires dropped items; moves test bots | [037](../037-combat-rebuild/spec.md), [025](../025-enemy-overhaul/spec.md) |
| `mob_tick` | 1 s | See the list below | several |
| `plant_growth_tick` | 10 s | Removes regrown tree stumps (and stump rows with no hits), then counts mature plants for the log (only the older one-per-tile plants, not farming plots). It does **not** change crops | [022](../022-crafting/spec.md), [004](../004-interactions/spec.md) |
| `combat_cleanup_tick` | 30 s | Deletes `combat_event` rows more than 30 s old | this spec |
| `voice_cleanup_tick` | 60 s | Deletes voice channels with no participants and no activity for 300 s | [018](../018-multiplayer/spec.md) |
| `idle_gains_tick` | 300 s | Adds pending XP and gold to every player whose status is offline | [001](../001-idle-gains/spec.md) |
| `market_cleanup_tick` | 3,600 s | Template market: deletes unsold listings 24 h after they expire, and pays sellers whose 48 h hold has ended without a dispute | [011](../011-marketplace/spec.md) |
| `eco_maintenance_tick` | 3,600 s | Lowers tile eco ratings, re-pollutes neglected tiles that were cleaned before (new tiles start clean, so this has no effect in a world created by the current code), and charges vehicle maintenance once per UTC day per vehicle | [039](../039-corruption/spec.md), [006](../006-vehicles/spec.md) |

`mob_tick`, every second, in this order:

1. records its own run (which also arms missing jobs); after the steps below it continues any account deletion ([019](../019-database-schema/spec.md));
2. spawns roaming enemies near living online players;
3. for online players only: respawns the dead whose timer ended, stores safe respawn spots, applies poison and regenerates health;
4. deletes party invitations older than 60 s;
5. spawns, expires or reschedules the world boss;
6. ends the cleared period of explored sites, registers discoveries and spawns site guards;
7. returns scrolls and gear listed for more than 48 h to their sellers, with a letter that names the item and the price. The letter shows in the game, or at the next login.

Crop maturity is calculated from the planting time whenever it is needed, so growth does not depend on a job.

### Protection and consistency

- The job reducers are private in SpacetimeDB 2.19: game clients cannot call them. The database owner still can. The code has no additional caller check of its own.
- Jobs take no values from clients. Time comes from the server (`ctx.timestamp`).
- Each run is one database transaction: changes are saved together or not at all.
- Rows that no longer exist are skipped. The job reducers return no error value. A job that stops shows as late on the administrator screen.

### Last run and administrator screen

- The private table `job_run` keeps the last run of each job, written at most every 10 s, and when the job was first known.
- A job is late after 1.5 times its interval, with at least 60 s of slack (`jobs::late`). A job that never ran is late only after its first turn should have come.
- The view `my_jobs` returns the eight jobs to an administrator and nothing to anyone else. In the game, Options shows a "Servidor" page only when that view has rows.
- An administrator is a player listed in the private table `keeper`. Only the database owner can write there, by SQL. The list counts only when the server requires the Steam login, because a typed name proves nothing; a `dev_tools` build used on test servers accepts it without Steam.
- `spawn_bots`, `remove_bots`, `backfill_hex_coords` and `run_job` exist only in the `dev_tools` build and need the same administrator.

### Records

- `gain_log` (private) says what each player gained or lost: gold, XP, purification points, stackable items and gear. There is one row per player, hour, thing and reason, with the totals and the number of times, so steady play does not flood it. Kept 30 days ([010](../010-economy/spec.md)).
- `scheduled_log` gets a row only when the history cleanup removed something. Kept 7 days.

## Where it lives

- `crates/idlecore-server/src/jobs.rs`: `ensure`, `ran`, `admin`, view `my_jobs`; rules in `crates/idlecore-core/src/jobs.rs`
- `crates/idlecore-server/src/ledger.rs`: gain log and its cleanup; rules in `crates/idlecore-core/src/ledger.rs`
- `crates/idlecore-client/src/settings/jobs.rs`: administrator page
- `crates/idlecore-server/src/types/mod.rs`: `Scheduled*` tables and `*_tick` reducers
- `crates/idlecore-server/src/scheduler.rs`: `*_tick_body` functions and `audit`
- `crates/idlecore-server/src/types/economy_tables.rs`: `ScheduledLog`
- `crates/idlecore-server/src/combat/tick.rs`: `tick` (1 s) and `combat_tick` (250 ms)
- `crates/idlecore-core/src/combat_clock.rs`: `COMBAT_TICK_MS`
- Job work: `idle.rs`, `voice.rs`, `market.rs`, `eco.rs`, `vehicles.rs`, `crafting.rs` (`clear_regrown_stumps`), `roam.rs`, `hunt/`, `loot.rs`, `world_boss.rs`, `sites.rs`, `scroll_market.rs`, `party.rs`, `bots.rs`, `tidy.rs` and `account.rs`, all in `crates/idlecore-server/src/`

Tables: [019](../019-database-schema/spec.md). Reducers: [021](../021-server-protocol/spec.md).

## Differences from the original spec

| Original requirement | Today |
|---|---|
| Four jobs | Changed: eight recurring jobs |
| FR1 idle gains every 5 min | Works; counts from `last_seen`, not `last_login` |
| FR2 plant growth every 10 s, marking crops ready | Changed: the job runs, but maturity is calculated on demand and no "ready" state is stored |
| FR3 voice clean-up every minute, 5 min empty | Works on the server; no participant notice |
| FR4 listing clean-up every hour | Works for templates, with 24 h of grace. Scrolls are checked every second |
| Notify the seller when a listing expires | Works, by letter |
| FR5 server-authoritative | Works |
| FR6 audit log for all scheduled actions | Changed: `gain_log` records what each player gained or lost, by hour |
| NFR1 not callable externally | Works through SpacetimeDB; `validate_context` exists only in core, not wired |
| NFR2 atomic updates | Works through SpacetimeDB transactions; no custom commit or rollback code |
| NFR3 error handling, `error_count`, `last_run`, `is_running` | Partial: the last run is kept and late jobs are shown; errors are not counted |
| NFR4 under 100 ms per job | Never measured |
| Rate limiting | Never built for jobs; the interval is the only limit |
| Separate thread (Q1) | Not applicable: SpacetimeDB runs the schedule |
| Several servers (Q2) | Never built: one database runs all jobs |
| Intervals per deployment (Q3) | Never built: fixed in code |

## Acceptance criteria

Confirmed by reading the code. Unless a test is named, there is no automated test.

- [x] The eight recurring jobs are created with the intervals above
- [x] A missing job is armed and a repeated one removed after an update, with nobody connected (tried on a local server; rule tests in core `jobs.rs`)
- [x] Only an administrator sees the jobs or calls the maintenance commands (tried on a local server)
- [x] Gains and losses are recorded per player and kept 30 days (tests in core `ledger.rs`)
- [x] The fine clock is 250 ms (`dodge_window_matches_the_client_burst` checks the constant)
- [x] Clients cannot call the job reducers (SpacetimeDB 2.19 rule)
- [x] Jobs use only server data and server time
- [x] Each run is a single transaction
- [x] Voice channels empty for 5 min are deleted
- [x] Expired template listings are deleted after the 24 h grace, and finished holds are paid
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

**Resposta:** a). Só quando mexe com ouro, XP ou itens. _(2026-12-24)_

**D3. Ao atualizar o servidor, os trabalhos que faltam devem ligar sozinhos?**
Hoje eles são criados só quando o banco nasce. Um trabalho novo não começaria a rodar no banco que já existe; só o relógio do combate se religa sozinho.
- a) Sim, o servidor confere e religa todos (recomendado: evita que algo fique parado sem ninguém perceber)
- b) Não, ligar à mão a cada atualização

**Resposta:** a). O servidor confere e religa todos. _(2026-12-24)_

**D4. Como você quer saber que um trabalho falhou ou parou?**
Hoje não há aviso nem contagem de falhas.
- a) Guardar a última execução de cada trabalho e mostrar as atrasadas em uma tela só para administradores (recomendado)
- b) Receber um aviso fora do jogo, por exemplo por mensagem
- c) Deixar como está

**Resposta:** a). Guardar a última execução e mostrar as atrasadas em tela de administrador. _(2026-12-24)_

**D5. O vendedor deve ser avisado quando um anúncio expira?**
Hoje o pergaminho volta para a mochila depois de 48 horas sem nenhum aviso.
- a) Sim, com um aviso no jogo, ou no próximo login se ele estiver fora (recomendado)
- b) Não, voltar em silêncio

**Resposta:** a). Avisar no jogo, ou no próximo login. _(2026-12-24)_

**D6. Quando apagar o que sobrou da compensação da Capital?**
Mesma decisão do spec 019: responda em [019, D3](../019-database-schema/spec.md).
