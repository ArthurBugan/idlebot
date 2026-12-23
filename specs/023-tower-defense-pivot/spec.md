# Spec 023: Tower Defense Pivot — Land Claim, Capital City, Raids

> **Objective (original):** a tower-defense layer where players claim land around a Capital City, build towers, and hold off server-driven raids.

**Status:** Removed
**Reviewed against code:** 2026-12-22

## Current behaviour

No player can found a capital, claim land, build a tower, wall or trap of the old set, or be raided. The reducers, the balance config, the raid simulation and the client build mode and capital HUD no longer exist. New players receive no Capital Core.

What took its place:

| Old idea | Today |
|---|---|
| Towers fight, players do not | Players fight directly: [037](../037-combat-rebuild/spec.md) |
| Raid mobs marching on a capital | Wild enemies and bosses out in the world: [025](../025-enemy-overhaul/spec.md) |
| Capital and claimed land | Block-by-block housing. No land is claimed. A block cannot be placed within `NEIGHBOR_GAP` = 4 slots of a block owned by someone outside the builder's party, and only the owner and their party may change a block. Limit: `MAX_BLOCKS` = 1500 per player |
| Defensive walls with HP | House blocks have no HP. Enemies cannot break them; walls stop them, and an enemy that stays blocked for `SIEGE_MS` = 8 s gives up and goes home |
| Metal Part and Bone as defense materials | Both remain as ordinary materials: [022](../022-crafting/spec.md) |

### One-time compensation

The code that retires the system is still in the server. It runs when a leftover `scheduled_raid_tick` row fires, then deletes that row so it does not repeat. `init` never creates this row, so a fresh database never runs it. The code does not show whether it has already run on the live database.

| What the player had | What they receive |
|---|---|
| Capital that was not destroyed | 300 gold + 100 per level above 1 |
| Each claimed hex (the free starter land is excluded) | 5 Wood + 3 Stone |
| Each old tower, wall or trap | Its full material price, plus all XP invested in its levels |
| Each Capital Core, or scroll for the core or an old building, in the bag, in a chest or listed for sale | 40 gold |

Old items lying on the ground are deleted without payment. Raid mobs and wave records are deleted. Storage chests are not refunded as buildings: they become house blocks, or, where a chest may not stand, their contents and price return to the owner.

### What is left in the database

- **Unused after the compensation:** `capital`, `territory`, `raid_wave`, `scheduled_raid_tick`.
- **Still in use, with an old name or old columns:** `defense_structure` now holds only storage chests; `mob` and `combat_event` keep `capital_id` and `wave_id`, always written as 0 for wild mobs and `capital_id` 0 for events. The mob AI finds wild mobs through `capital_id = 0`.

The full table list belongs to [019](../019-database-schema/spec.md).

## Where it lives

- `crates/idlecore-core/src/retired.rs`: compensation prices (`building_cost`, `capital_gold`, `item_gold`, `invested_xp`, `CLAIM_COST`).
- `crates/idlecore-server/src/retire.rs`: `run`, `Package`.
- `crates/idlecore-server/src/scheduler.rs`: `raid_tick_body`, which only calls `retire::run`.
- `crates/idlecore-server/src/types/capital_tables.rs`: old tables, plus the live `Mob`, `CombatEvent`, `ChestItem` and `DefenseStructure`.
- `crates/idlecore-server/src/housing.rs`: `adopt_chest`, `place`, `remove`. Rules and pieces: `crates/idlecore-core/src/housing.rs`.
- `crates/idlecore-core/src/mob_ai.rs`: `SIEGE_MS`.
- `crates/idlecore-client/src/net/td/`: keeps the old folder name but now holds the mob view, combat effects and combat HUD.

## Differences from the original spec

| Original requirement | Today |
|---|---|
| Capital Core for new players, `place_capital`, capital HP and levels | Removed |
| `claim_land`, territory tint and borders | Removed; no land ownership |
| `build_defense`, `remove_defense`, Bone Barricade, Arrow Tower, Ballista | Removed |
| `repair_structure` (planned for a second phase) | Never built |
| Raid waves, pressure formula, grace windows, raids on offline players | Removed; nothing attacks a player's base |
| Capital destruction cascade | Removed |
| Scavenger, Bone Walker, Rust Husk | Replaced by the species in 025 |
| Players do not fight directly | Reversed |
| Capital HUD, raid banner, build mode, minimap markers | Removed from the Bevy client |
| Listed as non-goals: raids between players, shared capitals | Never built |

## Acceptance criteria

- [x] No reducer founds a capital, claims land, builds a defense or starts a raid.
- [x] A fresh database never schedules the raid job (`init` in `crates/idlecore-server/src/lib.rs`).
- [x] Old buildings pay back price and invested XP (`buildings_give_back_price_and_xp`, `every_old_building_gives_its_full_price_back`, `invested_xp_adds_the_finished_levels_and_the_rest`).
- [x] Claimed land is paid back, starter land is not (`starter_land_was_free_and_claimed_land_is_paid_back`).
- [x] Capitals and leftover items become gold (`capital_and_leftover_items_become_gold`, `stronger_capitals_pay_more`, `only_items_that_left_the_game_turn_into_gold`).
- [x] Old chests stay only where a chest may stand (`old_chests_stay_only_where_a_chest_may_stand`).
- [ ] Compensation confirmed on the live database (cannot be checked from the code).
- [ ] Old tables removed.

The tests named above exist; they were not run in this review.

## Dúvidas

**D1. A casa do jogador deve poder ser atacada por inimigos?**
Hoje não: os blocos não têm vida, e o inimigo barrado por uma parede desiste depois de 8 segundos.
- a) Manter a casa sempre segura (recomendado: combina com um jogo de exploração de longo prazo, e ninguém perde a construção enquanto está fora).
- b) Criar um evento de invasão opcional, que só começa quando o dono está online e aceita.
- c) Permitir que inimigos quebrem blocos a qualquer momento.

**Resposta:** _(aguardando)_

**D2. O jogador deve poder reservar um terreno antes de construir?**
Hoje não existe posse de terra. O que protege a casa é a distância mínima de 4 espaços entre blocos de jogadores que não são do mesmo grupo. Um vizinho pode, portanto, cercar uma casa e impedir que ela cresça.
- a) Deixar como está por enquanto (recomendado: é simples, e dá para rever se houver reclamações).
- b) Reservar automaticamente uma área maior em volta da cama do jogador.
- c) Trazer de volta a compra de terreno, pedaço por pedaço.

**Resposta:** _(aguardando)_

**D3. Podemos apagar o que sobrou do sistema antigo?**
Restam tabelas e colunas sem uso, o código da compensação e uma função e uma imagem do antigo caminho de ataque. No servidor oficial, a atualização de dezembro de 2026 já rodou e foi conferida: não havia capitais, torres nem baús antigos, então não havia nada a pagar.
- a) (recomendado) Apagar já o código, a função e a imagem; retirar as tabelas e colunas do banco em uma migração planejada, com cópia de segurança antes.
- b) Manter tudo como está, sem prazo.

**Resposta:** _(aguardando)_

**D4. Você quer algum evento de defesa em grupo no futuro?**
Hoje não há nada parecido com as ondas de inimigos do plano antigo.
- a) Não, encerrar essa ideia (recomendado: o foco atual é exploração).
- b) Sim, defender uma vila contra ondas de inimigos, em um spec novo.

**Resposta:** _(aguardando)_
