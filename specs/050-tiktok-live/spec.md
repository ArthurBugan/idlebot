# Spec 050: TikTok live

> **Objective:** during a TikTok live, each viewer becomes a character in the game. The game's own AI keeps them playing, chat commands steer them, and a director camera shows them to the audience.

**Status:** Implemented
**Reviewed against code:** 2026-12-25

## Current behaviour
- **Own world.** The live runs on its own server (by default a local one on port 3200), never on production. Servers with Steam login only accept a bridge listed in `live_bridge`. Its data folder is `~/Documents/idlebot-live`, outside the repository, with production dumps in `dumps/`.
- **TikTok, Twitch, YouTube and Kick in one world.** The TikTok live stands up (9:16, usually captured on Windows); a Twitch, YouTube and Kick live lies down (1920×1080, captured on the Mac with OBS). Both show the same world, each with its own invisible camera account (`aovivo_camera` standing, `aovivo_horizontal` lying down) and its own director, and neither camera is drawn in the other's picture. Each platform opens and closes its own stage (`live_open` / `live_close`); when one ends only its viewers leave, and the world stays live while any stage is open. Viewers are kept apart by address: `tt-<name>` for TikTok, `tt-tw-<login>` for Twitch, `tt-yt-<channel id>` for YouTube, `tt-kk-<name>` for Kick.
- **Twitch.** Read anonymously from the public chat (IRC over WebSocket, no login). A chat line counts like a TikTok comment; bits are a gift (one per 100 bits, and the words around the cheer still count); a sub, resub or gifted sub is a gift worth 5, a gift of N subs is worth 5·N; a raid brings the raider in with a share-sized reward.
- **YouTube.** Read without login from the live's public chat page, every 1 to 5 s (not the official API, which allows a read only every 20 to 90 s; it can stop working if YouTube changes the page). A chat line counts like a comment; a Super Chat or Super Sticker is a gift (one per 5 of the currency); a new member or milestone is a gift worth 5; N gifted memberships are worth 5·N. The channel can be a handle, a channel id or a video link; without a live the bridge looks again every minute.
- **Kick.** Read without login from Kick's own web chat feed (the realtime socket its site uses, with a guest key; the old Pusher feed no longer answers). A chat line counts like a comment, emotes become their names; a sub is a gift worth 5, N gifted subs are worth 5·N, Kicks are a gift (one per 100), a host brings the host in with a share-sized reward. It is not an official API and can stop working if Kick changes its site.
- **Fully automatic.** The streamer has no character in the live. The game logs in as an invisible camera account (`aovivo_camera`, or `aovivo_horizontal` for the lying-down live) that stands just outside a village, cannot be attacked and never sends its position.
- **Admin page.** Before entering, the game asks for the TikTok, Twitch, YouTube and Kick channels and the SpacetimeDB server; plus a "test without live" switch. With TikTok the window stands up; with only Twitch, YouTube or Kick it lies down at 1920×1080 (`IDLEBOT_LIVE_WIDE=1` forces it for a test). It saves them, opens the chat bridge itself and closes it when the game closes.
- **Joining.** A viewer who comments, enters, likes, follows, shares or sends a gift becomes a character near the camera. The address is `tt-<tiktok name>`, the look is fixed per person, and the name on screen is cleaned (letters of any script, numbers, emojis and symbols, up to 16 characters; invisible and direction-flipping characters are dropped; offensive names become "Viajante 1234").
- **Saved.** Characters keep level and items between lives. When the live ends they leave the world; the next time the viewer shows up they come back.
- **Up to 200 at once.** When full, the viewer quiet for the longest leaves to make room.
- **Resting.** A viewer with no comment, like or gift for 5 minutes leaves the world ("foi descansar") and comes back on their next interaction.
- **Likes, gifts, follows and shares.** Each one gives the person's character a reward and an aura that glows under them (pink for likes, gold for gifts, blue for follows and shares): likes heal 15% and give a little experience; a gift heals fully, gives up to 5 potions, experience and 20 s of extra damage; a follow or share heals half and gives a potion. While the aura lasts (up to 15 minutes) the character also heals 3% of its life once a second (it used to be every tick, 12% a second, which made aura wearers almost unkillable). Characters without an aura lose life and die like anyone. Likes from the same person post on screen at most once every 30 s.
- **AI.** Each character has a style picked from its TikTok name (fighter, gatherer, fisher or explorer) and every 1.2 s chooses: run away when hurt, heal, pick up drops, hunt monsters up to its level plus 0-2, gather plants, logs, rocks and trees, fish with a rod at the nearest water, or roam to a new spot inside the leash. It crafts tools, armour and a fishing rod, places stations, and equips its best gear. A target it cannot reach is dropped for 40 s. New live characters get a wooden sword and two bandages. Every 15 s it also equips its newest skills and uses them in fights, picks talents on its path as it levels, salvages its weakest spare gear past 24 pieces, and gives 4 of a material it has 12 or more of to a nearby character who needs it ("deu 4 Madeira para ana"). At most four characters hunt the same monster. They strike from inside their weapon's reach and chase a little faster than they walk. A drop within 25 units is picked up before the next fight, and drops of live characters are shared among them. A character that walks into a wall slides along it, and if it stays blocked for a second it steps sideways and drops that target for 40 s.
- **Purpose and states.** Every character follows a purpose and a state machine (`live_mind.rs`). Purposes: gain a level, gather materials, catch fish, explore new ground, craft items; each has a target that grows each time it is reached, and they rotate in a cycle picked by the style. When a purpose is done the character celebrates, gets experience and a potion, and the feed shows "concluiu: …". States: explore, hunt, gather, fish, craft, loot, heal, flee, social, obey, celebrate, return. Each 1.2 s the next state is picked in this order: a chat order, fleeing or healing, finishing a celebration, going back when near the leash, a drop nearby, a chat with a nearby character (at most every 45 s), finishing the current hunt, gathering or fishing, the purpose's own work, a fallback job (fishing gets boring after 30 s and is left alone for 45 s), a chance within 30 units, else explore. While exploring the character heads for the nearest tree, water or beatable monster its purpose needs, or keeps a heading in long legs. Those after a level take on monsters one level higher. Every character carries a rod. The close-up card shows the goal ("Meta: Juntar materiais 3/12") and the current state.
- **Commands** (with or without `!`, accents ignored): `lutar`, `coletar`, `explorar [norte|sul|leste|oeste]`, `seguir @nome`, `voltar`, `descansar`, `fabricar`, `dançar`, `livre`, `câmera`, `eu` (also `onde`, `cadê`), `duelo @nome` (also `duelar`, `desafiar`), `grupo` (also `juntos`, `equipe`, `time`), `presente @nome` (also `dar`, `doar`). A command that needs a name and has none is ignored. The command line on screen lists the main ones and fits in 150 characters; the tips cover the rest.
- **Where am I.** `!eu` asks the camera for the person's character, with the same once-a-minute limit as `!câmera`; the character says "Estou aqui!" and the feed tells where it is and what it is doing ("está a 300 passos ao leste da câmera, pescando", or "pertinho da câmera"). It is not stored as an order, so the character keeps doing what it was doing.
- **Speech bubbles.** Any chat line that is not a command is said by the person's character in a bubble over its head (cut to 48 characters, item marks removed, shown 4.5 s, table `live_speech`), and also goes to the feed. A character greets when it joins ("Oi, pessoal!") or comes back ("Voltei!"), says a short line when given a social order ("Bia, eu te desafio!"), and everything it does through the feed (trades, greetings, goals, duel taunts, rally shouts, rescues, gifts and crafted items) is also said in a bubble. The same 2.5 s per person limit applies. Crafting is visible: the character stops for 3 seconds per item and says what it made.
- **Word filter.** A chat line with an offensive word is dropped: it is not said, not shown and not obeyed (the same short list that renames offensive names). There is no way yet to remove or silence one viewer.
- **Duels.** `!duelo @nome` challenges an active live character (self, someone already dueling, or the same pair within 3 minutes is refused with a short line). Both walk to the midpoint and take turns swinging once a second; whether a swing lands is a roll weighted by their gear. First to 2 hits wins, at most 30 seconds, no damage and nothing lost. The winner celebrates and earns a little experience (`live_duel`, `EVENT_DUEL`, `EVENT_DUEL_WON`). A chip shows "Ana 1 VS 0 Bia" while it lasts.
- **Groups and gifts between characters.** Fighters within 60 units form a squad under the highest level and follow the leader's target. `!grupo` makes the character follow the nearest leader and join its fights ("vou com você, X!"). `!presente @nome` sends the character to the named friend (up to 30 seconds) to hand over a material the friend needs or a potion, bandage, mushroom or rod.
- **Rally (world boss).** Two minutes after the live starts and then every 8 minutes, with at least 3 live characters, a boss (a large elite slime, level = the group's average + 2, life scaled by how many are near) appears near the biggest group and lasts at most 3 minutes. Characters within 600 units go fight it, with no limit on hunters. A "CHEFE" marker pulses over it and a chip counts down; the wide shot frames it. When it falls, the banner names who hit it most and everyone who took part earns experience (`live_rally`, `EVENT_RALLY`, `EVENT_RALLY_WON`).
- **Community goal.** The whole live fills one bar ("Comunidade: 140/300 pontos de aventura"): +1 per monster defeated, +1 per fish, +10 per finished goal, +25 per boss. Gifts and likes never count. When it fills, a festival gives every active character experience, a full heal and a celebration, and the next round asks for 150 more (`live_goal`, `EVENT_COMMUNITY`).
- **Rescue.** When a character flees with little life, a friend within 60 units who still has half its life attacks the chaser and says "aguenta, {nick}!" (`EVENT_RESCUE`, at most once a minute for the same friend).
- **Split camera.** A duel (highest priority, 3 to 15 seconds), two characters talking, two pending camera requests, or a recent gift giver and the character nearest them split the screen in two: top and bottom on the standing live, left and right on the lying one, with a gold divider and a name label per half. It splits only when the two are within about 220 units (the world around their midpoint is loaded); closer than 25 units they share one frame. At most one split every 3 shots (duels excepted), 8 to 10 seconds. Far cuts and splits pass through a quick fade to dark. For testing, `IDLEBOT_LIVE_PAIR=1` makes the camera split whenever two characters are 60 to 200 units apart. On the standing live the community bar joins the rotating cards instead of sitting over the picture.
- **Camera requests.** `!câmera` puts the person in a queue (once a minute per person); the camera shows each one for 5 s in order, ahead of its own shots, and skips whoever left. An order lasts 3 minutes. One message per person every 2.5 seconds counts.
- **Leash.** No character goes farther than 1600 units from the camera's post; explore legs stay within 80% of that, so the characters spread over distant lands and the camera cuts to them. The game knows where every live character is, and loads the world around wherever the camera looks.
- **Camera.** It cuts straight to a character farther than 60 units and glides to closer ones. A wide shot of the biggest group (9 s), then two close-ups (11 s each). The camera shows newcomers first, then whoever just gave an order, then whoever was shown least. `PageDown` jumps to the next shot and `PageUp` to the wide one.
- **Rankings.** In the tip's spot, while the tip is away, soft cards fade in and out in turn: highest levels and most time in the game (top 3 among the characters in the live; time adds up across visits); the lying-down live (Twitch, YouTube, Kick) also shows most gifts. The standing TikTok live leaves the gift ranking out: TikTok's LIVE rules forbid pressuring viewers to send gifts, and an unattended live already risks its monetization, so it stays on the safe side (table `live_score`).
- **Big moments.** A level-up ("subiu para o nível N!") or a finished goal ("concluiu a meta!") shows a banner, and the camera cuts to that character for 6 seconds with a level-up burst, at most one such cut every 20 seconds, after gifts and before `!câmera` requests. The character also celebrates.
- **Camera pacing.** Close-ups last 7 to 12 seconds (longer while fighting); a requested shot lasts 8 seconds and the card says "Pedido de {nick}"; wide shots take turns between the three biggest groups; the world around the next shot starts loading a second before the cut. Whoever chatted in the last 10 seconds shows their name even when the close-up is on someone else.
- **Characters meet.** Characters look for others within 40 units, walk over and greet or trade; when someone new joins, the one or two nearest characters go to welcome them. Explorers drift a little toward other characters and take side jobs close to their path. The strength goal is "defeat N monsters" (5 to 8), counted on each kill. A side job (gathering, fishing) tires after a while so characters change activity.
- **Gift spotlight.** When someone sends a gift, the camera goes to their character for 8 seconds (ahead of `!câmera` requests) while fireworks in changing colours burst above them every half second. Gifts that arrive together wait their turn; a giver whose character is not on the map is skipped.
- **Name badges.** Each name grows with level or gifts, whichever is higher: ✦ (level 5 or 1 gift), ★ (10 or 10), ♛ (20 or 50), 👑 (35 or 200). The badge shows on both sides of the name, the name takes the badge's colour, and a framed plate with a thicker coloured edge sits behind it.
- **Getting out of dungeons.** A character that keeps bumping into walls looks for the real way out (a short path search over the blocks around it) and walks through the gap; if it is sealed in, it steps out to the nearest open ground.
- **Smooth movement.** Other characters glide at the pace the server sends updates, learning that rhythm; one character's update no longer makes everyone else rush to their last spot and stop, which looked like stutter.
- **Fishing and armour on screen.** Another character with a line in the water stands in the fishing pose with the rod; the line is pulled in when the character stops fishing, dies or rests, so no float is left on the water. Armour stays on through attacks, fishing and every other action, not only standing and walking.
- **Banners.** A banner welcomes each newcomer and celebrates gifts, follows, shares and likes; gifts go first, likes from the same person do not pile up. The bottom line rotates between the command list and tips about playing.
- **Sound.** Rain is quieter, and half as loud again in the live. If the music stops it starts again within a second. The camera hears only what happens within 3 tiles of where it looks, and the music follows the biome there.
- **TikTok safe area.** In the standing window nothing is drawn in the top 13% (TikTok's header), the bottom 31% (comments and buttons) or the right 16% (action buttons). From the top: "AO VIVO" and the count; a tip that shows for 7 s every 30 s; up to 2 event lines that each stay 4 s and leave (likes, gifts, joins and rests only get the banner, not a second line); then the featured character, framed in the clear band between the event lines and the banner; the banner always stacks just above the card, and the card sits just above the comments. In a close-up only the featured character's name shows. Names over characters keep the same size on screen at any zoom.
- **Fonts.** On the desktop build, text falls back from Inter to Noto Sans, Noto Sans Symbols 1 and 2, Noto Sans Math, Noto Emoji (one colour) and GNU Unifont, so any name shows (all under the SIL Open Font License, in `assets/fonts`). The web build does not load them.
- **Screen.** "AO VIVO", the number of characters, the latest 7 events (4 when the window is taller than wide), a card with the name, level, goal and what the close-up character is doing, and the list of commands. The normal HUD is hidden.
- **Bridge.** `live/bridge.ts` reads TikTok with the open source `tiktok-live-connector` library, and Twitch and YouTube with its own readers (`live/platforms.ts`); `--check --twitch <canal>`, `--check --youtube <@canal>` or `--check --kick <canal>` prints what would be sent without touching the server. TikTok has no official API for this: the library can stop working when TikTok changes, and it sends the channel name to the EulerStream signing service. `--fake` simulates viewers without a live.

## How to run
```bash
live/live.sh start                         # local server
live/live.sh dump && live/live.sh restore  # copy production into it (only when asked)
live/live.sh publish                       # after server changes
live/live.sh game                          # admin page, then the live; capture it in OBS (Twitch/YouTube/Kick only: 1920×1080)
live/live.sh windows                       # Windows bridge; see live/windows/README.md for the full package
cd live && bun brain_eval.ts --config <dir>/cli.toml --secs 150   # score the AI with 30 fake viewers (test server only)
```

## Where it lives
- Rules: `crates/idlecore-core/src/live.rs` (commands, help line, tips, greetings, where-am-I line)
- Server: `crates/idlecore-server/src/live.rs`, `live_events.rs` (duels, rally, goal, rescue), `bots.rs` (`obey`, `live_mind`), `minds.rs`, `reducers/live.rs`; state machine in `crates/idlecore-core/src/live_mind.rs`, styles and plans in `live_brain.rs`; tables `live_bridge` (private, who may call), `live_show`, `live_viewer`, `live_feed`, `live_aura`, `live_event`, `live_camera`, `bot_mind`, `live_stage`, `live_score`, `live_speech`, `live_duel`, `live_rally`, `live_goal`; reducers `live_start`, `live_stop`, `live_open`, `live_close`, `live_join`, `live_say`, `live_cheer`
- Client: `crates/idlecore-client/src/stream/` (live mode with `IDLEBOT_LIVE=1`, `--live` or a program name containing "live"); admin page in `stream/admin.rs`, rules in `stream/setup.rs`, director and split camera in `stream/shots.rs`, chips, rankings and boss marker in `stream/show.rs`, bubbles in `stream/speech.rs`, banners, tips and auras in `stream/cheers.rs`, font fallback in `ui/fonts.rs`
- Bridge: `live/bridge.ts`, `live/rules.ts`, `live/platforms.ts`, `live/live.sh`; AI score in `live/brain_score.ts` and `live/brain_eval.ts`

## Acceptance criteria
- [x] Commands, names, leash and room rules (tests in `live.rs`, `stream/`, `live/rules.test.ts`)
- [x] 30 and 200 simulated viewers on the local server: 160 at once on screen at 60 fps, server around 7% of one core
- [x] A real TikTok live (@arthurcodes, with gifts and likes)
- [x] Two stages at once on the test server (TikTok and Twitch simulated): closing the lying-down live parked only its 30 viewers and left the 15 TikTok ones playing
- [x] Real public chats read in check mode: Twitch messages, a YouTube 24/7 live and a Kick live
- [ ] A real Twitch, YouTube or Kick live of ours, with a gift
- [x] AI score of 95 or more with 30 fake viewers (activity 35, experience per minute 25, variety of states 20, not stuck 10, not dying 10): 66 before the state machine, 95 to 98 after
- [ ] AI score of 95 or more with the togetherness metric folded in (activity 33, experience per minute 24, variety 19, not stuck 9, not dying 9, togetherness 6)

## AI evaluator
`live/brain_eval.ts` runs the fake bridge against the test server, samples every live character every 3 s and prints a report from `live/brain_score.ts`:
- **Activity.** Each step counts 1 when the character gains experience, follows a chat order, or works (hunts, gathers, fishes, crafts, loots, heals, socialises, obeys, celebrates) while moving. Standing still in a work state without moving or gaining experience counts half, since it may be stuck. Purposeful searching counts 0.7, aimless wandering 0.5, standing idle or dead 0.
- **Progress.** Experience per minute against a goal of 60.
- **Variety.** How many different states each character went through, up to 4.
- **Stuck and deaths.** Share of characters that stood still for 6 samples in a row, and share of samples spent dead.
- **Togetherness.** Share of samples where a character has another live character within 30 units; 25% or more gives full credit. It weighs lightly, so a lonely but healthy run still scores around 90 and a healthy social run reaches 95.
- **State changes per minute** and **interactions per minute** (feed lines about trades, greetings, welcomes, duels, groups, gifts and rescues), plus **speech per minute** (new bubbles), are reported without changing the score.

## Dúvidas

**D1. Presentes do TikTok devem dar algo no jogo?**
- a) (recomendado) Sim: um presente dá ao personagem uma poção ou um item visual.
- b) Não, presentes só fazem entrar.

