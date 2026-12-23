# Spec 027 — Player combat: weapons, attacks, dashes

> **Objective:** the player is a fighter: an equipped weapon, a
> server-decided attack, a dodge with a short invulnerability window, a life
> total, and a clear rule for dying and coming back.

**Status:** Partially implemented (combat, dodge, death and respawn work; the
two weapon-switch keys do not do what they say)
**Reviewed against code:** 2026-12-22

This spec owns the player's **life, death, respawn and combat state**. Exact
swing shapes, combo timing, dodge and stamina numbers belong to
[Spec 037](../037-combat-rebuild/spec.md); the weapon and armour list to
[Spec 033](../033-weapons-armor-matrix/spec.md); enemies to
[Spec 025](../025-enemy-overhaul/spec.md); XP to
[Spec 017](../017-level-progression/spec.md); gold to
[Spec 010](../010-economy/spec.md).

## Current behaviour

### Attacking

- Left click aims at the enemy near the cursor (or at the cursor); `F` attacks
  the way the character faces. Gamepad: X or RT. One press is one strike; there
  is no hold-to-attack. A press made during recovery is buffered for up to 0.5 s.
- The client sends `player_strike(angle)`. The server picks who is hit using
  the shape of the swing (cone, line or bow line), checks that no house wall is
  in the way, applies the damage at once and starts the recovery time.
- Three consecutive strikes form a combo whose third hit is stronger, pushes
  harder and can interrupt an enemy that is preparing an attack.
- Damage uses weapon + equipped gear, combo step, critical chance, weapon
  mastery, a bonus while the enemy is recovering, and a penalty against enemies
  more than 2 levels above the player. Striking with no stamina still works but
  is weaker.
- The bow spends 1 Arrow per shot, whether or not it hits. With no arrows the
  shot is refused with a message.
- `Q`, `E` and `R` (or right click) use the equipped skills through
  `use_skill`. These are separate from the basic attack.
- Players cannot damage each other.

### Weapons

- There are 71 weapon entries: Fists plus 7 families in 10 materials (Spec 033).
- A weapon is a `gear` item with its own rarity and stats, crafted at a station
  or dropped by an enemy. One is equipped at a time. Switching is free and
  instant, but gear more than 2 levels above the player is refused.
