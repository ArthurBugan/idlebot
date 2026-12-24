# Spec 045: Talents, unique gear and gentler deaths

> **Objective:** make levels and gear change how the character fights, not only the numbers.

**Status:** Implemented
**Reviewed against code:** 2026-12-24

## Current behaviour

### On level-up
- Health is refilled and the player receives `20 × level` gold for each level gained.
- Every 5 levels also give a rare or better item of that level and open a talent.

### Talents
- 12 talents, one every 5 levels up to 60. Each asks for one choice among three. Choices are made in the "Talentos" window (U).
- Undoing all choices costs `100 + 75 × talents chosen` gold.

| Level | Option 1 | Option 2 | Option 3 |
|---|---|---|---|
| 5 | Primeiro golpe (Opener 25) | Pele de ouriço (Thorns 30) | Mãos cheias (DoubleGather 10) |
| 10 | Sede de vitória (HealOnKill 4) | Fôlego de caçador (BreathOnKill 12) | Faro para ouro (GoldFind 15) |
| 15 | Golpe final (Execute 20) | Casca grossa (LowGuard 10) | Pés leves (LightStep 25) |
| 20 | Rastro de fogo (FireTrail 40) | Embalo (SkillEmpower 30) | Mochila firme (SafePack 50) |
| 25 | Ricochete (Ricochet 40) | Passo gelado (Frost 20) | Corpo forte (Vitality 8) |
| 30 | Sangue quente (Berserk 25) | Magia que cura (SkillHeal 4) | Colheita farta (DoubleGather 15) |
| 35 | Explosão (KillBlast 50) | Mente rápida (HasteOnKill 8) | Caçador de tesouros (GoldFind 25) |
| 40 | Tempestade (Storm 40) | Última chance (LastStand 40) | Dança (LightStep 30) |
| 45 | Emboscada (Opener 35) | Fome de batalha (LeechCrit 3) | Coração de pedra (Vitality 10) |
| 50 | Carrasco (Execute 30) | Muralha (LowGuard 12) | Terra queimada (FireTrail 50) |
| 55 | Corrente (Ricochet 50) | Espinheiro (Thorns 60) | Nada se perde (SafePack 50) |
| 60 | Olho do furacão (Storm 60) | Renascer (LastStand 60) | Fúria do herói (Berserk 40) |

### Unique gear
- Epic and legendary weapons, armour and charms carry one of 14 effects, shown by the end of the name. Common and rare gear has none.
- The effects of worn gear and talents are added together, up to a limit per effect (`Power::cap`).

| Name | Effect | Epic | Legendary |
|---|---|---|---|
| … da Fúria | Berserk | 20 | 35 |
| … do Urso | LowGuard | 10 | 18 |
| … das Brasas | FireTrail | 30 | 55 |
| … da Raposa | Ricochet | 35 | 60 |
| … das Tempestades | Storm | 35 | 60 |
| … dos Espinhos | Thorns | 40 | 80 |
| … da Aurora | HealOnKill | 4 | 8 |
| … do Abismo | Frost | 15 | 25 |
| … da Ruína | KillBlast | 40 | 70 |
| … do Ceifador | Execute | 20 | 35 |
| … dos Ecos | SkillEmpower | 25 | 45 |
| … do Vampiro | LeechCrit | 2 | 4 |
| … do Vento | HasteOnKill | 5 | 10 |
| … da Fênix | LastStand | 20 | 100 |

### What each effect does (N is the number above)

| Effect | Text in the game |
|---|---|
| Opener | +N% de dano em inimigos com a vida cheia |
| Execute | +N% de dano em inimigos com menos de 30% de vida |
| Berserk | +N% de dano quando sua vida está abaixo de 40% |
| KillBlast | O inimigo derrotado explode e causa N% do golpe em volta |
| Ricochet | O golpe ricocheteia em mais um inimigo com N% do dano |
| Storm | O último golpe da sequência solta raios em até 3 inimigos com N% do dano |
| Frost | O último golpe da sequência congela os passos do inimigo por N/10 s |
| FireTrail | A esquiva deixa fogo no chão: N% do seu dano a cada meio segundo |
| HealOnKill | Derrotar um inimigo cura N% da vida |
| BreathOnKill | Derrotar um inimigo devolve N de fôlego |
| HasteOnKill | Derrotar um inimigo adianta as habilidades em N/10 s |
| LeechCrit | Golpes críticos curam N% da vida |
| Thorns | Quem te acerta recebe N% do dano de volta |
| LowGuard | N% menos dano recebido quando sua vida está abaixo de 50% |
| LastStand | Sobrevive a um golpe mortal, uma vez a cada 240 − 1,2 × N s |
| SkillEmpower | Depois de usar uma habilidade, o próximo golpe causa +N% de dano |
| SkillHeal | Usar uma habilidade cura N% da vida |
| GoldFind | +N% de ouro dos monstros |
| DoubleGather | N% de chance de coletar em dobro |
| SafePack | Perde N% menos itens ao cair em combate |
| Vitality | +N% de vida máxima |
| LightStep | A esquiva gasta N% menos fôlego |

### Dying
- Share of each stack of materials and consumables that falls: nothing below level 10, 25% from 10 to 29, 50% from 30. `SafePack` reduces it. Gear, gold and XP are never lost.
- The screen shows what is lost and a bar with the time left. The rest is in [027](../027-player-combat/spec.md).

## Where it lives
- Rules: `crates/idlecore-core/src/powers.rs`, `talents.rs`
- Server: `crates/idlecore-server/src/powers.rs`, `economy.rs` (`add_xp`), `loot.rs`; tables `talent_pick`, `hero_fire`
- Client: `crates/idlecore-client/src/themes/talents.rs`, `net/td/combat_hud.rs`

## Acceptance criteria
- [x] One choice per tier, only when the level allows it (tests in `talents.rs`)
- [x] Limits per effect and words for every effect (tests in `powers.rs`)
- [x] Level-up, gold and refill checked on a local server
- [ ] Storm, KillBlast, Thorns, LastStand and SkillEmpower seen in a real fight
- [ ] Numbers adjusted after real play

## Dúvidas

**D1. Os talentos e efeitos escolhidos estão bons?**
Foram definidos sem a sua revisão, para o trabalho poder andar.
- a) (recomendado) Jogar algumas semanas e ajustar o que ficar forte ou fraco demais.
- b) Rever a lista agora.

**Resposta:** _(aguardando)_
