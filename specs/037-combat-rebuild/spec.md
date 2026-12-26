# Spec 037 — THE TICKENING: the combat rebuild, phase by phase

> **Objective:** responsive directional combat with real commitment, a timed
> dodge, honest warnings before every enemy attack, and stamina that punishes
> button-mashing.

**Status:** Implemented
**Reviewed against code:** 2026-12-25

This spec owns **player strikes, skills, dodge, stamina and enemy strike
timing**. Life, death and respawn are in
[027](../027-player-combat/spec.md); mouse and key input in
[030](../030-click-attack/spec.md); weapons and armour in
[033](../033-weapons-armor-matrix/spec.md); enemy species, AI and bosses in
[025](../025-enemy-overhaul/spec.md); vigor and mastery XP in
[017](../017-level-progression/spec.md); scheduled jobs in
[015](../015-scheduler-security/spec.md).

Distances are in world units. A player walks at 10 units per second.

## Current behaviour

### Clock

- The server advances enemies, falling blasts and damaging pools every
  **250 ms** (`combat_tick`). Player strikes, skills and dodges resolve at once,
  when the request arrives.
- Spawning, health regeneration and respawn run on a separate 1 s tick.
- The client predicts the animation, cooldown, combo step, dodge and stamina at
  the press. Hits and damage come only from the server.

### Basic strike (`player_strike`)

- One press is one strike, aimed freely. Every enemy inside the shape is hit for
  full damage, except bow steps 1 and 2, which hit only the nearest. House walls
  block hits.
- Strikes chain into a **three-step combo**. The next step counts if it starts
  within 600 ms after the previous recovery ends. A dodge or a skill resets it.
- Step 3 is the finisher: stronger, longer push, and it can interrupt.

Each cell shows steps 1–2 / step 3. Every weapon type fights its own way.

| Weapon | Shape | Reach | Width | Damage | Push | Recovery ms | Stop ms |
|---|---|---|---|---|---|---|---|
| Fists | cone | 3.8 / 4.2 | 50° / 60° each side | ×0.85 / ×2.0 | 0.8 / 5 | 220 / 420 | 110 / 210 |
| Sword | cone / thrust line | 4.6 / 7.4 | 60° / 2.6 | ×1.0 / ×1.8 | 1 / 5 | 300 / 500 | 160 / 260 |
| Sickle | cone / full ring | 6.2 / 6.8 | 70° / – | ×0.95 / ×1.6 | 1 / 4 | 310 / 540 | 160 / 260 |
| Hoe | line | 7.4 / 9.6 | 1.6 / 2.2 | ×0.95 / ×1.7 | 1 / **pulls** 4.5 | 320 / 520 | 170 / 260 |
| Axe (heavy) | cone / full ring | 5.0 / 6.0 | 70° / – | ×1.0 / ×1.9 | 2 / 8 | 420 / 720 | 220 / 380 |
| Shovel (heavy) | cone | 4.8 / 5.6 | 90° / 110° each side | ×1.0 / ×1.6 | 3 / 10 | 400 / 680 | 210 / 340 |
| Pickaxe (heavy) | line | 6.2 / 8.0 | 1.8 / 3.0 | ×1.05 / ×2.2 | 2 / 7 | 430 / 740 | 230 / 380 |
| Bow | line | 24 | 1.3 / 2.0 | ×1.0 / ×1.6 | 0.8 / 4 | 513 / 756 | 216 / 297 |

- A pull never drags an enemy closer than 2.4 units.
- "Recovery" is the wait before the next strike. "Stop" is how long the client
  ignores walking input. The server stores this value but does not use it to
  limit movement.
- Fighting is refused on the boat and while swimming, and dismounts the horse; see
  [006](../006-vehicles/spec.md).
- Weapon mastery 10 cuts the recovery of strikes and skills by 10%, on the server
  and in the client's prediction.

### Damage

In this order:

1. (weapon damage + gear damage) × strike or skill multiplier × the effect of the
   weapon's material: ×1.3 for Shadow on enemies at 30% health or less, ×1.6 for
   Obsidian on 15% of hits.
