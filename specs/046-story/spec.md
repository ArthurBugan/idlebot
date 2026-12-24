# Spec 046: The story, "A Estrela Partida"

> **Objective:** give the player a reason to travel, told by the villagers, beside the chapter goals.

**Status:** Implemented
**Reviewed against code:** 2026-12-24

## Current behaviour
- A star fell and broke into eight pieces, one per region. The story has 32 parts, 4 per region, in order.
- A part starts and ends by talking to a villager. The window shows who speaks, the request, the goal, progress and reward. A "!" floats over the villager who has something to say.
- Goals are hunting a kind, delivering items, visiting places, going down the Depths or beating the lord of the region.
- Reward: XP of 18 kills and gold of 20 kills at the middle level of the region, plus one upgrade stone. The last part of each region pays double, with two stones.
- The journal (N) and the tracker show the next step. Chapters and daily quests still exist beside the story.

Parts: Gente nova na vila, Fome não espera, Recado para a bruxa, A coroa do Rei Gosma, Sopa de sombra, O uivo da noite, Boca de caverna, O Ancião que esqueceu, Rota fechada, Mapa por um preço, A sala acesa, Pavio curto, Peixe para o inverno, Os olhos do bando, Marcas na neve, O fim da caçada, Raiz de gelo, Couro de verdade, Descida ao escuro, O broto que não dorme, Ouro que canta, Os que curam a pedra, Passagem alta, Rachar a montanha, Banquete na Selva, Donos do rio, Mais fundo, A última flor, Fim do mapa, Isca de luz, O coração embaixo, A estrela inteira.

## Where it lives
- Text and rules: `crates/idlecore-core/src/tales.rs`
- Server: `crates/idlecore-server/src/tales.rs`; table `tale_line`
- Client: `crates/idlecore-client/src/quests/tale.rs`, `quests/journal.rs`, `shop_ui.rs`

## Acceptance criteria
- [x] Every part can be reached in order and has a reward (tests in `tales.rs`)
- [ ] The whole story played from start to end by a person

## Dúvidas

**D1. O texto da história está bom?**
- a) (recomendado) Ler jogando e anotar o que mudar.
- b) Trocar o enredo.

**Resposta:** _(aguardando)_
