# Spec 014: Player Identity Management

> **Objective:** Give each player a persistent account, with a name, a look and personal records, that is still there on the next visit.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-22

## Current behaviour

### Account and login
- **When Steam login is on, [spec 038](../038-steam-login/spec.md) replaces what follows.** The name login below is used only while the server has no Steam key.
- The login page asks for one thing, "Nome do aventureiro", and has one button, "Entrar no mundo". 
- The name is the account key, stored in `player.address`. The client keeps only letters, digits and `_`, at most 20 characters, and converts it to lower case. Accented letters are accepted. An empty name is refused by the client.
- The name can be typed on the keyboard, in a native text field on the web build, or on the on-screen keyboard that appears when a gamepad is in use.
- The last name used is remembered and filled in next time. It is kept, with the connection token issued by SpacetimeDB, in `~/.idlebot_client_identity` on desktop or in the browser's local storage on the web. On desktop, `IDLEBOT_PROFILE` gives each profile its own file and `IDLEBOT_AUTOLOGIN` logs in with a given name.
- First login with a name creates the player. Later logins load the same row. If the saved position is at sea, the player is moved to the default spawn tile.
- Each player row holds the identity of its latest login. The server finds the acting player from the connection; if one identity has used several names, the row seen most recently is the active one.
- If the connection fails or drops, the client does not reconnect by itself, although the login page says it is trying again. The one exception is a rejected saved token, which triggers a single new attempt. See [spec 018](../018-multiplayer/spec.md).
- There is no "log out" or "change character" button. To use another name the player has to reopen the game.

### New player defaults

| Field | Value |
|---|---|
| Level / XP / eco points | 1 / 0 / 0 |
| Gold | 100 (`STARTING_GOLD`; see [spec 010](../010-economy/spec.md)) |
| Avatar | `"Tetrahedron"` (matches none of today's characters, see below) |
| Display name, bio | empty |
| Position | a starting village chosen by the server; see [spec 003](../003-player-spawn/spec.md) |

### Online and offline
- Login sets the status to `online`; closing the connection sets it to `offline`. A `logout` reducer exists, but the game clients do not call it.
- The client sends a heartbeat every 30 s. Whenever any heartbeat arrives, the server marks offline everyone not seen for more than 90 s (`ONLINE_WINDOW_SECS`).
- On login, a living player recovers the health they would have regenerated while away, up to the maximum.
- A login less than 300 s after the previous one counts as rapid. The second rapid login in a row blocks idle gains for 90 days; the count returns to 0 on a normal login. The effect belongs to [spec 001](../001-idle-gains/spec.md).

### Profile

| Item | Server rule (`update_profile`) | What the player can do today |
|---|---|---|
| Display name | Up to 20 characters, letters and digits only (no `_`). Not unique. An empty value is ignored, so it can be changed but not cleared. | "Edit Name" button in the debug panel only (F1 or Z), then Enter. |
| Avatar | Any text is stored; there is no list check. | Cycle Alex, Josh, Lyria, Manu and Tori with `[` and `]`, or "Avatar -> Next" in the debug panel. Free. |
| Bio | Up to 200 characters; a longer text is ignored. | Nothing: no screen edits or shows it. |

- `update_profile` does not return an error to the client, so a refused change is reported as successful.
- Other players see the display name above the character, or the account name when there is none. Party invitations and party messages always use the account name.
- When the avatar is not one of the five characters, as in every new account, the player sees Alex, while others see a character derived from the account name. They can differ until the player picks one.
- Players already on screen do not see a change of character or display name at once: both are read only when the other player's figure is created.

### Personal records

| Counter on the player row | Updated by | Shown to the player |
|---|---|---|
| `pollution_cleaned` | nothing any more | no |
| `plants_planted`, `plants_harvested` | only the older `plant` and `harvest` reducers (one plant per tile). The farming plots players use today (`plant_plot`, `harvest_plot`) and planted trees do not count, so these stay at 0 in normal play. | no |
| `templates_published`, `templates_purchased` | nothing any more | no |
| `total_play_time` | leaving the game; adds only the time since the last movement or heartbeat, so it does not measure real play time | no |

There is no profile or statistics screen. The debug panel shows level, XP, gold, purification points, vehicle and the number of players nearby.

### Search
Players cannot search for someone. The server looks players up by account name internally. The Bevy client only receives its own row, party members and players in the surrounding region.

### In core, not wired
`player_identity.rs` in `idlecore-core` has `Player`, `PlayerManager`, `PlayerStats` and `AvatarType` (the five shapes). Only its own unit tests use them. Its rules differ from the real ones, for example a default name `Player_...` and Sphere as the default avatar.

## Where it lives
- Login page: `crates/idlecore-client/src/net/login.rs` (`LoginPlugin`, `LoginPage`)
- Gamepad keyboard: `crates/idlecore-client/src/pad/hud.rs` (`show_keyboard`, `type_name`)
- Connection, login request, heartbeat: `crates/idlecore-client/src/net/plugin/mod.rs` (`Net`, `send_heartbeat`)
- Saved token and last name: `crates/idlecore-client/src/net/plugin/token.rs`
- Edit name, change avatar, debug panel: `crates/idlecore-client/src/net/hud.rs`
- Own row and other players: `crates/idlecore-client/src/net/plugin/remote.rs`; characters: `crates/idlecore-client/src/skins/`
- Reducers `login`, `logout`, `client_disconnected`: `crates/idlecore-server/src/lib.rs`
- Reducers `update_profile`, `heartbeat`: `crates/idlecore-server/src/reducers/session.rs`
- Account rules: `crates/idlecore-server/src/player.rs` (`resolve_login`, `login`, `logout`, `update_profile`, `address_of_identity`)
- Heartbeat and offline rule: `crates/idlecore-server/src/movement.rs` (`heartbeat`, `is_stale`)
- `Player` table: `crates/idlecore-server/src/types/player_tables.rs`; full schema in [spec 019](../019-database-schema/spec.md)
- Unwired prototype: `crates/idlecore-core/src/player_identity.rs`

## Differences from the original spec

| Original | Today |
|---|---|
| FR1: ID is the wallet address (64 hex characters), plus a UUID | Changed: the ID is the typed name; there is no UUID |
| FR2: profile stored on the server | Built |
| FR3: optional display name, up to 20 characters | Built on the server; editing only in the debug panel |
| FR4: five avatars, geometric shapes | Changed: five drawn characters; the default is still a shape name |
| Bio | Server only; no screen |
| FR5: statistics (play time, actions) | Five action counters exist; none normally rises in a world created by the current code, and none is shown. Play time is not measured correctly |
| FR6: search by address or name | Never built |
| Index on display name | Never built; the indexes are on identity and status |
| `current_hex` optional | Changed: `hex_q`, `hex_r` and `hex_id` are always filled |
| `PlayerManager` | Not wired; the server works directly on the `player` table |
| Open ideas: player tags or roles, admin tools, reputation | Never built |

## Acceptance criteria
- [x] Player created on first login (`creation_from_wallet_address_works` in `player.rs`)
- [x] Later login loads the same account (`empty_identity_claim_binds`, `stale_identity_rebinds_instead_of_locking_out`)
- [x] With several names on one identity, the most recent is active (`newest_address_picks_most_recent_binding`)
- [x] Players not seen for more than 90 s count as offline (`stale_after_online_window` in `movement.rs`)
- [x] Avatar can be changed and is saved (step 8 and 9 of the `e2e` binary)
- [x] Data persists across sessions (`player` table)
- [ ] Display name can be changed from a normal game screen (debug panel only; no test)
- [ ] A new player looks the same to themselves and to others
- [ ] A refused profile change is reported to the player
- [ ] Farming on plots counted as planted and harvested
- [ ] Play time measured correctly
- [ ] Statistics visible to the player
- [ ] Player search

## Dúvidas

A forma de entrar na conta é a Steam ([spec 038](../038-steam-login/spec.md)); as contas atuais são ligadas a ela. A escolha do personagem é a D4 do [spec 007](../007-cosmetics/spec.md). As respostas de lá valem aqui.

**D1. O nome que os outros veem deve ser o mesmo nome usado para entrar?**
Hoje são dois: o nome de entrada, que identifica a conta, e um nome de exibição opcional, que pode se repetir entre jogadores e só é trocado no painel técnico (F1 ou Z).
- a) (recomendado) Manter separados, com o nome de exibição único e escolhido ao criar o personagem. Assim ninguém se passa por outro, e dá para mudar a forma de entrar sem mudar o nome no jogo.
- b) Manter separados e permitir nomes repetidos, como hoje.
- c) Um nome só, igual ao de entrada, que nunca muda.

