# Spec 025 — Enemy overhaul

> **Objective:** the world is populated by distinct, animated enemy species
> that sense, chase, surround, flee and give up, plus lair bosses and a world
> boss with phased attack patterns.

**Status:** Implemented
**Reviewed against code:** 2026-12-23

The original spec described raiders attacking a player's capital. That raid
system was removed. The species, their art and their mechanics survived and now
live in the open world, fighting players directly.

This spec owns species, AI and bosses. Exact attack timing, dodge and stamina
are in [037](../037-combat-rebuild/spec.md); XP in
[017](../017-level-progression/spec.md); gold in
[010](../010-economy/spec.md); tables in
[019](../019-database-schema/spec.md); scheduled jobs in
[015](../015-scheduler-security/spec.md).

## Current behaviour

Distances are in world units. A walking player moves at 10 units per second.

### Species

27 kinds. Health and damage are the level 1 base values.

| Kind (name shown in the bestiary) | HP | Damage | Speed | Family | Attack area |
|---|---|---|---|---|---|
| Slime (Gosma verde) | 22 | 3 | 6 | Hopper | short slam |
| Blue Slime (Gosma azul) | 30 | 4 | 6 | Hopper | short slam |
| Pink Slime (Gosma rosa) | 40 | 5 | 6 | Hopper | short slam |
| Pupple Slime (Gosma roxa) | 70 | 6 | 6 | Hopper | short slam |
| Black Slime (Gosma negra) | 130 | 10 | 6 | Hopper | short slam |
| Blue / Pink / Purple Sprout Slime (Broto azul / rosa / roxo) | 34 / 42 / 52 | 4 / 5 / 6 | 7 | Ambusher | leap onto the target |
| Spear Goblin (Goblin lanceiro) | 55 | 7 | 7.5 | Lancer | charge along a line |
| Archer Goblin (Goblin arqueiro) | 40 | 6 | 6.5 | Archer | long line, 22 |
| Bomb Goblin (Goblin bombardeiro) | 45 | 10 | 6 | Bomber | circle of 4.2 at the target |
| Myconid (Micônide) | 70 | 5 | 5 | Spore | cone |
| Myconid Blue / Pink / Purple / Red | 90 / 85 / 100 / 150 | 6 / 8 / 8 / 12 | 5 | Spore | cone |
| Venom Bloom (Cogumelo venenoso) | 90 | 8 | rooted | Turret | ring around itself, 6.5 |
| Spike (Caracol cuspidor) | 70 | 8 | rooted | Turret | line, 16 |
| Giant Slime (Gosma gigante) | 200 | 12 | 4.5 | Brute | circle of 4.4 at the target |
| Wolf (Esqueleto errante) | 48 | 7 | 8 | Stalker | short pounce, 7.5; hunts in packs |
| Crow (Abutre agourento) | 28 | 5 | 8.2 | Stalker | dive onto the target |
| Pirate (Saqueador) | 75 | 9 | 7.2 | Stalker | cone |
| Boar (Javali) | 85 | 9 | 6 | Charger | long charge, 14, then a long rest |
| Hippo (Orc bruto) | 170 | 12 | 4.8 | Charger | wide charge, 11; not interrupted |
| Goblin Shaman (Goblin xamã) | 55 | 6 | 5.8 | Healer | circle at the target; heals fighting allies within 14 by 4% per second (1% for bosses and elites) |
| Golden Slime (Gosma dourada) | 60 | 1 | 8.3 | runs away | 2% chance per group; 15× the gold |
| Big Slime (Slime Colossal), world boss only | 260 | 14 | 4.5 | Brute | its own attacks |

- Health at level L = base × (1 + 0.2 × (L − 1)); damage = base ×
  (1 + 0.14 × (L − 1)), then the multiplier of the attack.
- Any number of players inside the attack area are hit, unless a wall is in the
  way. Being in a village makes a player untouchable.
- A Giant Slime calls a Slime every second attack, up to 2
  at a time. At 30% health or less its area is 1.3× larger and its wind-up and
  recovery are 20% shorter.

