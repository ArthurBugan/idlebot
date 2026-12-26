# Spec 014: Player Identity Management

> **Objective:** Give each player a persistent account, with a name, a look and personal records, that is still there on the next visit.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-25

## Current behaviour

### Account and login
- **When Steam login is on, [spec 038](../038-steam-login/spec.md) replaces what follows.** The name login below is used only while the server has no Steam key.
- The login page asks for one thing, "Nome do aventureiro", and has one button, "Entrar no mundo". 
- The name is the account key, stored in `player.address`. The client keeps only letters, digits and `_`, at most 20 characters, and converts it to lower case. Accented letters are accepted. An empty name is refused by the client.
- The name can be typed on the keyboard, in a native text field on the web build, or on the on-screen keyboard that appears when a gamepad is in use.
- The last name used is remembered and filled in next time. It is kept, with the connection token issued by SpacetimeDB, in `~/.idlebot_client_identity` on desktop or in the browser's local storage on the web. On desktop, `IDLEBOT_PROFILE` gives each profile its own file and `IDLEBOT_AUTOLOGIN` logs in with a given name.
- First login with a name creates the player. Later logins load the same row. If the saved position is at sea, the player is moved to the default spawn tile.
- Each player row holds the identity of its latest login. The server finds the acting player from the connection; if one identity has used several names, the row seen most recently is the active one.
- A dropped connection is restored by itself. See [spec 018](../018-multiplayer/spec.md).
- **Sair da conta:** a red button in Opções, page Geral. It asks once more ("Sair mesmo?"), calls `logout` and goes back to the login page. On the web the page reloads. There is one character per account.
- A new account cannot use a name that is already the display name of somebody else.
- **Apagar conta:** a second red button in Opções, page Geral. The player types the character's name; the server deletes the character and everything it owns, refuses during a fight, and frees the name. Details in [019](../019-database-schema/spec.md).

### New player defaults

| Field | Value |
|---|---|
| Level / XP / eco points | 1 / 0 / 0 |
| Gold | 100 (`STARTING_GOLD`; see [spec 010](../010-economy/spec.md)) |
| Character | one of the five, picked from the account name |
| Display name | the account name |
| Position | a starting village chosen by the server; see [spec 003](../003-player-spawn/spec.md) |

### Online and offline
- Login sets the status to `online`; closing the connection sets it to `offline`. `Sair da conta` calls `logout`, which does the same.
- The client sends a heartbeat every 10 s. Whenever any heartbeat arrives, the server marks offline everyone not seen for more than 90 s (`ONLINE_WINDOW_SECS`).
- On login, a living player recovers the health they would have regenerated while away, up to the maximum.
- There is no penalty for logging in often. The old rapid-login block of idle gains is gone; its columns (`rapid_login_count`, `idle_gains_blocked_until`) remain unused.

### Name and character
- Both are changed in the **Amigos** tab (key `V`).
- **Display name:** unique, 1 to 20 Latin letters (accents allowed), digits or `_`. Capitals are kept, but "Gil" and "gil" are the same name. It can also not be the account name of somebody else. The first change is free at any time, then one every 30 days (`RENAME_SECS`). A refused change shows its reason.
- **Character:** Alex, Josh, Lyria, Manu or Tori. The first choice is free; later changes cost gold ([007](../007-cosmetics/spec.md)), with the button "Personagem" in the tab. The server refuses anything else. Old accounts with a shape name get a character at login, and everyone sees the same one. A change is seen at once by players nearby.
- The display name is used over the character, in the party, invitations, chat, friends and scroll market.
- There is no bio. The `bio` column still exists, empty and unused, because removing a column would mean wiping the database.

### Profile screen
- Opened with "Meu perfil", or "Perfil" beside a friend or somebody nearby. Anyone can open anyone's.
- Shows name, level, character, whether they are in the game, play time, enemies and elites beaten, bosses beaten, places found, harvests, fish caught and the level of each profession.
- Enemies, harvests and fish come from the collection book (`collection_tally`), so they count today's farming. The old counters on the player row are not used.
- Play time adds the time between heartbeats and moves, ignoring gaps of more than 60 s (`PLAY_GAP_SECS`).

### Friends
- Up to 50 (`MAX_FRIENDS`). Added by name or from the "Por perto" list. The other player has to accept.
- The list shows who is in the game, and a friend entering the game shows the notice "<nome> entrou no jogo". An online friend can be invited to the party from any distance ([018](../018-multiplayer/spec.md)).
- Only the two players can read their friendship: the table is private and each client reads its own through the `my_friends` view.

