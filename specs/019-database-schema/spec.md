# Spec 019: Database Schema Design

> **Objective:** Describe every table of the game server: what it stores, its key, how clients receive it and how long rows live.

**Status:** Implemented (with a schema that grew well beyond the 9 tables first planned)
**Reviewed against code:** 2026-12-25 (table list, subscriptions and lifetimes)

This spec owns the list of tables. Rules and numbers of each feature belong to its own spec: scheduled jobs 015, reducers 021, gold 010, accounts 014, planting 004, crafting 022, enemies 025.

## Current behaviour

The server is one SpacetimeDB module (`spacetimedb` 2.19) with **123 tables**: 82 declared `public` (a client can subscribe to them) and 41 private, among them `thirsty_hex`, `mob_brain`, `boss_clock`, `deco_hex`, `deco_regrow`, `presence`, `steam_account`, `steam_session`, the six of chat and friends, the eight scheduled tables, the history tables and `live_bridge`.

### General rules
- **A player is identified by `address`**, a lowercase string, and other tables refer to the player by that same string (`player` or `owner` column). There is no UUID.
- **Keys.** Either an auto-increment number, or the player address, or a computed key. Tables with several rows per player mostly use a text key `address|thing`, for example `ana|Wood` in `player_item`. A map square uses `hex_id`, computed from its two coordinates.
- **Types.** Kinds, terrain, status and categories are stored as text, not as database enums; the accepted words come from `idlecore-core`. Times are integers since the Unix epoch, in seconds, or in milliseconds when the name ends in `_ms`.
- **No foreign keys.** SpacetimeDB does not enforce links between tables; reducers check ownership and existence themselves.
- **Atomic changes.** Every reducer, scheduled ones included, runs as one transaction.
- **Adding columns.** `player`, `mob`, `world_object`, `defense_structure` and a few others use `#[default(...)]` for columns added later; newer features were added as separate tables instead of widening `player`.
- **Names.** The word "hex" in names is historical; the map is made of squares (spec 002).

### Player tables (17)
| Table | Key | Stores |
|---|---|---|
| `player` | `address` | Profile, level, XP, gold and purification points (`eco_points`), an unused `usdt` column, position, health, timers, totals of equipped gear, counters. Indexed by `identity` and `status` |
| `player_item` | `address\|item` | Stackable bag items and their count; the row is deleted at 0 |
| `item_lock` | `address\|item` | Items the player locked (gear is locked as `gear:<id>`) |
| `item_known` | `address\|item` | Items the player has already held |
| `recipe_known` | `address\|recipe` | Recipes learned |
| `gear` | `gear_id` | Each weapon, armour or tool: stats, rarity, item level, equipped or not |
| `gear_upgrade` | `gear_id` | Upgrade level and progress of one gear piece |
| `profession_xp` | `address\|profession` | XP per profession |
| `weapon_mastery` | text key per player and weapon type | XP per weapon type |
| `player_stamina` | `player` | Stamina, exhaustion, vigor XP |
| `skill_loadout` | `player` | Skills on Q, E and R and when each is ready |
| `player_vehicle` | `vehicle_id` | Vehicles owned, durability, equipped |
| `player_cosmetic` | `cosmetic_id` | Cosmetics owned, equipped |
| `dig_log` | text key | Spots each player already dug, until they renew |
| `player_meal` | `player` | The meal a player ate and until when its effect lasts |
| `explored` (private) | `player\|block` | Map blocks each player has seen, as a bit mask; read through the view `my_explored` ([009](../009-minimap/spec.md)) |
| `presence` (private) | `player` | Live connection of each player and when a hero left in combat goes away |