**Resposta:** _(aguardando)_

**D2. Se houver nome de exibição, o jogador pode trocá-lo quando quiser?**
Hoje a troca é livre, sem custo nem limite.
- a) (recomendado) Uma troca grátis a cada 30 dias, em uma tela normal do jogo.
- b) Troca livre, como hoje, mas em uma tela normal.
- c) Troca paga com ouro.
- d) Não pode trocar.

**Resposta:** _(aguardando)_

**D3. Cada pessoa terá um personagem ou vários?**
Hoje cada nome é um personagem separado, e não há limite de nomes. Também não existe botão para sair ou trocar: é preciso reabrir o jogo.
- a) (recomendado) Um personagem por conta, com um botão "Sair da conta" no menu. Combina com a progressão de meses.
- b) Até três personagens por conta, com tela de escolha.
- c) Deixar como está.

**Resposta:** _(aguardando)_

**D4. Você quer uma tela de perfil do jogador?**
Hoje o jogo guarda alguns números, mas não mostra nenhum. Na prática, eles ficam parados ou errados: o plantio atual não entra na conta, a poluição saiu do jogo e o tempo de jogo sai errado.
- a) (recomendado) Sim: nome, personagem, nível, profissões, tempo de jogo e contadores corrigidos, e marcas de aventura, como chefes vencidos e lugares descobertos. Outros jogadores também podem abrir.
- b) Sim, mas só o próprio jogador vê.
- c) Não, e os contadores sem uso deixam de ser guardados.

**Resposta:** _(aguardando)_

**D5. O texto de apresentação ("bio") deve existir?**
Hoje o servidor aceita até 200 letras, mas nenhuma tela mostra ou edita.
- a) (recomendado) Remover: texto livre exige cuidar de ofensas e agrega pouco agora.
- b) Trocar por um título ganho jogando, como "Mestre Ferreiro".
- c) Mostrar e editar na tela de perfil.

**Resposta:** _(aguardando)_

**D6. Como um jogador encontra um amigo?**
Hoje não há busca nem lista de amigos. Só dá para convidar para o grupo quem está perto.
- a) (recomendado) Lista de amigos: adicionar pelo nome, ver quem está online e convidar para o grupo de longe.
- b) Só uma busca por nome para convidar para o grupo.
- c) Manter só o convite por proximidade.

**Resposta:** _(aguardando)_