**Resposta:** a) Sim, e curtidas, seguidas e compartilhamentos também dão benefício e aura.

**D2. O que fazer quando os nomes se sobrepõem?**
Quando vários personagens param no mesmo lugar (chefe, festa, grupo), as placas de nome ficam umas em cima das outras e ninguém consegue ler o próprio nome.
- a) (recomendado) Afastar as placas para cima, uma acima da outra, quando se tocam; com mais de 4 juntas, mostrar só as 4 de maior emblema ou de quem falou agora, e um "+N".
- b) Só afastar as placas, sem limite.
- c) Deixar como está.

**Resposta:**

**D3. Como melhorar a tela dividida na live em pé?**
Hoje a tela divide no meio da faixa livre, mas o cartão e o banner ocupam parte da metade de baixo, que fica baixa e mostra pouco do personagem.
- a) (recomendado) Esconder o cartão durante a divisão (cada metade já tem o nome) e dar a altura que sobra para a metade de baixo.
- b) Trocar a divisão por uma janela pequena dentro da tela, no canto livre.
- c) Deixar como está.

**Resposta:**

**D4. Como tirar da live alguém que atrapalha?**
Hoje só existe um filtro fixo de palavras em nomes e falas. Se alguém faz spam ou ofende de outro jeito, não há como remover a pessoa nem calar o personagem dela.
- a) (recomendado) Uma lista de bloqueio na página de administração e um comando para os moderadores do canal (por exemplo `!tirar @nome`), que manda o personagem descansar e ignora a pessoa até o fim da live.
- b) Só a lista na página de administração, mexida pelo dono.
- c) Deixar como está.

