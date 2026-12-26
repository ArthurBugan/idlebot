# Spec 034 — Combat game feel: HLD/Terraria cadence, juice and attack rhythm

> **Objective:** make every strike, hit, kill, dodge and wound feel immediate, through
> attack rhythm and client-side feedback (freeze, shake, numbers, trails, sound).
>
> **Status:** Implemented
> **Reviewed against code:** 2026-12-23

This spec owns the *feedback* layer. Combat rules (swing shapes, damage, dodge,
stamina, enemy strike timing) belong to [037](../037-combat-rebuild/spec.md),
weapon stats to [033](../033-weapons-armor-matrix/spec.md), and enemies and bosses
to [025](../025-enemy-overhaul/spec.md).

## Current behaviour

### Attack rhythm and input

- **One press, one strike.** Left click aims at the cursor (snapping to a near
  enemy); `F` strikes in the facing direction. On a gamepad, X/□ or the right
  trigger acts as the click. Holding the button does not repeat, unless "Segurar para atacar" is on in Options (off by default).
- A press during recovery is remembered for **0.5 s** and fired when the weapon is ready.
- Strikes do not use the shared action cooldown of the gathering and land actions.
  Each strike has its own recovery and is part of a 3-step combo (values in 037).
- The client plays the swing at once, before the server answers. The server
  decides hits and damage.
- Walking input is ignored during the short commitment of each strike. A dodge
  cancels the swing, the remembered press and the combo.
- Touch: buttons for attack, dodge and the three skills, aimed at the nearest enemy in reach ([029](../029-ui-panel-unification/spec.md)).

### Swing

- The weapon clip is stretched to the real recovery of the strike, so heavy weapons
  (axe, pickaxe, shovel) and finishers move slower. Other players' swings follow the
  same rule. The next strike restarts it. When it ends, the character returns to idle or walking.
- **Lunge:** each strike or skill adds a speed impulse of **6 units/s** toward the
  facing direction. Normal easing absorbs it, so from standstill the player really
  moves about 0.4 world units (a tile is about 17.3).
- A translucent copy of the hit area flashes for 0.16 s: white, gold on the combo
  finisher and normal skills, blue on the special, bright gold on a strike strengthened by a perfect dodge. Bow strikes draw a flying arrow instead.

### Impact feedback

| Moment | Slow-motion budget | Shake added | Visual |
|---|---|---|---|
| common hit | 0.07 s | none | gold bloom |
| finisher or critical | 0.13 s | 0.50, or 0.70 with a heavy weapon | gold bloom |
| `mob_fell` | 0.13 s | none; 0.85 for a boss or Giant Slime | large gold bloom and a white one |
| `player_hurt` | none | 0.55 | red bloom, 0.45 s red tint, hurt clip if not mid-swing |
| Boss roar | none | 0.60 | three expanding rings |

- **Slow motion** runs game time at **0.3×**. The budget is counted in real time. Overlapping events keep the
  largest budget; they do not add up.
- **Shake** accumulates up to 1.0 and decays by 1.6 per second. The offset is at most
  `shake² × 0.9` world units: a few pixels on a finisher, more on a boss. "Tremor da tela" in Options turns it off.
- These reactions happen only for the player's own fight. Other fights show only sparks and sound when near.
- **Bloom position:** a hit blooms on the enemy; deaths and wounds use the centre of
  the target's tile. A bow shot draws one arrow and no other projectile.
- An enemy that loses life plays its hurt clip with a red tint for 0.25 s. A dead
  enemy plays its death clip and fades. New enemies pop in over 0.3 s.

### Damage numbers

- Shown only for the local player's own hits and wounds. They last 0.85 s, arc
  upward and fall, and fade over the last 38% of their life.
- Hits are cream. Critical hits, and hits on a recovering enemy, are larger, gold and
  end in `!`. Wounds are red with a minus sign.
- A dodged enemy strike shows "Esquivou!" over the local character; a perfect dodge
  shows "Esquiva perfeita!" in gold.
- In PvP land, damage between other players also shows over the one who was hit.

### Dodge trail

- During the 0.2 s dodge burst, a light-blue copy of the character appears every
  0.03 s and fades over 0.22 s. Dash skills use the same trail.

### Particles and sound

- Particles: spark and splatter on a hit, a stronger burst on a critical, and bursts
  for wound, dodge, enemy wind-up and death. "Menos partículas e efeitos" keeps about
  30% of them; it does not change slow motion, shake or numbers.
