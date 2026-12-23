# Spec 005: Voice Chat System

> **Objective:** let players in the same hex talk to each other by voice, as if in the same room.

**Status:** Partially implemented (the server can keep a list of who is in a channel; no player can use it and there is no audio)
**Reviewed against code:** 2026-12-22

## Current behaviour

### What the player has
Nothing. The game has no voice, microphone access, mute button, volume control or voice indicator. The Bevy client subscribes to the `voice_channel` table but never reads it, and never calls the voice reducers. There is no text chat either.

### What the server has
A channel is one row in the public table `voice_channel`, keyed by `hex_id`: `players` (JSON list of lowercase addresses), `created_at`, `last_activity` (seconds) and `is_active`.

| Operation | Rule |
|---|---|
| `voice_join(hex_id)` | Does nothing if the caller has no player. The first join creates the row with `is_active = false`. The second distinct player sets `is_active = true`. Joining twice changes nothing. |
| `voice_leave(hex_id)` | Removes the caller and updates `last_activity`. `is_active` becomes false only when the list is empty, so a channel with one player left stays active. Does nothing if the channel does not exist. |
| `voice_cleanup_tick` | Runs every 60 s. Deletes channels whose list is empty and whose `last_activity` is at least 300 s old (`CHANNEL_EMPTY_TIMEOUT_SECS`). Writes a `voice_cleanup` line to `scheduled_log` on every run. |

- Joining and leaving are explicit calls. Walking, teleporting, login, logout and disconnecting do not touch channels.
- The `hex_id` sent by the caller is stored as given; it is not compared with the player's position.
- There is no player limit per channel.
- No official client calls these reducers, so in normal play the table stays empty and the cleanup has nothing to delete.

### Rules in core, not wired
`VoiceChatManager` in `idlecore-core` keeps channels in memory and moves a player between them on a hex change. The server and clients never use it; the server has its own logic. Its rules also differ: it opens a channel for one player and removes an empty one immediately on a move. The voice messages in core `protocol.rs`, `voice_channel_timeout` and the core scheduler's `run_voice_cleanup` are also unused by the server and clients.

## Where it lives

- `crates/idlecore-server/src/voice.rs`: `join`, `leave`, `cleanup`, `CHANNEL_EMPTY_TIMEOUT_SECS`
- `crates/idlecore-server/src/reducers/social.rs`: reducers `voice_join`, `voice_leave`
- `crates/idlecore-server/src/types/economy_tables.rs`: table `VoiceChannel`
- `crates/idlecore-server/src/types/mod.rs`: `ScheduledVoiceCleanup`, `voice_cleanup_tick`
- `crates/idlecore-server/src/scheduler.rs`: `voice_cleanup_tick_body`; the 60 s job is created by `init` in `crates/idlecore-server/src/lib.rs`
- `crates/idlecore-client/src/net/region.rs`: subscription in `GLOBAL_QUERIES`
- `crates/idlecore-core/src/voice.rs`: `VoiceChannel`, `VoiceChatManager` (not wired)
- `crates/idlecore-server/tests/unused/voice_flow_test.rs`: old test file, in a folder Cargo does not build

Related: jobs in [015](../015-scheduler-security/spec.md), connection handling in [018](../018-multiplayer/spec.md), tables in [019](../019-database-schema/spec.md), reducers in [021](../021-server-protocol/spec.md).

## Differences from the original spec

| Original requirement | Today |
|---|---|
| FR1: detect players in the same hex | Not wired: exists only in core `VoiceChatManager` |
| FR2: create a channel when 2+ players share a hex | Changed: the first `voice_join` creates it, the second activates it; no client calls it |
| FR3: join and leave automatically | Not wired: the server only has explicit calls |
| FR4: destroy after 5 min empty | Works on the server: 300 s, checked every 60 s |
| FR5: proximity / voice indicator | Never built |
| FR6: audio quality optimisation | Never built: there is no audio |
| Voice transport with str0m WebRTC | Never built: no crate depends on str0m or another voice library |
| Non-positional sound, no leakage between hexes | Never built |
| NFR1 latency < 100 ms, NFR2 100+ channels, NFR3 48 kbps | Never built or measured |
| Mute button (owner answered yes) | Never built |
| Disconnected player leaves the channel (owner answered yes) | Not wired: `client_disconnected` and `logout` do not call `voice::leave` |
| No recording (owner answered no to recording) | Still the decision; nothing records audio |

## Acceptance criteria

- [x] The server marks a channel active when a second distinct player joins (code only, no automated test)
- [x] The server deletes a channel that has been empty for 5 min (code only, no automated test)
- [ ] A channel is created automatically when 2+ players are in the same hex
- [ ] Changing hex moves the player to the new channel (only in core: `player_move_updates_channels`)
- [ ] A disconnected player leaves the channel
- [ ] Players in the same hex hear each other
- [ ] No audio leaks between hexes
- [ ] An indicator shows voice status
- [ ] Mute button
- [ ] Audio latency < 100 ms

## Dúvidas

**D1. O jogo ainda deve ter conversa por voz?**
Hoje ninguém consegue falar: só existe no servidor uma lista de participantes que o jogo não usa.
- a) Adiar: manter a ideia no papel e não construir agora (recomendado, porque voz é cara de fazer e o foco atual é exploração e progressão)
- b) Construir agora
- c) Desistir e remover o que sobrou no servidor

**Resposta:** _(aguardando)_

**D2. Enquanto não houver voz, você quer uma conversa por texto?**
Hoje os jogadores não têm nenhuma forma de conversar dentro do jogo.
- a) Sim, um chat de texto simples para o grupo e para quem está perto (recomendado: bem mais simples que voz)
- b) Só mensagens prontas e gestos, como "ajuda" e "vem aqui"
- c) Não, deixar sem conversa

**Resposta:** _(aguardando)_

**D3. Se houver voz, quem deve ouvir quem?**
O plano original era ouvir todos no mesmo hexágono. Hoje o jogo já tem grupos de até 4 jogadores, que podem andar separados.
- a) Só o grupo, a qualquer distância (recomendado: evita ouvir estranhos e combina com as lutas em grupo)
- b) Todos que estiverem no mesmo hexágono, como no plano original
- c) Os dois, com o jogador escolhendo

**Resposta:** _(aguardando)_

**D4. Se houver voz, o microfone deve começar ligado ou desligado?**
Você já decidiu que haverá botão de mudo, mas nada foi construído.
- a) Desligado, falando só ao segurar uma tecla (recomendado: mais privacidade e menos ruído)
- b) Desligado, e fica aberto depois que o jogador liga
- c) Ligado assim que entra no canal

**Resposta:** _(aguardando)_
