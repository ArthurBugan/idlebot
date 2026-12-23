# IdleBot — Ecosystem Mechanics Specification

> **Objective:** one-page map of the game loops: how gold and XP enter and leave the game, how long progression takes, and which spec owns each detail.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-22

The game is an exploration action RPG with months-long progression. This file is a summary. When a number here disagrees with the owner spec, check the code and fix both.

---

## Current behaviour

### 1. Engagement loops

| Loop | What the player does today |
|------|----------------------------|
| Minutes | Fight roaming enemies, gather, chop, mine, fish, farm, cook; pick up drops. |
| Day | 3 daily tasks (one free swap; the day turns at 00:00 Brasília time); ancient places (cave, ruin, lair) with guards, a chest per player every 20 h and lair bosses; a world boss, next one 30 min after a kill. |
| Weeks to months | Level 1 to 60 through regions of rising level; 8 story chapters, one per region; gear +1 to +15; 6 professions (level 50); weapon mastery (level 30); stamina training (level 50); house comfort; collections with permanent bonuses. |

Playing together: parties of up to 4 share kill gold and XP. The pool gains 15% per extra member and is split equally within 40 units.

There is no Capital, territory, tower defence or raid. See "Differences".

### 2. Where gold comes from

A new player starts with **100 G**. Owner of prices and flow: [010-economy](010-economy/spec.md).

| Source | Gold |
|--------|------|
| Killing an enemy | `(2 + mob_level / 2) × m`; m = 1 normal, 3 elite, 6 Big Slime. Shared in a party. |
| Lair boss / world boss | Same formula, m = 6 / 8, for each player with at least 2% of the damage |
| Chest of an ancient place | `15 + 4 × place level`; double in a lair |
| Daily task | `(2 + level / 2) × 12` |
| Story chapter | `(2 + top level of the region / 2) × 40` |
| Harvesting a tilled plot | 15 G per plot, plus the crop |
| Selling a recipe scroll to another player | Price set by the seller, minus 5% (rounded up) |
| Offline gains | See section 5 |

Divisions are whole-number. There is no shop that buys items: materials, crops, fish and gear cannot be sold for gold. Only recipe scrolls can be traded between players.

### 3. Where gold goes

| Sink | Gold |
|------|------|
| Gear upgrade attempt, +N to +N+1 | `25 × (N + 1)²`: 25 G for +1, 5,625 G for +15. Paid on failure too, with one Arcane item. The level never drops. |
| Shrine travel | `5 + 4 per km`, capped at `30 + 6 × player level` |
| Map teleport to a chosen tile | `floor(100 × √level)`: 100 G at level 1, 316 at 10, 707 at 50, 774 at 60. Needs 60 s since the last action. Not usable in the game: the technical panel has a button, but nothing in the client sets the destination ([008](008-teleport/spec.md)). |
| Horse | 100 G once. The buy button is only in the technical panel. |
| Vehicle upkeep | 120 G per owned vehicle per day, mounted or not |
| Scroll market fee | 5% of the sale leaves the game |

- Upkeep is charged by the hourly job, once per UTC day, so the first charge comes within about an hour of buying. If the player cannot pay, the vehicle loses 10 durability; durability has no effect on anything yet.
- Crafting, cooking, building and planting cost items, not gold.
- Dying costs no gold. It drops half of each item stack on the ground (locked to the owner for 2 min, gone after 10 min).

### 4. XP and pacing

Owner: [017-level-progression](017-level-progression/spec.md).

- XP from level L to L+1: `100 × L²`. Level cap: **60**.
- Kill XP: `(12 + 6 × mob_level) × level-gap factor × m`. The factor goes from 0.05 (mob 8+ levels below) to 1.5 (5+ above). A level 60 player gets no kill XP.
- Being rested adds +10% XP by a campfire, or +10/12/15/20% by house tier. It applies to all XP.

| Level | Total XP | Same-level normal kills, if kills were the only source |
|-------|----------|--------------------------------------------------------|
| 5 | 3,000 | about 100 |
| 10 | 28,500 | about 550 |
| 20 | 247,000 | about 2,700 |
| 30 | 855,500 | about 6,500 |
| 50 | 4,042,500 | about 19,000 |
| 60 | 7,021,000 | about 27,700 |

The kill column is arithmetic from the formulas, not a measurement of real play.

Other XP:

