# Spec 041: Villages that grow

> **Objective:** Give everyone a shared, long-term use for gold and materials: works that improve each village for all players.

**Status:** Implemented
**Reviewed against code:** 2026-12-24

## Current behaviour

- Each village has 5 works with 3 stages. All players donate to the same total, and the building in the village changes with the stage.

| Work | Stage 1 | Stage 2 | Stage 3 |
|---|---|---|---|
| Forja | furnace for everyone | and anvil | and upgrading in the village costs 10% less gold |
| Mercado | market fee 4% | 3% | 2% |
| Estufa | crops near the village grow 10% faster | 20% | 30% |
| Muralha | corruption around grows 25% slower | 50% | 75% |
| Monumento | daily blessing of 10 min (+15% XP) | 20 min | 30 min |

- The market fee uses the best Mercado in the world, because the market is one for all.
- Donations are made inside the village, in the "Mundo" window (X, or T beside a work): 50 or 500 gold, 5 or 50 of a material. Nothing beyond what is missing is taken.
- Donating gives points (1 per 10 gold; materials 1 to 15 each, gold ingot the most) and materials also give 2 XP per point. Points have no other use: the window lists the village's 5 biggest donors.
- Donations are refused while corruption has taken over the land around the village, and for materials locked in storage.
- The Estufa and the Muralha act around their village; where two villages reach, the higher stage counts. A finished stage is only written to the server log: players are not told.
- The blessing can be received every 20 hours.
- Stages never go down.

Amounts per stage are in `Work::needs`. They doubled on 2026-12-24: the last stage asks for 6,000 to 12,000 gold plus materials. Finished stages stay finished and everything already donated still counts.

## Where it lives

- Rules: `crates/idlecore-core/src/works.rs`
- Server: `crates/idlecore-server/src/works.rs`; tables `village_work`, `work_donor`; reducers `donate`, `pray`
- Client: `crates/idlecore-client/src/themes/world_tab.rs`, art in `housing/art.rs`

## Acceptance criteria

- [x] Donations fill needs, never overshoot and raise the stage (tests in `works.rs`)
- [x] Every work looks different at each stage (`every_piece_has_art_in_every_state`)
- [x] Donation and blessing checked on a local server
- [x] Donations made before the increase still count (`gifts_from_before_the_price_rise_still_count`)
- [ ] Amounts checked against the real number of players

## Dúvidas

**D1. As quantidades pedidas estão certas para o número de jogadores?**
O último estágio de cada obra pede de 3.000 a 6.000 de ouro mais materiais raros, igual em todas as vilas.
- a) (recomendado) Observar um mês e ajustar.
- b) Aumentar já.

**Resposta:** b). Aumentar já: dobrar ouro e materiais em todos os estágios. _(2026-12-24)_

**D2. Avisar quando uma obra sobe de estágio?**
Hoje ninguém é avisado: quem doou o último material não vê nada especial, e quem está longe nunca sabe que a vila melhorou.
- a) (recomendado) Mensagem para quem está na vila e uma carta para cada doador da obra, dizendo o novo benefício.
- b) Mensagem para todos os jogadores conectados.
- c) Deixar como está.

**Resposta:**

**D3. Os pontos de doação devem valer alguma coisa?**
Hoje eles só ordenam a lista dos 5 maiores doadores. Doar ouro não dá XP nem outra recompensa, então quem não está no topo tem pouco motivo para continuar.
- a) (recomendado) Marcos pessoais por vila: a cada tantos pontos, uma pedra de aprimoramento ou um título visível.
- b) Só um título para os 5 maiores doadores.
- c) Deixar como está; o benefício da obra já é a recompensa.

**Resposta:**

**D4. O que acontece depois do estágio 3?**
Hoje, com as 5 obras completas, a vila não pede mais nada para sempre e o ouro dos jogadores deixa de ter esse destino. Só a Muralha e o Monumento ajudam no combate.
- a) (recomendado) Uma sexta obra que só abre com as outras completas, voltada ao combate, por exemplo mais eventos de região e chefes perto da vila.
- b) Uma oferenda semanal que mantém um bônus extra enquanto for paga.
- c) Nada; a vila pronta é o fim.

**Resposta:**
