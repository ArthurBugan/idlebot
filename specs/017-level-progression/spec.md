# Spec 017: Level Progression System

> **Objective:** the server turns experience points (XP) into a character level, and into separate levels for professions, weapon mastery and vigor.

**Status:** Implemented
**Reviewed against code:** 2026-12-25

XP, levels, professions and their displays work, including other players' levels and level-ups.

## Current behaviour

### Character level

- A new character starts at level 1 with 0 XP. The cap is **level 60** (`LEVEL_CAP`).
- XP to go from level `L` to `L + 1` is `L² × (100 + 7 × max(0, L − 10))`. The first ten levels cost `100 × L²`; every later level costs 7% more on top. The database stores the lifetime total (`total_xp`).

| Reach level | Total XP | Equal-level normal kills for the last step (approx.) |
|---|---|---|
| 2 | 100 | 6 |
| 5 | 3,000 | 44 |
| 12 | 51,447 | 166 |
| 20 | 332,575 | 467 |
| 30 | 1,587,000 | 1,054 |
| 40 | 4,880,775 | 1,873 |
| 50 | 11,722,900 | 2,927 |
| 60 | 24,042,375 | 4,213 |

- Pace target, checked by a core test: at 140 equal-level normal kills per hour and no other XP, level 12 takes about 6 hours and level 60 about 618 hours. Another test keeps chapters, daily quests and idle time a small share of that road.
- **Older players:** the curve became longer on 2026-12-24. `player.xp_curve` says which curve the saved XP follows. A row still on curve 0 is converted once, the next time the server uses it: same level, same progress inside the level, same surplus above level 60 (stars). The client applies the same function when it reads a row that was not converted yet.
- XP is never lost, including on death, and the level never goes down.
- Only the server grants XP. Each grant saves `total_xp` and `level` in the same player row and adds a row to the transaction history. A level-up also adds a `level_up` history row and a server log line.
- At level 60 new daily quests are created with 0 XP. Kills and every other source still add to `total_xp`, with no effect on the saved level; that surplus becomes constellation stars ([040](../040-constellation/spec.md)).

### What a level gives

- **Health:** maximum health is `80 + 10 × level`, plus gear. A level-up refills health.
- **Gear:** an item can be equipped when its level is at most the character level + 2.
- **Recipes:** some crafts require a character level, from 3 (leather) to 30 (gold). Details: spec 022.
- **Skill:** "Grito de Guerra" requires level 10 and vigor 8. Every other skill depends only on mastery and vigor.
- **Fights against stronger enemies:** from 3 levels above the character, enemies take less damage and deal more (specs 025 and 037).
- **World:** level also affects how far away enemies notice the character (spec 025), the safe respawn area, the shrine travel price limit (spec 008), which daily quests appear and their size, and which recipes can be discovered.
- **Prize and choice:** gold on every level, an item and a talent every 5 ([045](../045-talents-and-unique-gear/spec.md)). Levels do not add damage directly.

### Where character XP comes from

Values are before the rested bonus. Kill XP and gold also grow with the corruption of the place, and a blessing raises XP for a while ([039](../039-corruption/spec.md)).

| Source | XP |
|---|---|
| Kill | `(12 + 6 × enemy level) × level difference factor`, rounded, minimum 1, then `× type` |
| Discover an ancient site (once per site) | `30 + 10 × site level` |
| Daily quest | `12 × (12 + 6 × level saved when the day's quests were created)` |
| Story chapter | 25% of the XP step at the top level of the chapter's region |
| Clean pollution | 15 |
| Harvest a crop | 10 |
| Plant a seed | 5 |
| Cut a grown tree object with an axe | 5 |
| Craft, per unit made | 3 |
| Break a rock, collect a log | 3 |
| Fish | 3 to 30, by species |
| Till, fell a scenery tree, collect grass, place a station | 2 |
| Water, forage, chip a rock, shake a tree, plant a tree or grass | 1 |
| Time offline | see spec 001 |