2. ×2 on a critical: the gear's critical chance, plus a separate 10% roll from
   mastery 25.
3. +1% per mastery level (maximum 30).
4. ×0.85 for each enemy level beyond 2 above the player, never below ×0.06.
5. **×1.5 while the enemy is recovering** from its own attack, or while an elite
   or boss is stunned. It is shown as a critical.
6. **×1.5 on the first strike or skill within 3 s of a perfect dodge.**
7. ×0.6 if a basic strike was made with no stamina.

The enemy's own modifiers (025) apply last. Talents and unique gear
([045](../045-talents-and-unique-gear/spec.md)) and constellation stars
([040](../040-constellation/spec.md)) add further damage, area and effects.

Three other materials act besides damage, also with skills: Crimson heals a
little, Fairy returns 3 stamina per swing that hits, and **Frost slows** each
enemy hit to 60% of its movement speed for 2 s (85% for lair and world bosses).
Frost does not change wind-up or recovery. The full table is in 033.

### Interrupting and pushing enemies

- A finisher, or a skill marked "stuns", cancels a wind-up and leaves the enemy
  stunned for 700 ms.
- Any other hit makes an enemy flinch for 220 ms, unless it is winding up,
  recovering, stunned or fleeing. An idle, searching or returning enemy starts
  chasing first.
- Neither works on elites, Giant Slimes, bosses, or enemies 5 or more levels
  above the player.
- Elites, Giant Slimes and bosses have a **resistance bar** of 100 instead. Each hit fills
  it: 6 × the strike's multiplier, ×1.6 for finishers and skills that stun, ×1.5
  with a heavy weapon, ×1.3 on elites, ×0.4 on bosses, and half when the enemy is
  5 or more levels above. On a world boss it also drops with the number of
  contributors. Full bar: the enemy is stunned for 1.6 s (2.5 s for bosses), its
  attack is cancelled and the bar starts over. With the sword that takes about 3
  combos on an elite and 9 on a boss. The bar resets after 6 s without a hit, and
  does not fill during a stun or a roar.
- Push is ×0.35 against elites, Giant Slimes and bosses, and a further ×0.2 against
  enemies 5 or more levels above. Rooted plants are never pushed. Water and
  walls stop the push.

### Skills

- `Q` and `E` hold normal skills; `R` (or right click) holds a special one. New
  players start with Golpe Firme on `Q`, nothing on `E`, and Fúria on `R`. Skills
  are chosen in the Habilidades window (`H`).
- A skill needs its unlock levels, its weapon type, its own cooldown and stamina.
  It ignores the recovery of the basic strike and starts a new one of 450 ms,
  with a 260 ms stop (none for dashes). Fúria uses 550 / 380 ms in melee and
  500 / 300 ms with the bow.
- Bow skills, and Fúria with a bow, spend 1 arrow.

M = mastery of that weapon, V = vigor. "Safe" is invulnerability in ms.

