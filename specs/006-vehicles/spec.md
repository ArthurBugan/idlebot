# Spec 006: Vehicle System

> **Objective:** let the player buy a vehicle with gold, mount it, and move faster.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-22

In practice the game has one vehicle, the **Horse**. The server also accepts four others (Scooter, Motorcycle, Boat, Airplane), but no screen in the client sells them.

## Current behaviour

### Catalogue (server prices)

| Vehicle | Speed | Price | Can the player buy it in the game? |
|---------|-------|-------|------------------------------------|
| None (on foot) | 1x | - | - |
| Horse | 2x | 100 gold | Yes, from the debug panel |
| Scooter | 3x | 1,000 gold | No button; server accepts the request |
| Boat | 4x | 2,000 gold | No button; server accepts the request |
| Motorcycle | 5x | 2,500 gold | No button; server accepts the request |
| Airplane | 10x | 10,000 gold | No button; server accepts the request |

"Car" and "Bicycle" are old names of the Horse; the server converts them. In code the Horse is still the enum variant `Vehicle::Bicycle`.

### Buying
- The only purchase control is "Buy Horse (100G)" in the technical/debug panel, opened with F1 or Z ("Painel técnico" in the key settings). There is no vehicle shop.
- The server rejects an unknown type, a vehicle already owned and insufficient gold. There is no level requirement.
- A purchase deducts the gold, creates a `player_vehicle` row and adds one item with the vehicle's name to the inventory. It does not mount the vehicle.
- The reducer returns no error to the client, so a rejected purchase is recorded only in the server log and the panel reports "ok".

### Mounting and dismounting
- Selecting the hotbar slot that holds the vehicle (number keys, or left/right on the gamepad D-pad) mounts it. Moving from it to a slot without a vehicle dismounts. Moving straight from one vehicle slot to another changes nothing.
- Clicking the vehicle in the open inventory toggles it. "Mount Horse" in the debug panel toggles the Horse.
- Only one vehicle is active at a time. Mounting is instant, with no cooldown and no place restriction.
- Taking damage, attacking and dying do not dismount.

### Speed
- Walking speed is 10 units/s times the vehicle multiplier: 20 on the Horse. Sprint doubles it again (40 on the Horse) and uses stamina as on foot; see [037](../037-combat-rebuild/spec.md).
- The dodge burst is the same mounted or on foot: 50 units/s in the client.
- The client moves the player; the server uses the same multiplier to limit speed.
- The multiplier has no combat exception, so it also applies when fighting enemies or players. Vehicles change no damage or defence value.
- In the client, water blocks movement with every vehicle, including Boat and Airplane.

### Appearance
- Horse: your own character is drawn riding, with idle and running animation, for all five characters. While mounted, an attack shows a still riding frame instead of the attack animation.
- Other vehicles have no art: Scooter and Motorcycle show a coloured diamond under the player, Boat and Airplane a plain white square. All four leave a coloured particle trail while moving; the Horse does not. The text label exists in code but is always hidden.
- Other players' vehicles are not drawn: they appear on foot, moving faster.

### Upkeep and durability
- Every owned vehicle, mounted or not, costs 120 gold per day (5 per hour x 24), including while the owner is offline.
- An hourly job charges it once per UTC day. A new vehicle is first charged at the next hourly run after purchase.
- If the owner cannot pay, nothing is charged and that vehicle loses 10 durability, from 100 down to 0.
- Durability has no effect: it is not shown, does not reduce speed, does not break the vehicle and cannot be repaired.

### Persistence
- Ownership is stored in `player_vehicle`; the mounted vehicle is stored in `player.vehicle` and restored at login.
- `player_vehicle.equipped` is not cleared on dismount, so `player.vehicle` is the field that says what is mounted.
- Ownership belongs to the account row, not to the inventory item. Holding a "Horse" item without that row does not allow mounting.
- There is no way to sell or trade a vehicle.

## Where it lives

- Server rules: `crates/idlecore-server/src/vehicles.rs` (`catalog`, `canonical_type`, `multiplier`, `buy_vehicle`, `equip_vehicle`, `charge_daily_maintenance`)
- Reducers: `crates/idlecore-server/src/reducers/economy.rs` (`buy_vehicle`, `equip_vehicle`)
- Speed limit: `crates/idlecore-server/src/movement.rs` (`move_player`)
- Upkeep job: `crates/idlecore-server/src/scheduler.rs` (`eco_maintenance_tick_body`); rate `VEHICLE_MAINTENANCE_PER_HOUR` in `types/mod.rs`; schedule in [015](../015-scheduler-security/spec.md)
- Table: `VehicleOwned` in `crates/idlecore-server/src/types/player_tables.rs`; see [019](../019-database-schema/spec.md)
- Shared multipliers and names: `Vehicle` in `crates/idlecore-core/src/lib.rs`
- Client buying: `crates/idlecore-client/src/net/hud.rs` (`HudAction::BuyBicycle`, `HudAction::EquipBicycle`)
- Client mounting: `crates/idlecore-client/src/inventory/equip.rs` (`toggle_vehicle_equip`, `auto_unequip_on_deselect`)
- Client movement and plate: `crates/idlecore-client/src/plugins/player.rs` (`player_movement`, `update_vehicle_indicator`)
- Horse animation: `crates/idlecore-client/src/skins/animate.rs`; trail: `crates/idlecore-client/src/assets.rs` (`update_trail_vfx`)