Type multiplier for kills: normal 1, elite 3, Big Slime 6, site boss 6, world boss 8.

| Enemy level minus character level | Factor |
|---|---|
| +5 or more | 1.5 |
| 0 to +4 | 1.0 to 1.4 (+0.1 per level) |
| -1 to -4 | 0.9 to 0.6 (-0.1 per level) |
| -5 to -7 | 0.25 |
| -8 or less | 0.05 |

**Party:** up to 4 members. For normal, elite and Big Slime kills, everyone alive, online and within 40 units of the killer receives a share. Each member's kill XP is calculated with their own level, multiplied by `100% + 15%` per extra member, then divided by the number sharing, rounded up. Site and world bosses are not split: each player who dealt enough damage receives the full value.

**Rested bonus:** applies to every XP grant while the rest is active. A campfire gives 10%. A home gives 10% (shelter), 12% (simple), 15% (cozy) or 20% (grand). The extra is rounded up, so an action worth 1 XP gives 2.

### Professions

Six professions, levels 1 to **50**. Total XP to reach level `L` is `15 × (L - 1)²` (36,015 for level 50). A matching action gives the profession **twice its base character XP**; the rested bonus does not count here. Crafts also give `2 × the profession level the recipe asks for`.

| Profession | Trained by | Chance of the bonus, per level | Bonus |
|---|---|---|---|
| Lenhador | felling, logs, shaking trees | 1% | 1 extra wood |
| Mineração | breaking or chipping rocks, digging | 1% | 1 extra of the first item |
| Agricultura | tilling, planting seeds, trees or grass, watering, harvesting, foraging, collecting grass, animals and makers (6 per product) | 1.5% | double crop |
| Culinária | crafting at a campfire or kitchen | 1% | 1 extra portion |
| Pesca | catching fish | 0.5% | rolls twice, keeps the rarer fish |
| Forja | crafting at a workbench, furnace or anvil | 0.8% | materials not spent |

Fractions are rounded down. Shaking a tree and planting train the profession but do not roll its bonus. Recipes open up to Forja 48 and Culinária 50, never more than 8 levels apart (spec 022). Crafts made by hand train no profession. The bonus of saving material only happens at the furnace and the anvil. The professions tab opens with `J` by default.

### Weapon mastery

- One mastery per type: fists, sword, axe, pickaxe, hoe, shovel, sickle and bow. Levels 0 to **30**; total XP for level `L` is `120 × L²` (108,000 for level 30).
- Each enemy hit gives 1 XP, or 7 if the hit kills it.
- Each level adds 1% damage with that type. Level 10 shortens attack recovery by 10%. Level 25 unlocks a 10% critical chance.
- Mastery levels 2, 5, 8 and 10 also unlock skills. The current weapon's mastery appears in the inventory.

### Vigor

- Levels 0 to **50**; total XP for level `L` is `200 × L²` (500,000 for level 50). Each point of stamina spent gives about 1 XP, with a minimum of 1 per spend.
- Each level gives +2 maximum stamina, 1% lower stamina cost and 2% faster recovery. Stamina rules: spec 037.

### What the player sees

- The hotbar shows `Nv {level}`, a bar, and XP inside the current level, such as `200 / 400`. At level 60 it shows the constellation.
- A character level-up plays a particle effect and a sound, and shows "Você subiu para o nível {n}!". Players nearby see the same particle effect over that character, without sound.
- Profession level-ups (`Forja subiu para nível 5!`) and newly unlocked skills use the same notice. Mastery and vigor level-ups use a separate on-screen notice.
- Another player's level appears in the party list and beside the name over the character (`Ana · Nv 12`).

## Where it lives