## Where it lives
- Login page: `crates/idlecore-client/src/net/login.rs` (`LoginPlugin`, `LoginPage`)
- Gamepad keyboard: `crates/idlecore-client/src/pad/hud.rs` (`show_keyboard`, `type_name`)
- Connection, login request, heartbeat: `crates/idlecore-client/src/net/plugin/mod.rs` (`Net`, `send_heartbeat`)
- Saved token and last name: `crates/idlecore-client/src/net/plugin/token.rs`
- Amigos tab, profile and text entry: `crates/idlecore-client/src/social/` (`tab.rs`, `profile.rs`, `entry.rs`); character keys: `net/hud.rs`
- Sign out: `settings/menu.rs`, `net/plugin/mod.rs` (`sign_out`, `signed_out`); delete account: `settings/farewell.rs`, server `account.rs`
- Rules: `crates/idlecore-core/src/social.rs`; server: `crates/idlecore-server/src/social.rs`
- Own row and other players: `crates/idlecore-client/src/net/plugin/remote.rs`; characters: `crates/idlecore-client/src/skins/`
- Reducers `login`, `logout`, `client_disconnected`: `crates/idlecore-server/src/lib.rs`
- Reducers `rename_hero`, `choose_hero`, `befriend`, `unfriend`, `silence`, `say`, `heartbeat`: `crates/idlecore-server/src/reducers/session.rs`
- Account rules: `crates/idlecore-server/src/player.rs` (`resolve_login`, `login`, `logout`, `seen`, `address_of_identity`)
- Heartbeat and offline rule: `crates/idlecore-server/src/movement.rs` (`heartbeat`, `is_stale`)
- `Player` table: `crates/idlecore-server/src/types/player_tables.rs`; full schema in [spec 019](../019-database-schema/spec.md)

## Differences from the original spec

| Original | Today |
|---|---|
| FR1: ID is the wallet address (64 hex characters), plus a UUID | Changed: the ID is the typed name; there is no UUID |
| FR2: profile stored on the server | Built |
| FR3: optional display name, up to 20 characters | Built: unique, one change every 30 days |
| FR4: five avatars, geometric shapes | Changed: five drawn characters |
| Bio | Removed |
| FR5: statistics (play time, actions) | Built, on the profile screen |
| FR6: search by address or name | Partial: a friend is added by exact name; there is no search list |
| Index on display name | Built as the private table `hero_name`, whose key is the name |
| `current_hex` optional | Changed: `hex_q`, `hex_r` and `hex_id` are always filled |
| `PlayerManager` | Not wired; the server works directly on the `player` table |
| Open ideas: player tags or roles, admin tools, reputation | Never built |

## Acceptance criteria
- [x] Player created on first login (`creation_from_wallet_address_works` in `player.rs`)
- [x] Later login loads the same account (`empty_identity_claim_binds`, `stale_identity_rebinds_instead_of_locking_out`)
- [x] With several names on one identity, the most recent is active (`newest_address_picks_most_recent_binding`)
- [x] Players not seen for more than 90 s count as offline (`stale_after_online_window` in `movement.rs`)
- [x] Character can be changed and is saved (step 8 and 9 of the `e2e` binary)
- [x] Data persists across sessions (`player` table)
- [x] Display name can be changed from a normal game screen, once every 30 days (`a_name_changes_once_a_month`; tried on a real server on 2026-12-23)
- [x] Two players cannot have the same name (tried on a real server on 2026-12-23)
- [x] Signing out and entering with another name loads the other account (tried on 2026-12-23)
- [x] A new player looks the same to themselves and to others (`everyone_sees_the_same_hero`)
- [x] A refused name change is reported to the player
- [x] Farming on plots counts as harvested (planting is not counted)
- [x] Play time measured correctly (`only_time_in_the_game_counts`)
- [x] Statistics visible to the player and to others (`a_profile_adds_up_the_adventure`)
- [ ] Player search

## Dúvidas

A forma de entrar na conta é a Steam ([spec 038](../038-steam-login/spec.md)); as contas atuais são ligadas a ela. A escolha do personagem é a D4 do [spec 007](../007-cosmetics/spec.md). As respostas de lá valem aqui.

