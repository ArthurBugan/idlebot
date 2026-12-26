# IdleBot: specs

Cada spec descreve como o jogo funciona **hoje**. O código é a referência: se os dois discordarem, o spec está errado.
Última revisão geral contra o código: 2026-12-22. Specs 038 a 043 escritos em 2026-12-23 e 044 em 2026-12-24, quando os specs de sistemas que saíram do jogo foram apagados (o histórico do git guarda tudo).

## Como responder às dúvidas

Cada `spec.md` termina com a seção **Dúvidas**. Escreva a resposta na linha `**Resposta:**`, por exemplo `a` ou um texto livre.
Quando a mesma decisão aparece em mais de um spec, ela é respondida em um só; os outros têm um link.
Respondido um spec, ele é atualizado com a decisão e só então o código muda.

Já respondidas: ganho offline baixo (001), Godot removido (021), celular é plataforma (029), login só pela Steam (038), criptomoedas fora do projeto e, no lugar da ecologia, corrupção, constelação, vilas que crescem e profundezas (039 a 042).
Em 2026-12-24 todas as dúvidas abertas foram respondidas. Em 2026-12-25 uma nova revisão contra o código corrigiu os textos e abriu 71 dúvidas novas. As respostas são decisões: a parte "como funciona hoje" de cada spec só muda quando o código mudar.

## Índice

### Combate

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [037](037-combat-rebuild/spec.md) THE TICKENING: the combat rebuild, phase by phase | Implementado | 2 |
| [027](027-player-combat/spec.md) Player combat: weapons, attacks, dashes | Implementado | 2 |
| [025](025-enemy-overhaul/spec.md) Enemy overhaul | Implementado | 3 |
| [033](033-weapons-armor-matrix/spec.md) Full weapons & armor ladder (RPG-icons matrix) + armor defense | Implementado | 2 |
| [034](034-combat-game-feel/spec.md) Combat game feel: HLD/Terraria cadence, juice and attack rhythm | Implementado | 2 |
| [030](030-click-attack/spec.md) Click-to-strike + polish pass (weapon scale, labels, select fix) | Parcial | 0 |
| [031](031-weapons-wave-two/spec.md) Second weapon wave: Iron Axe + Frost Sickle | Implementado | 0 |

### Itens, coleta e progressão

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [022](022-crafting/spec.md) Grass Regrowth, Logs, Craft Bench & Discovery Crafting | Implementado | 1 |
| [004](004-interactions/spec.md) Farming (Till, Plant, Water, Harvest) | Parcial | 2 |
| [017](017-level-progression/spec.md) Level Progression System | Parcial | 0 |
| [007](007-cosmetics/spec.md) Cosmetics System | Parcial | 1 |

### Mundo vivo e longo prazo

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [039](039-corruption/spec.md) Corruption | Implementado | 2 |
| [040](040-constellation/spec.md) Constellation | Implementado | 2 |
| [041](041-village-works/spec.md) Villages that grow | Implementado | 3 |
| [042](042-depths/spec.md) The Depths | Implementado | 2 |
| [045](045-talents-and-unique-gear/spec.md) Talents, unique gear and gentler deaths | Implementado | 2 |
| [046](046-story/spec.md) The story, "A corrupção acordou" | Implementado | 2 |
| [047](047-region-events/spec.md) Region events | Implementado | 3 |
| [048](048-letters-and-gear-trade/spec.md) Letters and gear trade | Implementado | 3 |

### Economia

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [ECOSYSTEM](ECOSYSTEM_SPEC.md) IdleBot — Ecosystem Mechanics Specification | Parcial | 0 |
| [010](010-economy/spec.md) Economy System | Parcial | 0 |
| [001](001-idle-gains/spec.md) Idle Gains Calculation | Parcial | 1 |
| [011](011-marketplace/spec.md) Marketplace System | Parcial | 2 |
| [006](006-vehicles/spec.md) Mounts | Implementado | 2 |

### Mundo e mapa

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [002](002-world-map/spec.md) World map | Parcial | 0 |
| [003](003-player-spawn/spec.md) Player Spawn and WASD Movement | Implementado | 0 |
| [043](043-housing/spec.md) Housing | Implementado | 3 |
| [044](044-living-world/spec.md) Living world | Implementado | 3 |
| [008](008-teleport/spec.md) Teleport Mechanic | Implementado | 1 |
| [009](009-minimap/spec.md) Minimap and Global Map | Parcial | 2 |
| [016](016-assets/spec.md) Assets (Placeholder → Low-Poly → Polish) | Parcial | 2 |

### Jogadores e interface

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [038](038-steam-login/spec.md) Steam login | Implementado | 1 |
| [014](014-player-identity/spec.md) Player Identity Management | Parcial | 2 |
| [018](018-multiplayer/spec.md) Multiplayer Architecture | Parcial | 3 |
| [029](029-ui-panel-unification/spec.md) Unified UI: one tabbed "Command Panel" | Parcial | 1 |

### Técnica

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [019](019-database-schema/spec.md) Database Schema Design | Implementado | 1 |
| [021](021-server-protocol/spec.md) Server-Client Protocol | Parcial | 2 |
| [015](015-scheduler-security/spec.md) Scheduler Security | Parcial | 2 |
| [049](049-backup/spec.md) Backup and restore | Implementado | 1 |
| [050](050-tiktok-live/spec.md) TikTok live | Implementado | 8 |

Números que faltam (005, 012, 013, 020, 023, 024, 026, 028, 032, 035, 036) não são reutilizados. O próximo livre é o 050.

## Sistemas que existem e ainda não têm spec próprio

Alguns aparecem resumidos em outros specs, mas nenhum é dono das regras:

- Vilas, cavernas, ruínas e covis (`villages.rs`, `landmarks.rs`, `sites.rs`)
- Missões, tarefas diárias e livro de coleção (`quests.rs`, `collection.rs`)
- Aprimoramento +1 a +15 (`upgrade.rs`, `glow.rs`)
- Profissões e maestria de armas (`professions.rs`, `mastery.rs`)
- Pesca (`fishing.rs`)
- Grupos e reviver aliados (`party.rs`)
- Opções, troca de teclas e suporte a controle (`idlecore-client/src/{settings,pad}/`)
- Som, partículas, luz e sombras (`idlecore-client/src/{audio,particles}/`, `lighting.rs`, `shadows.rs`)

## Estrutura

```
specs/
├── constitution.md      princípios
├── ECOSYSTEM_SPEC.md    resumo da economia e da progressão
└── <NNN>-<slug>/
    ├── spec.md          como funciona hoje, diferenças do plano original e dúvidas
    ├── plan.md          arquitetura (alguns specs não têm)
    └── tasks.md         checklist (alguns specs não têm)
```

## Regras

- Não há código sem spec, para trabalho não trivial.
- Specs são documentos vivos: mudou o código, atualize o spec junto.
- Números de spec nunca são reutilizados.
- Cite o spec em commits e PRs: `Refs: specs/NNN-slug/`.
- Não amplie o escopo em silêncio: atualize o spec ou divida.
