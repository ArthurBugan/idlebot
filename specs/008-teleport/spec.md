# Spec 008: Teleport Mechanic

> **Objective:** Let the player cross the very large world quickly, for a price in gold, without making exploration pointless.

**Status:** Implemented, with a different design: travel goes from shrine to shrine ("Santuário"), not to any hex on the map. The first version (hex teleport) was removed.

**Reviewed against code:** 2026-12-24

## Current behaviour

### Shrine travel (what the player uses)

- **Where shrines are:** one in each of the 6 villages (Vale do Trigo, Pouso da Garça, Campo Sereno, Acácia Alta, Passo do Vento, Terra Rubra) and one in every exploration site (cave, ruin, lair).
- **Which are open:** each village shrine opens per player, permanently, the first time that player is inside the village. A new player starts with the village where the hero was created. A player from before this rule keeps, on the next entry, the first village plus the village nearest to where they stand, to their bed, to their campfire and to each site they discovered. A site shrine opens per player, permanently, once that player either opened the site chest or had already discovered the site (walked into it) and was within 80 units of its centre, online, when its last guardian fell.
- **How to travel:**
  1. Stand within 6.5 units of any shrine. The hint "Santuário · [T] viaja" appears. The starting shrine does not have to be unlocked.
  2. Press T (rebindable). The world map opens with the closest other open shrine already chosen, or, if there is none, the closest closed village and how to open it.
  3. Click another icon to change the destination, then use "Viajar" or Enter. The card shows the price; the button appears only at a shrine, for an open destination, with enough gold. On a gamepad, the map mode sends Enter with the left face button (X / Square).
- **Map contents:** all villages, plus only the sites this player has discovered. A locked site says "vença os guardiões para liberar o santuário"; a closed village has a lock and says it must be reached on foot once.
- **Price:** `min(5 + round(4 × km), 30 + 6 × level)` gold, where km is the straight line between the two shrines, wrapping around the globe. The cap is 36 at level 1, 90 at level 10 and 330 at level 50. Villages are on different continents, so village-to-village trips always cost the cap. Gold flow is owned by [010](../010-economy/spec.md).
- **Refused when:** dead; not near a shrine; already at the destination; destination not open; in combat; not enough gold. "In combat" means the player was hurt by an enemy in the last 20 s, or an enemy within 60 units is chasing them. The server's reason (in Portuguese) appears as an on-screen message.
- **Arrival:** immediate, on a free slot near the shrine (village) or just outside the gate (site), preferring a slot more than 2.5 units from other online players. If every slot is blocked the trip is refused and nothing is charged. The player gets 5 s of protection from enemies, which ends early if they attack or use a skill.
- **No cooldown**, no travel time and no item needed.
- **Feedback:** a short blue glow with sound at the departure and at the arrival, seen by everyone nearby. The traveller sees the departure glow for 0.35 s before leaving. The map closes on arrival.
- Position, gold and the unlock state are decided by the server; other players receive the new position through the normal player table. The client stops sending its own movement for up to 1.5 s while it waits for the jump.

Beds and campfires are wake-up points after death, not travel destinations.

### First trip to another village ("Além do mar")

- The villages are thousands of kilometres apart: more than a day of non-stop running between any two. So the Fisher ("Pescador") of any village offers a crossing.
- The boat goes to the closest village still closed for that player and costs 3 ropes (Corda). It leaves the player on dry land about 670 m from the village; walking in opens its shrine. The ropes are charged once: until the player gets there, boarding again is free.
- Refused when dead, away from the Fisher, in combat, with every village open, or without the ropes.
- The journal always shows the next step while a village is closed. After boarding, the step also appears in the on-screen tracker and an arrow points to the village.
- Opening a village gives the same XP as discovering a site, and a message.

### Return scroll ("Pergaminho de retorno")

- Takes the player to the last village visited, from anywhere, without a shrine or gold. Used from the quick slot or the bag.
- Made at the workbench with 4 Fibra, 2 Pena and 1 Esporo, or bought from the village Witch for 60 gold.
- Refused when dead, in the depths, in combat, or already in that village. It is spent only when the trip happens. Arrival protection and glow are the same as shrine travel.