### World and housing tables (21)
| Table | Key | Stores |
|---|---|---|
| `hex_tile` | `hex_id` | Terrain, elevation, eco rating, pollution, the old single plant (JSON) and the farm plots (JSON) |
| `world_object` | `object_id` | Trees, rocks, logs, grass, placed benches and stations |
| `object_removed` | text key | Objects taken and when they may return |
| `ground_deco` | `deco_id` | Decoration that can be gathered |
| `deco_hex` (private) | `hex_id` | Marks squares whose decoration was already created |
| `deco_regrow` (private) | `id` | Gathered plants and when they return |
| `scenery_stump` | computed from slot | Scenery trees being cut or regrowing |
| `ground_item` | `drop_id` | Loot on the ground, who has priority, when it expires |
| `thirsty_hex` (private) | `hex_id` | Squares with dry farm plots, waiting for rain |
| `fishing_cast` | `address` | Current fishing cast |
| `maker` | `key` | Machines in a player's house or farm ([044](../044-living-world/spec.md)) |
| `farm_animal` | `animal_id` | Animals a player keeps ([044](../044-living-world/spec.md)) |
| `pet` | `owner` | Pet of each player |
| `house_block` | computed from slot and layer | Every placed building block and its owner |
| `player_home` | `player` | Bed used as home, its tier, rest bonus |
| `land_plot` | `hex_id` | Land a player bought, what was paid and since when ([043](../043-housing/spec.md)) |
| `defense_structure` | `structure_id` | **Only house chests today**; the name is left from the removed Capital system |
| `chest_item` | `chest\|item` | Items inside chests |
| `site_state` | computed from site | Exploration places cleared, until the guards return |
| `site_boss` | `mob_id` | Boss guarding a place |
| `site_visit` | `site\|address` | Places and waterfalls a player found, cleared or looted |

### Enemies and combat (10)
`mob` (enemies alive), `mob_brain` (private AI memory), `resting_ground` (private, where enemies were killed in the last 3 minutes), `mob_hazard` (danger areas), `mob_blast` (delayed explosions), `combat_event` (short-lived events used for sound, effects and damage numbers), `world_boss`, `boss_hit` (damage per player on a boss), `boss_clock` (private, next world boss), `respawn_point` (where a player comes back).

### Quests, party, market and others (14)
- Quests: `quest_line`, `quest_daily`, `collection_tally`, `collection_perk`.
- Party: `party_member`, `party_invitation`.
- Trade: `scroll_listing` (recipe scrolls for gold, in use); `market_listing` (unused since the template market was removed).
- Idle: `idle_gain` (pending XP and gold).
- Voice: `voice_channel` (the game client never joins one, spec 018).
- Test players: `bot`.
- History: `transaction`, `eco_transaction`, `scheduled_log`.

### Corruption, stars, villages, Depths and Steam (14)
`corruption`, `corruption_spot`, `purifier`, `blessing` ([039](../039-corruption/spec.md)); `star_chart` ([040](../040-constellation/spec.md)); `village_work`, `work_donor` ([041](../041-village-works/spec.md)); `depth_run`, `depth_diver`, `depth_best`, `depth_record` ([042](../042-depths/spec.md)); `auth_key`, and the private `steam_account` and `steam_session` ([038](../038-steam-login/spec.md)).

### Chat and friends (6, all private)
`hero_name` (display names in use and when each was changed), `viewer` (which player each connection is, so views can answer), `chat_line` (one row per reader), `chat_pace`, `friend_tie`, `muted`. Clients read them only through the views `my_chat`, `my_friends`, `my_muted` and `my_name` ([018](../018-multiplayer/spec.md), [014](../014-player-identity/spec.md)).

### Travel and map upkeep (5)
`village_log` (villages each player has opened and the boat trip under way), `travel_glow` (short-lived light where someone arrived), `land_setup` (private, marks that land was granted under old houses), `tidy_mark` (private, where the clean-up of unchanged map squares stopped, [015](../015-scheduler-security/spec.md)), `test_mode` (private, marks a test database).

### Live (14)
`live_bridge` (private, who may run a live), `live_show`, `live_stage`, `live_viewer`, `live_feed`, `live_aura`, `live_event`, `live_camera`, `live_score`, `live_speech`, `live_duel`, `live_rally`, `live_goal`, and `bot_mind` (purpose and state of each AI character). Rules: [050](../050-tiktok-live/spec.md). The live runs on its own server, but the tables exist in every database.

