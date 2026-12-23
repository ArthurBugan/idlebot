# Spec 003: Player Spawn and WASD Movement

> **Objective:** Put each player in a sensible place in the world and let them walk around it smoothly, with other players seeing them move.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-22

Spawning and walking work. Partial because other players stop being shown correctly once you walk away from where you entered, and boats and planes cannot cross water.

## Current behaviour

### First spawn
- A new player starts on the plaza of one of six fixed villages: Vale do Trigo (North America), Pouso da Garça (South America), Campo Sereno (Europe), Acácia Alta (Africa), Passo do Vento (Asia), Terra Rubra (Oceania). The player does not choose.
- The server picks the village with the most online players within 48 tiles, among villages holding fewer than 12. On a tie, the first in the list wins, so an empty server sends newcomers to Vale do Trigo. If all are at 12 or more, the least crowded one is used. Bots do not count.
- Inside the village it takes a free plaza spot at least 2.5 units from other players. If none is free, it takes the roomiest one.
- The player starts at level 1 with 100 gold, and that spot becomes the first respawn point.

### Returning
- Login puts the player back at the last saved position. HP recovers for the time spent offline.
- A player whose saved position is in water is moved to a fixed land tile near longitude -90, latitude 45.5.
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
- Vehicle multipliers: Horse 2, Scooter 3, Boat 4, Motorcycle 5, Airplane 10. The client only offers the Horse for sale, through the technical panel. Details: [spec 006](../006-vehicles/spec.md).

### Obstacles and the edge of the world
- The player stops at water, visible tree trunks, and blocking house or village pieces, sliding along them when one axis is free. The same water rule applies to every vehicle, including Boat and Airplane.
- Positions stay inside the map rectangle (the whole Earth; there is no wrap-around from east to west).

### Network
- The client moves its own character immediately, then sends its position at most every 0.1 s while moving and about every 0.5 s when still.
- The server saves position and tile on each report, and prepares the surrounding tiles when the tile changes.
- After a respawn, shrine travel or other jump of more than 30 units, the client moves the character to the server position.
- A player is marked offline on disconnect, or after more than 90 s without contact when another player's heartbeat (every 30 s) runs the check.
- Other players are drawn gliding between reports, and only within 3 tiles (less toward the north-east and south-west, because the check still uses the old hexagon formula). That distance is measured from the tile where you logged in, respawned or last jumped, not from where you are now. After walking away, nearby players may not appear, and players already drawn can stay frozen in place. Multiplayer scope: [spec 018](../018-multiplayer/spec.md).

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

Unused by the game: `CorePlayer` with `find_nearest_empty_hex` (core `player.rs`) and `random_starter_tile` (core `zones.rs`). Only tests call them.

## Differences from the original spec

| Original | Today |
|---|---|
| Spawn at the nearest empty hex | Changed: free spot on a village plaza; the old rule exists in core, not wired |
| Base speed 10 m/s | 10 units/s, about 11 m/s; sprint added |
| Direction based on camera angle | Dropped: the camera does not rotate, so directions follow the screen |
| Vehicle multipliers 2x-10x | Applied by client and server; only the Horse is offered in the client |
| Boundary collision at the grid edge | Built: positions are clamped to the map; water, trees and buildings also block |
| Smooth movement | Built for the own player and for others |
| Network-synced movement | Partly working: see the 3-tile rule under Network |
| Input latency < 100 ms, 60 fps | Own movement does not wait for the server; neither target is measured by a test |

## Acceptance criteria
- [x] A new player starts on a free village spot (`newcomers_gather_until_a_village_is_crowded`, `arrivals_are_free_and_apart`)
- [x] A returning player continues from the saved position (code read; no dedicated test)
- [x] Respawn prefers a village only when it is closer (`a_village_takes_over_the_respawn_only_when_it_is_closer`)
- [x] Walking speeds up and stops smoothly (`velocity_accelerates_toward_commanded_speed`, `velocity_snaps_to_zero_after_release`)
- [x] Vehicle and sprint multipliers apply (`test_vehicle_type_speed_multipliers`, `sprint_cap_doubles_only_with_stamina`)
- [x] Positions stay inside the map (clamp in `move_player`; no dedicated test)
- [x] Position reports are sent at the intended rate (`move_due_waits_for_interval_and_real_motion`)
- [ ] Nearby players are always visible and up to date while you walk
- [ ] Boat and Airplane can cross water

## Dúvidas

**D1. O jogador novo deve escolher onde começa?**
Hoje o servidor escolhe a vila: junta os novatos na mais movimentada, até 12 pessoas por perto.
- a) Manter automático (recomendado: o novato encontra gente logo no início).
- b) Deixar escolher entre as seis vilas.
- c) Automático, mas quem é convidado por um amigo começa na vila dele.

**Resposta:** _(aguardando)_

**D2. Barco e avião devem atravessar a água?**
Mesma decisão do spec 006: responda em [006, D1](../006-vehicles/spec.md).

**D3. Até que distância você quer ver outros jogadores?**
Hoje o limite é de 3 quadrados do mapa (uns 58 metros), e a conta parte do lugar onde você entrou, o que é um defeito a corrigir de qualquer forma.
- a) Mostrar todos os que cabem na tela (recomendado).
- b) Manter 3 quadrados, contando de onde você está.

**Resposta:** _(aguardando)_

**D4. O mundo deve dar a volta?**
Mesma decisão do spec 002: responda em [002, D4](../002-hex-grid/spec.md).