| Weapon | Skill | Slot | Needs | Cooldown s | Stamina | Damage | Shape, reach | Extras |
|---|---|---|---|---|---|---|---|---|
| Any | Golpe Firme | Q/E | – | 4 | 10 | ×1.6 | cone 5.5 | stuns |
| Any | Investida | Q/E | V2 | 6 | 15 | ×1.3 | line 9 | dash, safe 250 |
| Any | Fúria (melee) | R | – | 6 | 25 | ×2.5 | ring 7.5 | stuns, safe 300 |
| Any | Fúria (bow) | R | – | 6 | 25 | ×1.6 | cone 22 | stuns, safe 300 |
| Any | Grito de Guerra | R | V8, level 10 | 30 | 30 | ×0.6 | ring 6 | stuns, heals 20%, safe 1200 |
| Fists | Rajada de Socos | Q/E | M2 | 3.5 | 8 | ×2.0 | cone 3.8 | stuns |
| Fists | Punho Sísmico | R | M8 V4 | 20 | 30 | ×3.0 | circle 4.5, 3 ahead | stuns |
| Sword | Corte Cruzado | Q/E | M2 | 4 | 10 | ×1.8 | cone 5.5 | |
| Sword | Estocada | Q/E | M5 V2 | 5 | 12 | ×2.2 | line 8 | stuns |
| Sword | Dança das Lâminas | R | M10 V5 | 22 | 35 | ×3.2 | ring 6.5 | stuns, safe 500 |
| Axe | Machadada | Q/E | M2 V2 | 4.5 | 12 | ×2.2 | cone 5 | stuns |
| Axe | Redemoinho | Q/E | M5 | 6 | 15 | ×1.5 | ring 5 | |
| Axe | Fúria do Lenhador | R | M10 V6 | 25 | 40 | ×3.8 | cone 7 | stuns |
| Pickaxe | Perfurar | Q/E | M2 | 4 | 10 | ×2.0 | line 7 | stuns |
| Pickaxe | Estilhaçar | Q/E | M5 V3 | 6 | 14 | ×1.8 | circle 3.5, 4 ahead | |
| Pickaxe | Terremoto | R | M10 V6 | 25 | 40 | ×2.8 | ring 8 | stuns |
| Hoe | Rasteira | Q/E | M2 | 4 | 9 | ×1.6 | line 7.5 | stuns |
| Hoe | Sulco | Q/E | M5 V2 | 5.5 | 12 | ×1.7 | line 11 | |
| Hoe | Arado Furioso | R | M10 V5 | 22 | 35 | ×3.0 | line 14 | stuns, dash, safe 400 |
| Shovel | Pazada | Q/E | M2 | 4 | 10 | ×1.7 | cone 5 | stuns |
| Shovel | Nuvem de Terra | Q/E | M5 V3 | 7 | 12 | ×1.2 | circle 4, 5 ahead | stuns, safe 400 |
| Shovel | Soterrar | R | M10 V6 | 24 | 38 | ×3.0 | circle 6, 6 ahead | stuns |
| Sickle | Ceifar | Q/E | M2 | 3.5 | 9 | ×1.6 | cone 5 | |
| Sickle | Gancho | Q/E | M5 V2 | 5 | 11 | ×1.9 | line 8 | stuns, hits only the nearest |
| Sickle | Colheita Sangrenta | R | M10 V5 | 22 | 35 | ×3.0 | ring 6 | heals 10% |
| Bow | Tiro Perfurante | Q/E | M2 | 4.5 | 10 | ×1.9 | line 26 | |
| Bow | Disparo Triplo | Q/E | M5 V2 | 5.5 | 12 | ×1.4 | cone 20 | |
| Bow | Chuva de Flechas | R | M10 V6 | 25 | 40 | ×3.0 | circle 6, 14 ahead | stuns |

### Dodge (`player_dash`)

- `Space`, or B on the gamepad. The character bursts for 0.2 s at 5× walking
  speed (about 10 units) in the walking direction, or where it faces.
- It is invulnerable for **400 ms**. The next dodge is available after
  **750 ms**, so chained dodges leave a 350 ms gap.
- It costs 18 stamina, cancels the current strike and resets the combo.
- **Perfect dodge:** if an attack lands in the first 250 ms of the dodge, the 18
  stamina comes back and the next strike or skill within 3 s deals ×1.5 and
  interrupts. Only one reward per dodge. The character glows gold meanwhile.
- The window ignores enemy strikes, falling blasts and damaging pools. It does
  not stop poison already applied.

### Stamina and vigor

- Maximum: 100, +2 per vigor level. It recovers 20 per second after 0.8 s
  without spending; doubled while rested, +2% per vigor level.
- Every cost drops 1% per vigor level (50% at the maximum level, 50). Vigor XP
  equals the stamina spent.

| Use | Cost |
|---|---|
| Sprint (2× walking speed), in a fight | 12 per second |
| Sprint away from fights | 1.2 per second |
| Basic strike | 6 |
| Dodge | 18 |
| Skill | see the table above |
| Digging | 8 |
| Mining / chopping / tilling | 5 / 4 / 4 |
| Gathering grass or logs | 3 |
| Fishing cast, planting, foraging | 2 |

