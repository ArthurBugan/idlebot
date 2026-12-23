# Spec 017: Level Progression System

> **Objective:** the server turns experience points (XP) into a character level, and into separate levels for professions, weapon mastery and vigor.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-22

XP, levels and the player's own XP bar work. Missing: other players' levels in the world, a level-up notice to other players, and a proper display at the level cap.

## Current behaviour

### Character level

- A new character starts at level 1 with 0 XP. The cap is **level 60** (`LEVEL_CAP`).
- XP to go from level `L` to `L + 1` is `100 × L²`. The database stores the lifetime total (`total_xp`).

| Reach level | Total XP | Equal-level normal kills for the last step (approx.) |
|---|---|---|
| 2 | 100 | 6 |
| 5 | 3,000 | 44 |
| 12 | 50,600 | 155 |
| 20 | 247,000 | 287 |
| 30 | 855,500 | 452 |
| 40 | 2,054,000 | 618 |
| 50 | 4,042,500 | 785 |
| 60 | 7,021,000 | 951 |

- Pace target, checked by a core test: at 140 equal-level normal kills per hour and no other XP, level 12 takes about 6 hours and level 60 about 198 hours.
- XP is never lost, including on death, and the level never goes down.
- Only the server grants XP. Each grant saves `total_xp` and `level` in the same player row and adds a row to the transaction history. A level-up also adds a `level_up` history row and a server log line.
- At level 60, kills give 0 XP and new daily quests are created with 0 XP. Every other source still adds to `total_xp`, with no effect on the saved level.

### What a level gives

- **Health:** maximum health is `80 + 10 × level`, plus gear. A level-up does not refill health.
- **Gear:** an item can be equipped when its level is at most the character level + 2.
- **Recipes:** some crafts require a character level, from 3 (leather) to 30 (gold). Details: spec 022.
- **Skill:** "Grito de Guerra" requires level 10 and vigor 8. Every other skill depends only on mastery and vigor.
- **Fights against stronger enemies:** from 3 levels above the character, enemies take less damage and deal more (specs 025 and 037).
- **World:** level also affects how far away enemies notice the character (spec 025), the safe respawn area, the shrine travel price limit (spec 008), which daily quests appear and their size, and which recipes can be discovered.
- There are no attribute points, no choices and no prize on level-up. Levels do not add damage directly.

### Where character XP comes from

Values are before the rested bonus.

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

Six professions, levels 1 to **50**. Total XP to reach level `L` is `15 × (L - 1)²` (36,015 for level 50). A matching action gives the profession **twice its base character XP**; the rested bonus does not count here.

| Profession | Trained by | Chance of the bonus, per level | Bonus |
|---|---|---|---|
| Lenhador | felling, logs, shaking trees | 1% | 1 extra wood |
| Mineração | breaking or chipping rocks | 1% | 1 extra of the first item |
| Agricultura | tilling, planting seeds or trees, watering, harvesting | 1.5% | double crop |
| Culinária | crafting at a campfire or kitchen | 1% | 1 extra portion |
| Pesca | catching fish | 0.5% | rolls twice, keeps the rarer fish |
| Forja | crafting at a furnace or anvil | 0.8% | materials not spent |

Fractions are rounded down. Shaking a tree and planting train the profession but do not roll its bonus. Some recipes require Forja 5 or 12, or Culinária 4; no recipe requires more. Crafts made by hand or at other stations train no profession. The professions tab opens with `J` by default.

### Weapon mastery

- One mastery per type: fists, sword, axe, pickaxe, hoe, shovel, sickle and bow. Levels 0 to **30**; total XP for level `L` is `120 × L²` (108,000 for level 30).
- Each enemy hit gives 1 XP, or 7 if the hit kills it.
- Each level adds 1% damage with that type. Level 10 shortens attack recovery by 10%. Level 25 unlocks a 10% critical chance.
- Mastery levels 2, 5, 8 and 10 also unlock skills. The current weapon's mastery appears in the inventory.

### Vigor

- Levels 0 to **50**; total XP for level `L` is `200 × L²` (500,000 for level 50). Each point of stamina spent gives about 1 XP, with a minimum of 1 per spend.
- Each level gives +2 maximum stamina, 1% lower stamina cost and 2% faster recovery. Stamina rules: spec 037.

### What the player sees

- The hotbar shows `Nv {level}`, a bar, and XP inside the current level, such as `200 / 400`. The client works this out from `total_xp` **without the cap**. After 7,381,000 total XP it therefore shows level 61 while the server still treats the character as level 60.
- A character level-up plays a particle effect and a sound, and shows the text `LEVEL UP! Now level {n}` (in English) above the hotbar for 3.5 s, for that player only. That notice shows only the newest line of the message log, so another message arriving at the same moment can replace it.
- The client starts every session assuming level 1, so the same text also appears when a character above level 1 enters the game.
- Profession level-ups (`Forja subiu para nível 5!`) and newly unlocked skills use the same notice. Mastery and vigor level-ups use a separate on-screen notice.
- Another player's level appears only in the party list. The marker over other players shows the name, not the level.
- The technical panel compares **lifetime** XP with the XP of the current step only, so its `XP x/y to Level n` line is wrong from level 2 on. The hotbar is correct.

### Rules that exist only in core

`xp_remaining_for_next_level`, and the older XP code in `economy.rs`, `actions.rs` and `player_identity.rs` (which includes a different level formula), are not used by the server or the Bevy client.

## Where it lives

