# IdleBot: specs

Cada spec descreve como o jogo funciona **hoje**. O código é a referência: se os dois discordarem, o spec está errado.
Última revisão geral contra o código: 2026-12-22. Specs 038 a 042 escritos em 2026-12-23.

## Como responder às dúvidas

Cada `spec.md` termina com a seção **Dúvidas**. Escreva a resposta na linha `**Resposta:**`, por exemplo `a` ou um texto livre.
Quando a mesma decisão aparece em mais de um spec, ela é respondida em um só; os outros têm um link.
Respondido um spec, ele é atualizado com a decisão e só então o código muda.

Já respondidas: ganho offline baixo (001), Godot removido (021), celular é plataforma (029), login só pela Steam (038), criptomoedas fora do projeto (012) e, no lugar da ecologia, corrupção, constelação, vilas que crescem e profundezas (039 a 042).

Comece por estas, porque outras respostas dependem delas:

1. [029, D5](029-ui-panel-unification/spec.md) e [034, D5](034-combat-game-feel/spec.md): janelas e combate no celular.
2. [010, D3](010-economy/spec.md): em que gastar ouro no dia a dia, além das obras das vilas.

## Índice

### Combate

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [037](037-combat-rebuild/spec.md) THE TICKENING: the combat rebuild, phase by phase | Implementado | 4 |
| [027](027-player-combat/spec.md) Player combat: weapons, attacks, dashes | Parcial | 6 |
| [025](025-enemy-overhaul/spec.md) Enemy overhaul | Implementado | 6 |
| [033](033-weapons-armor-matrix/spec.md) Full weapons & armor ladder (RPG-icons matrix) + armor defense | Parcial | 5 |
| [034](034-combat-game-feel/spec.md) Combat game feel: HLD/Terraria cadence, juice and attack rhythm | Parcial | 5 |
| [030](030-click-attack/spec.md) Click-to-strike + polish pass (weapon scale, labels, select fix) | Parcial | 1 |
| [031](031-weapons-wave-two/spec.md) Second weapon wave: Iron Axe + Frost Sickle | Parcial | 4 |
| [032](032-retire-artless-weapons/spec.md) Retire art-less weapon tiers | Substituído | 2 |
| [036](036-combat-redesign/spec.md) Complete combat redesign: THE BEAT | Substituído | 4 |

### Itens, coleta e progressão

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [022](022-crafting/spec.md) Grass Regrowth, Logs, Craft Bench & Discovery Crafting | Implementado | 6 |
| [004](004-interactions/spec.md) Basic Interactions (Plant, Harvest, Clean) | Parcial | 5 |
| [017](017-level-progression/spec.md) Level Progression System | Parcial | 5 |
| [007](007-cosmetics/spec.md) Cosmetics System | Parcial | 5 |

### Mundo vivo e longo prazo

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [039](039-corruption/spec.md) Corruption | Implementado | 1 |
| [040](040-constellation/spec.md) Constellation | Implementado | 0 |
| [041](041-village-works/spec.md) Villages that grow | Implementado | 1 |
| [042](042-depths/spec.md) The Depths | Implementado | 1 |

### Economia

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [ECOSYSTEM](ECOSYSTEM_SPEC.md) IdleBot — Ecosystem Mechanics Specification | Parcial | 1 |
| [010](010-economy/spec.md) Economy System | Parcial | 2 |
| [001](001-idle-gains/spec.md) Idle Gains Calculation | Parcial | 3 |
| [011](011-marketplace/spec.md) Marketplace System | Parcial | 4 |
| [006](006-vehicles/spec.md) Vehicle System | Parcial | 6 |

### Mundo e mapa

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [002](002-hex-grid/spec.md) Hex Grid Generation and Rendering | Substituído | 5 |
| [003](003-player-spawn/spec.md) Player Spawn and WASD Movement | Parcial | 2 |
| [008](008-teleport/spec.md) Teleport Mechanic | Implementado | 6 |
| [009](009-minimap/spec.md) Minimap and Global Map | Parcial | 5 |
| [016](016-assets/spec.md) Assets (Placeholder → Low-Poly → Polish) | Parcial | 4 |

### Jogadores e interface

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [038](038-steam-login/spec.md) Steam login | Implementado | 2 |
| [014](014-player-identity/spec.md) Player Identity Management | Parcial | 6 |
| [018](018-multiplayer/spec.md) Multiplayer Architecture | Parcial | 3 |
| [029](029-ui-panel-unification/spec.md) Unified UI: one tabbed "Command Panel" | Parcial | 4 |
| [005](005-voice-chat/spec.md) Voice Chat System | Parcial | 4 |

### Técnica

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [019](019-database-schema/spec.md) Database Schema Design | Implementado | 4 |
| [021](021-server-protocol/spec.md) Server-Client Protocol | Parcial | 4 |
| [015](015-scheduler-security/spec.md) Scheduler Security | Parcial | 4 |

### Sistemas que saíram do jogo

| Spec | Estado | Dúvidas abertas |
|---|---|---|
| [020](020-eco-points/spec.md) Eco Points & Hex Rating System | Substituído | 0 |
| [012](012-smart-contracts-anchor/spec.md) Smart Contracts (Solana / Anchor) | Removido | 0 |
| [013](013-wallet-auth/spec.md) Wallet Authentication | Substituído | 0 |
| [023](023-tower-defense-pivot/spec.md) Tower Defense Pivot — Land Claim, Capital City, Raids | Removido | 4 |
| [024](024-capital-progression/spec.md) Capital Progression — Levels, Buildable XP, Grown Territory | Removido | 2 |
| [026](026-td-structure-ui/spec.md) Structure interaction: click-select, attack area, upgrade panel | Substituído | 5 |
| [035](035-td-dirt-path/spec.md) Classic TD path: fixed dirt trace from the frontier to the capital | Removido | 1 |

O número 028 não é usado (ficou reservado para fazenda e vida selvagem, hoje no 004). O próximo livre é o 043.

## Sistemas que existem e ainda não têm spec próprio

Alguns aparecem resumidos em outros specs, mas nenhum é dono das regras:

- Casas bloco a bloco, conforto, cama e baús (`idlecore-core/src/housing.rs`, `idlecore-server/src/{housing,buildings,storage}.rs`)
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