Not used by the game: `vehicle.rs`, `vehicle_visual.rs`, `vehicle_persistence.rs` and the vehicle functions of `actions.rs` in `idlecore-core`, plus `Vehicle::purchase_cost`, which still says 500 gold for the Horse. The `.glb` vehicle models listed in `idlecore-core/src/assets.rs` do not exist in the client assets.

## Differences from the original spec

| Original requirement | Today |
|----------------------|-------|
| 5 vehicles for sale | Only the Horse has a button; the other 4 exist only on the server |
| Bicycle, 500 gold | Replaced by the Horse, 100 gold |
| Speeds 2x / 3x / 5x / 4x / 10x | Kept |
| Equip from the inventory | Kept, and also from the hotbar |
| Vehicle visible on the player | Riding art for the Horse; plate and trail for the rest; not visible on other players |
| Unlock by level (plan.md: levels 2, 3, 5, 7) | Not wired; no level is checked |
| No PvP advantage, cosmetic only | Not built; the speed bonus applies everywhere |
| Vehicles have durability (owner's answer: yes) | Stored and reduced by unpaid upkeep, but has no effect |
| Boats work on water (owner's answer: yes) | Never built; water blocks the Boat |
| Not in the original | Daily upkeep of 120 gold per owned vehicle |

## Acceptance criteria

Tests named here exist in the code; they were not run in this review.

- [ ] All 5 vehicles can be bought in the game (Horse only)
- [x] The server validates type, ownership and gold (`purchase_with_sufficient_gold`, `purchase_with_insufficient_gold`, `purchase_unknown_vehicle`, `purchase_duplicate_rejected`)
- [ ] A rejected purchase tells the player why
- [x] Mount, swap and dismount (`equip_unequip_cycle` covers the rule)
- [x] The mounted vehicle multiplies movement speed (`speed_multipliers_match_catalog` covers the values)
- [x] The mounted vehicle is shown on your own character
- [ ] The mounted vehicle is shown on other players
- [x] Vehicles and the mounted vehicle persist after logout (confirmed by reading the tables and login sync; no end-to-end test)
- [x] The inventory shows owned vehicles
- [ ] Durability affects the vehicle
- [ ] The Boat crosses water

## Dúvidas

**D1. Quais veículos o jogo deve ter, e o que cada um atravessa?** Hoje só o Cavalo aparece para comprar. Patinete, Moto, Barco e Avião existem no servidor, mas sem botão e sem desenho próprio, e nenhum entra na água.
- (a) Recomendado: ficar com Cavalo e Barco (o Barco anda só na água) e retirar os outros três.
- (b) Só o Cavalo; viagem entre continentes só pelos santuários.
- (c) Manter os cinco, com loja e desenhos para todos; o Barco anda na água e o Avião passa por cima de tudo.
- (d) Trocar os modernos por outras montarias que combinem com o RPG, por exemplo uma mais rápida para níveis altos.

**Resposta:** _(aguardando)_

**D2. Onde o jogador compra o cavalo, e por quanto?** Hoje só pelo painel técnico (F1 ou Z), por 100 de ouro, que é todo o ouro inicial, e sem nível mínimo.
- (a) Recomendado: um vendedor nas vilas, com preço maior e nível mínimo, para o cavalo ser uma conquista.
- (b) Uma aba de loja no menu, mantendo 100 de ouro.
- (c) Recompensa de missão em vez de compra.

**Resposta:** _(aguardando)_

**D3. A manutenção diária continua?** Hoje cada veículo custa 120 de ouro por dia, mesmo sem uso e com o jogador fora do jogo. O cavalo custa só 100. Quem não paga perde durabilidade, que não muda nada.
- (a) Recomendado: remover a manutenção e cobrar mais na compra.
- (b) Cobrar só nos dias em que o veículo foi usado, com valor menor.
- (c) Manter, avisar antes da compra e impedir o uso por quem não paga.

**Resposta:** _(aguardando)_

**D4. O que a durabilidade deve fazer?** Você já respondeu que os veículos devem ter durabilidade. Hoje ela só cai quando falta ouro para a manutenção, e chegar a zero não muda nada.
- (a) Recomendado: em zero, não dá para montar até pagar um conserto ou cuidado; o veículo nunca é perdido.
- (b) Quanto menor a durabilidade, menor a velocidade.
- (c) Desistir da durabilidade.

**Resposta:** _(aguardando)_

**D5. Pode lutar montado?** Hoje pode, com a velocidade dobrada inclusive contra outros jogadores, e nada derruba da montaria. O spec original pedia que veículos não dessem vantagem em PvP.
- (a) Recomendado: atacar ou levar dano desmonta, com alguns segundos para montar de novo.
- (b) Permitir contra monstros e desmontar só contra jogadores.
- (c) Manter como está.

**Resposta:** _(aguardando)_

**D6. Como o Barco deve funcionar na água?** Você já respondeu que ele anda na água, mas hoje a água bloqueia todos os veículos. Só vale se o Barco ficar na D1.
- (a) Recomendado: o Barco só anda na água, e o jogador embarca e desembarca na margem.
- (b) O Barco anda na água e na terra.

**Resposta:** _(aguardando)_
