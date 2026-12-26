# Spec 045: Talents, unique gear and gentler deaths

> **Objective:** make levels and gear change how the character fights, not only the numbers.

**Status:** Implemented
**Reviewed against code:** 2026-12-24

## Current behaviour

### On level-up
- Health is refilled and the player receives `20 × level` gold for each level gained.
- Every 5 levels also give a rare or better item of that level and open a talent.

### Talents
- 12 talents, one every 5 levels up to 60. Each asks for one choice among three. Choices are made in the "Talentos" window (U). No effect appears twice among the 36 options.
- Undoing all choices costs `100 + 75 × talents chosen` gold.

| Level | Fúria | Guardião | Ofícios |
|---|---|---|---|
| 5 | Primeiro golpe (Opener 25) | Pele de ouriço (Thorns 30) | Mãos cheias (DoubleGather 10) |
| 10 | Olho afiado (Precision 5) | Sede de vitória (HealOnKill 4) | Faro para ouro (GoldFind 15) |
| 15 | Golpe final (Execute 20) | Casca grossa (LowGuard 10) | Aprendiz dedicado (Craftsman 25) |
| 20 | Rastro de fogo (FireTrail 40) | Mochila firme (SafePack 50) | Dedo verde (GreenThumb 15) |
| 25 | Ricochete (Ricochet 40) | Passo gelado (Frost 20) | Isca esperta (QuickBite 25) |
| 30 | Sangue quente (Berserk 25) | Magia que cura (SkillHeal 4) | Panela cheia (ExtraPortion 15) |
| 35 | Explosão (KillBlast 50) | Fôlego de caçador (BreathOnKill 15) | Lar doce lar (Homely 5) |
| 40 | Tempestade (Storm 40) | Última chance (LastStand 40) | Terra viva (QuickGrowth 20) |
| 45 | Caça-gigantes (GiantSlayer 20) | Fome de batalha (LeechCrit 3) | Rede dupla (DoubleCatch 20) |
| 50 | Embalo (SkillEmpower 45) | Coração de pedra (Vitality 12) | Tempero forte (LongMeal 50) |
| 55 | Mente rápida (HasteOnKill 12) | Pés leves (LightStep 40) | Olho de pescador (RareCatch 30) |
| 60 | Fúria do herói (Finisher 40) | Muralha (Guard 10) | Banquete (HeartyMeal 50) |

**Paths.** Each column is a path. Choices can be mixed; having 3, 6 and 9 talents of the same path gives a bonus, and each step replaces the one before.

| Path | Bonus | 3 | 6 | 9 |
|---|---|---|---|---|
| Fúria | Might | 3% | 6% | 10% |
| Guardião | Vitality | 4% | 7% | 12% |
| Ofícios | LightWork | 15% | 25% | 40% |

The window shows, for each path, how many talents were chosen, the active bonus and the next one.

**Older choices.** The options changed on 2026-12-24 (`talent_pick.board`). On the first login, choices whose effect and number still exist are kept, even when they moved to another column; the others return for free and a letter says how many. This happens once.

### Unique gear
- Epic and legendary weapons, armour and charms carry one of 14 effects, shown by the end of the name. Common and rare gear has none.
- The effects of worn gear, talents, paths and the meal in use (spec 022) are added together, up to a limit per effect (`Power::cap`).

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
| Might | +N% de dano em todos os golpes |
| Precision | +N% de chance de acerto crítico |
| GiantSlayer | +N% de dano em elites e chefes |
| Finisher | O último golpe da sequência causa +N% de dano |
| Guard | N% menos dano recebido |
| Craftsman | +N% de XP nas profissões |
| GreenThumb | N% de chance de colher a plantação em dobro |
| QuickBite | O peixe morde N% mais rápido |
| ExtraPortion | N% de chance de render uma porção a mais ao cozinhar |
| Homely | Descansar na casa que você construiu dá +N% de XP a mais |
| QuickGrowth | O que você planta cresce N% mais rápido |
| DoubleCatch | N% de chance de pescar dois peixes de uma vez |
| LongMeal | O efeito das comidas dura N% mais |
| RareCatch | +N% de chance de fisgar um peixe mais raro |
| HeartyMeal | Comidas e poções curam N% mais |
| LightWork | Coletar, plantar e pescar gasta N% menos fôlego |

### Dying
- Share of each stack of materials and consumables that falls: nothing below level 10, 25% from 10 to 29, 50% from 30. `SafePack` reduces it. Gear, gold and XP are never lost.
- The screen shows what is lost and a bar with the time left. The rest is in [027](../027-player-combat/spec.md).

## Where it lives
- Rules: `crates/idlecore-core/src/powers.rs`, `talents.rs`
- Server: `crates/idlecore-server/src/powers.rs`, `economy.rs` (`add_xp`), `loot.rs`; tables `talent_pick`, `hero_fire`
- Client: `crates/idlecore-client/src/themes/talents.rs`, `net/td/combat_hud.rs`

## Acceptance criteria
- [x] One choice per tier, only when the level allows it (tests in `talents.rs`)
- [x] No option repeats an effect, and following a path pays at 3, 6 and 9 (`no_effect_or_name_appears_twice`, `following_one_path_pays_at_three_six_and_nine`)
- [x] Older choices keep their meaning or return, once (`old_picks_keep_their_meaning_or_come_back`, `choices_come_back_only_once`; checked on a local server)
- [x] Limits per effect and words for every effect (tests in `powers.rs`)
- [x] Level-up, gold and refill checked on a local server
- [ ] Storm, KillBlast, Thorns, LastStand and SkillEmpower seen in a real fight
- [ ] New attack, fishing and farm effects seen in real play
- [ ] Numbers adjusted after real play

## Dúvidas

**D1. Os talentos e efeitos escolhidos estão bons?**
Foram definidos sem a sua revisão, para o trabalho poder andar.
- a) (recomendado) Jogar algumas semanas e ajustar o que ficar forte ou fraco demais.
- b) Rever a lista agora.

**Resposta:** b). Rever a lista agora: trocar os efeitos repetidos por opções novas, agrupar em caminhos com bônus para quem segue o mesmo e incluir talentos de vida pacífica (fazenda, pesca, cozinha e construção). _(2026-12-24)_

**D2. Talentos de ofício devem disputar lugar com os de luta?**
Hoje cada degrau de talento pede uma escolha entre Fúria, Guardião e Ofícios. Quem escolhe "Dedo verde" ou "Rede dupla" fica mais fraco em combate, que é o centro do jogo, então a maioria tende a nunca pegar os de ofício.
- a) (recomendado) Separar: os talentos de ofício abrem pelo nível das profissões, numa trilha própria, e os níveis do personagem ficam só para luta.
- b) Dar dois pontos a cada degrau, um de luta e um de ofício.
- c) Deixar como está: a escolha difícil é o objetivo.

**Resposta:**

**D3. O jogador deve poder trocar o efeito de uma peça épica ou lendária?**
Hoje o efeito (por exemplo "… da Fúria") é sorteado quando a peça cai e nunca muda. Achar a lendária certa com o efeito certo pode levar meses, e uma lendária com efeito que não combina vira peça de desmontar.
- a) (recomendado) Na bigorna, sortear outro efeito pagando Aprimoramento Arcano e ouro, com custo que sobe a cada troca.
- b) Escolher o efeito, com um material raro de chefe.
- c) Deixar como está: a sorte faz parte da caça.

**Resposta:**
