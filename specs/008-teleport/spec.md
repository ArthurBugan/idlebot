# Spec 008: Teleport Mechanic

> **Objective:** Let the player cross the very large world quickly, for a price in gold, without making exploration pointless.

**Status:** Implemented, with a different design: travel goes from shrine to shrine ("Santuário"), not to any hex on the map. The first version (hex teleport) survives only as a leftover reducer.

**Reviewed against code:** 2026-12-22

## Current behaviour

### Shrine travel (what the player uses)

- **Where shrines are:** one in each of the 6 villages (Vale do Trigo, Pouso da Garça, Campo Sereno, Acácia Alta, Passo do Vento, Terra Rubra) and one in every exploration site (cave, ruin, lair).
- **Which are open:** village shrines are always open to everyone. A site shrine opens per player, permanently, once that player either opened the site chest or had already discovered the site (walked into it) and was within 80 units of its centre, online, when its last guardian fell.
- **How to travel:**
  1. Stand within 6.5 units of any shrine. The hint "Santuário · [T] viaja" appears. The starting shrine does not have to be unlocked.
  2. Press T (rebindable). The world map opens with the closest other open shrine already chosen.
  3. Click another icon to change the destination, then use "Viajar" or Enter. The card shows the price; the button appears only at a shrine, for an open destination, with enough gold. On a gamepad, the map mode sends Enter with the left face button (X / Square).
- **Map contents:** all villages, plus only the sites this player has discovered. A locked site says "vença os guardiões para liberar o santuário".
- **Price:** `min(5 + round(4 × km), 30 + 6 × level)` gold, where km is the straight line between the two shrines, wrapping around the globe. The cap is 36 at level 1, 90 at level 10 and 330 at level 50. Villages are on different continents, so village-to-village trips always cost the cap. Gold flow is owned by [010](../010-economy/spec.md).
- **Refused when:** dead; not near a shrine; already at the destination; destination not open; in combat; not enough gold. "In combat" means the player was hurt by an enemy in the last 20 s, or an enemy within 60 units is chasing them. The server's reason (in Portuguese) appears as an on-screen message.
- **Arrival:** immediate, on a free slot near the shrine (village) or just outside the gate (site), preferring a slot more than 2.5 units from other online players. If every slot is blocked the trip is refused and nothing is charged. The player gets 5 s of protection from enemies, which ends early if they attack or use a skill.
- **No cooldown**, no travel time and no item needed.
- **Feedback:** the map closes on arrival. There is no travel animation, particle effect or sound of its own.
- Position, gold and the unlock state are decided by the server; other players receive the new position through the normal player table. The client stops sending its own movement for up to 1.5 s while it waits for the jump.

Beds and campfires are wake-up points after death, not travel destinations.

### Hex teleport (leftover of the first version)

- The reducer `teleport_player(q, r)` still exists. It requires login, a 60 s cooldown, a valid world hex and `floor(100 × sqrt(level))` gold (100 at level 1, 316 at level 10, 1,000 at level 100).
- Its cooldown reads and writes `last_action_at`, the same field used by gathering and tile actions, so it also waits 60 s after those actions.
- **In the Bevy client it cannot be used.** The debug panel (F1 or Z) has a "Teleport (hex)" button, but nothing sets the selected hex any more, so it always answers "click a hex on the map or minimap first".
- Its remaining callers are the `e2e` and `stress` test programs.
- `idlecore-core/src/teleport.rs` holds an older rule set (8-hex range, price also capped at level², animation, UI text) that no server or client code runs. The server imports only its base cost of 100.

## Where it lives

| Part | Path |
|---|---|
| Rules: price, reach, refusals, landings | `crates/idlecore-core/src/shrines.rs` (`Shrine`, `cost`, `cost_cap`, `refusal`, `near`, `unlocked`) |
| Shrine placement | `crates/idlecore-core/src/villages.rs`, `crates/idlecore-core/src/landmarks.rs` |
| Server travel and unlock | `crates/idlecore-server/src/shrines.rs` (`travel`, `mark_cleared`), `crates/idlecore-server/src/sites.rs` (`discover`, `open_chest`, `on_guard_down`) |
| Reducer | `travel_to_shrine` in `crates/idlecore-server/src/reducers/shrines.rs` |
| Unlock data | table `site_visit` (`opened_at`, `cleared_at`) |
| Client | `crates/idlecore-client/src/places/` (`mod.rs`, `map.rs`, `marks.rs`, `travel.rs`), registered as `PlacesPlugin` |
| Gamepad on the map | `crates/idlecore-client/src/pad/bindings.rs` (`Mode::Map`) |
| Leftover hex teleport | `crates/idlecore-server/src/teleport.rs`, `teleport_player` in `reducers/economy.rs`, `try_send_teleport` in `crates/idlecore-client/src/net/hud.rs`, `crates/idlecore-core/src/teleport.rs` |

