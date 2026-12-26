# Spec 030 — Click-to-strike + polish pass (weapon scale, labels, select fix)

> **Objective:** left-click in the world is the player's basic attack: it strikes toward the cursor with the equipped weapon and plays that weapon's animation.

**Status:** Partially implemented. Click-to-strike and the animations work; the building labels and building selection from the original spec were removed with the tower-defence system.

**Reviewed against code:** 2026-12-25

This spec owns the *input and presentation* of the basic attack in the Bevy client. Damage, hit shapes, combo, cooldowns, stamina and dodge belong to [037](../037-combat-rebuild/spec.md); the weapon list belongs to [033](../033-weapons-armor-matrix/spec.md).

## Current behaviour

### What triggers a basic attack

| Input | Aim |
|---|---|
| Left mouse click | Toward the cursor, with a small snap to enemies (below) |
| `F` ("Atacar", can be rebound in the options) | The direction the character is facing |
| Gamepad X/□ or RT/R2 | Sends a left click; the cursor is placed by the pad (below) |

One press is one attack. Holding the button repeats it only when "Segurar para atacar" is on in Options (off by default; [027](../027-player-combat/spec.md)).

A left click does **not** attack when: the player is logged out or dead, the command panel is open, house building is active, the cursor is over any interactive widget (the options menu covers the whole screen, so it counts), or the cursor is over the minimap square. `F` is stopped by logged out, dead, typing a name, options menu open, house building and the command panel.

A click while the world map is open is not excluded: it marks the map and also strikes.

### Aim

- The client looks for the enemy nearest to the cursor. If it is less than **2.4** units from the cursor, and no farther from the player than `range_hexes x TILE_SIZE x 1.6 + TILE_SIZE` (`TILE_SIZE` = 17.32), the strike points at that enemy. Otherwise it points at the clicked spot.
- The character turns to that angle. Only the angle is sent (`player_strike(angle)`); the server decides who is hit.
- Gamepad: the cursor sits ahead of the character, or where the right stick points. While attacking, aim help picks an enemy within `range_hexes x TILE_SIZE x 1.6`, inside 0.35 rad of the right stick; with the stick at rest, inside 1.3 rad of the facing, or anywhere within 7 units.

### Pressing during the previous strike

The press is kept and fires as soon as the weapon is ready, for up to **0.5 s**. A newer press replaces the kept one; a dodge clears it.

### What one strike does on the client

1. A weapon with ammo and none in the bag: no strike, and the message "Sem Arrows! Crie na forja [G] ou troque de arma na hotbar." at most every 1.5 s (the item name comes from the ammo constant).
2. Plays the swing sound and the weapon animation, draws the swing area, and pushes the character forward with a small lunge (`LUNGE_IMPULSE` = 6.0).
3. Predicts combo step, cooldown and movement lock; the server row corrects them.
4. With a non-ranged weapon and a scenery tree in front and in reach, also sends `chop_scenery`. Yields are in [022](../022-crafting/spec.md).

### Animation

- Each weapon kind has its own sheet, sliced into 8 directions, at **0.07 s** per frame (`ATTACK_FRAME_TIME`). It plays once, then returns to idle/walk/run. A new strike restarts it.
- Full length: sword 10 frames (0.70 s), bow 7 (0.49 s), axe, sickle, pickaxe and hoe 6 (0.42 s), shovel and fists 5 (0.35 s). Fists use `Throwing_items.png`.
- Striking on the horse dismounts it first ([006](../006-vehicles/spec.md)). On the boat or while swimming the strike is refused with a message.
- Other players are seen attacking too: their clip starts when their replicated `attack_cd_until_ms` moves forward. It plays in the direction of the strike or skill, which the server keeps in `player.strike_angle`; a direction that is not a number is refused.

### Other clicks in the world

- Left-click never teleports. On the world map it marks a place or selects an icon ([009](../009-minimap/spec.md)); travel is between shrines ([008](../008-teleport/spec.md)).
- Clicking a workbench also asks the server to pick it up (`gather_object`), in addition to striking.
- Right-click on the ground, `Q`, `E` and `R` are skills (037). Right-click uses a skill only outside the world map.

### Changing weapon

- Moving the hotbar selection to a weapon equips it: a specific gear piece through `equip_gear`, otherwise by weapon id through `equip_weapon`. Selecting something else keeps the current weapon.
- `C` ("Trocar de arma") goes to the next weapon in the quick bar.
- No weapon sprite is drawn in the character's hand; the attack sheet shows the weapon.

### Not covered

