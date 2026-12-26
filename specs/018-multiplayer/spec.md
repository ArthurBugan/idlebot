# Spec 018: Multiplayer Architecture

> **Objective:** Let players share one persistent world: connect, see each other move, and play together, with the server holding the official state.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-25

Shared world, movement sync, parties, text chat and friends work. Tile occupancy rules and a proven 100-player capacity do not exist.

## Current behaviour

### Connection and presence
- The client connects by itself at start-up, reusing the SpacetimeDB token saved on the device. If that token is rejected it is erased and one anonymous retry is made.
- The player then enters a character name and the client calls `login`. Accounts: [014](../014-player-identity/spec.md); Steam login: [038](../038-steam-login/spec.md).
- `player.status` is `online` or `offline`. `login` sets it online; `logout` or a closed connection sets it offline at once when the hero is out of combat. In combat the hero stays in the world, and can be hurt, for 10 s. Coming back in that time keeps everything as it was. An old connection that closes late does not remove the new one. Enemies only consider online players.
- The client sends `heartbeat` every 10 s. Each heartbeat marks its sender online and marks offline anyone whose `last_seen` is more than 90 s old.
- The character row is never deleted. Position, vehicle, items and party membership survive disconnection. At login the character returns to the stored position; if that point is not on land it moves to the default spawn tile.
- **Reconnection is automatic.** A closed connection, or 15 s without any answer, shows "Conexão perdida. Reconectando..." and the client tries again after 1, 2, 4 ... up to 30 s. It enters with the same hero and place. The hero does not walk while disconnected.

### Movement sync
- The local character moves immediately. The client sends `move_player` at most every 0.1 s while moving (more than 0.02 units), and every 0.5 s or so when still.
- The server limits distance by elapsed time and allowed speed: base speed 10 units/s × vehicle multiplier, ×2 when sprinting with stamina, ×5 during a dash. An excessive move is shortened, not refused. The position is also kept inside the world bounds. Stamina: [037](../037-combat-rebuild/spec.md).
- The server's position is applied to the local character only on first load and after a jump of more than 30 units, or when waking after death. Smaller differences are not corrected on screen. There are no sequence numbers or input replay.
- Other players are moved smoothly to each new position over 0.05 to 0.25 s.
- Players do not block one another and any number may stand on the same tile.

### What each client receives
- Players, enemies, objects, houses and similar rows within **14 tiles** on each axis (a tile is about 17.3 units). The area is requested again after moving more than 5 tiles from its centre.
- Always: the player's own row and party members' rows, at any distance.
- Globally: combat events, chest contents, voice channels, parties and invitations, world boss and its hits, site states, scroll and gear listings, region events, corruption, village works and the Depths.
- The area is chosen by the client's subscription queries.

### Seeing other players
- A character with name, skin, armour look and attack animation is shown while an online player is in the 14-tile area received by the client, which is more than fits on the screen, and removed when that player goes farther or leaves the game.
- The minimap shows every received player who is not dead, offline ones included: party members green, others blue ([009](../009-minimap/spec.md)).

### Parties
| Rule | Value |
|---|---|
| Size | up to 4 |
| Invite | nearest online player within 6 units; `P`. A friend can be invited from any distance in the Amigos tab |
| Answer | `Y` accepts, `Shift+Y` declines; expires after 60 s |
| Leave | `Shift+P`; a party left with one member is dissolved |
| Shared kills | living, online members within 40 units of the killer |
| XP and gold | the reward pool grows 15% per extra member, then is divided equally |
| Revive | within 2.6 units with the interact key (`T`), restoring 35% health and 5 s of protection |
| Downed time | 25 s before respawn when in a party |

Members also share access to locked ground loot and may edit each other's house blocks. The party frame shows name, level, health and downed state. Keys are the defaults and can be changed.

### Chat
| Rule | Value |
|---|---|
| Open | `Enter`, the "Falar" button on the phone, `LT` + right stick press on a gamepad (on-screen keyboard) |
| Send, cancel | `Enter`, `Esc` |
| Channel | `Tab` switches between Perto and Grupo |
| Perto reaches | online players within 140 units (`CHAT_REACH`) |
| Grupo reaches | every online party member, at any distance |
| Length | 120 letters |
| Pace | 5 messages every 10 s |
| Kept | 10 minutes on the server, then deleted |