| Action | XP |
|--------|----|
| Till / plant / water / harvest a plot | 2 / 5 / 1 / 10 |
| Craft one item | 3 |
| Forage / chop a scenery tree | 1 / 2 |
| Gather, mine, cut a tree object | 1 to 5 |
| Catch a fish | 3 to 30, by species |
| Discover an ancient place | `30 + 10 × place level` |
| Daily task | XP of 12 same-level kills (0 at level 60) |
| Story chapter | 25% of `100 × (top level of the region)²` |

There are no diminishing returns by player level, apart from the level-gap factor.

### 5. Offline gains

Owner: [001-idle-gains](001-idle-gains/spec.md).

- Every 5 min the server looks at each offline player. One absence pays one row by time away: over 1 min 10 XP / 5 G; 1 h 60 / 30; 6 h 100 / 50; 12 h or more 150 / 75. It never pays more than that, however long the absence.
- The balance waits until the player presses "Claim Idle Gains", which exists only in the technical panel. Login does not pay it.
- Without spending gold the gain is multiplied by 0.9 (from the 8th full day), 0.75 (from the 16th) or 0.5 (from the 31st). Any gold spent through a purchase resets this; vehicle upkeep does not.
- Three logins in a row, each within 5 min of the previous one, block offline gains for 90 days.

### 6. Corruption, stars, village works and Depths

Pollution left the game on 2026-12-23. In its place: the corruption ([039](039-corruption/spec.md)) raises gold and XP by up to 50% in taken areas; XP past level 60 becomes stars ([040](040-constellation/spec.md)); village works are the shared gold sink ([041](041-village-works/spec.md)); the Depths give gold and upgrade stones per floor ([042](042-depths/spec.md)).

### 7. Controls on inflation

Every gold change made through `spend_gold` / `add_gold` is written to the `transaction` table (vehicle upkeep is not). Nothing measures total gold, inflation or inequality, and no price adjusts itself.

---

## Where it lives

| Topic | Code | Owner spec |
|-------|------|------------|
| Gold and XP entry points | `crates/idlecore-server/src/economy.rs` (`spend_gold`, `add_gold`, `add_xp`) | 010, 017 |
| Kill rewards, zone levels, cap | `crates/idlecore-core/src/zones.rs`; `crates/idlecore-server/src/loot.rs` (`on_roamer_kill`, `boss_rewards`) | 025, 017 |
| Level curve | `crates/idlecore-core/src/progression.rs` | 017 |
| Ancient places | `crates/idlecore-core/src/landmarks.rs`, `crates/idlecore-server/src/sites.rs` | none |
| Quests, dailies, collections | `crates/idlecore-core/src/quests.rs`, `collection.rs`; `crates/idlecore-server/src/quests.rs` | none |
| Gear upgrade | `crates/idlecore-core/src/upgrade.rs`, `crates/idlecore-server/src/upgrade.rs` | none |
| Shrines / map teleport | `shrines.rs` (core and server) / `crates/idlecore-server/src/teleport.rs` | 008 |
| Vehicles | `crates/idlecore-server/src/vehicles.rs` (`charge_daily_maintenance`) | 006 |
| Scroll market | `scroll_market.rs` (core and server), `crates/idlecore-client/src/market_ui.rs` | 011 |
| Farming | `crates/idlecore-server/src/interactions.rs`, `crates/idlecore-core/src/farming.rs` | 004 |
| Offline gains | `crates/idlecore-server/src/idle.rs`, `crates/idlecore-core/src/idle_config.rs` | 001 |
| Professions, mastery, party, housing | `professions.rs`, `mastery.rs`, `party.rs`, `housing.rs` (core and server) | none |
| Scheduled jobs | `crates/idlecore-server/src/scheduler.rs`, `lib.rs` (`init`) | 015 |
| Technical panel | `crates/idlecore-client/src/net/hud.rs` (`HudAction`) | 029 |

`crates/idlecore-core/src/economy.rs` holds an older economy model (`PlayerEconomy`, `calculate_idle_gains`, `apply_vehicle_maintenance`). The server does not use it for the rules above.

---

## Differences from the original spec