- Touch: attack, dodge and skill buttons aimed at the nearest enemy in reach, described in [029](../029-ui-panel-unification/spec.md) and [034](../034-combat-game-feel/spec.md).

## Where it lives

- `crates/idlecore-client/src/net/td/combat_hud.rs`: `td_combat_input`, `fire_player_strike`, `out_of_ammo`, `next_owned_tier`
- `crates/idlecore-client/src/skins/`: `mod.rs` (`ATTACK_FRAME_TIME`, `AttackAnim`, `sheet_paths`), `action.rs` (`of_weapon`, `frames_of`), `animate.rs` (`start_attack`, `consume_lunge`), `remote.rs` (`animate_remote_skins`)
- `crates/idlecore-client/src/net/plugin/remote.rs`: starts other players' attack clip
- `crates/idlecore-client/src/net/plugin/interact.rs`: `scenery_tree_in_swing`
- `crates/idlecore-client/src/inventory/`: `equip.rs` (`auto_equip_weapon_on_select`), `interact.rs` (`handle_world_click`)
- `crates/idlecore-client/src/pad/`: `bindings.rs` (`act`), `mod.rs` (`aim_world`), `nav.rs` (`assist`)
- `crates/idlecore-client/src/minimap.rs`: `cursor_on_minimap`
- `crates/idlecore-server/src/combat/attack.rs`: `player_strike`, `equip_weapon`

## Differences from the original spec

| Original | Today |
|---|---|
| Left-click strikes an enemy or the clicked ground | Kept; free angle instead of a facing arc |
| Clicking a building selects it and does not attack (`td_structure_pick`) | Removed with the tower-defence buildings |
| World left-click / double-click teleport deleted | Kept deleted |
| Minimap click, double-click and HUD button teleport to a hex | Replaced by shrine travel; `try_send_teleport` remains, but nothing sets `selected_hex` |
| Only sword and bow clips; every melee weapon uses the sword | Changed: one sheet per weapon kind |
| Fist-only clip (open task) | Built with `Throwing_items.png` |
| Other players do not play the attack clip (open task) | Built, facing the strike |
| Weapon-in-hand sprite resized to 10 units | Dropped: the sprite was removed |
| Hotbar selection equips the weapon | Kept, extended to individual gear pieces |
| Smaller building level pip and nameplate | Removed with the buildings |

## Acceptance criteria

- [x] Left-click on an enemy or on the ground sends one strike in that direction (`td_combat_input`; no test)
- [x] Clicks on widgets, the minimap, with the command panel open or while building do not strike (`td_combat_input`; no test)
- [ ] Clicks on the open world map do not strike
- [x] Left-click never teleports (no caller in the click path)
- [x] A press during a strike is kept for up to 0.5 s (`td_combat_input`; no test)
- [x] Each weapon kind plays its own one-shot clip (`AttackAnim::of_weapon`; sheet paths in `skins/asset_paths.rs` tests)
- [x] Other players' attacks are animated (`animate_remote_skins`; no test)
- [x] Other players' attacks face the direction of the strike (`a_strike_direction_is_kept_inside_one_turn`; the drawing has no test)
- [x] Both gamepad attack buttons act as one click (`attack_and_trigger_share_one_click`)
- [x] Gamepad aim help respects range and stick (`aim_help_picks_the_enemy_ahead_and_respects_the_stick`)
- [x] Selecting a weapon in the hotbar equips it (`auto_equip_weapon_on_select`; no test)
- [x] `C` cycles through the weapons in the quick bar (`the_weapon_key_walks_the_quick_bar`)

## Dúvidas

**D1. Segurar o botão do mouse deve continuar atacando?**
Mesma decisão do spec 027: responda em [027, D5](../027-player-combat/spec.md).

**D2. Como se ataca no celular?**
Mesma decisão do spec 034: responda em [034, D5](../034-combat-game-feel/spec.md).

**D3. O que as teclas `C` e `V` devem fazer?**
Mesma decisão do spec 027: responda em [027, D1](../027-player-combat/spec.md).

**D4. Clicar na bancada deve recolher a bancada?**
Mesma decisão do spec 022: responda em [022, D3](../022-crafting/spec.md).

**D5. Os outros jogadores devem aparecer virados para onde atacam?**
Hoje você vê o golpe deles, mas virado para o lado em que andaram por último. Corrigir exige que o servidor guarde a direção do golpe.
- (Recomendado) Sim, guardar a direção; ajuda a entender a luta em grupo.
- Não, manter como está.

**Resposta:** Sim, guardar a direção do golpe. _(2026-12-24)_