- `crates/idlecore-core/src/progression.rs`: `xp_for_next_level`, `calculate_level`, `level_progress`, `on_curve`
- `crates/idlecore-core/src/zones.rs`: `LEVEL_CAP`, `base_kill_xp`, `level_gap_factor`, `kill_xp`, `gear_level_ok`
- `crates/idlecore-core/src/`: `professions.rs`, `mastery.rs`, `stamina.rs`, `party.rs` (`share_xp`), `landmarks.rs` (`discovery_xp`), `quests.rs` (`reward`), `housing.rs` (`rested_xp_pct`), `player_combat.rs` (`player_max_hp`), `fishing.rs` (`FISH`)
- `crates/idlecore-server/src/economy.rs`: `add_xp`, the path for all gameplay XP. `retire.rs` (`pay`) adds XP directly, only for the compensation of the removed Capital system.
- `crates/idlecore-server/src/`: `professions.rs`, `mastery.rs`, `stamina.rs`, `loot.rs` (`on_roamer_kill`, `boss_rewards`), `sites.rs` (`discover`), `quests.rs` (`pay`), `interactions.rs`, `objects/`, `crafting.rs`, `storage.rs`, `fishing.rs`, `idle.rs`
- Tables: `player` (`level`, `total_xp`, `xp_curve`), `profession_xp`, `weapon_mastery`, `player_stamina` (`vigor_xp`), `transaction`. Details: spec 019.
- `crates/idlecore-client/src/`: `inventory/hotbar.rs` (`update_hotbar_xp_bar`), `net/plugin/remote.rs`, `net/hud.rs`, `inventory/toast.rs` (`update_toast`), `particles/triggers.rs`, `audio/systems.rs`, `party_hud.rs`, `professions_ui.rs`, `mastery_hud.rs`, `stamina_hud.rs`

## Differences from the original spec

| Original | Today |
|---|---|
| `100 × level²` per level | Kept up to level 10, steeper after it, with a cap of 60 |
| XP from planting, harvesting, cleaning and idle time | Same 5 / 10 / 15 values; kills, crafting, gathering, fishing, discoveries and quests added |
| FR2: level visible on the avatar, for all players | Beside the name |
| FR3: "75 / 100 XP to Level 2" | Hotbar shows `75 / 100` without the sentence |
| FR4: level-up notifies all relevant clients | The effect is seen by players nearby; sound and text are only for the player |
| `level_up_timestamp` field | Never added; the `level_up` history row has the time |
| Level recalculated at login | Not done; the saved level changes only when XP is granted |
| Level rewards: "cosmetic only for now" | Levels affect health, gear, recipes and one skill; each level-up gives gold, and every 5 levels an item and a talent ([045](../045-talents-and-unique-gear/spec.md)) |

## Acceptance criteria

- [x] Level follows the curve (`test_calculate_level`, `threshold_exactness`, `only_the_later_levels_ask_for_more`)
- [x] The longer curve takes no level, progress or star from anyone, and runs once (`the_new_curve_keeps_every_level_and_its_progress`, `stars_and_players_already_moved_are_left_alone`, `coming_back_moves_the_xp_to_the_new_curve_once`; checked on a local server with rows of the previous version)
- [x] The server limits the saved level to 60 (`economy::add_xp`; no direct test)
- [x] The hotbar shows progress inside the level (`level_progress_tracks_the_ring_fill`)
- [x] The hotbar and the technical panel respect the level 60 cap (`xp_view`)
- [x] Other players' levels are visible in the world
- [x] A level-up is seen by nearby players (`a_neighbour_glows_only_when_the_level_really_rises`)
- [x] `total_xp` and `level` are saved together, by the server only (`economy::add_xp`)
- [x] Weak enemies give little XP, also at the cap (`farming_far_below_your_level_is_pointless`)
- [x] Level 60 takes about 600 hours (`progression_takes_months_for_a_daily_player`, `other_rewards_do_not_shorten_the_road_much`)
- [x] Professions open recipes all the way up (`something_new_opens_all_the_way_up`)
- [x] Party XP is shared with a bonus (`sharing_gives_group_a_bonus_pool`)
- [x] Professions, mastery and vigor have their own curves and caps (`levels_grow_quadratically_and_cap`, `level_for_walks_the_thresholds`, `with_state_copies_and_grants_vigor_xp`)

