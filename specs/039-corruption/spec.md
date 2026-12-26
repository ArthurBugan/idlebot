# Spec 039: Corruption

> **Objective:** Give the shared map a living threat that players push back together. It replaces the old ecology theme.

**Status:** Implemented
**Reviewed against code:** 2026-12-25

## Current behaviour

### How it spreads

- The map is divided into areas of 64 x 64 tiles. Areas that contain a village, or that are mostly water, never get corrupted.
- Corruption appears near players: at most 2 corrupted areas in the 3 x 3 areas around each one. A new one starts at 10%. Players in the Depths and bots do not count.
- It grows 1% per minute while players are around, up to 100%. A village Wall slows it ([041](../041-village-works/spec.md)).
- A purified area stays clean for 6 hours. An area nobody visits for 3 days is forgotten.

### What it changes

| Effect | At 100% (grows in proportion) |
|---|---|
| Gold and XP from roaming enemies | +50% |
| Chance of elites | +18 points |
| Light and minimap ground | purple tint |

At 100% a boss appears 40 to 65 units from a player in the area: the region's lair boss, 2 levels above the zone, with lair-boss health. If it leaves, another comes 1 minute later. At 100% kills, elites and rifts no longer lower the level; only the boss does. Defeating it purifies the whole area and gives triple purification points (30).

### Pushing it back

| Deed | Reduction | Help points |
|---|---|---|
| Kill an enemy | 0.5% | 1 |
| Kill an elite | 2% | 3 |
| Close a rift | 5% | 5 |
| Clear a cave, ruin or lair | 10% | 6 |

- The reduction is divided by the square root of the number of people helping in the area. The Aurora star ([040](../040-constellation/spec.md)) raises it.
- **Rifts:** up to 2 per area, for 15 minutes, with 3 guardians each. With the guardians dead, T beside the rift closes it and gives 5 purification points.
- **Purified area:** everyone with at least 3 help points gets 10 purification points and 30 minutes of blessing (+15% XP).

### Ranks

Purification points use the old `eco_points` column, so earlier points count. Ranks: Aprendiz (0), Purificador (100), Guardião da Luz (500), Farol do Mundo (1,000). The rank colours the aura under the player's own hero.

The "Mundo" window (X) shows the level, the rewards, the rank and the blessing.

## Where it lives

- Rules: `crates/idlecore-core/src/corruption.rs`
- Server: `crates/idlecore-server/src/corruption.rs`; tables `corruption`, `corruption_spot`, `purifier`, `blessing`
- Client: `crates/idlecore-client/src/themes/` (`mod.rs`, `rifts.rs`, `world_tab.rs`), `minimap.rs`, `lighting.rs`, `zone_hud.rs`

## Acceptance criteria

- [x] Corruption seeds, grows, is reduced by the four deeds and never enters village areas (tests in `corruption.rs`)
- [x] Boss at 100% and rift with guardians (checked on a local server)
- [x] Clean land keeps its colours (`clean_land_keeps_its_colours_and_corrupted_land_turns_purple`)
- [ ] Balance checked with real players

## Dúvidas

**D1. A corrupção deve avançar mesmo sem ninguém por perto?**
Hoje ela só cresce onde há jogadores, para ninguém voltar e achar tudo tomado.
- a) (recomendado) Manter assim.
- b) Crescer devagar no mundo todo.

**Resposta:** a). Manter assim. _(2026-12-24)_

**D2. Deixar a corrupção em 100% deve render mais do que limpá-la?**
Hoje, aos 100%, a área dá +50% de ouro e XP e mais elites, e matar inimigos não baixa mais o nível; só o chefe limpa. Quem não mata o chefe pode caçar ali com o bônus máximo sem fim.
- a) (recomendado) Aos 100% a área transborda: enquanto o chefe estiver vivo, a corrupção se espalha para uma área vizinha de tempos em tempos.
- b) Aos 100% o bônus de ouro e XP some até o chefe cair.
- c) Deixar como está: caçar no máximo é a recompensa pelo risco.

**Resposta:**

**D3. Os títulos de purificação devem ir além de 1.000 pontos?**
Hoje o último título (Farol do Mundo) chega com 1.000 pontos, perto de 100 áreas limpas ou 33 chefes: algumas semanas de jogo diário. Depois disso os pontos não servem para mais nada.
- a) (recomendado) Mais títulos até 10.000 pontos, cada um com uma cor nova de aura.
- b) Trocar pontos por pedras de aprimoramento e relíquias.
- c) Deixar como está.

**Resposta:**