### Talents, story, letters and events (8)
`talent_pick`, `hero_fire` ([045](../045-talents-and-unique-gear/spec.md)); `tale_line` ([046](../046-story/spec.md)); `region_event`, `event_deed`, `event_clock` ([047](../047-region-events/spec.md)); `letter`, `gear_listing` ([048](../048-letters-and-gear-trade/spec.md)).

### Scheduled tables (8)
`scheduled_idle_gains`, `scheduled_plant_growth`, `scheduled_voice_cleanup`, `scheduled_market_cleanup`, `scheduled_eco_maintenance`, `scheduled_combat_cleanup`, `scheduled_mob_tick`, `scheduled_combat_tick`. Intervals are in spec 015. Missing rows are created by the server itself.

### Server records (6, private except the last)
`gain_log` ([010](../010-economy/spec.md)), `job_run` and `keeper` ([015](../015-scheduler-security/spec.md)), `farewell` (accounts being deleted), `news_pace` (how often news went out, [021](../021-server-protocol/spec.md)), and the public `server_info` (protocol version).

### Left over from the removed Capital system
- The tables `capital`, `territory`, `raid_wave` and `scheduled_raid_tick`, their code and three indexes were removed. Publishing works without deleting data only while those four tables are empty; otherwise SpacetimeDB refuses the update and keeps everything as it was.
- SpacetimeDB cannot drop a column without a manual migration, even in an empty table. So `capital_id` (in `mob`, `combat_event` and `defense_structure`), `wave_id` (in `mob` and `combat_event`), and `step_accum_secs`, `path_idx` and `next_strike_at` in `mob`, stay unused. The index `mob_by_capital` and the name `defense_structure` (house chests) also stay.

### Deleting an account
- Options has "Apagar conta". The player types the character's name; the server compares it with the caller's own account, so nobody can delete someone else's. It is refused during a fight.
- The account closes at once: its sessions end, it goes offline and cannot enter. Then, once a second, `account::tick` takes the house down, frees the land, deletes up to 300 rows, and clears the name from planted squares, 2,000 at a time. The last step frees the name and deletes the player.
- Everything that belongs to the player goes: character, items, gear, chests, letters, chat, friendships, listings, records and the Steam link. The test `no_table_with_an_owner_is_forgotten` fails when a new table with an owner column is not handled.

### Abandoned homes
Every hour, up to three players who have not entered for 183 days have the house taken down. The material goes back to the bag, land is paid at its resale price, and a letter explains it. The character stays.

### Indexes
Besides primary keys there are 45 B-tree indexes: 2 on `player` columns and 43 declared on tables, mostly "by player/owner" and "by hex". `house_block` is the only table indexed by the pair (`hex_q`, `hex_r`).

### What each client receives
Each client chooses its subscriptions. The only server-side filter is in the `my_...` views (`my_chat`, `my_friends`, `my_muted`, `my_name`, `my_explored`, and `my_jobs` for administrators), which return just the caller's rows.

**Bevy client**, 74 tables and views (86 in live mode):
- **Near the player:** `player`, `mob`, `world_object`, `ground_deco`, `defense_structure`, `house_block`, `site_boss` and `hex_tile` within `REGION_RADIUS` = 14 squares in each direction; stumps, casts, ground items, hazards and blasts over a matching area. The area is requested again after moving more than `RESUBSCRIBE_AFTER` = 5 squares from its centre.
- **Own rows only:** bag, locks, known items and recipes, vehicles, cosmetics, visits, quests, collections, home, idle gains, respawn point, mastery, professions, stamina, skills. For gear and upgrades it also receives equipped gear, and gear upgrades, of nearby players.
- **Party members** at any distance.
- **Whole table:** `combat_event`, `chest_item`, `voice_channel`, `party_member`, `party_invitation`, `world_boss`, `boss_hit`, `site_state`, `scroll_listing`, `gear_listing`, `region_event`, `event_deed`, `corruption`, `village_work`, `work_donor`, `depth_run`, `depth_diver`, `depth_record`, `server_info`.
- **Live mode only:** the twelve public live tables and the `player` rows of live characters at any distance.