- Weapons are equipped from the backpack or by selecting their hotbar slot.
- `C` ("Trocar de arma", also L3 on the gamepad) and `V` ("Arma do próximo
  nível") still use an old five-weapon list. Today `C` only **unequips** the
  current weapon. `V` asks for the weapon whose number is one higher, only up to
  number 5 (the swords from Wood to Platinum), and works only if the player
  already owns it.
- Arrows are crafted at the Workbench: "Flechas" gives 6, "Flechas de osso"
  gives 8 (recipes in [Spec 022](../022-crafting/spec.md)). Picking up a bow from
  the ground also gives 20 arrows.

### Dodge

- `Space` (gamepad B) calls `player_dash`. The character bursts for 0.2 s at
  5× base speed (about 10 world units) in the walking direction, or the facing
  direction when standing still. It cancels the current swing and leaves a
  trail of ghost images.
- The dodge costs stamina and has its own cooldown. During the invulnerability
  window every enemy hit is ignored. Numbers in Spec 037.

### Life

- Maximum HP = `80 + 10 × level + HP from equipped gear and quest perks`
  (level 1 = 90 before gear).
- Damage taken = enemy damage, raised when the enemy is more than 2 levels
  above the player, minus total defense, never below 1.
- Being hit marks the player as in combat for 20 s. Outside combat the player
  recovers 2 HP per second, or 6 HP per second while rested.
- At login, a living player also recovers HP for the time away, calculated at
  8 HP per second.
- Poison lasts 6 s after a hit from a poisonous enemy. It stops regeneration
  and drains 2% of maximum HP each second (at least 1), but never below 1 HP.
- Inside a village the player takes no damage from enemies and is not targeted.
- HP is shown as hearts, which beat at 30% or less and turn green when poisoned.

### Death and respawn

- At 0 HP the screen darkens, shows "Você caiu." and counts down. The wait is
  **10 s**, or **25 s** when the player is in a party.
- During those 25 s a party member within 2.6 units can revive the player with
  35% of maximum HP and 5 s of protection.
- Death drops **half of every stack of materials and consumables** (rounded
  down, so a single unit is never lost) on the ground. Only the player and their
  party can collect it for 120 s, then anyone can; it disappears after 600 s.
  Gear, gold and XP are not lost.
- The player returns with full HP and 60 s of protection, at the first place
  that applies:
  1. beside their bed, if it is the last place they rested and its room is still
     a valid home;
  2. at the campfire where they last rested, if it still exists;
  3. at the last safe place remembered by the server, or at a village when that
     place is inside one, or when a village is within 64 tiles of the death and
     closer than the remembered place.
- A place is remembered automatically when the zone suits the player's level
  and 8 s have passed since the combat mark ended. It is not updated while a
  campfire is bound.
- During protection enemies do not target or hit the player. It ends early when
  the player attacks, dodges or uses a skill.

### Enemies met while exploring

- Enemies appear 45 to 85 units from living online players, with kinds chosen
  by biome and level by zone, in groups of 1 to 3. Elites and Big Slimes are
  rare. Rules and behaviour are in Spec 025.
- An enemy that is hit turns on its attacker for 20 s, renewed by each hit.
- Loot falls on the ground, reserved for the killer and their party for 20 s,
  and lasts 180 s. XP and gold go directly to the killer and are shared with
  party members within 40 units.

## Where it lives

- `crates/idlecore-core/src/player_combat.rs`: `player_max_hp`, `weapons`,
  `heading_index`, respawn, protection and dash constants.
- `crates/idlecore-core/src/action_combat.rs`: `combo_swing`, `hit_damage`,
  `shape_hits`.
- `crates/idlecore-server/src/combat/attack.rs`: `player_strike`,
  `resolve_swing_at`, `player_dash`, `equip_weapon`.
- `crates/idlecore-server/src/combat/vitals.rs`: `player_pass`,
  `remember_safe_spot`, `respawn_tile`, `offline_regen`.
- `crates/idlecore-server/src/roam.rs`: `hurt_player`, `on_player_hit`,
  `spawner_pass`.
- `crates/idlecore-server/src/loot.rs`: `equip`, `refresh_stats`,
  `drop_on_death`, `on_roamer_kill`.
- `crates/idlecore-server/src/party.rs`: `revive`.
- `crates/idlecore-server/src/reducers/combat.rs`: reducers.
- `crates/idlecore-client/src/net/td/combat_hud.rs`: `td_combat_input`,
  `fire_player_strike`, death screen.
- `crates/idlecore-client/src/plugins/player.rs`: dodge input and movement.
- `crates/idlecore-client/src/inventory/equip.rs`:
  `auto_equip_weapon_on_select`.
- `crates/idlecore-client/src/status_hud.rs` (hearts) and
  `crates/idlecore-client/src/pad/bindings.rs` (gamepad).

Left in code but not used by this game client:

- `Player.weapons_owned`, always 0. The `gear` table replaced it.
- The `ROAMER_*` constants, `roamer_wander_dir`, `ARROW_COST` and
  `ARROW_BATCH_CAP` in `player_combat.rs`: rules exist in core, not wired.

## Differences from the original spec

| Original | Today |
|---|---|
| 5 weapons (Club, Spear, Stone Sword, Iron Blade, later Bow) | Replaced by 71 entries, with rarity and stats per item |
| First equip buys the weapon; ownership kept in a bitmask | Replaced by crafted or dropped `gear` items |
| `C` cycles owned weapons, `V` buys the next | Keys remain on the old list; `C` only unequips |
| `craft_arrows`, batches up to 32, 2 Wood + 1 Stone each | Dropped; arrows are normal Workbench recipes |
| 8-direction attack on the nearest enemy, 1 to 3 hexes | Replaced by free aim with swing shapes and a combo |
| An empty bow shot does not spend an arrow | Changed: every shot spends one |
| Dash: 6 s cooldown, 0.4 s, 3× speed, no stamina | Changed: 0.2 s, 5× speed, costs stamina, short cooldown |
| 2 HP per second out of combat | Kept; rested, offline and poison rules added |
| Death: 10 s, return to the capital, nothing lost | 10 s or 25 s, return to bed, campfire, safe place or village, lose half of each stack |
| Slime packs of 2–4, at most 6 packs, 300 s lifetime | Replaced by enemies chosen by biome and level |
| Drops go straight to the inventory, fixed 50 XP | Ground loot; XP by level, shared with the party |
| Raiders, towers, traps and capital XP | Removed with the Capital system |
| Stamina for the dash and ranged weapons were non-goals | Both exist |
| PvP out of scope | Still not built |
| A bow draw and release pose tuned to its range | No dedicated work found; the bow uses its attack sheet and a projectile effect |

## Acceptance criteria

Tests are named where they exist; they were not run in this review.

- [x] Maximum HP follows `80 + 10 × level` (`max_hp_grows_ten_per_level`) plus
      gear HP (`max_hp_of`).
- [x] The server refuses attacks from a dead player or during recovery.
- [x] The bow needs and spends arrows.
- [x] The dodge ignores enemy hits during its window (`hurt_player`).
- [x] A death wait ends in a respawn
      (`respawn_due_only_after_death_timer_runs_out`).
- [x] Protected players and players in a village are not targeted
      (`crowd_finds_players_across_bucket_edges`,
      `enemies_never_target_someone_inside_a_village`).
- [x] Death drops half of each stack and keeps gear (no test found for
      `drop_on_death`).
- [x] A party member can revive a fallen player.
- [ ] The weapon-switch keys go through the weapons the player owns.
- [ ] HP recovers at the same rate online and offline (today 2 and 8 per
      second).

## Dúvidas

**D1. O que as teclas de trocar de arma devem fazer?**
Hoje a tecla `C` ("Trocar de arma") só desequipa a arma e deixa você de mãos
vazias. A `V` ("Arma do próximo nível") só funciona com as cinco primeiras
espadas, e só se você já tiver a próxima.
- a) (recomendado) `C` alterna entre as armas que estão na barra rápida, e a `V` deixa de existir.
- b) `C` alterna entre todas as armas da mochila, e a `V` equipa a mais forte.
- c) Remover as duas teclas e trocar de arma só pela barra rápida.

