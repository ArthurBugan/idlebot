# Spec 024: Capital Progression — Levels, Buildable XP, Grown Territory

> **Objective:** (original) make the Capital a base that levels up, with territory that grows and defense structures improved by spending the player's XP.

**Status:** Removed
**Reviewed against code:** 2026-12-22

The capital, territory, defense structures, raids and XP investment no longer exist in the game. The only part of this spec still in use is the **storage chest**, now a piece of furniture in the block-by-block housing system.

## Current behaviour

### What replaced it
- **A base to improve:** housing. Players place floors, walls, roofs and furniture one block at a time, with no land claim. A closed room with a door, a full roof and a bed counts as a home; its comfort sets one of four tiers (Abrigo, Casa simples, Casa aconchegante, Casa completa), which set the rest time and the XP bonus. Houses and pieces have no level.
- **Something to spend on for power:** gear upgrade, weapon mastery and professions. XP is never spent; it only raises the level (spec 017).
- **Enemies:** they roam the world and live in explorable sites (spec 025). Nothing attacks buildings.

### Storage chest (still working)
- Built from the build window (default key `B`) for 8 Wood + 2 Metal Part. It follows the housing placement rules and needs neither a territory nor a house around it.
- Holds up to 64 different items, with no practical limit on the quantity of each. Equipment pieces cannot be stored.
- Only the owner can open it. The chest area appears in the inventory when the player is on the same tile as one of their own chests; if there are several, the nearest is used.
- Buttons: store the active hotbar item, store items the chest already has, store all materials. The last two skip locked items. Clicking a stored row takes the whole stack.
- Crafting and building use materials from the player's own chests within 30 world units when the bag does not have enough.
- Chests cannot be damaged. When one is removed or replaced, its contents return to the owner's bag. Removing it also returns its full material cost to the owner. Party members can remove or replace each other's blocks, including chests, but cannot open them.

### Compensation for players who had a capital
The code pays this once, on a database that still has the old raid timer row; the run then deletes that row. A new database never runs it. The code cannot tell us whether the live database has already done it.

| What the player had | What they receive |
|---|---|
| Standing capital | 300 gold + 100 per level above 1 |
| Destroyed capital | nothing for the capital itself |
| Each claimed tile | 5 Wood + 3 Stone (starter land was free, so it is not paid) |
| Each tower, wall or trap | full material price + the XP invested in it |
| Capital Core, or a scroll for the capital or a defense, in the bag, a chest or for sale | 40 gold each (copies lying on the ground are deleted without payment) |
| Storage chest | kept as a housing block; where a chest is not allowed, contents and price go to the bag |

Returned XP can raise the player's level (maximum 60) and never lowers it.

### What is left over
- Tables `capital`, `territory` and `raid_wave`: nothing writes to them; only the compensation reads and empties them.
- Table `scheduled_raid_tick`: no new rows are created. Its `raid_tick` job now only runs the compensation.
- Table `defense_structure`: in use, but only for storage chests. Columns `level`, `total_xp` and `capital_id` have no effect.
- `mob.capital_id`: always 0 for current enemies.

## Where it lives

- `crates/idlecore-core/src/retired.rs`: compensation values (`capital_gold`, `building_cost`, `invested_xp`, `item_gold`).
- `crates/idlecore-server/src/retire.rs`: `run`, called by `raid_tick_body` in `crates/idlecore-server/src/scheduler.rs`.
- `crates/idlecore-server/src/types/capital_tables.rs`: the old tables, plus `ChestItem`, `Mob` and `CombatEvent`, which are in use.
- `crates/idlecore-server/src/buildings.rs`: `chest_deposit`, `chest_withdraw`, `refund_chest`.
- `crates/idlecore-server/src/storage.rs`: `stash`, `pay`, `near_chests`; reducers in `crates/idlecore-server/src/reducers/storage.rs`.
- `crates/idlecore-core/src/housing.rs`, `crates/idlecore-server/src/housing.rs`: pieces, placement, `adopt_chest`, `take_chest`.
- `crates/idlecore-core/src/bag.rs`, `crates/idlecore-core/src/gather.rs`: `CHEST_KINDS`, `stash_plan`, `CHEST_REACH`.
- `crates/idlecore-client/src/inventory/chest.rs`, `crates/idlecore-client/src/inventory/near_chests.rs`: chest area and nearby materials.