### Where they appear

- The spawner runs every second. For each living online player with fewer than
  4 enemies within 110 units, there is a 1 in 3 chance to place a group 45 to 85
  units away, on land and away from buildings, villages and sites.
- World limit: 12 enemies per online player, never below 600 or above 2400.
- A group has 1 to 3 enemies; rooted plants come alone. The first member has an
  8% chance to be elite. From zone level 5 up there is
  also a 2% chance of a lone **Giant Slime**, 3 levels above the zone, and a 35%
  chance of a **ready-made pack** of 2 to 4 of the region, with fighters in front
  and archers and bombers 5 units behind (two to four packs per region, `biome_packs`).
- Enemy level = zone level + 0 to 2, capped at 60. Zone levels by biome are
  `zones::band`.
- Enemies with no online player within 200 units are removed. The world boss is
  the exception.

| Biome | Kinds (repeats are more common) |
|---|---|
| Fields | Boar, Crow, Slime ×2, Blue Slime, Pink Slime, Spear Goblin, Archer Goblin, Pink and Blue Sprout |
| Forest | Wolf, Boar, Goblin Shaman, Myconid ×2, Myconid Blue, Slime, Venom Bloom, Spear Goblin, Pink Sprout |
| Taiga | Wolf ×2, Crow, Goblin Shaman, Myconid, Myconid Blue, Blue Sprout, Spike, Venom Bloom, Spear Goblin |
| Rainforest | Hippo, Boar, Goblin Shaman, Myconid Pink, Purple and Red, Venom Bloom, Pink Slime, Purple and Pink Sprout |
| Desert | Pirate ×2, Crow, Spike ×2, Bomb Goblin, Archer Goblin, Black Slime, Spear Goblin |
| Mountain | Crow, Wolf, Goblin Shaman, Spike ×2, Pupple Slime, Blue Sprout, Archer Goblin, Spear Goblin |
| Tundra and polar ice | Wolf, Crow, Blue Sprout ×2, Pupple Slime, Blue Slime, Archer Goblin, Spike |
| City ruins | Pirate, Goblin Shaman, Spear, Archer and Bomb Goblin, Black Slime, Spike |

### Elites

An elite has 3× health, 1.3× damage, 1.3× sight and 60% of the normal recovery
time. Common hits do not interrupt it; it has a resistance bar (037). It is drawn golden
and larger (Giant Slime keeps its size). It has one
modifier, or two from level 20:

| Modifier | Effect |
|---|---|
| Venenoso | a hit poisons for 6 s, 2% of maximum health per second, never lethal |
| Veloz | 1.35× speed, 60% recovery time |
| Escudo | takes half damage while above half health |
| Invocador | every third attack calls a weaker copy, 2 levels lower, up to 2 alive and 3 calls in its life |
| Explosivo | on death leaves a blast of radius 3.4 that goes off after 1.5 s, unless it is killed while winding up an attack |

### Senses and decisions

The AI runs every 250 ms on the server.

- **Noticing.** Base sight is 22 (26 for Archer, Bomber and Big Slime, 18 for
  Spike, 12 for Venom Bloom). Walls block sight. Most enemies also hear at 35%
  of their sight, doubled while the player is attacking. Ambushers see only 45%
  as far and hear nothing; turrets hear nothing. Sight is 1.3× against a player
  5 or more levels below and 0.4× against one 10 or more levels above.
- A seen player triggers a "!" and a short pause; a heard one triggers a "?" and
  a search. An enemy that notices calls pack members within 24 units.
- **Losing the player.** After 1.5 s without seeing or hearing the target it
  searches the last known place for up to 7.5 s, then goes home. It also gives
  up after 8 s without a way through, or when it gets farther from home than its
  leash (60; 80 for Big Slime, 30 for Spike, 26 for Venom Bloom), or when its
  target is farther from that home than 1.3× the leash (21 for Myconids). Home is
  where it stood when it noticed the player. Rooted plants skip the search.
- **Going home.** It heals 10% of its health per AI step and then stays less
  alert (half sight, no hearing) for 12 s from the moment it gave up.
