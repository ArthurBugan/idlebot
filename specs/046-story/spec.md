# Spec 046: The story, "A corrupção acordou"

> **Objective:** give the player a reason to travel, told by the villagers, beside the chapter goals.

**Status:** Implemented
**Reviewed against code:** 2026-12-24

## Current behaviour
- **Plot, "A corrupção acordou".** A voice calls from the Depths. Long ago miners dug a well, found company at the bottom, sealed it with eight stones (one per region) and left without a word. Someone up here answered the voice, and it woke. The corruption is not poison: it is a call too strong for whoever hears it. The Depths copy what the voice remembers, which is why lands and lords repeat there.
- What each region reveals: Campos, the bronze seal with eight holes; Floresta, someone answered; Deserto, copies of our lands below and the word "Fiquem"; Taiga, what the call does to people; Tundra, the Depths copy everything, and "Perdão" on the seal; Montanhas, the miners and the mayor's family; Selva, she was abandoned; Gelo Eterno, the mayor's confession, the last watchman and the farewell.
- 32 parts, 4 per region, in order. A part starts and ends by talking to a villager. The window shows the request, the goal, progress and reward. A "!" floats over the villager who has something to say, and a "?" over the one waiting.
- Goals are hunting a kind, hunting elites of the region, delivering items, carrying a message to another villager, opening chests of caves, ruins or lairs of the region, winning a floor of the Depths or beating the lord of the region.
- A part is offered only from the lowest level of its region (Campos 1, Floresta 8, Deserto 18, Taiga 28, Tundra and Montanhas 38, Selva 45, Gelo Eterno 54); before that the villager says to come back at that level.
- The last region changed order: part 3 is the lord (Arqueiro), and part 4, the end of the story, is winning floor 60 of the Depths. Every other goal is the same as before.
- Reward: XP of 18 kills and gold of 20 kills at the middle level of the region, plus one upgrade stone. The last part of each region pays double, with two stones and a piece of rare or better gear at the player's level (at least the region's lowest).
- The journal (N) and the tracker show the next step. The journal also recalls the last thing discovered. After the end, each villager has a farewell line.
- **Players who were in the old story** keep their part and count. Until they finish one part, the journal and the window show a line saying that the "broken star" was the eight stones of a seal. Nothing already paid is paid again, because a reward belongs to a part number and the number only goes up. Players who had finished the old story see its ending and the farewell lines, but do not replay it.

Parts: Gente nova na vila, Fome não espera, Recado para a bruxa, A coroa do Rei Gosma, Sopa de sombra, Ossos na noite, Boca de caverna, O Ancião que esqueceu, Rota fechada, Mapa por um preço, A sala acesa, Pavio curto, Peixe para o inverno, Os olhos do bando, Marcas na neve, O fim da caçada, Raiz de gelo, Couro de verdade, Descida ao escuro, O broto que não dorme, Ouro que canta, Os que curam a pedra, Passagem alta, Rachar a montanha, Banquete na Selva, Donos do rio, Mais fundo, A última flor, Fim do mapa, Isca de luz, O último vigia, Até logo.

## Where it lives
- Text and rules: `crates/idlecore-core/src/tales.rs` (`TALES`, `LEARNED`, `BRIDGE`, `farewell`)
- Server: `crates/idlecore-server/src/tales.rs`; table `tale_line` (`plot` tells which story the player began)
- Client: `crates/idlecore-client/src/quests/tale.rs`, `quests/journal.rs`, `shop_ui.rs`

## Acceptance criteria
- [x] Every part can be reached in order and has a reward (tests in `tales.rs`)
- [x] No text of the old plot is left (`nothing_is_left_of_the_old_star`)
- [x] Who was in the old story keeps the part and sees the bridge (`only_who_began_the_old_story_needs_the_bridge`)
- [x] The story ends in the Depths, on a boss floor (`the_last_part_is_faced_below`)
- [ ] The whole story played from start to end by a person

## Dúvidas

**D1. O texto da história está bom?**
- a) (recomendado) Ler jogando e anotar o que mudar.
- b) Trocar o enredo.

**Resposta:** b). Trocar o enredo por "A corrupção acordou": algo nas Profundezas espalha a corrupção e cada região revela uma parte da origem, até o confronto lá embaixo. Mantém as 32 partes e as 8 regiões. _(2026-12-24)_

**D2. O que o jogador faz na história depois do fim?**
Hoje, depois de "Até logo", cada morador só tem uma fala de despedida. Como chegar ao nível 60 leva meses, quem termina cedo fica sem fio de história pelo resto do tempo.
- a) (recomendado) Um epílogo curto e repetível por região: "limpar a terra" que ainda tem corrupção, com uma tarefa por semana e prêmio no nível do jogador.
- b) Um segundo capítulo inteiro, escrito depois.
- c) Nada; a história acaba ali.

**Resposta:**

**D3. As oito pedras do lacre devem aparecer no mundo?**
Hoje as pedras só existem no texto: o prefeito diz que guarda cada uma no cofre, mas nada no jogo mostra quantas já foram trazidas.
- a) (recomendado) Um lacre de bronze na praça de cada vila que acende uma pedra por região vencida, visto só pelo próprio jogador.
- b) Mostrar só no diário, como uma linha de progresso.
- c) Deixar como está.

**Resposta:**