### How long rows live
| Data | Removed when |
|---|---|
| `combat_event` | More than 30 s old |
| `ground_item` | 180 s after dropping; 600 s for items dropped on death |
| `party_invitation`, `scroll_listing`, `gear_listing`, `site_state` | Expired; an unsold scroll or piece of gear goes back to the seller with a letter |
| `market_listing` | Never: nothing writes or cleans it since the template market was removed |
| `voice_channel` | Empty for 300 s |
| `chat_line` | 10 minutes old |
| `viewer` | The player has left the game |
| `object_removed` | Return time passed and someone comes near again |
| `scenery_stump` | The tree has regrown (checked every 10 s); a tree only partly cut keeps its row until someone fells it |
| `gain_log` and old `transaction` rows; `scheduled_log` | 30 days; 7 days |
| `hex_tile`, `world_object`, `ground_deco`, `deco_hex` | Created when a player first comes near (tiles radius 3, decoration radius 6). Squares more than 24 away from every online player whose rows still match the generated world are deleted bit by bit, 120 squares every 10 s (`tidy.rs`); changed squares stay |
| `player` and everything a player owns | Only when the player deletes the account. A home unused for 183 days is taken down |

`transaction` is no longer written: `gain_log` replaced it. No game screen reads the history tables.

## Where it lives
- Tables: `crates/idlecore-server/src/types/` (`player_tables.rs`, `world_tables.rs`, `economy_tables.rs`, `social_tables.rs`, `hunt_tables.rs`, `quest_tables.rs`, `storage_tables.rs`, `capital_tables.rs`; scheduled tables and shared constants in `mod.rs`)
- First-run rows: `init` in `crates/idlecore-server/src/lib.rs`; cleanup jobs in `scheduler.rs`
- History: `ledger.rs`, called from `economy.rs`, `objects/items.rs`, `loot.rs` and `scroll_market.rs`
- Account deletion and abandoned homes: `account.rs`, `reducers/account.rs`, rules in `crates/idlecore-core/src/account.rs`; button in `crates/idlecore-client/src/settings/farewell.rs`
- Map rows on demand: `ensure_tiles_around`, `ensure_deco_around` in `world.rs`
- Subscriptions: `region_queries`, `own_queries`, `party_queries`, `GLOBAL_QUERIES` in `crates/idlecore-client/src/net/region.rs`
- Generated client code: `crates/idlecore-client/src/net/gen/`

## Differences from the original spec
| Original | Today |
|---|---|
| 9 tables | 123 tables |
| Player keyed by UUID with a wallet index | Changed: key is `address`; `identity` is indexed |
| `vehicles`, `cosmetics`, `market_listings`... | Renamed: `player_vehicle`, `player_cosmetic`, `market_listing`, `transaction`, `idle_gain` |
| `scheduled_functions_state` with status and error count | Never built; one schedule table per job plus `scheduled_log`, which has no status or errors |
| Database enums for terrain, plant, vehicle, action | Changed: text |
| `eco_rating_changes` list inside each tile | Changed: `eco_transaction` table |
| `hex_s` and `peer_data` (WebRTC) columns | Dropped |
| Enforced foreign keys | Not available; checked in reducers |
| Server-side filters (5 squares for tiles, 3 for voice) | Changed: the client asks for 14 squares around it; `voice_channel` comes whole |
| Queries under 10 ms, 100+ connections | Not confirmed by this review. A load tool exists (`crates/idlecore-client/src/bin/stress/`) but no test enforces a limit |
| Archiving of transactions (open question) | Changed: deleted after 30 days |