- **Choosing a target.** Every 3 s it weighs distance, share of hits received
  and its current target, so it can switch to whoever attacks it most.
- **Taking turns.** Simultaneous wind-ups on one player are limited to 1 for
  enemies of level 1–4, 2 for 5–14 and 3 from 15. Waiting enemies spread around
  the player.
- No normal attack starts from outside the default camera view.
- Enemies path around walls, never enter water or villages, and cannot open
  doors. They do not damage buildings.

| Family | How it fights |
|---|---|
| Hopper | moves in hops with pauses |
| Ambusher | stays still until someone is close, then leaps and rests longer |
| Lancer | circles at about 7, then charges |
| Archer / Bomber | stands at about 13 / 11.5 and backs off when approached |
| Spore | holds its ground; from level 5, or when elite, its attack leaves a cloud of radius 2.6 for 4 s, gone as soon as it dies |
| Turret | never moves |
| Brute | slow, long hops |

After recovering, an enemy rests before the next attack: 1.5 s at level 1–4, 1 s
at 5–14, 0.75 s at 15–29 and 0.5 s from 30. An elite rests as one step higher
(0.25 s from level 30). Ambushers add 1 s, Bombers add 0.75 s and Turrets rest
half as long. From level 5, non-elite goblins flee once, for 2.5 s, when below
25% health.

### Site guards and lair bosses

- Caves have 4 guards, ruins 3 (the first is elite) and lairs 2 plus a boss.
  They appear when a living player is within 80 units. Once all are dead the
  site stays clear for 20 minutes, and no roaming enemy appears within 80 units
  of it in that time.
- Away from sites, a killed enemy keeps its place in the local limit of 4 for
  3 minutes (`resting_ground`), so clearing an area gives a real break. Moving
  110 units away finds new enemies. Region events refill on their own rules.
- A lair boss is an elite, 2 levels above the site, with a further 5× health.

| Region | Boss | Species used |
|---|---|---|
| Campos | Rei Gosma dos Campos | Pink Slime |
| Floresta | Ancião dos Cogumelos | Myconid |
| Deserto | Bombardeiro das Dunas | Bomb Goblin |
| Taiga | Caçador da Taiga | Spear Goblin |
| Tundra | Broto Glacial | Blue Sprout Slime |
| Montanhas | Colosso das Montanhas | Pupple Slime |
| Selva | Matriarca Rubra | Myconid Red |
| Gelo Eterno | Arqueiro do Gelo Eterno | Archer Goblin |

### World boss

- "Slime Colossal" plus the region name; an elite Big Slime, 3 levels above the
  zone, with a further 9× health.
- The first appears 5 minutes after the clock starts, 55 to 75 units from a
  random living online player (bots excluded) who is in a zone of level 5 or more. The next comes 30 minutes after a
  kill, or 15 minutes after one leaves.
- It leaves 20 minutes after appearing, but **never during a fight**: a wounded boss
  stays until it falls or recovers.
- Chat announces it and the minimap shows a purple dot.

### Boss fights

- A boss rolls two modifiers at any level, but Invocador is discarded, so it has
  one or two.
- Each of the 9 bosses has its own three phases, with 2 to 4 attacks each, used
  in order. Phases start at 60% and 30% health (66% and 33% for the world boss).
  A phase change is a 1.75 s roar.
- Besides the normal shapes, bosses use safe-centre rings, crosses, chained
  attacks, falling blasts, damaging pools and summons (up to 4 helpers).
- A boss stays within 46 units of its lair (62 for the world boss) and ignores
  players outside it. If nobody alive is inside for 4 s (45 s for the world
  boss), it returns to full health and forgets all contributions.
- Maximum health grows by 60% of the solo value for each extra contributor, up
  to 8 players, and does not shrink during the fight.
- Every player with at least 2% of the total damage gets their own reward: one
  piece of gear with better odds, upgrade stones, a scroll, gold and XP (×6 lair,
  ×8 world). Lair bosses also give one regional relic.