The map itself is owned by [009](../009-minimap/spec.md).

## Differences from the original spec

| Original requirement | Today |
|---|---|
| FR1: click any hex on the map | Changed: choose an open shrine, while standing at a shrine |
| FR2: fixed 100 gold | Changed: by distance, capped by level |
| FR3: check the player has enough gold | Kept, on the server |
| FR4: instant | Kept |
| 1 minute cooldown | Dropped for shrines; exists only in the leftover hex teleport |
| FR5: cooldown timer on screen | Never built in the interface; not needed by shrines |
| FR6: animation / particle effect | Not wired for shrines. An animation rule exists in core, unused; a burst effect fires only for the hex teleport |
| NFR1, NFR2: server decides, position synced | Kept |
| NFR3: no teleport during combat | Kept for shrines |
| Q1: discount with premium currency (owner answered "yes") | Never built; see D4 |

## Acceptance criteria

Checked by reading the code; the tests named here were not run in this review.

- [x] Destination is chosen on the map and must be an open shrine (`a_shrine_suggests_the_closest_trip`, `every_village_is_on_the_map_with_an_open_shrine`)
- [x] A site shrine opens after its chest or its guardians (`a_site_tells_its_level_chest_and_shrine`, `travel_is_refused_for_the_right_reason`)
- [x] Price grows with distance and is capped by level (`short_trips_are_cheap_and_long_ones_are_capped`, `distance_wraps_around_the_globe`)
- [x] Travel is refused when dead, in combat, away from a shrine or short of gold (`travel_is_refused_for_the_right_reason`)
- [x] Gold is charged by the server only when there is a free landing slot (no test)
- [x] The player lands on a free slot (`landings_are_free_near_the_shrine_and_outside`) and the client follows the jump (`only_real_jumps_move_the_body`)
- [x] 5 s of protection on arrival (no test)
- [ ] Travel plays an animation, effect or sound

## Dúvidas

**D1. O que fazer com o teleporte antigo, aquele que ia para qualquer ponto do mapa?**
Hoje o jogador não consegue usá-lo no jogo principal, mas ele continua no servidor, usado só pelos programas de teste.
- a) Remover do jogo e deixar só os santuários; os testes ganham outra forma de posicionar jogadores (recomendado).
- b) Manter só como ferramenta de administrador.
- c) Trazer de volta para os jogadores, como opção mais cara.

**Resposta:** _(aguardando)_

**D2. Todas as vilas devem estar abertas desde o começo?**
Hoje um jogador de nível 1 pode ir para qualquer continente por 36 de ouro, sem nunca ter andado até lá.
- a) Abrir cada vila só depois de o jogador chegar nela a pé uma vez, deixando a vila inicial aberta (recomendado, combina com um jogo de exploração; como as vilas ficam em continentes diferentes, precisaria de um primeiro caminho, por exemplo uma missão).
- b) Deixar como está, para amigos se encontrarem com facilidade.
- c) Abrir as outras vilas por nível ou por capítulo de missão.

**Resposta:** _(aguardando)_

**D3. O preço da viagem está bom?**
Hoje custa 5 de ouro mais 4 por quilômetro, com teto de 36 no nível 1, 90 no nível 10 e 330 no nível 50. Viagem entre vilas sempre paga o teto.
- a) Manter e ajustar depois de ver quanto ouro os jogadores acumulam (recomendado).
- b) Deixar mais caro, para a viagem ser uma decisão importante.
- c) Deixar grátis entre vilas e cobrar só para cavernas, ruínas e covis.

**Resposta:** _(aguardando)_

**D4. Ainda quer desconto na viagem para quem paga com moeda premium?**
Você respondeu "sim" na versão antiga, mas o desconto nunca foi feito, e o preço da viagem só olha distância e nível.
- a) Desistir do desconto, porque a viagem já é barata (recomendado).
- b) Manter a ideia e definir a moeda e o tamanho do desconto.

**Resposta:** _(aguardando)_

**D5. A viagem deve ter um efeito visual e som?**
Hoje o personagem simplesmente aparece no destino, sem som próprio.
- a) Um brilho curto com som na saída e na chegada, visto também por quem está perto (recomendado).
- b) Uma preparação de alguns segundos que é cancelada se o jogador levar dano.
- c) Deixar como está.

**Resposta:** _(aguardando)_

**D6. Deve existir um jeito de voltar para casa ou para a vila de longe?**
Hoje é preciso andar até um santuário para viajar; cama e fogueira só servem para acordar depois de cair.
- a) Um pergaminho de retorno, fabricado ou comprado, que leva à última vila visitada (recomendado).
- b) Uma habilidade gratuita com espera longa, por exemplo 30 minutos.
- c) Não ter, para a volta a pé fazer parte da aventura.

**Resposta:** _(aguardando)_