- Digging, mining, chopping and tilling cost 5% less per tier of the best tool
  owned (022).
- At level 0 a full bar gives a little over 8 s of sprint in a fight and 80 s
  away from one. "In a fight" means hurt in the last 20 s, or 4 s after the
  player's own last strike recovers.
- An action goes through with any stamina left, even less than its cost.
- Reaching zero makes the player **exhausted**: no sprint, dodge or skill until
  25% is back.
- While the bar is empty, gathering, digging, mining, chopping, farming and fishing are
  also refused, and basic strikes deal 60% damage. Both return to normal as soon
  as any stamina is back.
- Food also restores stamina equal to the health it heals.

### Heavy blows against the player

- Hits from elites, Giant Slimes and bosses, including their falling blasts, push
  the player 3.5 units in 0.14 s, away from the blow. Walls stop the push. It
  does not happen on the boat, and common enemies never push.

### Fights between players

- In land where the zone level is **40 or more**, outside villages and the Depths,
  strikes and skills also hit other players, for half the damage. Both must be
  inside such land. Party members, protected players and players on the boat are
  never hit. Finishers push. Death rules are in 027.

### Enemy strike timing

- Every attack is drawn on the ground before it lands. The enemy follows its
  target for the first 40% of the wind-up, then the aim is locked.
- Damage applies only to players inside the drawn area at the moment of the
  strike, with no wall in between. Between strikes, contact does not hurt.
- After striking, the enemy recovers (the ×1.5 damage window) and then rests
  before attacking again; rest times are in 025.
- Wind-up and recovery shrink with enemy level, down to 70% at level 60. The
  strike lands on the first 250 ms tick after the wind-up ends.

Level 1 values:

| Enemy | Shape | Starts within | Wind-up ms | Recovery ms | Damage |
|---|---|---|---|---|---|
| Slimes | circle 3 | 4.2 | 1100 | 900 | ×1.4 |
| Sprout Slimes | leap, circle 3.6 | 7 | 1000 | 800 | ×1.3 |
| Spear Goblin | charge, line 9.5 × 2.2 | 8 | 1050 | 1000 | ×1.8 |
| Archer Goblin | line 22 × 1.4 | 18 | 1200 | 900 | ×1.4 |
| Bomb Goblin | circle 4.2 on target | 15 | 1500 | 1000 | ×1.6 |
| Myconids | cone 6, 40° each side | 5 | 1100 | 900 | ×1.5 |
| Venom Bloom | ring 6.5 | 6.5 | 1300 | 1300 | ×1.5 |
| Spike | line 16 × 1.4 | 14 | 1100 | 1200 | ×1.4 |
| Giant Slime | circle 4.4 on target | 5.4 | 1400 | 1100 | ×1.7 |

- Elites and enemies with "Veloz" recover in 60% of the time.
- A Giant Slime at 30% health or less attacks with a 1.3× larger area and 0.8×
  wind-up and recovery.
- Lair and world bosses use their own attacks (025). Their wind-ups start at
  1000 ms or more. Chained repeats use 70% of the wind-up, never below 850 ms,
  before the level reduction.

### Feedback

- The danger area fills with red and flickers near the end. The fill is timed to
  finish 200 ms before the wind-up does. The enemy also blinks faster as the
  strike approaches, turns bluish while recovering or slowed by
  frost, and wobbles when stunned. Elites, Giant Slimes and bosses show the
  resistance left as a thin yellow bar, and "Atordoado!" when it breaks.
- Your hits show cream numbers, criticals gold with "!", damage taken red.
  Numbers from other players' fights are not shown.
- The player's own hits, kills and damage taken briefly slow the game to 30% speed; only the strong moments shake the camera (034). Shaking can be turned off in Opções; the slowdown cannot.
- Melee draws the swing area, tinted with the colour of the weapon's material
  (white for Wood and Fists). The bow draws a flying arrow.