**Resposta:** _(aguardando)_

**D2. A perda ao morrer está no ponto certo?**
Hoje metade de cada pilha de materiais e consumíveis cai no chão. Você tem
2 minutos para buscar antes que outros possam pegar, e tudo some em 10 minutos.
Equipamento, ouro e XP ficam com você.
- a) (recomendado) Manter como está.
- b) Perder menos (por exemplo, um quarto) nos primeiros níveis e metade depois.
- c) Não perder nada, como era na ideia original.

**Resposta:** _(aguardando)_

**D3. Quanta vida o jogador deve recuperar enquanto está desconectado?**
Hoje a recuperação é de 2 pontos por segundo jogando e de 8 por segundo
desconectado. Sair e voltar cura quatro vezes mais rápido, mesmo se você sair no
meio de uma luta.
- a) (recomendado) Usar 2 por segundo nos dois casos e só começar a contar depois que o combate terminaria.
- b) Manter a cura rápida desconectado, mas não para quem saiu em combate.
- c) Manter como está.

**Resposta:** _(aguardando)_

**D4. Quem está em grupo deve sempre esperar 25 segundos ao morrer?**
Hoje basta estar em um grupo para a espera passar de 10 para 25 segundos, mesmo
que os colegas estejam longe ou desconectados e ninguém possa reviver você.
- a) (recomendado) Esperar 25 segundos só se houver um colega vivo por perto; senão, 10.
- b) Manter 25 segundos, com um botão para desistir e voltar antes.
- c) Manter como está.

**Resposta:** _(aguardando)_

**D5. Segurar o botão deve continuar atacando?**
Hoje cada ataque exige um novo clique ou aperto. Repetir ao segurar já foi testado e retirado porque parecia
uma metralhadora, mas o combate mudou desde então: há combo, fôlego e uma pequena parada a cada golpe.
- a) (recomendado) Manter um clique por golpe e oferecer "segurar para atacar" como opção desligada, útil para quem cansa a mão.
- b) Manter só o clique.
- c) Ligar para todos, no ritmo da arma.

**Resposta:** _(aguardando)_

**D6. Vai existir combate entre jogadores?**
Hoje um jogador não consegue ferir outro em nenhum lugar.
- a) (recomendado) Não; o jogo segue cooperativo.
- b) Sim, só em duelos aceitos pelos dois.
- c) Sim, em áreas específicas do mapa.

**Resposta:** _(aguardando)_