**Resposta:**

**D5. Como fazer o espectador voltar na próxima live?**
O personagem fica guardado entre lives, mas nada dá motivo para voltar. Prêmios por presença não envolvem presentes, então não ferem a regra do TikTok.
- a) (recomendado) Contar lives seguidas: quem volta ganha um pequeno bônus e um banner "3ª live seguida!", e o personagem conta no balão o que conquistou da última vez.
- b) Só o banner de boas-vindas com o resumo, sem bônus.
- c) Deixar como está.

**Resposta:**

**D6. O chat deve votar no que acontece no mundo?**
Hoje o chat só comanda o próprio personagem. Uma votação junta todo mundo numa decisão e dá motivo para comentar mesmo sem personagem perto da câmera.
- a) (recomendado) A cada 10 minutos, uma votação de 60 segundos com 2 ou 3 opções (para onde o grupo viaja, qual chefe chamar, chuva ou sol); vota-se com `1`, `2` ou `3` no chat e a barra aparece na tela.
- b) Votação só quando o dono pedir, pela página de administração.
- c) Sem votação.

**Resposta:**

**D7. Quais comandos novos valem a pena?**
Hoje não dá para mandar pescar, e para saber nível e itens o espectador precisa esperar a câmera. A linha de comandos já está perto do limite de 150 caracteres, então os novos iriam para as dicas.
- a) (recomendado) `!pescar` e `!status` (o personagem diz no balão nível, meta e melhor item, e a câmera não muda).
- b) Esses dois mais `!equipar` e `!vender`, deixando o espectador cuidar da mochila.
- c) Nenhum por enquanto.

**Resposta:**

**D8. O que mostrar quando a live está vazia ou com poucos espectadores?**
No começo da live, ou num horário fraco, o mundo fica com um ou dois personagens e a câmera repete as mesmas cenas. Personagens falsos fingindo ser espectadores podem ser vistos como engajamento falso pelas plataformas.
- a) (recomendado) Um modo de espera: a câmera passeia pelo mundo (vilas, chefes, paisagens) com um convite grande "Comente para entrar" até haver 3 personagens.
- b) Trazer, como figurantes marcados "descansando", os personagens de quem já veio em lives passadas.
- c) Deixar como está.

**Resposta:**

**D9. O espectador pode levar o personagem da live para o jogo?**
Hoje o personagem da live vive num servidor separado e nunca chega ao jogo normal. Levar para o jogo pode trazer jogadores novos, mas mistura duas economias e pede um jeito seguro de provar que a conta é da pessoa.
- a) (recomendado) Não levar o personagem, mas dar um item visual no jogo para quem provar que é o espectador (o jogo mostra um código e a pessoa o escreve no chat da live).
- b) Levar o personagem inteiro, com nível e itens.
- c) Manter tudo separado.

**Resposta:**