- Strikes, hits, criticals, wind-ups, dodges and deaths have sounds and
  particles.
- A successful dodge shows "Esquivou!"; a perfect one shows "Esquiva perfeita!" in gold.
- Archers' arrows and bombers' bombs are seen flying. They do not change when or
  where the damage lands.
- The slowdown, camera shake, hurt pose and dodge text react only to the
  player's own fight. A kill counts for the last player who hit the enemy.

## Where it lives

- `crates/idlecore-core/src/fight.rs`: perfect dodge, resistance bar, push on
  players and `pvp_at`.
- `crates/idlecore-core/src/action_combat.rs`: `weapon_swing`, `is_heavy`, `special_swing`,
  `next_combo_step`, `hit_damage`, `shape_hits`, `mob_profile`,
  `enraged_attack`, `DODGE_IFRAME_MS`, `DODGE_CD_MS`, `PUNISH_MULT`,
  `AIM_TRACK_PCT`.
- `crates/idlecore-core/src/materials.rs`: `effect_of`, `effect_mult`, `leech`,
  `chilled_speed`.
- `crates/idlecore-core/src/stamina.rs`, `mastery.rs`, `skills.rs`,
  `skills/catalog.rs`; `zones.rs` (`windup_scale`, `outgoing_gap_mult`);
  `boss_kit.rs` (`chain_windup`).
- `crates/idlecore-core/src/combat_clock.rs`: only `COMBAT_TICK_MS` is used by
  the live combat.
- `crates/idlecore-server/src/combat/attack.rs`: `player_strike`,
  `resolve_swing_at`, `player_dash`; `combat/tick.rs`: `combat_tick`,
  `blast_pass`.
- `crates/idlecore-server/src/skills.rs`: `use_skill`, `equip_skill`;
  `stamina.rs`; `movement.rs`: sprint and dash speed.
- `crates/idlecore-server/src/hunt/mod.rs`: `begin`, `track`, `strike`,
  `recover`; `roam.rs`: `start_windup`, `hurt_player`, `on_player_hit`.
- `crates/idlecore-server/src/scheduler.rs`: `mob_tick_body` recreates the
  250 ms schedule if its row is missing.
- `crates/idlecore-client/src/net/td/combat_hud.rs`: `td_combat_input`,
  `fire_player_strike`; `net/td/fx.rs`; `net/telegraph.rs`; `skills_ui.rs`:
  `fire_skill`; `stamina_hud.rs`; `plugins/player.rs`: dodge and sprint.
- Tables: `player`, `player_stamina`, `skill_loadout`, `mob`, `mob_blast`,
  `mob_hazard`, `combat_event`, `scheduled_combat_tick`.

Left from earlier versions:

- `combat_clock::WINDUP_MS` (900): used only by a test. It is not a live value.
- `Mob.next_strike_ms` and `next_strike_at`: written as 0, never read.

## Differences from the original spec

| Original | Today |
|---|---|
| 250 ms combat clock beside the 1 s tick | Kept |
| Every enemy winds up for 900 ms | Changed: 1000–1500 ms per species, shorter at high level |
| Fixed beat per enemy (arm, wind, strike) | Replaced by AI states: notice, chase, wind-up, recover, rest |
| Dodge: 600 ms safe, 900 ms cooldown, 300 ms gap | Changed: 400 / 750 / 350 ms, and it costs stamina |
| Server refuses steps during a swing | Not wired: only the client stops the character |
| Stop time tuned per weapon family (260–800 ms) | Built again: shape, rhythm and finisher per weapon type |
| A strike that hits nothing still costs its recovery | Kept |
| Client predicts visuals; the server's numbers are final | Kept |
| No dodging through walls | Kept |
| A hit shoves the player one tile | Changed: only heavy blows push, 3.5 units |
| Boss slam, summon every second beat, enrage | Kept for the Giant Slime; lair and world bosses have their own patterns |
| Glowing ellipse under the enemy as the warning | Replaced by the exact attack area |
| Melee shows contact, only the bow shows a projectile | Kept |
| Combat sounds, skipped for lack of assets | Built |
| Damage numbers from towers and fire traps; raids; capital spacing of 50 | Removed with the Capital system |
| Horse icon in the inventory | Kept |
| 30-trace simulation and beat tests | Gone with the old beat machine; `mob_ai` has its own simulations |
| Playtest checklist with the owner | No record that it was done |