## Acceptance criteria
- [x] Every table is declared in `crates/idlecore-server/src/types/` with a primary key.
- [x] A player is found directly by `address`, `identity` or `status`.
- [x] Nearby data is limited to 14 squares and to the player's own rows (tests `region_queries_bound_space_and_owner`, `players_are_region_bounded_not_global`).
- [x] Every table on the test's list of HUD tables is subscribed (test `every_table_the_hud_reads_is_subscribed`).
- [x] The area is requested again only after moving more than 5 squares (test `resubscribes_only_after_leaving_the_core`).
- [x] Scheduled jobs read and write tables in the same transaction.
- [x] A player deletes only their own account, by typing its name (tried on a local server with three accounts; the others stayed intact)
- [x] A home unused for 183 days is taken down and its material returned (tried on a local server)
- [x] History tables have a retention limit.
- [x] Tables of the removed Capital system are gone from the schema (some columns stay, see above).
- [ ] Query time and 100+ connections are measured against a target.

## Dúvidas

**D1. Por quanto tempo guardar os históricos?**
Hoje o jogo anota para sempre cada ganho e gasto de ouro e XP, e também cada execução das tarefas automáticas (cerca de 13 mil linhas por dia, mesmo sem ninguém jogando). Nenhuma tela usa isso, e o banco só cresce.
- a) (recomendado) Guardar ouro, XP e eco por 90 dias, e as tarefas automáticas por 7 dias, anotando só quando algo aconteceu de fato.
- b) Guardar ouro para sempre e apagar o resto depois de 7 dias.
- c) Deixar como está.

**Resposta:** a), para ouro, XP e tarefas automáticas. _(2026-12-24)_

**D2. O que fazer quando um jogador some ou quer apagar a conta?**
Hoje não existe apagar conta: personagem, itens e casa ficam para sempre, e os blocos de quem parou de jogar continuam ocupando o mapa.
- a) (recomendado) Criar o botão "apagar conta" e, após 6 meses sem entrar, desmontar a casa e devolver os materiais ao dono, mantendo o personagem.
- b) Só criar o botão "apagar conta".
- c) Deixar tudo para sempre.

**Resposta:** a). Botão de apagar conta e, após 6 meses sem entrar, desmontar a casa e devolver os materiais. _(2026-12-24)_

**D3. Podemos apagar as tabelas do antigo sistema de Capital?**
Restam tabelas e colunas sem uso, o código da compensação e uma função e uma imagem do antigo caminho de ataque. O banco de produção foi recriado em 2026-12-23, então não há nada antigo a pagar.
- a) (recomendado) Apagar tudo.
- b) Manter como está.

**Resposta:** a). Apagar tudo. _(2026-12-24)_

**D4. As tabelas que nenhuma tela usa devem ficar restritas ao servidor?**
Hoje 72 das 77 tabelas são públicas, inclusive históricos e controles internos. O cliente Bevy usa pouco mais da metade.
- a) (recomendado) Restringir históricos e controles internos ao servidor.
- b) Manter públicas, para criar no futuro telas como "extrato de ouro".

**Resposta:** a). Históricos e controles internos agora são privados. _(2026-12-24)_

**D5. Como será o backup do banco?**
No repositório não há rotina de cópia de segurança. Como a progressão leva meses, perder o banco seria perder tudo. Se você já faz backup por fora, basta dizer como.
- a) (recomendado) Cópia automática diária, guardando os últimos 14 dias em outra máquina.
- b) Cópia manual antes de cada atualização do servidor.
- c) Sem backup por enquanto.

**Resposta:** Manual, e só quando o dono do projeto pedir. _(2026-12-24)_

**D6. Fazer uma limpeza única do banco?**
Restam colunas e tabelas sem uso: `usdt` e o resto da Capital em `player`, `mob` e `combat_event`, `market_listing`, `transaction` (não é mais escrita), `eco_transaction`, e o nome `defense_structure` para os baús. O SpacetimeDB só tira colunas com uma migração à mão (copiar, recriar o banco e restaurar), que para o jogo por alguns minutos.
- a) (recomendado) Fazer uma vez só, junto com a troca de nomes dos trabalhos automáticos ([015, D7](../015-scheduler-security/spec.md)), com uma cópia feita antes a seu pedido.
- b) Fazer só quando outra mudança obrigar a recriar o banco.
- c) Deixar como está.

**Resposta:**