### Material drops

Chance, then quantity. Helpers called by another enemy give nothing.

| Kind | Drops |
|---|---|
| Slime, Blue, Pink and all Sprout Slimes | SlimeGel 65% (1–2) |
| Pupple Slime | SlimeGel 75% (1–2), Spore 25% (1) |
| Black Slime | SlimeGel 85% (2–3), Coal 40% (1–2) |
| Spear Goblin | Leather 75% (1–2), Bone 50% (1) |
| Archer Goblin | Feather 85% (1–3), Leather 40% (1), Bone 40% (1) |
| Bomb Goblin | Coal 65% (1–2), Metal Part 35% (1), Leather 30% (1) |
| Myconids | Spore 70% (1–2), Mushroom 55% (1–2) |
| Venom Bloom | Spore 85% (1–2), Fiber 70% (2–3) |
| Spike | Bone 60% (1–2), Pebble 60% (1–3), Spore 30% (1) |
| Giant Slime | always SlimeGel (4–6), Coal (2–3) and Copper Ore (2–4); Gold Ore 60% (1–2) |

- Gear: 8% from a normal enemy, one piece from an elite, two from a Giant
  Slime.
- Upgrade stones: 5% normal, 35% elite, always from a Giant Slime.
- Scrolls: 3% normal, 25% elite or Giant Slime.

### What the player sees

- Every kind has its own idle, walk, attack, hurt and death animation. Slimes,
  sprouts, Giant Slime and Big Slime reuse the walk sheet for attacks; plants reuse idle for
  walking.
- Enemies glide between server positions and snap only when a jump exceeds two
  tiles. They face their target, flash when hurt, and show level, modifiers and
  a health bar once damaged.
- Attacks draw their real area on the ground before landing. Archers'
  arrows and bombers' bombs are also seen flying.
- Bosses have a bar within 90 units showing name, level, health, phase and the
  player's contribution. The world boss also shows the time left.

## Where it lives

- `crates/idlecore-core/src/mob_config.rs` — `MOB_KINDS`
- `crates/idlecore-core/src/action_combat.rs` — `mob_profile`, `biome_roster`,
  `mob_hp_for_level`, `enraged_attack`, `ROAM_*`, `ELITE_*`, `biome_packs`, `GIANT_CHANCE_PCT`,
  `PACK_CHANCE_PCT`
- `crates/idlecore-core/src/mob_ai.rs` — `family`, `senses`, `decide`, `spread`
- `crates/idlecore-core/src/mob_path.rs` — `search`
- `crates/idlecore-core/src/boss_kit.rs` — `KITS`, `WORLD_KIT`
- `crates/idlecore-core/src/{world_boss,landmarks,affixes,zones}.rs`
- `crates/idlecore-core/src/crafting.rs` — `mob_drops`
- `crates/idlecore-server/src/hunt/` — `tick_ms`, `run_boss`, `hazard`, `Grid`
- `crates/idlecore-server/src/{roam,sites,world_boss,loot}.rs`
- `crates/idlecore-server/src/combat/tick.rs` — 1 s and 250 ms passes
- Tables: `mob`, `mob_brain`, `mob_hazard`, `mob_blast`, `site_boss`,
  `world_boss`, `boss_clock`, `boss_hit`, `combat_event`
- `crates/idlecore-client/src/net/{mob_anim,mob_feel,telegraph}.rs`,
  `net/td/`, `boss_hud.rs`; art in
  `crates/idlecore-client/assets/models/cf/Enemy/`, baked by `tools/art/monsters.py`

## Differences from the original spec

