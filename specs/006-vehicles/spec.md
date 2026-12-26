# Spec 006: Mounts

> **Objective:** let the player earn a faster way to travel, on land and on water.

**Status:** Implemented
**Reviewed against code:** 2026-12-23

The game has two mounts: the **Horse** (land) and the **Boat** (water).

## Current behaviour

### Catalogue

| Mount | Speed | Price | Level | Wears 1 point every | Care, per missing point |
|---|---|---|---|---|---|
| Horse ("Cavalo") | 2x | 1,500 gold | 10 | 1,200 units (average) | 3 gold |
| Boat ("Barco") | 4x | 6,000 gold | 20 | 2,400 units (average) | 8 gold |

"Car" and "Bicycle" are old names of the Horse and still work. In the client the Horse is the enum variant `Vehicle::Bicycle`.

### Buying
- Both are sold by the village vendor ("Mercador", [010](../010-economy/spec.md)): stand next to them and press `T`.
- The server checks distance to a vendor, level, gold and that the player does not own it yet. A refusal tells the player why.
- The purchase creates a `player_vehicle` row and adds one item with the mount's name to the inventory. It does not mount.
- Mounts cannot be sold or traded. Holding the item without the row does not allow riding.

### Mounting and dismounting
- Selecting the quick-bar slot that holds the mount uses it. With the item in hand, `T` gets off or on again. Clicking it in the inventory does the same.
- Leaving the slot dismounts the Horse. It does not leave the Boat: the sailor may hold anything.
- Attacking, using a skill or taking damage dismounts the Horse; it can be mounted again after 5 s.
- Mounting is refused when dead, in the Depths and with durability 0.

### Boat
- It boards from the shore, or while swimming: the nearest water slot within 14 units. Away from water the server refuses.
- On the boat the player crosses water, cannot fight, dodge or sprint.
- Rowing onto land leaves the boat. `T` with the boat in hand also leaves it, onto the nearest free land slot within 14 units.
- Logging out at sea keeps the player on the boat. Any teleport or death takes them off it.

### Durability
- It goes from 100 to 0 with distance ridden. There is no daily upkeep.
- At 0 the mount cannot be used again until the vendor cares for it. It is never lost, and the current ride is not interrupted.
- Care restores 100 and costs the missing points times the price in the table (up to 300 gold for the Horse, 800 for the Boat).
- The vendor window is the only place that shows it.

### Appearance
- Horse: the character is drawn riding, for the player and for everyone else.
- Boat: a canoe under the character, turned to one of four directions, for the player and for everyone else.

### Old vehicles
Scooter, Motorcycle and Airplane left the game. The hourly job removes the ones already bought and returns their old price (1,000, 2,500 and 10,000 gold). Horses and boats bought earlier stay with their owners and go back to 100 durability once.

## Where it lives

- Rules shared by both sides: `crates/idlecore-core/src/mounts.rs`
- Server: `crates/idlecore-server/src/vehicles.rs`; reducers `buy_vehicle`, `care_vehicle`, `equip_vehicle` in `reducers/economy.rs`; speed and water in `movement.rs`; retirement in `scheduler.rs` (`eco_maintenance_tick_body`)
- Table `VehicleOwned` (`player_vehicle`) in `types/player_tables.rs`; the active mount is `player.vehicle`. `equipped` and `last_maintenance_day` have no use for the player
- Client: `crates/idlecore-client/src/mounts.rs` (riding, canoe), `shop_ui.rs` (buying, care), `inventory/equip.rs` (quick bar), `plugins/player.rs` (movement), `skins/remote.rs` (other players)


## Acceptance criteria

- [x] The vendor sells both mounts, once each, with level and price (`buying_needs_level_and_gold_once`, `a_mount_is_sold_once_and_then_cared_for`; checked on a test server)
- [x] A refused purchase tells the player why
- [x] Durability 0 blocks riding until cared for (`a_worn_mount_rests_until_cared_for`)
- [x] Fighting dismounts and the Horse needs 5 s to return (`a_fight_throws_the_rider_but_not_the_sailor`; attack checked on a test server, damage taken only by reading the code)
- [x] The Boat boards at the shore, crosses water and lands (`only_boarding_and_leaving_by_key_moves_the_body`; played on a test server)
- [x] Old vehicles are paid back (Airplane checked on a test server)
- [ ] Another player's Horse and Boat were seen on screen (the code draws them; only the Boat was seen)
- [ ] Durability is visible outside the vendor window

## Dúvidas