## Differences from the original spec

| Original requirement | Today |
|---|---|
| Capital levels from raid XP, +25 HP per level, larger waves | Removed |
| Claim radius growing with level (83 to 91), spacing between capitals | Removed; there is no land ownership |
| Build only inside your own territory | Removed; housing has its own placement rules |
| Structure levels 1 to 5, +30% HP and +25% damage per level | Removed |
| Spend your own XP on a structure (`transfer_building_xp`, key U) | Removed; nothing consumes XP |
| Destroyed structure returns at half level | Removed; buildings cannot be destroyed by enemies |
| Level-up toast and level mark for the capital on the minimap | Removed with the capital |
| Storage chest, 8 Wood + 2 Metal Part, 64 slots | Kept, as housing furniture; the limit is 64 different items |
| Chest contents returned if a raid destroys it | Changed; returned when the chest is removed or replaced |
| Building menu for defenses | Replaced by the housing build window |
| Item name and count when hovering inventory slots | Kept; owned by spec 029 |

## Acceptance criteria

- [x] No reducer places a capital, claims land, builds a defense or invests XP in a building.
- [x] No new raid timer is created when the database starts.
- [x] Old buildings return their full price and invested XP (`buildings_give_back_price_and_xp`, `every_old_building_gives_its_full_price_back`, `invested_xp_adds_the_finished_levels_and_the_rest`).
- [x] Claimed land is paid back and free starter land is not (`starter_land_was_free_and_claimed_land_is_paid_back`).
- [x] Capitals and leftover items become gold (`capital_and_leftover_items_become_gold`, `stronger_capitals_pay_more`, `only_items_that_left_the_game_turn_into_gold`).
- [x] Old chests stay only where a chest may stand (`old_chests_stay_only_where_a_chest_may_stand`).
- [x] Only the owner uses a chest (`only_my_own_storage_chests_count`).
- [x] Contents return to the owner when the chest is removed (`take_chest`; no dedicated test).
- [ ] XP invested in a storage chest is returned (the compensation skips chests).
- [ ] Unused capital tables removed.

## Dúvidas

**D1. A casa deve ter alguma evolução por nível, no lugar da capital?**
Hoje a casa melhora só pelo que você constrói: mais conforto dá mais tempo de descanso e mais bônus de XP. Nada gasta XP.
- a) Manter assim, sem níveis (recomendado: a progressão longa já está no equipamento, na maestria e nas profissões).
- b) Criar níveis para a casa, pagos com ouro e materiais.
- c) Voltar a permitir gastar XP, agora na casa.

**Resposta:** _(aguardando)_

**D2. Quem está no seu grupo deve poder usar o seu baú?**
Hoje só o dono abre o baú. Mesmo assim, alguém do grupo pode remover o baú ou colocar outro móvel no lugar dele; o conteúdo volta para a mochila do dono.
- a) O grupo não abre nem remove baús dos outros (recomendado: evita surpresas).
- b) O dono escolhe, em cada baú, se o grupo pode abrir.
- c) Deixar como está.

**Resposta:** _(aguardando)_

**D3. Criamos um spec próprio para construção de casas e baús?**
Mesma decisão do spec 026: responda em [026, D1](../026-td-structure-ui/spec.md).

**D4. Podemos apagar de vez o que sobrou da capital?**
Mesma decisão do spec 023: responda em [023, D3](../023-tower-defense-pivot/spec.md).