- Sound: swing by weapon type, louder for heavy weapons and finishers, hit, critical, wound and dodge.
- Each enemy has a voice with its own pain, wind-up and death sounds: slime, goblin, bone (Esqueleto errante),
  vulture, raider, boar, orc, mushroom and snail. Elites, bosses and giant slimes sound deeper, sprout slimes higher.
  Slime, bone and shell bodies also change the sound of the hit. A killing blow plays the death sound without the
  pain cry, and a normal hit draws a cry half of the time (always on a critical).
- Enemy arrows and bombs are heard when shot and when they land; a boss roars when it changes phase.
- Sounds from events fade with distance, stop beyond 10 tiles, and are limited
  to 4 per frame.
- There is no gamepad vibration.

### Event data

- `player_strike` and `use_skill` emit `player_hit` with
  `"<weapon>[!]|<damage>|@<player>"`; `!` marks a critical. `mob_fell` carries the enemy kind.
- Combat events are deleted by a 30 s job once they are more than 30 s old.

## Where it lives

- `crates/idlecore-client/src/net/td/fx.rs`: `process_combat_events`, `combat_fx_tick`, `animate_mobs`.
- `crates/idlecore-client/src/net/td/combat_hud.rs`: `td_combat_input`, `fire_player_strike`.
- `crates/idlecore-client/src/net/td/entities.rs`: `sync_td_entities`.
- `crates/idlecore-client/src/net/telegraph.rs`: `spawn_swings`, `fly_arrows`, `hit_indicators`, `tick_indicators`.
- `crates/idlecore-client/src/net/mob_feel.rs`: `roar_waves`.
- `crates/idlecore-client/src/plugins/camera.rs`: `CameraShake`, `follow_camera`.
- `crates/idlecore-client/src/plugins/player.rs`: `player_movement`, `dash_ghosts`.
- `crates/idlecore-client/src/skins/animate.rs`: `start_swing`, `start_attack`, `consume_lunge`, `LUNGE_IMPULSE`.
- `crates/idlecore-client/src/particles/`, `crates/idlecore-client/src/audio/`, `crates/idlecore-client/src/settings/`.
- `crates/idlecore-core/src/combat_event.rs`: event kinds, `strike_detail` and its parsers.
- `crates/idlecore-server/src/combat/`: `player_strike`, `resolve_swing_at`, `kill_or_wound`, `emit_player_event`.

## Differences from the original spec

| Original requirement | Today |
|---|---|
| S1: attacks obey only the weapon's cooldown (≥ 1 s) | Kept independent of the action cooldown; replaced by millisecond combo recovery through `player_strike`. |
| S2: dash cooldown 3 s, burst ×3 for 0.4 s | Changed: 0.75 s cooldown, ×5 for 0.2 s (see 037). `DASH_CD_SECS = 2` is still stored but gates nothing |
| S3: event carries `weapon\|damage` | Extended with the critical mark and the player |
| S4: kill event for roamers and raiders | Done for all enemies; raiders were removed with the Capital system |
| S5: range in hexes, 120° cone, no signature change | Replaced by per-weapon shapes and free-angle aiming (037) |
| C1: hold to swing | An option, off by default; otherwise click only, with a 0.5 s remembered press |
| C2: `F` strikes the facing direction | Done |
| C3: visual lunge of 0.22 tile that never moves the player | Changed: a small real movement impulse |
| C4: slow weapons hold their last frame | Changed: the whole clip follows the real strike time |
| C5: 0.3× for about 70 ms | Built: 0.07 s of real time, 0.13 s on strong moments |
| C6: shake on hits and wounds | Changed: only finishers, criticals, wounds, boss deaths and boss roars |
| C7: white trail every 60 ms, fading in 0.25 s | Light blue, every 30 ms, fading in 0.22 s |
| C8: number rises for 0.7 s on hits and kills | 0.85 s arc on hits and wounds; a kill has no separate number |
| C9: bloom pushed toward the target | Blooms on the enemy; pushed only on non-critical bow hits |

## Acceptance criteria

- [x] Strikes ignore the shared action cooldown (`player_strike`; no dedicated test).
- [x] The combo advances, wraps after the finisher and resets when its window lapses (`combo_chains_then_resets`).
- [x] Hit events carry weapon, critical mark, damage and player (`strike_detail_matches_legacy_formats`, `strike_detail_parses_back`).
- [x] Every combat event kind has a client effect (`fx_plan_covers_every_server_event_kind`).
- [x] One press makes one strike, and a press during recovery is remembered for 0.5 s (no test).
- [x] Only strong moments shake the screen (`only_strong_moments_shake_the_screen`).
- [x] Shake can be turned off in Options (setting saved: `settings_survive_a_round_trip`).
- [x] The dodge burst leaves a fading trail (no test).
- [x] Damage numbers show only the local player's hits and wounds (no test).
- [x] Slow motion, shake and wound reactions happen only for the local player's own events (tests in `net/td/fx.rs`).
- [x] Slow motion lasts 70 ms of real time, 130 ms on strong moments (no test).
- [x] The impact bloom appears on the enemy (no test).
- [x] The animation follows the real strike time (no test).
- [x] Holding repeats only with the option on (`holding_strikes_again_only_with_the_option_on`).

