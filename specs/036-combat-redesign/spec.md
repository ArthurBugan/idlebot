# Spec 036 — Complete combat redesign: THE BEAT

> **Objective:** every enemy strike is announced before it lands, and the
> player's skill is reacting to it: hit in the gaps, dodge, or walk out.

**Status:** Superseded — the idea is live, but the 1-second "beat" machine this
spec designed is gone. Player combat, strike timing, dodge and stamina are now
described by [Spec 037](../037-combat-rebuild/spec.md); enemy species, AI and
bosses by [Spec 025](../025-enemy-overhaul/spec.md).
**Reviewed against code:** 2026-12-22

## Current behaviour

What survives of this spec, as it works today.

**Announced strikes**
- Enemies have no continuous damage aura. An attack is wind-up → one hit check →
  recovery, driven by `ai_state` and `state_until_ms`, processed every 250 ms.
- During the wind-up the danger area (circle, cone, line or ring; bosses also
  use donut and cross) is drawn on the ground and fills up, and the enemy blinks
  faster as the hit approaches. A `mob_wind` event is also emitted.
- The hit lands only on players inside that area at the end, with a clear line
  (house walls block). Walking out means no damage.
- The aim follows the target for the first 40% of the wind-up, then locks.
- Wind-up length is per species and shortens with enemy level. Values: Spec 037.
- Other telegraphed damage exists apart from the strike: delayed blasts and
  boss rain. Two sources tick instead: spore/pool clouds (once per second) and
  poison (from "Venenoso" elites).

**Dodge**
- Space, or B on the gamepad: a short burst in the movement direction (facing
  direction when idle), with a server-side invulnerability window, a cooldown
  and a stamina cost. Values: Spec 037.
- A strike dodged this way deals 0 and emits `player_dodge`, shown as a grey
  "DODGED!". The burst leaves blue ghosts. The HUD has an "Esquiva" chip with
  the cooldown.
- The touch controls have no dodge button and no attack button.

**Player strikes**
- A swing hits every enemy inside its shape, each for full damage. There is no
  cap of victims. Exception: the bow's first two combo steps hit one target;
  its third step can hit several.
- Every weapon pushes enemies back. The third combo step pushes much harder and
  interrupts the wind-up of enemies that can be interrupted; elites and the Big
  Slime are pushed less, rooted plants not at all.
- Hitting an enemy during its recovery deals ×1.5.
- One click is one swing. A click made too early is kept for 0.5 s.

**When the player is hit**
- Damage minus defence, minimum 1. The player is not pushed.
- Feedback: red number, camera shake 0.3, hit-stop 0.05 s, red flash.

**Enemy roles**
- Species map to 8 behaviour families (hopper, ambusher, lancer, archer, bomber,
  spore, turret, brute). See Spec 025.

**Roaming Big Slime**
- Always telegraphs a splash at the target's position. It cannot be interrupted.
- Every second strike it calls one Slime, up to 2 alive.
- At 30% life or less the attack area is 1.3× larger and wind-up and recovery
  take 80% of the time. Damage does not change.
- Site bosses and the world boss use their own three-phase kits (Spec 025).

**Leftovers of the original design**
- Database columns `mob.next_strike_at` and `mob.next_strike_ms` are always 0.
  `mob.beat_count` is still used, to time summons.
- `combat_clock::{WINDUP_MS, DODGE_IFRAME_MS, DODGE_CD_MS}` do not drive the
  game; only tests read them. `player.dash_cd_until` is written but not checked.

## Where it lives

| Topic | Code |
|---|---|
| Attack shapes, enemy attack profiles, combo | `crates/idlecore-core/src/action_combat.rs` (`shape_hits`, `mob_profile`, `enraged_attack`, `combo_swing`) |
| Behaviour families | `crates/idlecore-core/src/mob_ai.rs` (`family`, `decide`) |
| Boss kits | `crates/idlecore-core/src/boss_kit.rs` |
| Event names | `crates/idlecore-core/src/combat_event.rs` |
| Wind-up, dodge check, push | `crates/idlecore-server/src/roam.rs` (`start_windup`, `hurt_player`, `on_player_hit`) |
| Strike resolution, summons | `crates/idlecore-server/src/hunt/mod.rs` (`strike`, `hit_area`, `track`), `hunt/boss.rs`, `hunt/hazard.rs` |
| Player strike, dodge | `crates/idlecore-server/src/combat/attack.rs` (`player_strike`, `player_dash`) |
| Danger areas and damage numbers | `crates/idlecore-client/src/net/telegraph.rs` |
| Enemy pose, shake, "DODGED!" | `crates/idlecore-client/src/net/td/fx.rs` |
| Input | `crates/idlecore-client/src/net/td/combat_hud.rs`, `plugins/player.rs`, `pad/bindings.rs`, `touch.rs` |

