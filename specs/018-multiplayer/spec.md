# Spec 018: Multiplayer Architecture

> **Objective:** Let players share one persistent world: connect, see each other move, and play together, with the server holding the official state.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-22

Shared world, movement sync and parties work. Automatic reconnection, tile occupancy rules, the 5-second disconnect grace period and a proven 100-player capacity do not exist.

## Current behaviour

### Connection and presence
- The client connects by itself at start-up, reusing the SpacetimeDB token saved on the device. If that token is rejected it is erased and one anonymous retry is made.
- The player then enters a character name and the client calls `login`. There is no wallet signature or JWT step (accounts: [014](../014-player-identity/spec.md), wallet: [013](../013-wallet-auth/spec.md)).
- `player.status` is `online` or `offline`. `login` sets it online; `logout` or a closed connection sets it offline **immediately**, with no grace period. Enemies only consider online players.
- The client sends `heartbeat` every 30 s. Each heartbeat marks its sender online and marks offline anyone whose `last_seen` is more than 90 s old.
- The character row is never deleted. Position, vehicle, items and party membership survive disconnection. At login the character returns to the stored position; if that point is not on land it moves to the default spawn tile.
- **There is no automatic reconnection.** After a drop the game stays on screen with no dedicated warning. The debug panel (F1 or Z) shows "Disconnected" and has a "Connect & Login" button, but that button does not repeat the login or renew the subscriptions around the player. After a connection *error* the button does nothing. Restarting the client is the reliable way back.

### Movement sync
- The local character moves immediately. The client sends `move_player` at most every 0.1 s while moving (more than 0.02 units), and every 0.5 s or so when still.
- The server limits distance by elapsed time and allowed speed: base speed 10 units/s × vehicle multiplier, ×2 when sprinting with stamina, ×5 during a dash. An excessive move is shortened, not refused. The position is also kept inside the world bounds. Stamina: [037](../037-combat-rebuild/spec.md).
- The server's position is applied to the local character only on first load and after a jump of more than 30 units, or when waking after death. Smaller differences are not corrected on screen. There are no sequence numbers or input replay.
- Other players are moved smoothly to each new position over 0.05 to 0.25 s.
- Players do not block one another and any number may stand on the same tile.

### What each client receives
- Players, enemies, objects, houses and similar rows within **14 tiles** on each axis (a tile is about 17.3 units). The area is requested again after moving more than 5 tiles from its centre.
- Always: the player's own row and party members' rows, at any distance.
- Globally: combat events, chest contents, voice channels, parties and invitations, world boss and its hits, site states, scroll listings.
- The area is chosen by the client's subscription queries.

### Seeing other players
- A character with name, skin, armour look and attack animation is created when an online player is within **3 tiles** (less toward the north-east and south-west, because the check still uses the old hexagon formula). The distance is measured from the tile where you logged in, respawned or last jumped, not from where you are now, so after walking away nearby players may not appear ([003](../003-player-spawn/spec.md)).
- Once created, it is not removed when that player goes past that range or offline. It stays frozen until the player's row leaves the 14-tile area. The debug panel's "jogadores por perto" count has the same delay.
- The minimap shows every received player who is not dead, offline ones included: party members green, others blue ([009](../009-minimap/spec.md)).

### Parties
| Rule | Value |
|---|---|
| Size | up to 4 |
| Invite | nearest online player within 6 units; `P` |
| Answer | `Y` accepts, `Shift+Y` declines; expires after 60 s |
| Leave | `Shift+P`; a party left with one member is dissolved |
| Shared kills | living, online members within 40 units of the killer |
| XP and gold | the reward pool grows 15% per extra member, then is divided equally |
| Revive | within 2.6 units with the interact key (`T`), restoring 35% health and 5 s of protection |
| Downed time | 25 s before respawn when in a party |

Members also share access to locked ground loot and may edit each other's house blocks. The party frame shows name, level, health and downed state. Keys are the defaults and can be changed.

### Other shared play
- World bosses reward every player who dealt enough damage ([025](../025-enemy-overhaul/spec.md)).
- Players can sell recipe scrolls to each other ([011](../011-marketplace/spec.md)).
- Players cannot damage each other.
- There is no text chat, friends list, guild or online-player list. Voice has server-side room records only: the client never joins a room and no audio is sent ([005](../005-voice-chat/spec.md)).
- Test companions: `F9` adds 4 bots, `F10` removes all bots, up to 12 in the world.

### Capacity and latency
- The game sets no player limit. The `stress` tool simulates 10, 25, 50, 100, 200, 300 and 500 clients by default, but no result is recorded in the repository, so support for 100 players is unproven.
- Ping is measured every 3 s and shown on screen: green up to 80 ms, yellow up to 160 ms, red above.

