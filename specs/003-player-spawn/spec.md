# Spec 003: Player Spawn and WASD Movement

> **Objective:** Put each player in a sensible place in the world and let them walk around it smoothly, with other players seeing them move.

**Status:** Implemented
**Reviewed against code:** 2026-12-25

Spawning and walking work. On foot the player swims; boats cross water faster ([006](../006-vehicles/spec.md)).

## Current behaviour

### First spawn
- A new player starts on the plaza of one of six fixed villages: Vale do Trigo (North America), Pouso da Garça (South America), Campo Sereno (Europe), Acácia Alta (Africa), Passo do Vento (Asia), Terra Rubra (Oceania). The player does not choose.
- The server picks the village with the most online players within 48 tiles, among villages holding fewer than 12. On a tie, the first in the list wins, so an empty server sends newcomers to Vale do Trigo. If all are at 12 or more, the least crowded one is used. Bots do not count.
- Inside the village it takes a free plaza spot at least 2.5 units from other players. If none is free, it takes the roomiest one.
- The player starts at level 1 with 100 gold, and that spot becomes the first respawn point.

### Returning
- Login puts the player back at the last saved position. HP recovers for the time spent offline.
- A player whose saved position is in water while riding the Horse is moved to a fixed land tile near longitude -90, latitude 45.5.
- Login itself is described in [spec 014](../014-player-identity/spec.md).

### After death
- The wait is 10 s, or 25 s when the player is in a party.
- The player wakes at the first of these that applies:
  1. A bound bed in a valid home.
  2. The bound campfire.
  3. A village: the one containing the last safe spot, or one within 64 tiles of the place of death that is closer than that spot.
  4. The last safe spot: a tile of low enough level where the player was out of combat (saved from 8 s after hostility ends).
- They return with full HP and 60 s of grace. Combat rules: [spec 037](../037-combat-rebuild/spec.md).

### Movement
- Default keys are WASD, rebindable in the options menu; the arrow keys also work. The touch joystick and the gamepad left stick also move the player, and a partial push walks slower.
- Direction is fixed to the screen: up is always north. The camera does not rotate; it follows the player smoothly and jumps when more than 50 units away.
- Speed = 10 units/s x vehicle multiplier, x2 while sprinting. One unit is about 1.1 m; a tile is 17.32 units wide.
- Sprint is Shift, the joystick pushed to 95% or more, or the gamepad left trigger (LT/L2). It costs stamina (spec 037).
- Speed eases in and out instead of changing instantly. Attacks briefly block walking input; death stops the player.
- Dodge is a 0.2 s burst at 50 units/s, whatever the vehicle.
- Mount multipliers: Horse 2, Boat 4 (only on water). Both are sold by the village Mercador. Details: [spec 006](../006-vehicles/spec.md).
- On foot and on the Horse, terrain changes speed a little: mountain 0.9, tropical rainforest 0.92, city 1.08 ([002](../002-world-map/spec.md)).

### Obstacles and the edge of the world
- The player stops at visible tree trunks and blocking house or village pieces, sliding along them when one axis is free. Only the Horse stops at water.
- **Swimming.** On foot the player enters rivers, lakes and the sea and swims at 0.6x the walking speed. Sprinting works and spends stamina as on land. There is no drowning. While swimming the player cannot attack, use skills, dodge, fish, mount the Horse or gather; eating and boarding the Boat work. Enemies do not follow into water. The place to return to after death is never recorded in water. Logging out while swimming keeps the player there.
- Swimming has its own animation for the five characters (strokes while moving, floating when still), splashes and sound, for the player and for others nearby. Armour is not drawn on it, since only head and arms are above water.
- The server refuses the same obstacles on its own: a step into a blocking piece, or into water on the Horse, stops, or goes around it when there is a short way. Someone already inside a blocked slot can always walk out. Dead players do not move.
- Positions stay inside the map rectangle (the whole Earth; there is no wrap-around from east to west).

### Network
- The client moves its own character immediately, then sends its position at most every 0.1 s while moving and about every 0.5 s when still.
- The server saves position and tile on each report, and prepares the surrounding tiles when the tile changes.
- After a respawn, shrine travel or other jump of more than 30 units, the client moves the character to the server position.
- A player is marked offline on disconnect, or after more than 90 s without contact when another player's heartbeat (every 30 s) runs the check.
- Other players are drawn gliding between reports, everywhere in the 14-tile area received by the client, which is more than fits on the screen. They disappear when they go farther or leave the game. Multiplayer scope: [spec 018](../018-multiplayer/spec.md).

