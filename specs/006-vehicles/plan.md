# Plan 006: Vehicle System

> Corrected against the code on 2026-12-22. [spec.md](spec.md) holds the values and rules.

## Architecture as built
- `idlecore-core/src/lib.rs`: `Vehicle` enum with names and speed multipliers
- `idlecore-server/src/vehicles.rs`: price catalogue, purchase, equip and daily upkeep
- `idlecore-server/src/reducers/economy.rs`: `buy_vehicle` and `equip_vehicle` reducers
- `idlecore-server/src/movement.rs`: applies the multiplier to the speed limit
- `idlecore-client/src/net/hud.rs`: Horse purchase in the debug panel
- `idlecore-client/src/inventory/equip.rs`: mount and dismount from inventory and hotbar
- `idlecore-client/src/plugins/player.rs`: movement speed and vehicle plate
- `idlecore-client/src/skins/animate.rs`: Horse animation

## Not built
- Level unlocks (levels 2, 3, 5 and 7 in the original plan)
- Purchase screen for Scooter, Motorcycle, Boat and Airplane
- Durability effect, water travel, vehicles drawn on other players

## Testing
- Unit tests for catalogue, purchase, equip and multipliers are in `idlecore-server/src/vehicles.rs`
- There is no integration test for purchase -> equip -> movement

## Dependencies
- 003-player-spawn (movement) and 010-economy (gold)