## Dúvidas

**D1. O que você deve sentir quando outro jogador luta?**
Hoje a câmera lenta, o tremor, o personagem piscando em vermelho e o aviso "DODGED!"
também disparam com os golpes de outros jogadores, mesmo longe de você.
- a) *(recomendado)* Só os seus golpes, seus ferimentos e suas esquivas mexem com a sua tela. Os dos outros mostram apenas faíscas e som, se estiverem perto.
- b) Igual à opção a, mas a morte de um chefe próximo treme a tela de todos.
- c) Os golpes do seu grupo também contam, mais fracos.

**Resposta:** a). Só a própria luta mexe com a tela; a dos outros mostra faíscas e som, se estiver perto. _(2026-12-23)_

**D2. Quanto deve durar a "congelada" quando você acerta?**
A ideia original era 0,07 segundo. Hoje dura perto de 0,2 segundo e, como dá para bater
cerca de 3 vezes por segundo, o jogo passa boa parte da luta em câmera lenta.
- a) *(recomendado)* Curta (0,07 s) no golpe comum e mais longa só no último golpe do combo, no crítico e na morte.
- b) Voltar a 0,07 s em todos os acertos.
- c) Manter como está.

**Resposta:** a). Curta no golpe comum; mais longa no último golpe do combo, no crítico e na morte. _(2026-12-23)_

**D3. O tremor da tela deve ser mais forte?**
Hoje um acerto comum move a imagem menos de 1 pixel, ou seja, quase não se vê. Uma morte move cerca de 2.
- a) *(recomendado)* Acerto comum quase sem tremor; tremor visível no último golpe do combo, no crítico, ao ser ferido e em chefes.
- b) Aumentar tudo por igual.
- c) Deixar discreto como está.

**Resposta:** a). Tremor visível só nos momentos fortes. _(2026-12-23)_

**D4. Segurar o botão deve continuar atacando?**
Mesma decisão do spec 027: responda em [027, D5](../027-player-combat/spec.md).

**D5. Dá para lutar no celular?**
Hoje os controles de toque têm andar, interagir, mochila, zoom e menu, mas nenhum botão de atacar, esquivar ou usar habilidade.
- a) *(recomendado)* Adicionar atacar, esquivar e as três habilidades, com mira automática no inimigo mais próximo.
- b) Adicionar só atacar e esquivar por enquanto.
- c) Tocar no inimigo para atacar, sem botões novos.
- d) O celular não é prioridade; deixar sem combate.

**Resposta:** a). Atacar, esquivar e as três habilidades, com mira automática no inimigo mais próximo. _(2026-12-23)_

**D6. Armas pesadas devem parecer mais pesadas?**
Hoje machado, picareta e pá demoram mais entre os golpes, mas a animação corre na mesma velocidade das armas leves.
A ideia de segurar o último quadro nunca foi feita.
- a) *(recomendado)* Animação mais lenta nas pesadas, acompanhando o tempo real do golpe, com som e tremor mais fortes.
- b) Só segurar o último quadro, como no plano original.
- c) Deixar igual para todas.

**Resposta:** a). Animação mais lenta nas pesadas, com som e tremor mais fortes. _(2026-12-23)_

**D7. O jogo deve avisar quando a vida está baixa?**
Hoje só os corações pulsam com 30% de vida ou menos. No meio da luta o olhar fica no inimigo, e é fácil morrer sem perceber o perigo.
- a) (recomendado) Bordas da tela avermelhadas e um som baixo de batimento, com opção para desligar.
- b) Só as bordas avermelhadas.
- c) Deixar como está.

**Resposta:**

**D8. Mostrar a XP e o ouro ganhos ao derrotar um inimigo?**
Hoje XP e ouro entram direto, sem nenhum número na tela; só a barra de XP mexe. A recompensa de cada morte passa despercebida.
- a) (recomendado) Um texto pequeno, como "+12 XP · +5 ouro", sobre o inimigo derrotado, somando as mortes seguidas.
- b) Só um registro no canto da tela.
- c) Deixar como está.

**Resposta:**