## Acceptance criteria

Tests are named where they exist; they were not run in this review.

- [x] The combo chains, wraps after the finisher and lapses
      (`combo_chains_then_resets`).
- [x] Shapes hit what they cover (`shapes_hit_what_they_cover`).
- [x] Every normal attack has at least 1000 ms of base wind-up
      (`profiles_have_sane_windows`).
- [x] Every boss attack can be walked out of
      (`every_boss_attack_can_be_walked_out_of`).
- [x] The dodge blocks strikes, blasts and pools (`hurt_player`; no direct test).
- [x] Exhaustion lasts until 25% is back
      (`exhaustion_lasts_until_a_quarter_is_back`).
- [x] Basic strikes without stamina deal 60%
      (`powered_weakens_only_out_of_stamina`, `strike_spends_when_possible`).
- [x] Skills respect slot, unlock, weapon and cooldown
      (`check_use_gates_weapon_cooldown_and_lock`).
- [x] The 250 ms schedule repairs itself (`mob_tick_body`; no test).
- [x] The dodge tests check the live 400 / 750 ms
      (`the_dodge_window_fits_the_server_clock`,
      `fine_windows_never_desync_from_the_tick_grid`).
- [x] Mastery 10 makes attacks faster for the player
      (`a_trained_weapon_swings_as_fast_as_the_server_allows`).
- [x] Slowdown, shake and "Esquivou!" react only to the player's own fight
      (`only_my_own_fight_moves_my_screen`,
      `a_kill_belongs_to_the_last_one_to_hit`).
- [x] Each weapon type has its own area, rhythm and finisher
      (`every_weapon_fights_its_own_way`) and none is twice as strong as another
      (`no_weapon_leaves_the_others_behind`).
- [x] Heavy weapons are slower and push more
      (`heavy_weapons_are_slower_and_push_farther`).
- [x] The resistance bar breaks elites sooner than bosses and resets
      (`steady_blows_break_elites_soon_and_bosses_later`,
      `poise_comes_back_when_the_foe_is_left_alone`; checked live).
- [x] Only a last-moment dodge is perfect (`only_a_last_moment_dodge_is_perfect`;
      stamina return checked live).
- [x] Running is almost free away from fights
      (`running_is_almost_free_away_from_fights`).
- [x] Players only fight in lands of level 40 or more
      (`players_only_fight_in_the_hardest_lands`; hit, party and drop checked live).
- [x] The sickle reaches farther than the sword
      (`the_sickle_reaches_farther_than_the_sword`).
- [x] Frost slows for a moment, and bosses resist
      (`chill_wears_off_and_bosses_resist`).

## Dúvidas

**D1. Correr deve gastar fôlego fora de combate?**
Hoje correr gasta o mesmo fôlego sempre. No começo do jogo dá para correr uns
8 segundos, depois é preciso parar. O mundo é grande e o foco é exploração.
- a) (recomendado) Gastar bem menos, ou nada, quando não há luta por perto; em combate fica como hoje.
- b) Manter como está; o vigor alto e os veículos resolvem as viagens.
- c) Nunca gastar fôlego para correr.

**Resposta:** a). Quase nada longe de luta; em combate fica como hoje. _(2026-12-23)_

**D2. Inimigos de elite e chefes devem poder ser interrompidos?**
Hoje o terceiro golpe do combo e várias habilidades cancelam o ataque de um
inimigo comum. Elites, chefes e o Big Slime nunca são interrompidos: só resta
desviar e bater enquanto se recuperam.
- a) (recomendado) Dar a eles uma barra de resistência: bater bastante quebra a barra e atordoa por um momento.
- b) Permitir só com habilidades especiais (`R`).
- c) Manter como está.