**D1. O nome que os outros veem deve ser o mesmo nome usado para entrar?**
Hoje são dois: o nome de entrada, que identifica a conta, e um nome de exibição opcional, que pode se repetir entre jogadores e só é trocado no painel técnico (F1 ou Z).
- a) (recomendado) Manter separados, com o nome de exibição único e escolhido ao criar o personagem. Assim ninguém se passa por outro, e dá para mudar a forma de entrar sem mudar o nome no jogo.
- b) Manter separados e permitir nomes repetidos, como hoje.
- c) Um nome só, igual ao de entrada, que nunca muda.

**Resposta:** a). Separados: o nome de exibição é único e escolhido ao criar o personagem. _(2026-12-23)_

**D2. Se houver nome de exibição, o jogador pode trocá-lo quando quiser?**
Hoje a troca é livre, sem custo nem limite.
- a) (recomendado) Uma troca grátis a cada 30 dias, em uma tela normal do jogo.
- b) Troca livre, como hoje, mas em uma tela normal.
- c) Troca paga com ouro.
- d) Não pode trocar.

**Resposta:** a). Uma troca grátis a cada 30 dias, em uma tela normal do jogo. _(2026-12-23)_

**D3. Cada pessoa terá um personagem ou vários?**
Hoje cada nome é um personagem separado, e não há limite de nomes. Também não existe botão para sair ou trocar: é preciso reabrir o jogo.
- a) (recomendado) Um personagem por conta, com um botão "Sair da conta" no menu. Combina com a progressão de meses.
- b) Até três personagens por conta, com tela de escolha.
- c) Deixar como está.

**Resposta:** a). Um personagem por conta, com um botão "Sair da conta" no menu. _(2026-12-23)_

**D4. Você quer uma tela de perfil do jogador?**
Hoje o jogo guarda alguns números, mas não mostra nenhum. Na prática, eles ficam parados ou errados: o plantio atual não entra na conta, a poluição saiu do jogo e o tempo de jogo sai errado.
- a) (recomendado) Sim: nome, personagem, nível, profissões, tempo de jogo e contadores corrigidos, e marcas de aventura, como chefes vencidos e lugares descobertos. Outros jogadores também podem abrir.
- b) Sim, mas só o próprio jogador vê.
- c) Não, e os contadores sem uso deixam de ser guardados.

**Resposta:** a). Sim, com nome, personagem, nível, profissões, tempo de jogo, contadores corrigidos, chefes vencidos e lugares descobertos. Outros jogadores também podem abrir. _(2026-12-23)_

**D5. O texto de apresentação ("bio") deve existir?**
Hoje o servidor aceita até 200 letras, mas nenhuma tela mostra ou edita.
- a) (recomendado) Remover: texto livre exige cuidar de ofensas e agrega pouco agora.
- b) Trocar por um título ganho jogando, como "Mestre Ferreiro".
- c) Mostrar e editar na tela de perfil.

**Resposta:** a). Remover. _(2026-12-23)_

**D6. Como um jogador encontra um amigo?**
Hoje não há busca nem lista de amigos. Só dá para convidar para o grupo quem está perto.
- a) (recomendado) Lista de amigos: adicionar pelo nome, ver quem está online e convidar para o grupo de longe.
- b) Só uma busca por nome para convidar para o grupo.
- c) Manter só o convite por proximidade.

**Resposta:** a). Lista de amigos: adicionar pelo nome, ver quem está online e convidar para o grupo de longe. _(2026-12-23)_

**D7. O perfil deve mostrar o equipamento e o progresso de combate?**
Hoje o perfil mostra nível, tempo de jogo, inimigos, chefes, lugares, colheitas, peixes e profissões. Não mostra o que o jogador veste, o andar mais fundo das Profundezas, as estrelas nem a casa, que são o que mais conta num RPG de ação.
- a) (recomendado) Mostrar o equipamento vestido (com aprimoramento), o andar mais fundo e o nível da casa. Ajuda a montar grupo e dá vontade de imitar quem está à frente.
- b) Mostrar só o equipamento.
- c) Manter como está.

**Resposta:**

**D8. Deve existir um ranking entre jogadores?**
Hoje só as Profundezas têm uma classificação semanal. Não há como saber quem venceu mais chefes ou está mais à frente no jogo.
- a) (recomendado) Uma tela de rankings com poucos itens (nível e estrelas, chefes vencidos, andar mais fundo), com opção de ver só os amigos.
- b) Ranking só entre amigos.
- c) Não ter ranking além das Profundezas.

**Resposta:**