| Original | Today |
|---|---|
| Raiders attack a capital and its structures | Removed; enemies fight players in the open world |
| 15 kinds with a fixed level and reach per kind | 27 kinds (3 sprouts, Spike, Giant Slime, Wolf, Boar, Hippo, Crow, Pirate, Goblin Shaman and Golden Slime added); level comes from the zone |
| 1 s ticks, integer maths, one tile per step | AI every 250 ms, continuous positions, decimal maths |
| Spear Goblin bonus against walls | Dropped; enemies do not damage buildings |
| Bomb splash at half damage on other structures | Changed: full damage to every player in the circle |
| Enemies chew through a wall line | Dropped; they go around or give up |
| Big Slime every 4th wave | Changed: it is only the world boss; a smaller Giant Slime roams, 2% |
| Named wave patterns and a wave banner | Removed with raids; groups are ready-made packs or random picks from the biome |
| Crowd ring around the target | Kept, by spreading angles around the player |
| `combat_event` for each hit, 30 s clean-up | Table and clean-up kept. The server never sends `shot`, `melee` or `bomb`; `spore`, `struct_fell` and `capital_hit` do not exist |
| Visible arrow, spore and bomb in flight | Arrow and bomb built in the client from the enemy's warning; spores stay a cloud |
| Capital flash, toast and health pulse | Removed with the capital |
| Smooth movement, spawn pop, snap on long jumps | Built. Glide speed follows the observed distance, not the kind's step interval |
| Death with red flash and shrink | Changed: plays the death animation and fades |
| Threat to the player (stretch goal) | Built; it is now the whole system |
| Slime Gel with no recipe | Dropped by all slimes; recipes are in [022](../022-crafting/spec.md) |
| Goblin Merchant as a trader | Never built as an NPC; its art is used for village stalls |

`MobKind::step_interval_secs` no longer drives movement; zero only marks rooted
kinds in one older attack path. `MobProfile::keep_away` only decides who stands behind in a pack.

## Acceptance criteria

Test names were read, not run.

- [x] Every kind has a full animation set and its files exist —
  `every_roster_kind_has_an_animation_set`, `sheet_files_exist_with_the_declared_grid`
- [x] Biome lists contain only real kinds — `every_roster_kind_is_a_real_mob`
- [x] Every kind has a family and reaches its target —
  `every_roster_enemy_has_a_family_and_reaches_its_target`
- [x] Ranged enemies keep their distance and need sight —
  `archers_back_off_and_never_shoot_blind`
- [x] A hidden or unreachable target is given up —
  `a_hidden_target_is_searched_for_then_forgotten`,
  `a_target_that_cannot_be_reached_is_given_up`
- [x] Packs surround instead of stacking — `packs_surround_instead_of_stacking`
- [x] Movement glides and only long jumps snap —
  `snapshot_jump_beyond_two_hexes_snaps_not_glides`
- [x] Every boss has its own kit and every attack can be walked out of —
  `every_region_and_the_world_boss_have_their_own_kit`,
  `every_boss_attack_can_be_walked_out_of`
- [x] Boss health grows with the group —
  `health_grows_with_the_group_but_never_against_one_player`
- [x] Boss rewards go to each player with at least 2% of the damage —
  `contributors_need_a_real_share`
- [x] Enemy arrows and bombs are visible in flight — `archers_shoot_and_bombers_throw`,
  `a_thrown_bomb_rises_and_lands`
- [x] Some groups are ready-made, with archers behind —
  `made_up_packs_use_real_mobs_with_a_fighter_in_front`, `archers_stand_behind_the_spears`
- [x] The world boss does not leave during a fight — `the_boss_stays_while_the_fight_goes_on`
- [x] The Giant Slime is a smaller cousin of the boss — `the_giant_slime_is_a_smaller_colossus`

## Dúvidas

**D1. O chefe de mundo deve ir embora no meio da luta?**
Hoje ele some 20 minutos depois de aparecer, mesmo com gente batendo nele, e
ninguém ganha nada.
- a) (recomendado) Não some enquanto houver jogador lutando com ele.
- b) Some, mas quem participou ganha uma parte do prêmio.
- c) Deixar como está.

**Resposta:** a). Não some enquanto houver jogador lutando com ele. _(2026-12-23)_

**D2. Chefes podem aparecer perto de quem está começando?**
Hoje o chefe de mundo nasce perto de um jogador online sorteado, de qualquer
nível. O Slime Colossal comum também pode surgir em qualquer região (2% dos
grupos), sempre 3 níveis acima da área.
- a) (recomendado) Nenhum dos dois aparece nas áreas iniciais (nível 1 a 4).
- b) Só o chefe de mundo evita as áreas iniciais.
- c) Deixar como está: o susto faz parte da exploração.

