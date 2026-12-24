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
- Donating gives points (1 per 10 gold, more for rarer materials) and materials also give a little XP. The window lists the village's 5 biggest donors.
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
