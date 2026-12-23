# Spec 040: Constellation

> **Objective:** Keep XP useful after level 60: it becomes stars that the player spends on small permanent bonuses.

**Status:** Implemented
**Reviewed against code:** 2026-12-23

## Current behaviour

- After level 60, every XP counts towards stars. The first costs 50,000 XP and each next one 2,500 more, up to 60 stars.
- The "Estrelas" window (U) shows 13 stars in 4 branches. Each has 5 ranks and costs 1 star per rank.

| Branch | Star | Per rank | Requires |
|---|---|---|---|
| Lâmina | Gume | +1 damage | |
| | Precisão | +1% critical chance | Gume 2 |
| | Fúria | +4% skill damage | Gume 3, Precisão 2; excludes Varredura |
| | Varredura | +4% skill area | Gume 3, Precisão 2; excludes Fúria |
| Escudo | Guarda | +1 defence | |
| | Vitalidade | +10 health | Guarda 2 |
| | Firmeza | -1% damage taken | Guarda 3, Vitalidade 2 |
| Vento | Pulmões | +4 maximum stamina | |
| | Ritmo | -2% skill cooldown | Pulmões 2 |
| | Passada | -4% sprint stamina | Pulmões 3, Ritmo 2 |
| Colheita | Fartura | +3% chance of double gathering | |
| | Fortuna | +4% gold from enemies | Fartura 2 |
| | Aurora | +6% purification | Fartura 3, Fortuna 2 |

- Resetting returns every star and costs 200 gold plus 50 per star spent. The button asks for a second click.
- At level 60 the XP bar shows progress to the next star.
- XP earned past level 60 before this feature counts.

## Where it lives

- Rules: `crates/idlecore-core/src/constellation.rs`
- Server: `crates/idlecore-server/src/constellation.rs`; table `star_chart`; reducers `light_star`, `reset_stars`
- Client: `crates/idlecore-client/src/themes/stars.rs`, XP bar in `inventory/hotbar.rs`

## Acceptance criteria

- [x] Costs, requirements, exclusive pair and reset follow the table (tests in `constellation.rs`)
- [x] Lighting, refusal and reset checked on a local server
- [ ] Time per star measured with real players

## Dúvidas

Nenhuma aberta. O tempo até o nível 60 é a [017, D6](../017-level-progression/spec.md).