### Placing players in tests

`place_for_test(q, r)` serves the `e2e` and `stress` programs. It works only when the database owner has added a row to the private table `test_mode` and the server does not require Steam login. No reducer can add that row. Both programs refuse a server that is not local.

## Where it lives

| Part | Path |
|---|---|
| Rules: price, reach, refusals, landings | `crates/idlecore-core/src/shrines.rs` (`Shrine`, `cost`, `cost_cap`, `refusal`, `near`, `unlocked`, `village_open`, `village_locked`, `villages_known_from`, `scroll_refusal`) |
| Rules: crossing and its quest | `crates/idlecore-core/src/crossing.rs` |
| Shrine placement | `crates/idlecore-core/src/villages.rs`, `crates/idlecore-core/src/landmarks.rs` |
| Server travel and unlock | `crates/idlecore-server/src/shrines.rs` (`travel`, `sail`, `read_return`, `tick`, `mark_cleared`), `crates/idlecore-server/src/sites.rs` (`discover`, `open_chest`, `on_guard_down`) |
| Reducers | `travel_to_shrine`, `sail_to_village`, `place_for_test` in `crates/idlecore-server/src/reducers/shrines.rs` |
| Unlock data | table `site_visit` (`opened_at`, `cleared_at`) for sites; `village_log` (`open`, `last`, `sailing_to`) for villages |
| Glow data | table `travel_glow`, rows live about 6 s |
| Client | `crates/idlecore-client/src/places/` (`mod.rs`, `map.rs`, `marks.rs`, `travel.rs`, `voyage.rs`), registered as `PlacesPlugin` |
| Gamepad on the map | `crates/idlecore-client/src/pad/bindings.rs` (`Mode::Map`) |
| Placing players in tests | `crates/idlecore-server/src/teleport.rs` |

The map itself is owned by [009](../009-minimap/spec.md).

## Differences from the original spec

| Original requirement | Today |
|---|---|
| FR1: click any hex on the map | Changed: choose an open shrine, while standing at a shrine |
| FR2: fixed 100 gold | Changed: by distance, capped by level |
| FR3: check the player has enough gold | Kept, on the server |
| FR4: instant | Kept |
| 1 minute cooldown | Dropped |
| FR5: cooldown timer on screen | Never built in the interface; not needed by shrines |
| FR6: animation / particle effect | Glow and sound at both ends |
| NFR1, NFR2: server decides, position synced | Kept |
| NFR3: no teleport during combat | Kept for shrines |
| Q1: discount with premium currency (owner answered "yes") | Dropped; see D4 |

## Acceptance criteria

- [x] Destination is chosen on the map and must be an open shrine (`a_shrine_suggests_the_closest_trip`, `every_village_is_on_the_map_with_an_open_shrine`)
- [x] A site shrine opens after its chest or its guardians (`a_site_tells_its_level_chest_and_shrine`, `travel_is_refused_for_the_right_reason`)
- [x] Price grows with distance and is capped by level (`short_trips_are_cheap_and_long_ones_are_capped`, `distance_wraps_around_the_globe`)
- [x] Travel is refused when dead, in combat, away from a shrine or short of gold (`travel_is_refused_for_the_right_reason`)
- [x] Gold is charged by the server only when there is a free landing slot (no test)
- [x] The player lands on a free slot (`landings_are_free_near_the_shrine_and_outside`) and the client follows the jump (`only_real_jumps_move_the_body`)
- [x] 5 s of protection on arrival (no test)
- [x] Travel plays a glow and a sound at both ends (`the_traveller_sees_the_glow_before_leaving_but_wakes_at_once`, `a_far_glow_is_quiet`)
- [x] A village opens only for who got there, and old players keep the lands they left a trace in (`walking_in_opens_the_village_once_and_ends_the_crossing`, `an_old_player_keeps_the_start_the_home_and_where_they_stand`, `old_players_keep_every_land_they_left_a_trace_in`)
- [x] Every village can be reached: the boat leaves the player a short walk away (`the_boat_leaves_you_a_short_walk_from_each_village`, `the_fare_is_paid_once`)
- [x] The return scroll is refused like any trip and spent only on success (`the_scroll_is_refused_like_any_trip`)
- [x] Nobody can be placed on the map outside a test server (`players_are_placed_only_on_a_test_server_without_steam`)