## Where it lives
- `crates/idlecore-server/src/player.rs`: `login`, `resolve_login`, `new_player`, `update_hex`, `logout`
- `crates/idlecore-server/src/villages.rs`: `first_spot`, `respawn_spot`
- `crates/idlecore-core/src/villages.rs`: `VILLAGES`, `choose_start`, `crowds`, `arrival_spot`, `respawn_village`
- `crates/idlecore-server/src/combat/vitals.rs`: `player_pass`, `remember_safe_spot`, `respawn_tile`
- `crates/idlecore-server/src/housing.rs`: `home_spawn`
- `crates/idlecore-server/src/movement.rs`: `move_player`, `heartbeat`; reducers in `reducers/session.rs`
- `crates/idlecore-core/src/player.rs`: `BASE_SPEED`
- `crates/idlecore-client/src/plugins/player.rs`: `player_movement`, `step_velocity`, `walkable_at`
- `crates/idlecore-client/src/plugins/camera.rs`: `follow_camera`
- `crates/idlecore-client/src/net/plugin/sync.rs`: `sync_player_position`
- `crates/idlecore-client/src/net/plugin/remote.rs`: `sync_remote_players`, `animate_remote_markers`
- `crates/idlecore-client/src/places/travel.rs`: `snap_after_jump`
- `crates/idlecore-client/src/pad/`, `touch.rs`, `settings/keys.rs`: other inputs and key rebinding


## Differences from the original spec

| Original | Today |
|---|---|
| Spawn at the nearest empty hex | Changed: free spot on a village plaza; the old rule exists in core, not wired |
| Base speed 10 m/s | 10 units/s, about 11 m/s; sprint added |
| Direction based on camera angle | Dropped: the camera does not rotate, so directions follow the screen |
| Vehicle multipliers 2x-10x | Changed: only the Horse (2x) and the Boat (4x) remain |
| Boundary collision at the grid edge | Built: positions are clamped to the map; water, trees and buildings also block |
| Smooth movement | Built for the own player and for others |
| Network-synced movement | Built: others are seen within the 14-tile area received |
| Input latency < 100 ms, 60 fps | Own movement does not wait for the server; neither target is measured by a test |

## Acceptance criteria
- [x] A new player starts on a free village spot (`newcomers_gather_until_a_village_is_crowded`, `arrivals_are_free_and_apart`)
- [x] A returning player continues from the saved position (code read; no dedicated test)
- [x] Respawn prefers a village only when it is closer (`a_village_takes_over_the_respawn_only_when_it_is_closer`)
- [x] Walking speeds up and stops smoothly (`velocity_accelerates_toward_commanded_speed`, `velocity_snaps_to_zero_after_release`)
- [x] Vehicle and sprint multipliers apply (`test_vehicle_type_speed_multipliers`, `sprint_cap_doubles_only_with_stamina`)
- [x] Positions stay inside the map (clamp in `move_player`; no dedicated test)
- [x] Position reports are sent at the intended rate (`move_due_waits_for_interval_and_real_motion`)
- [x] Nearby players are visible and up to date while you walk (`people_show_up_around_you_in_every_direction_and_leave_when_gone`)
- [x] The Boat can cross water
- [x] The player on foot swims in lakes and in the sea (`only_people_on_foot_swim_and_only_in_water`, `swimming_is_the_slowest_way_and_only_the_horse_refuses_water`; seen on a test server, 2026-12-24)

## Dúvidas

**D1. O jogador novo deve escolher onde começa?**
Hoje o servidor escolhe a vila: junta os novatos na mais movimentada, até 12 pessoas por perto.
- a) Manter automático (recomendado: o novato encontra gente logo no início).
- b) Deixar escolher entre as seis vilas.
- c) Automático, mas quem é convidado por um amigo começa na vila dele.

**Resposta:** a). Automático, na vila com mais gente. _(2026-12-23)_

**D2. Barco e avião devem atravessar a água?**
Mesma decisão do spec 006: responda em [006, D1](../006-vehicles/spec.md).

**D3. Até que distância você quer ver outros jogadores?**
Hoje o limite é de 3 quadrados do mapa (uns 58 metros), contando de onde você está.
- a) Mostrar todos os que cabem na tela (recomendado).
- b) Manter 3 quadrados.

**Resposta:** a). Mostrar todos os que cabem na tela. _(2026-12-23)_
