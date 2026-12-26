# Spec 047: Region events

> **Objective:** bring nearby players together without needing a party.

**Status:** Implemented
**Reviewed against code:** 2026-12-24

## Current behaviour
- One event at a time in the world. The first opens 10 minutes after the server has players, the next 25 minutes after one ends. It lasts up to 12 minutes.
- It opens 60 to 95 units from a random online player (not a bot, not in the Depths), on open land, away from villages and houses, at the level of the zone.
- The number to defeat is fixed when it opens, from the living players within 120 units at that moment. The number alive at once follows who is near now, at most 18. Enemies only come back while someone is within 120 units.

| Event | Enemies to defeat (P players near, 1 to 12) | Alive at once |
|---|---|---|
| Horda: one kind of the region | 12 + 8 × P | 5 + 2 × P |
| Chuva de ouro: golden slimes that run away | 5 + 3 × P | 3 + P |
| Capitães à solta: elites | 2 + 2 × P | 1 + P |

- Everyone who defeats at least one enemy is paid, party or not: more for each defeat up to 10, plus an upgrade stone, or two from 5 defeats. The prize also arrives as a letter ([048](../048-letters-and-gear-trade/spec.md)).
- If the time runs out, the enemies left vanish and nobody is paid. The next event comes 25 minutes later.
- Players within 320 units get a message once ("Evento perto de você") and a bar with the count, the time left and their own part; from afar the bar says the distance and direction. The world map and the minimap mark the place with the lair icon, for everyone, at any distance.

## Where it lives
- Rules: `crates/idlecore-core/src/region_events.rs`
- Server: `crates/idlecore-server/src/region_events.rs`; tables `region_event`, `event_deed`, `event_clock`
- Client: `crates/idlecore-client/src/event_hud.rs`, `places/marks.rs`

## Acceptance criteria
- [x] Size grows with people and prize with deeds (tests in `region_events.rs`)
- [x] Winning pays and sends the letter, checked on a local server
- [ ] An event with several real players

## Dúvidas

**D1. Um evento só para o mundo inteiro basta?**
Hoje existe um evento por vez no planeta, aberto perto de um jogador sorteado. Quem está em outro continente quase nunca vê um, e com mais jogadores a chance de cada um cai.
- a) (recomendado) Um evento por vez em cada uma das 6 regiões das vilas, cada um perto de alguém que está ali.
- b) Um evento perto de cada grupo de jogadores, com limite total.
- c) Manter um só.

**Resposta:**

**D2. Quem ajudou e o tempo acabou deve ganhar algo?**
Hoje, se a contagem não chega ao fim em 12 minutos, ninguém recebe nada, mesmo quem derrotou muitos inimigos. Com poucas pessoas, a Horda pede 20 vitórias e pode frustrar quem joga sozinho.
- a) (recomendado) Pagar metade do prêmio por vitória feita, sem as pedras de aprimoramento.
- b) Nada, como hoje; o prêmio cheio só vem com a vitória.
- c) Dar mais tempo quando há só um jogador.

**Resposta:**

**D3. O evento deve terminar com um chefe?**
Hoje os três tipos acabam quando a contagem chega ao fim, e o prêmio é ouro, XP e pedras, sem equipamento próprio. Um chefe no final daria um momento de pico e um motivo para chamar outros.
- a) (recomendado) Sim: ao completar a contagem surge um capitão mais forte, com chance de item raro para todos que ajudaram.
- b) Só nos eventos de Horda.
- c) Não; manter como está.

**Resposta:**
