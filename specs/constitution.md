# IdleBot — Constitution

> **Princípios inegociáveis para o desenvolvimento do IdleBot.**
> Leia este arquivo antes de qualquer alteração.

## Regras Fundamentais

1. **Spec junto com o código** — o `spec.md` é atualizado na mesma mudança que o código (D3)
2. **Testes não são opcionais** — ≥1 assert por requisito novo comportamento
3. **Secrets nunca no código** — `.env` (gitignored) local, secret manager em produção
4. **Falhe alto, não silenciosamente** — Use `anyhow`, `thiserror`, nunca `unwrap()` em código de produção
5. **Mudanças no banco são aditivas** — colunas e tabelas novas em vez de apagar dados; limpezas só com backup pedido
6. **Plano e tarefas só em trabalho grande** — o resto vai direto do spec para o código e os testes

## Regras do IdleBot

7. **Economia balanceada** — verificar após cada mudança (valores no spec 010)
8. **Ganho offline no servidor** — calculado a cada 5 minutos pelo servidor (spec 001)
9. **Proximidade de voz** — princípio original, não construído (ver D2)
10. **Identidade** — a conta é a da Steam (spec 038); sem a chave configurada no servidor, ainda se entra digitando um nome

## Stack em uso

- **Cliente:** Bevy 0.20.1 (Rust), nativo e web (WebGPU)
- **Servidor:** SpacetimeDB 2.19 (self-hosted)
- **Som:** bevy_kira_audio 0.27
- **Linguagem:** Rust, edição 2021
- **Login:** serviço web em Bun (`docker/`), com OpenID da Steam
- **Voz:** adiada; antes vem o chat de texto (spec 018)

## Fluxo SDD

```
[Dono] → SPEC (o quê) → CÓDIGO + TESTES + SPEC atualizado → REVISÃO → MERGE
```

## Agentes

| Agente | Responsabilidade |
|--------|------------------|
| `leader` | Orquestrar fluxo, revisar specs |
| `spec_author` | Escrever specs de features |
| `architect` | Planos técnicos, decisões |
| `implementer` | Código de tarefas específicas |
| `reviewer` | Validar que tarefas estão completas |

## Onde Olhar

| Preciso de... | Arquivo |
|---|---|
| Proposta original (histórico, não descreve o jogo atual) | `PROPOSAL.md` |
| Estado de cada spec e dúvidas abertas | `specs/README.md` |
| Economia e progressão, em resumo | `specs/ECOSYSTEM_SPEC.md` |

## O Que NÃO Fazer

- Não invente APIs sem spec aprovado
- Não amplie escopo silenciosamente — atualize o spec
- Não pule linting/tests com flags de bypass
- Não escreva propriedades da struct como `#[serde(skip_serializing)]` sem razão clara
- Não use `unwrap()` em código de produção — use `?` ou `expect()` com mensagem clara

---

## Dúvidas

**D1. A carteira cripto continua sendo a identidade do jogador (regra 10)?**
**Resposta:** não. O login planejado é pela Steam ([038](038-steam-login/spec.md)). _(2026-12-22)_

**D2. A voz por proximidade continua sendo um princípio (regra 9)?**
**Resposta:** não por enquanto. A voz foi adiada; vem antes o chat de texto ([018, D5](018-multiplayer/spec.md)). _(2026-12-23)_

**D3. Quais regras de processo valem de verdade?**
Hoje as regras pedem spec aprovado antes de qualquer código, plano, tarefas, revisão e CHANGELOG. Na prática, vários sistemas foram feitos sem spec e não existe CHANGELOG.
- a) (recomendado) Simplificar: atualizar o `spec.md` junto com o código e manter os testes obrigatórios; plano e tarefas só para trabalhos grandes.
- b) Manter tudo e passar a seguir à risca.

**Resposta:** a). Simplificar. _(2026-12-24)_

---

**Última atualização:** 2026-12-22