- Speech of Perto shows as a bubble over the character for 7 s, and in a small window above the minimap (beside the joystick on the phone). Grupo shows only in the window. The window fades when nobody talks and comes back while typing.
- The same window carries party, friendship and other game notices. A notice repeated within 4 s is shown once.
- **Silenciar**, in the Amigos tab, hides a player's messages and also stops their friend requests and party invitations. The list of silenced players is private.
- Messages are private: each client reads only what was sent to it, through the `my_chat` view.

### Other shared play
- World bosses reward every player who dealt enough damage ([025](../025-enemy-overhaul/spec.md)).
- Players can sell recipe scrolls ([011](../011-marketplace/spec.md)) and gear ([048](../048-letters-and-gear-trade/spec.md)) to each other, and meet at region events ([047](../047-region-events/spec.md)).
- Players can hurt each other only in regions of level 40 or more ([027](../027-player-combat/spec.md)).
- There is no guild and no list of everyone online. Friends: [014](../014-player-identity/spec.md). Voice has server-side room records only: the client never joins a room and no audio is sent.
- Test companions (up to 12 bots) exist only in a server built with the `dev_tools` feature, never in the public one.

### Capacity and latency
- The game sets no player limit. The `stress` tool simulates 10, 25, 50, 100, 200, 300 and 500 clients by default, and on 2026-12-24 100 simulated players ran for 40 s on a local server (Mac) with no errors: 99% of moves answered within 25 ms, with one processor core about 92% busy, so 100 is close to the limit of that machine. The goal is 100 players at once. The tool refuses any address that is not local (`refuses_remote_servers`).
- Ping is measured every 3 s and shown on screen: green up to 80 ms, yellow up to 160 ms, red above.

## Where it lives
- Server connection: `crates/idlecore-server/src/lib.rs` (`login`, `logout`, `client_connected`, `client_disconnected`), `player.rs` (`resolve_login`, `online_players`, `update_hex`).
- Server presence: `presence.rs` (`arrive`, `leave`, `tick`, `LINGER_SECS`), private table `presence`.
- Server movement: `movement.rs` (`move_player`, `heartbeat`, `ONLINE_WINDOW_SECS`), `reducers/session.rs`.
- Chat, friends, silence: `crates/idlecore-core/src/social.rs`, server `social.rs`, client `social/` (`chat.rs`, `tab.rs`).
- Parties: `crates/idlecore-core/src/party.rs`, server `party.rs` and `reducers/social.rs`, client `party_hud.rs`.
- Client connection: `crates/idlecore-client/src/net/plugin/mod.rs` (`Net::connect`), `reconnect.rs` (`Line`, `keep_the_line`), `token.rs`, `callbacks.rs`, and `net/login.rs`.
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
| Disconnecting / Reconnecting states, cleanup after 5 s | Changed: 10 s in the world when in combat, at once otherwise |
| Leave voice on disconnect | Never built |
| Receive only players within 3 hexes | Changed: 14 tiles received and shown |
| All state changes validated by the server | Partial: gameplay goes through server reducers and distance is limited, but the client is not told when a move was shortened |
| 100 simultaneous players | Reached in a local test of 40 s; not measured with real players |
| State sync under 200 ms | Unproven: ping is displayed, not enforced |
| Reconnect after 1, 2, 4 ... 30 s | Built |
| (not in original) | Added: parties, revive, text chat, friends, bots |

## Acceptance criteria
- [ ] Player connects through wallet signature and JWT
- [x] Client connects automatically and reuses its saved token
- [x] Position is sent every 0.1 s while moving (`move_due_waits_for_interval_and_real_motion`)
- [x] Server limits movement by speed and time (`sprint_cap_doubles_only_with_stamina`, `displacement_cap_monotonic`)
- [ ] Client is corrected whenever its position differs from the server's
- [ ] Two players on the same tile are resolved by proximity
- [ ] Voice room is left on disconnect
- [x] Logging in again restores the last position on land
- [x] A dropped connection is restored automatically (tests in `reconnect.rs`; tried on a real server on 2026-12-23)
- [x] A hero in combat stays 10 s after a drop (tests in `presence.rs`)
- [x] Players are received by area, not globally (`players_are_region_bounded_not_global`)
- [x] Characters disappear when their player leaves view or goes offline (`people_show_up_around_you_in_every_direction_and_leave_when_gone`)
- [x] Silent players become offline after 90 s, when another player's heartbeat arrives (`stale_after_online_window` covers the time rule)
- [x] Party kills share a bonus reward pool (`sharing_gives_group_a_bonus_pool`)
- [x] Nearby and party messages reach only who should read them (tried on a real server on 2026-12-23)
- [x] Nobody can flood the chat (`nobody_floods_the_chat`)
- [x] A silenced player cannot talk to, invite or befriend who silenced them (tried on a real server on 2026-12-23)
- [x] A friend can be invited from afar, a stranger cannot (tried on a real server on 2026-12-23)
- [ ] 100 simultaneous players without degradation