## Dúvidas

**D1. O que acontece com quem chega ao nível 60?**
Hoje 60 é o máximo. Matar inimigos deixa de dar XP, mas colher, fabricar e explorar ainda somam XP sem efeito.
**Resposta:** o XP vira estrelas da Constelação ([040](../040-constellation/spec.md)) e as Profundezas ([042](../042-depths/spec.md)) dão desafio sem fim. _(2026-12-23)_

**D2. Subir de nível deve dar algo além de vida?**
Hoje cada nível dá 10 de vida e permite usar itens melhores. Não há prêmio nem escolha na hora de subir.
- **a) (recomendado)** Encher a vida ao subir e dar um prêmio a cada 10 níveis (por exemplo, um título ou item).
- b) Dar pontos para o jogador distribuir, como força ou vida. Exige rever o equilíbrio do combate.
- c) Deixar como está.

**Resposta:** ouro a cada nível, item e talento a cada 5 ([045](../045-talents-and-unique-gear/spec.md)). _(2026-12-24)_

**D3. Coletar, plantar e fabricar devem dar mais XP em níveis altos?**
Hoje o valor é fixo: uma colheita dá 10 XP no nível 1 e no nível 50. No nível 50, um inimigo do mesmo nível dá 312 XP, então só lutar faz subir.
- **a) (recomendado)** Manter o nível do personagem ligado à luta e à exploração, e deixar essas atividades para as profissões.
- b) Aumentar o XP conforme o nível da região ou do item, para dar para evoluir sem lutar.

**Resposta:** a). Não aumentar; essas atividades evoluem as profissões. _(2026-12-24)_

**D4. Os outros jogadores devem ver seu nível e quando você sobe?**
Hoje o nível dos outros só aparece no grupo. Ao subir, só você vê o efeito, ouve o som e lê um aviso rápido na tela, em inglês ("LEVEL UP! Now level 5").
- **a) (recomendado)** Mostrar "Nv 12" ao lado do nome, traduzir o seu aviso e mostrar o efeito para quem estiver perto.
- b) Só traduzir o aviso para você.
- c) Deixar como está.

**Resposta:** a). Mostrar o nível a todos, aviso em português e efeito visível para quem estiver perto. _(2026-12-24)_

**D5. O que as profissões devem liberar em níveis altos?**
Hoje elas vão até o nível 50, mas nenhuma receita pede mais que Forja 12 ou Culinária 4. Depois disso, só aumenta a chance de bônus.
- **a) (recomendado)** Criar receitas e melhorias próprias a cada 10 níveis de profissão.
- b) Reduzir o nível máximo das profissões para cerca de 20.
- c) Deixar só a chance de bônus.

**Resposta:** Rebalancear as receitas e criar comidas melhores, mais difíceis de fazer e que dependem de nível mais alto da profissão. _(2026-12-24)_

**D6. Quanto tempo deve levar até o nível 60?**
Pela conta do projeto, são cerca de 200 horas só lutando sem parar (140 inimigos por hora). Jogando 2 horas por dia, dá uns 100 dias. Missões, chefes e descanso encurtam isso, mas ninguém mediu quanto.
- **a) (recomendado)** Definir uma meta (por exemplo, 4 a 6 meses jogando 1 hora por dia), medir com jogadores reais e só então ajustar.
- b) Deixar mais longo já.
- c) Deixar mais curto já.
- d) Manter a curva e mexer só se houver reclamação.

**Resposta:** b). Mais longo já: cerca de 600 horas até o nível 60. _(2026-12-24)_

**D7. O jogador deve ver quanto ganhou a cada inimigo?**
Mesma decisão do spec 034: responda em [034, D8](../034-combat-game-feel/spec.md).