## Dúvidas

**D1. O que fazer com o teleporte antigo, aquele que ia para qualquer ponto do mapa?**
Hoje o jogador não consegue usá-lo no jogo principal, mas ele continua no servidor, usado só pelos programas de teste.
- a) Remover do jogo e deixar só os santuários; os testes ganham outra forma de posicionar jogadores (recomendado).
- b) Manter só como ferramenta de administrador.
- c) Trazer de volta para os jogadores, como opção mais cara.

**Resposta:** a). Remover; ficam só os santuários. _(2026-12-24)_

**D2. Todas as vilas devem estar abertas desde o começo?**
Hoje um jogador de nível 1 pode ir para qualquer continente por 36 de ouro, sem nunca ter andado até lá.
- a) Abrir cada vila só depois de o jogador chegar nela a pé uma vez, deixando a vila inicial aberta (recomendado, combina com um jogo de exploração; como as vilas ficam em continentes diferentes, precisaria de um primeiro caminho, por exemplo uma missão).
- b) Deixar como está, para amigos se encontrarem com facilidade.
- c) Abrir as outras vilas por nível ou por capítulo de missão.

**Resposta:** a). Cada vila abre depois da primeira chegada a pé; a inicial já vem aberta. _(2026-12-24)_

**D3. O preço da viagem está bom?**
Hoje custa 5 de ouro mais 4 por quilômetro, com teto de 36 no nível 1, 90 no nível 10 e 330 no nível 50. Viagem entre vilas sempre paga o teto.
- a) Manter e ajustar depois de ver quanto ouro os jogadores acumulam (recomendado).
- b) Deixar mais caro, para a viagem ser uma decisão importante.
- c) Deixar grátis entre vilas e cobrar só para cavernas, ruínas e covis.

**Resposta:** a). Manter o preço. _(2026-12-24)_

**D4. Ainda quer desconto na viagem para quem paga com moeda premium?**
Você respondeu "sim" na versão antiga, mas o desconto nunca foi feito, e o preço da viagem só olha distância e nível.
- a) Desistir do desconto, porque a viagem já é barata (recomendado).
- b) Manter a ideia e definir a moeda e o tamanho do desconto.

**Resposta:** a). Desistir do desconto. _(2026-12-24)_

**D5. A viagem deve ter um efeito visual e som?**
Hoje o personagem simplesmente aparece no destino, sem som próprio.
- a) Um brilho curto com som na saída e na chegada, visto também por quem está perto (recomendado).
- b) Uma preparação de alguns segundos que é cancelada se o jogador levar dano.
- c) Deixar como está.

**Resposta:** a). Brilho curto com som na saída e na chegada. _(2026-12-24)_

**D6. Deve existir um jeito de voltar para casa ou para a vila de longe?**
Hoje é preciso andar até um santuário para viajar; cama e fogueira só servem para acordar depois de cair.
- a) Um pergaminho de retorno, fabricado ou comprado, que leva à última vila visitada (recomendado).
- b) Uma habilidade gratuita com espera longa, por exemplo 30 minutos.
- c) Não ter, para a volta a pé fazer parte da aventura.

**Resposta:** a). Pergaminho de retorno até a última vila visitada. _(2026-12-24)_

**D7. Como encontrar um amigo do grupo que está em outro continente?**
Hoje só se viaja para santuários abertos pelo próprio jogador. Um amigo novo começa numa vila fechada para o outro e precisa de muitas travessias de barco para jogar junto, o que atrapalha o combate em grupo.
- a) (recomendado) Viajar até o santuário mais perto de um amigo do grupo, se o amigo já o abriu, pagando o preço normal; a vila continua fechada para quem viajou até chegar nela a pé.
- b) Abrir para o grupo todas as vilas que qualquer membro já abriu, enquanto estiverem no grupo.
- c) Deixar como está; a exploração vem primeiro.

**Resposta:**