## Dúvidas

**D1. O que deve acontecer quando a internet do jogador cai?**
Hoje o jogo não reconecta sozinho nem mostra um aviso claro; na prática é preciso reabrir.
- a) *(recomendado)* Mostrar "Reconectando..." e tentar sozinho após 1, 2, 4... até 30 segundos, voltando ao mesmo lugar.
- b) Mostrar um aviso com um botão "Reconectar".
- c) Voltar para a tela de entrada.

**Resposta:** a). Reconectar sozinho, com o aviso "Reconectando...". _(2026-12-23)_

**D2. O que acontece com o personagem se a conexão cair no meio de uma luta?**
Hoje ele fica offline na hora e os inimigos param de atacá-lo. Fechar o jogo serve, portanto, para escapar da morte.
- a) *(recomendado)* Se estiver em combate, continua no mundo e pode apanhar por cerca de 10 segundos; fora de combate, sai na hora.
- b) Continua sempre por 5 segundos, como no plano original.
- c) Manter como está.

**Resposta:** a). Em combate, o personagem fica no mundo por cerca de 10 segundos; fora de combate, sai na hora. _(2026-12-23)_

**D3. Até que distância devemos ver os outros jogadores?**
Mesma decisão do spec 003: responda em [003, D3](../003-player-spawn/spec.md).

**D4. Jogadores poderão lutar entre si?**
Mesma decisão do spec 027: responda em [027, D6](../027-player-combat/spec.md).

**D5. Como os jogadores vão conversar?**
**Resposta:** chat de texto para o grupo e para quem está perto, com opção de silenciar um jogador. A voz foi adiada. A fala de quem está perto aparece em um balão sobre o personagem e em uma pequena janela no canto, com as últimas mensagens. _(2026-12-23)_

**D6. Quantos jogadores ao mesmo tempo queremos garantir?**
O plano dizia 100. Existe uma ferramenta de teste, mas nenhum resultado guardado, e o jogo não limita as entradas.
- a) *(recomendado)* Manter a meta de 100, medir e registrar o resultado antes de abrir ao público.
- b) Meta menor no começo, por exemplo 30.
- c) Meta maior, de 300 ou mais, com mais trabalho no servidor.

**Resposta:** a). Meta de 100, medida em servidor separado antes de abrir ao público. _(2026-12-24)_

**D7. Como um jogador sozinho encontra grupo para um chefe ou para as Profundezas?**
Hoje só dá para convidar quem está a 6 unidades ou quem já é amigo. Quem joga sozinho não tem como achar gente para lutar junto.
- a) (recomendado) Um aviso "Procurando grupo" que o jogador liga, com o objetivo (chefe, Profundezas, evento); quem está na mesma região vê a lista e pede para entrar.
- b) Um quadro de grupos nas vilas, ao lado do quadro do mercado.
- c) Manter só convite por perto e por amigos.

**Resposta:**

**D8. O jogo deve ter guildas?**
Hoje o maior laço entre jogadores é o grupo de 4, que some quando todos saem. Num jogo de meses, uma guilda dá motivo para voltar todo dia e para ajudar os novos.
- a) (recomendado) Uma guilda simples: nome, até 30 membros, canal de chat próprio e lista de quem está online. Sem banco nem guerra por enquanto.
- b) Guilda completa, com baú comum e objetivos semanais.
- c) Não ter guilda por enquanto.

**Resposta:**

**D9. Deve existir um canal de chat para a região inteira?**
Hoje o chat alcança só 140 unidades (Perto) ou o grupo. Num mundo grande, quase ninguém está tão perto, e o chat fica vazio.
- a) (recomendado) Canal da região (o mesmo nível de zona), com o mesmo limite de mensagens e o silenciar que já existem.
- b) Canal do mundo inteiro.
- c) Manter só Perto e Grupo.

**Resposta:**