**Resposta:** a). Barra de resistência para elites e chefes; quebrada, atordoa por um momento. _(2026-12-23)_

**D3. Cada tipo de arma deve ter um jeito próprio de atacar?**
Hoje espada, foice e punhos atacam com a mesma área e o mesmo ritmo. Machado e
pá usam essa mesma área, só que mais devagar. A diferença maior está nas
habilidades.
- a) (recomendado) Sim: área, ritmo e golpe final próprios para cada tipo.
- b) Só separar as leves das pesadas, com as pesadas empurrando e batendo mais.
- c) Manter como está.

**Resposta:** a). Área, ritmo e golpe final próprios para cada tipo de arma. _(2026-12-23)_

**D4. Desviar no último instante deve dar uma recompensa?**
Hoje a esquiva só evita o dano (0,4 segundo sem ser atingido, com espera de
0,75 segundo). Esquivar cedo ou no momento exato dá no mesmo.
- a) (recomendado) Sim: uma esquiva no momento exato devolve o fôlego gasto e fortalece o próximo golpe.
- b) Sim, mas só devolvendo o fôlego.
- c) Não; evitar o dano já basta.

**Resposta:** a). Devolve o fôlego gasto e fortalece o próximo golpe. _(2026-12-23)_

**D5. O cliente em Godot deve acompanhar este combate?**
Mesma decisão do spec 021: responda em [021, D3](../021-server-protocol/spec.md).

**D6. O jogador deve ser empurrado quando leva um golpe?**
Hoje ele perde vida e a tela treme, mas ele não sai do lugar.
- a) (recomendado) Só em golpes pesados, como os de chefes e elites.
- b) Em todo golpe, como no plano original.
- c) Nunca, como hoje.

**Resposta:** a). Só golpes pesados empurram o jogador. _(2026-12-23)_

**D7. Um golpe que pega vários inimigos deve causar dano total em todos?**
Hoje sim, sem limite de inimigos. O plano original era no máximo 3 inimigos, com metade do dano nos secundários.
- a) (recomendado) Manter como hoje: juntar inimigos e acertar todos é divertido.
- b) Voltar ao limite de 3, com metade do dano nos secundários.
- c) Sem limite, mas com dano menor nos secundários.

**Resposta:** a). Dano total em todos os inimigos atingidos. _(2026-12-23)_

**D8. Armas pesadas devem empurrar mais do que as leves?**
Hoje todas empurram, e o que conta é o terceiro golpe da sequência. No plano original, só machado, picareta e pá empurravam.
- a) (recomendado) Todas empurram, mas as pesadas empurram mais.
- b) Manter como hoje.
- c) Só as pesadas empurram.

**Resposta:** a). Todas empurram; as pesadas empurram mais. _(2026-12-23)_

**D9. O aviso vermelho deve terminar no instante exato do golpe?**
Hoje o preenchimento termina 200 ms antes do fim da preparação, e o golpe só cai na batida seguinte do servidor (a cada 250 ms). Entre o fim do aviso e o dano passam de 200 a 450 ms, que variam com o nível do inimigo, e a esquiva perfeita (só os primeiros 250 ms) vira quase sorte.
- a) (recomendado) Calcular quando o golpe realmente cai e fazer o aviso terminar nesse momento.
- b) Aumentar a janela da esquiva perfeita para toda a invulnerabilidade (400 ms).
- c) Deixar como está.

**Resposta:**

**D10. A maestria deve abrir algo novo depois do nível 10?**
Hoje a maestria vai até 30, mas a última habilidade abre na 10 e o último marco (crítico extra) na 25. Entre 11 e 30 cada nível só dá +1% de dano, e quem joga meses com a mesma arma sente pouca mudança.
- a) (recomendado) Cada habilidade ganha uma melhoria nas maestrias 15, 20 e 30 (menos espera, área maior ou um efeito extra).
- b) Uma quarta habilidade por arma na maestria 20.
- c) Deixar como está; os talentos (045) já dão variedade.

**Resposta:**