## Differences from the original spec

| Original requirement | Today |
|---|---|
| Fight on a 1 s tick with `next_strike_at` | Changed: 250 ms steps with `ai_state` / `state_until_ms` |
| Fixed strike period per species (3–7 beats) | Dropped: wind-up, recovery and rest times per species, level and family |
| Wind-up exactly one beat (1 s) | Changed: varies by species and level |
| Strike damage = `dps × 2`, minimum 4 | Changed: scales with enemy level and an attack multiplier |
| Player pushed one tile when hit | Dropped: no push |
| Dodge: 1 s invulnerable, 2 s cooldown, ×3 speed for 0.6 s, free | Changed: other values, and it costs stamina |
| Mobile dodge button | Never built |
| Cone: 3 victims at most, half damage to side targets | Dropped: full damage to every target |
| Only Axe, Pickaxe and Shovel push | Changed: all push |
| No combos, no special attacks | Reversed: 3-step combo and Q/E/R skills exist |
| Click kept for 0.9 s | Changed: 0.5 s |
| Biter lunges on strike | Changed: only sprout slimes and the Spear Goblin lunge |
| Archer steps back after shooting | Changed: keeps its distance continuously |
| Bomber splash damages structures | Dropped with the structures |
| Big Slime: slam ×3 (×4 enraged), summons, enrage | Changed: enrage affects area and speed, not damage |
| Raid waves, siege rules, capital levels L1–L5 | Removed with the capital system |
| Optional visual for an enemy miss (`mob_whiff`) | Never built |
| Balance targets and playtest checklist | Not confirmed: no result is recorded, and the targets refer to waves that no longer exist |

## Acceptance criteria

Confirmed by reading the code; the tests named here were not run.

- [x] Enemy strikes are discrete and announced; leaving the area avoids them
  (`shapes_hit_what_they_cover`, `profiles_have_sane_windows`).
- [x] Dodging in the invulnerability window cancels the damage and emits
  `player_dodge` (`hurt_player`; no direct test).
- [x] `mob_wind` and `player_dodge` have a visual
  (`fx_plan_covers_every_server_event_kind`).
- [x] Big Slime enrages at 30% life (`bosses_enrage_at_a_third_of_their_life`)
  and keeps at most 2 summoned Slimes (no direct test).
- [x] Every species has a behaviour family
  (`every_roster_enemy_has_a_family_and_reaches_its_target`).
- [ ] An attack limits victims to 3 and halves side damage.
- [ ] Only heavy weapons push.
- [ ] The player is pushed when hit.
- [ ] Dodge button on touch screens.
- [ ] Balance checked in a recorded playtest.

## Dúvidas

**D1. Podemos aposentar este spec e manter só o 037 para o combate?**
Hoje os dois falam do mesmo assunto, e o 037 é o que descreve os valores atuais.
- a) (recomendado) Sim: este vira só histórico, e o que você aprovar abaixo passa para o 037.
- b) Não: manter os dois.

**Resposta:** _(aguardando)_

**D2. O jogo deve ter botões de atacar e esquivar na tela do celular?**
Mesma decisão do spec 034: responda em [034, D5](../034-combat-game-feel/spec.md).

**D3. O jogador deve ser empurrado quando leva um golpe?**
Hoje ele perde vida e a tela treme, mas ele não sai do lugar.
- a) (recomendado) Só em golpes pesados, como os de chefes e elites.
- b) Em todo golpe, como no plano original.
- c) Nunca, como hoje.

**Resposta:** _(aguardando)_

**D4. Um golpe que pega vários inimigos deve causar dano total em todos?**
Hoje sim, sem limite de inimigos. O plano original era no máximo 3 inimigos, com metade do dano nos secundários.
- a) (recomendado) Manter como hoje: juntar inimigos e acertar todos é divertido.
- b) Voltar ao limite de 3, com metade do dano nos secundários.
- c) Sem limite, mas com dano menor nos secundários.

**Resposta:** _(aguardando)_

**D5. Armas pesadas devem empurrar mais do que as leves?**
Hoje todas empurram, e o que conta é o terceiro golpe da sequência. No plano original, só machado, picareta e pá empurravam.
- a) (recomendado) Todas empurram, mas as pesadas empurram mais.
- b) Manter como hoje.
- c) Só as pesadas empurram.

**Resposta:** _(aguardando)_

**D6. O que fazer com o ataque antigo, que só o cliente Godot usa?**
Mesma decisão do spec 021: responda em [021, D3](../021-server-protocol/spec.md).