**D1. Quais veículos o jogo deve ter, e o que cada um atravessa?** Hoje só o Cavalo aparece para comprar. Patinete, Moto, Barco e Avião existem no servidor, mas sem botão e sem desenho próprio, e nenhum entra na água.
- (a) Recomendado: ficar com Cavalo e Barco (o Barco anda só na água) e retirar os outros três.
- (b) Só o Cavalo; viagem entre continentes só pelos santuários.
- (c) Manter os cinco, com loja e desenhos para todos; o Barco anda na água e o Avião passa por cima de tudo.
- (d) Trocar os modernos por outras montarias que combinem com o RPG, por exemplo uma mais rápida para níveis altos.

**Resposta:** a). Cavalo e Barco; o Barco anda só na água. Patinete, Moto e Avião saem. _(2026-12-23)_

**D2. Onde o jogador compra o cavalo, e por quanto?** Hoje só pelo painel técnico (F1 ou Z), por 100 de ouro, que é todo o ouro inicial, e sem nível mínimo.
- (a) Recomendado: um vendedor nas vilas, com preço maior e nível mínimo, para o cavalo ser uma conquista.
- (b) Uma aba de loja no menu, mantendo 100 de ouro.
- (c) Recompensa de missão em vez de compra.

**Resposta:** (a). Vendedor nas vilas: 1.500 de ouro, a partir do nível 10. Quem já tem cavalo fica com ele. _(2026-12-23)_

**D3. A manutenção diária continua?** Hoje cada veículo custa 120 de ouro por dia, mesmo sem uso e com o jogador fora do jogo. O cavalo custa só 100. Quem não paga perde durabilidade, que não muda nada.
- (a) Recomendado: remover a manutenção e cobrar mais na compra.
- (b) Cobrar só nos dias em que o veículo foi usado, com valor menor.
- (c) Manter, avisar antes da compra e impedir o uso por quem não paga.

**Resposta:** (a). Sem manutenção diária. _(2026-12-23)_

**D4. O que a durabilidade deve fazer?** Você já respondeu que os veículos devem ter durabilidade. Hoje ela só cai quando falta ouro para a manutenção, e chegar a zero não muda nada.
- (a) Recomendado: em zero, não dá para montar até pagar um conserto ou cuidado; o veículo nunca é perdido.
- (b) Quanto menor a durabilidade, menor a velocidade.
- (c) Desistir da durabilidade.

**Resposta:** (a). Desgasta com o uso; em zero pede um cuidado pago no vendedor. Nunca é perdido. _(2026-12-23)_

**D5. Pode lutar montado?** Hoje pode, com a velocidade dobrada inclusive contra outros jogadores, e nada derruba da montaria. O spec original pedia que veículos não dessem vantagem em PvP.
- (a) Recomendado: atacar ou levar dano desmonta, com alguns segundos para montar de novo.
- (b) Permitir contra monstros e desmontar só contra jogadores.
- (c) Manter como está.

**Resposta:** (a). Atacar ou levar dano desmonta; 5 segundos para montar de novo. _(2026-12-23)_

**D6. Como o Barco deve funcionar na água?** Você já respondeu que ele anda na água, mas hoje a água bloqueia todos os veículos. Só vale se o Barco ficar na D1.
- (a) Recomendado: o Barco só anda na água, e o jogador embarca e desembarca na margem.
- (b) O Barco anda na água e na terra.

**Resposta:** (a). Só anda na água; embarca e desembarca na margem. Comprado no vendedor, com preço e nível maiores que os do cavalo. _(2026-12-23)_

**D7. Onde o jogador vê o desgaste da montaria?**
Hoje a durabilidade só aparece na janela do Mercador. O cavalo chega a zero sem aviso e o jogador só descobre quando não consegue montar, às vezes longe da vila.
- a) (recomendado) Mostrar na dica do item e avisar com uma mensagem em 20 e em 0.
- b) Uma barrinha no espaço da barra rápida que segura a montaria.
- c) Deixar só no Mercador.

**Resposta:**

**D8. A montaria deve evoluir ao longo dos meses?**
Hoje o cavalo comprado no nível 10 é o mesmo no nível 60, e depois do Barco o ouro não tem mais destino nas montarias.
- a) (recomendado) Melhorias no Ferreiro (ferradura, sela) que somam até +25% de velocidade em 3 passos, caras e por nível.
- b) Aparências raras de cavalo caídas de chefes, com a mesma velocidade.
- c) Deixar como está.

**Resposta:**