| Original | Today |
|----------|-------|
| Upkeep of 5 G/h for five vehicles | Same rate (120 G/day), but the client only sells the horse. Scooter, motorcycle, boat and airplane exist on the server only. |
| Bicycle 500 G | Became the horse, 100 G |
| Idle decay of 10/25/50% per day | A fixed reduction by range, not accumulating per day |
| Offline gains limited to 75 G per 24 h | Not limited per day; see section 5 |
| Teleport cost by level | Kept on the server, but the client cannot choose a destination, so it cannot be used. Shrines are the way to travel. |
| Listing renewal of 10 G per 7 days, 24 h grace | Server reducers exist for template listings, with no screen. The scroll market has no renewal: a listing returns to the seller after 48 h. |
| Planting costs of 10 to 100 G and growth of 1 to 12 h | Replaced by plots: a seed item, no gold, 15 to 60 min after watering. The old `plant` reducer remains, unused by the game client. |
| Clear terrain (5 XP, -15 G) | Never built as an action; constants only |
| Publish template (-50 G) | Server only, no screen |
| Level milestones (level 10 = 5,500 XP, level 50 = 151,250) | Did not match the formula; corrected in section 4 |
| Level 100+ and diminishing returns above 50 | Dropped: cap of 60 |
| Cosmetics as a sink (50 to 500 G) | Server catalogue only, no buy screen |
| Voice chat and visiting busy hexes as the main loop | Server reducers only; the client never calls them. The main loop is combat and exploration. |
| Inflation under 5% a year, quarterly audit, automatic price changes | Never built. `weekly_audit` exists and is never called. |
| Simulation in `scripts/sim_economy.py`, Gini under 0.6 | Never built; the file does not exist |
| 7-day notice and player vote on prices | Never built |
| Spring Cleanup and Summer Sale events | Never built |
| Reputation in the community | Never built |
| Capital, territory and raids (added later by specs 023 to 026) | Removed, with compensation. `retire.rs` and the old tables remain only for that. |

---

## Acceptance criteria

Confirmed by reading the code; the tests named were not run in this review.

- [x] Kill gold and XP follow the formulas above (`zones.rs`)
- [x] Farming enemies far below the player's level gives little XP (`zones.rs`, `farming_far_below_your_level_is_pointless`)
- [x] Levels follow `100 × L²` (`progression.rs`, `test_calculate_level`) and stop at 60 (`add_xp`)
- [x] Gear upgrade costs gold on every attempt (`upgrade.rs`, `gold_cost_scales`)
- [x] The scroll market removes 5% of each sale (`scroll_market.rs`, `fee_is_a_small_gold_sink`)
- [x] Shrine travel is capped by level (`shrines.rs`, `short_trips_are_cheap_and_long_ones_are_capped`)
- [x] Vehicle upkeep is charged once per UTC day (`charge_daily_maintenance`)
- [ ] Offline gains stay within 150 XP / 75 G per absence
- [ ] Gold growth stays under 5% a year (nothing measures it)
- [ ] Gini coefficient under 0.6 at year 1 (nothing measures it)
- [ ] Level 10 in under 3 months for an active player (likely from the numbers above, not measured)
- [ ] Average session over 15 minutes (nothing measures it)
- [ ] Seasonal events

---

## Dúvidas

**D1. Quanto o jogador deve ganhar ficando fora do jogo?**
Mesma decisão do spec 001: responda em [001, D1](001-idle-gains/spec.md).

**D2. O que deve ser o grande gasto de ouro do jogo?**
Mesma decisão do spec 010: responda em [010, D3](010-economy/spec.md).

**D3. Quanto tempo um jogador ativo deve levar até o nível 60?**
Mesma decisão do spec 017: responda em [017, D6](017-level-progression/spec.md).

**D4. A poluição e os pontos ecológicos continuam no jogo?**
**Resposta:** não. A Corrupção entrou no lugar ([039](039-corruption/spec.md)). _(2026-12-23)_

**D5. O cavalo deve continuar custando 120 de ouro por dia?**
Mesma decisão do spec 006: responda em [006, D3](006-vehicles/spec.md).

**D6. Queremos acompanhar a economia e fazer eventos de temporada?**
Hoje nada mede quanto ouro existe no jogo, e os eventos do plano original (primavera e verão) nunca foram feitos.
- (a) Recomendado: primeiro um relatório semanal simples do ouro que entra e sai; eventos depois.
- (b) Fazer logo um evento, como uma semana de XP em dobro.
- (c) Deixar os dois fora por enquanto.

**Resposta:** _(aguardando)_