**Resposta:** a). Nenhum dos dois aparece nas áreas de nível 1 a 4. _(2026-12-23)_

**D3. Flechas e bombas dos inimigos devem ser vistas voando?**
Hoje só aparece a área vermelha no chão; o dano vem sem nenhum projétil.
- a) (recomendado) Mostrar flecha e bomba voando, sem mudar o dano nem o tempo.
- b) Deixar só a área no chão.

**Resposta:** a). Flecha e bomba aparecem voando; dano e tempo não mudam. _(2026-12-23)_

**D4. O Slime Colossal comum e o chefe de mundo devem ser diferentes?**
Hoje os dois usam o mesmo desenho e tamanho; o chefe só é mais dourado. O livro de coleção chama os dois de
"Chefe de mundo", mas só um tem barra de chefe e ponto roxo no minimapa.
- a) (recomendado) O comum vira um inimigo raro, com outro nome e tamanho menor.
- b) O comum deixa de existir e fica só o chefe de mundo.
- c) Deixar como está.

**Resposta:** a). O comum vira um inimigo raro, com outro nome e menor. _(2026-12-23)_

**D5. Os grupos de inimigos devem ser montados de propósito?**
Hoje cada grupo tem de 1 a 3 inimigos sorteados da região. A ideia original
tinha grupos com nome e função, como lanceiros na frente e arqueiros atrás.
- a) (recomendado) Criar alguns grupos prontos por região e manter parte sorteada.
- b) Manter tudo sorteado.

**Resposta:** a). Alguns grupos prontos por região e parte sorteada. _(2026-12-23)_

**D6. O chefe deve recuperar toda a vida quando todos morrem ou saem?**
Hoje bastam 4 segundos sem ninguém vivo na área. Quem joga sozinho e morre
sempre recomeça do zero.
- a) (recomendado) Manter para os chefes de covil e dar mais tempo no chefe de
  mundo, para o grupo conseguir voltar.
- b) Dar mais tempo nos dois.
- c) Deixar como está.

**Resposta:** a). Chefes de covil ficam como hoje; o de mundo espera mais tempo. _(2026-12-23)_

**D7. Chefes de covil devem dar um prêmio maior na primeira vitória do dia?**
Hoje o covil volta 20 minutos depois com o mesmo prêmio (×6). Dá para repetir o mesmo chefe o dia todo, e não há motivo para visitar covis de outras regiões.
- a) (recomendado) A primeira vitória do dia em cada chefe dá um prêmio maior (peça com raridade melhor e mais pedras); as seguintes dão o prêmio de hoje.
- b) O prêmio cai quando o mesmo jogador repete o mesmo covil no mesmo dia.
- c) Deixar como está.

**Resposta:**

**D8. As áreas de nível alto devem ter inimigos diferentes?**
Hoje cada região sorteia as mesmas espécies do nível 1 ao 60; só o nível e os modificadores mudam. Quem joga por meses continua vendo a Gosma verde nos campos de nível 50.
- a) (recomendado) Variantes mais fortes das espécies atuais nas áreas de nível 30 ou mais (outra cor, um ataque a mais), com a arte que já existe.
- b) Espécies novas, com arte nova, para as áreas altas.
- c) Só mais elites e modificadores nas áreas altas.
- d) Deixar como está.

**Resposta:**

**D9. O chefe de mundo deve ter hora marcada?**
Hoje ele surge 30 minutos depois da última morte, perto de um jogador sorteado. Quem joga uma hora por dia pode nunca encontrá-lo, e não dá para combinar com amigos.
- a) (recomendado) Horários fixos, por exemplo 3 por dia, com aviso no chat 10 minutos antes e o local no mapa.
- b) Manter o sorteio, mas avisar alguns minutos antes, com o local.
- c) Deixar como está.

**Resposta:**