## Where it lives
- Server connection: `crates/idlecore-server/src/lib.rs` (`login`, `logout`, `client_connected`, `client_disconnected`), `player.rs` (`resolve_login`, `online_players`, `update_hex`).
- Server movement: `movement.rs` (`move_player`, `heartbeat`, `ONLINE_WINDOW_SECS`), `reducers/session.rs`.
- Parties: `crates/idlecore-core/src/party.rs`, server `party.rs` and `reducers/social.rs`, client `party_hud.rs`.
- Client connection: `crates/idlecore-client/src/net/plugin/mod.rs` (`Net::connect`, `send_heartbeat`), `token.rs`, `callbacks.rs`, and `net/login.rs`.
- Client sync: `net/plugin/sync.rs` (`sync_player_position`), `net/plugin/remote.rs` (`sync_remote_players`), `places/travel.rs` (`snap_after_jump`).
- Subscriptions: `net/region.rs` (`GLOBAL_QUERIES`, `region_queries`, `REGION_RADIUS`, `RESUBSCRIBE_AFTER`).
- Ping: `ping.rs`. Bots: server `bots.rs`. Tools: client `src/bin/e2e.rs`, `src/bin/stress/`.
- Tables: [019](../019-database-schema/spec.md). Reducers: [021](../021-server-protocol/spec.md).

## Differences from the original spec
| Original | Today |
|---|---|
| Wallet signature → JWT → connection | Changed: SpacetimeDB token plus login by character name |
| Position sync every 100 ms | Built: at most every 0.1 s while moving |
| Correct the client whenever the server disagrees | Partial: only for large jumps; no sequence numbers |
| Server tracks who occupies each hex | Partial: each player row stores its tile; there is no occupancy list |
| Two players on a hex: closest to centre wins | Not in the code: tiles are shared freely |
| Disconnecting / Reconnecting states, cleanup after 5 s | Never built: offline at once, data kept |
| Leave voice on disconnect | Never built |
| Receive only players within 3 hexes | Changed: 14 tiles received; 3 tiles is only the distance at which a character first appears |
| All state changes validated by the server | Partial: gameplay goes through server reducers and distance is limited, but the client is not told when a move was shortened |
| 100 simultaneous players | Unproven: a stress tool exists, no recorded result |
| State sync under 200 ms | Unproven: ping is displayed, not enforced |
| Reconnect after 1, 2, 4 ... 30 s | Never built |
| (not in original) | Added: parties, revive, bots |

## Acceptance criteria
- [ ] Player connects through wallet signature and JWT
- [x] Client connects automatically and reuses its saved token
- [x] Position is sent every 0.1 s while moving (`move_due_waits_for_interval_and_real_motion`)
- [x] Server limits movement by speed and time (`sprint_cap_doubles_only_with_stamina`, `displacement_cap_monotonic`)
- [ ] Client is corrected whenever its position differs from the server's
- [ ] Two players on the same tile are resolved by proximity
- [ ] Voice room is left on disconnect
- [x] Logging in again restores the last position on land
- [ ] A dropped connection is restored automatically
- [x] Players are received by area, not globally (`players_are_region_bounded_not_global`)
- [ ] Characters disappear when their player leaves view or goes offline
- [x] Silent players become offline after 90 s, when another player's heartbeat arrives (`stale_after_online_window` covers the time rule)
- [x] Party kills share a bonus reward pool (`sharing_gives_group_a_bonus_pool`)
- [ ] 100 simultaneous players without degradation

## Dúvidas

**D1. O que deve acontecer quando a internet do jogador cai?**
Hoje o jogo não reconecta sozinho nem mostra um aviso claro; na prática é preciso reabrir.
- a) *(recomendado)* Mostrar "Reconectando..." e tentar sozinho após 1, 2, 4... até 30 segundos, voltando ao mesmo lugar.
- b) Mostrar um aviso com um botão "Reconectar".
- c) Voltar para a tela de entrada.

**Resposta:** _(aguardando)_

**D2. O que acontece com o personagem se a conexão cair no meio de uma luta?**
Hoje ele fica offline na hora e os inimigos param de atacá-lo. Fechar o jogo serve, portanto, para escapar da morte.
- a) *(recomendado)* Se estiver em combate, continua no mundo e pode apanhar por cerca de 10 segundos; fora de combate, sai na hora.
- b) Continua sempre por 5 segundos, como no plano original.
- c) Manter como está.

**Resposta:** _(aguardando)_

**D3. Até que distância devemos ver os outros jogadores?**
Mesma decisão do spec 003: responda em [003, D3](../003-player-spawn/spec.md).

**D4. Jogadores poderão lutar entre si?**
Mesma decisão do spec 027: responda em [027, D6](../027-player-combat/spec.md).

**D5. Como os jogadores vão conversar?**
Mesma decisão do spec 005: responda em [005, D2](../005-voice-chat/spec.md).

**D6. Quantos jogadores ao mesmo tempo queremos garantir?**
O plano dizia 100. Existe uma ferramenta de teste, mas nenhum resultado guardado, e o jogo não limita as entradas.
- a) *(recomendado)* Manter a meta de 100, medir e registrar o resultado antes de abrir ao público.
- b) Meta menor no começo, por exemplo 30.
- c) Meta maior, de 300 ou mais, com mais trabalho no servidor.

**Resposta:** _(aguardando)_