- `crates/idlecore-core/src/progression.rs`: `xp_for_next_level`, `calculate_level`, `level_progress`
- `crates/idlecore-core/src/zones.rs`: `LEVEL_CAP`, `base_kill_xp`, `level_gap_factor`, `kill_xp`, `gear_level_ok`
- `crates/idlecore-core/src/`: `professions.rs`, `mastery.rs`, `stamina.rs`, `party.rs` (`share_xp`), `landmarks.rs` (`discovery_xp`), `quests.rs` (`reward`), `housing.rs` (`rested_xp_pct`), `player_combat.rs` (`player_max_hp`), `fishing.rs` (`FISH`)
- `crates/idlecore-server/src/economy.rs`: `add_xp`, the path for all gameplay XP. `retire.rs` (`pay`) adds XP directly, only for the compensation of the removed Capital system.
- `crates/idlecore-server/src/`: `professions.rs`, `mastery.rs`, `stamina.rs`, `loot.rs` (`on_roamer_kill`, `boss_rewards`), `sites.rs` (`discover`), `quests.rs` (`pay`), `interactions.rs`, `objects/`, `crafting.rs`, `storage.rs`, `fishing.rs`, `idle.rs`
- Tables: `player` (`level`, `total_xp`), `profession_xp`, `weapon_mastery`, `player_stamina` (`vigor_xp`), `transaction`. Details: spec 019.
- `crates/idlecore-client/src/`: `inventory/hotbar.rs` (`update_hotbar_xp_bar`), `net/plugin/remote.rs`, `net/hud.rs`, `inventory/toast.rs` (`update_toast`), `particles/triggers.rs`, `audio/systems.rs`, `party_hud.rs`, `professions_ui.rs`, `mastery_hud.rs`, `stamina_hud.rs`

## Differences from the original spec

| Original | Today |
|---|---|
| `100 × level²` per level | Kept, with a cap of 60 added |
| XP from planting, harvesting, cleaning and idle time | Same 5 / 10 / 15 values; kills, crafting, gathering, fishing, discoveries and quests added |
| FR2: level visible on the avatar, for all players | Not built; own hotbar and party list only |
| FR3: "75 / 100 XP to Level 2" | Hotbar shows `75 / 100` without the sentence |
| FR4: level-up notifies all relevant clients | Partial: only the player who levelled up gets an effect, a sound and a text |
| `level_up_timestamp` field | Never added; the `level_up` history row has the time |
| Level recalculated at login | Not done; the saved level changes only when XP is granted |
| Level rewards: "cosmetic only for now" | Levels affect health, gear, recipes and one skill; no reward on level-up |

## Acceptance criteria

- [x] Level follows `100 × L²` (`test_calculate_level`, `threshold_exactness`)
- [x] The server limits the saved level to 60 (`economy::add_xp`; no direct test)
- [x] The hotbar shows progress inside the level (`level_progress_tracks_the_ring_fill`)
- [ ] The hotbar respects the level 60 cap
- [ ] The technical panel shows correct progress
- [ ] Other players' levels are visible in the world
- [ ] A level-up is announced to nearby players
- [x] `total_xp` and `level` are saved together, by the server only (`economy::add_xp`)
- [x] Weak enemies give little XP, and none at the cap (`farming_far_below_your_level_is_pointless`)
- [x] The pace is months for a daily player (`progression_takes_months_for_a_daily_player`)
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

**Resposta:** _(aguardando)_

**D3. Coletar, plantar e fabricar devem dar mais XP em níveis altos?**
Hoje o valor é fixo: uma colheita dá 10 XP no nível 1 e no nível 50. No nível 50, um inimigo do mesmo nível dá 312 XP, então só lutar faz subir.
- **a) (recomendado)** Manter o nível do personagem ligado à luta e à exploração, e deixar essas atividades para as profissões.
- b) Aumentar o XP conforme o nível da região ou do item, para dar para evoluir sem lutar.

**Resposta:** _(aguardando)_

**D4. Os outros jogadores devem ver seu nível e quando você sobe?**
Hoje o nível dos outros só aparece no grupo. Ao subir, só você vê o efeito, ouve o som e lê um aviso rápido na tela, em inglês ("LEVEL UP! Now level 5").
- **a) (recomendado)** Mostrar "Nv 12" ao lado do nome, traduzir o seu aviso e mostrar o efeito para quem estiver perto.
- b) Só traduzir o aviso para você.
- c) Deixar como está.

**Resposta:** _(aguardando)_

**D5. O que as profissões devem liberar em níveis altos?**
Hoje elas vão até o nível 50, mas nenhuma receita pede mais que Forja 12 ou Culinária 4. Depois disso, só aumenta a chance de bônus.
- **a) (recomendado)** Criar receitas e melhorias próprias a cada 10 níveis de profissão.
- b) Reduzir o nível máximo das profissões para cerca de 20.
- c) Deixar só a chance de bônus.

**Resposta:** _(aguardando)_

**D6. Quanto tempo deve levar até o nível 60?**
Pela conta do projeto, são cerca de 200 horas só lutando sem parar (140 inimigos por hora). Jogando 2 horas por dia, dá uns 100 dias. Missões, chefes e descanso encurtam isso, mas ninguém mediu quanto.
- **a) (recomendado)** Definir uma meta (por exemplo, 4 a 6 meses jogando 1 hora por dia), medir com jogadores reais e só então ajustar.
- b) Deixar mais longo já.
- c) Deixar mais curto já.
- d) Manter a curva e mexer só se houver reclamação.

**Resposta:** _(aguardando)_
