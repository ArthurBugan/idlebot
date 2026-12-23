# Spec 001: Idle Gains Calculation

> **Objective:** while a player is offline, the server accumulates XP and gold that the player can claim later.

**Status:** Partially implemented
**Reviewed against code:** 2026-12-22

The server side works and pays a small, limited amount per absence. What is missing is the player-facing side: the claim exists only in the hidden technical panel.

## Current behaviour

### Who accumulates, and when

- A scheduled job runs every 300 seconds (5 minutes) and processes every player whose status is `offline`. Online players accumulate nothing. Job details: spec 015.
- A player becomes offline on logout, on disconnect, or when more than 90 seconds pass without activity (this last check runs only when some other player's client sends its heartbeat).
- Offline time is `now - last_seen`, limited to 86,400 seconds (24 hours).

### Amount per absence

| Time away | Total XP | Total gold |
|---|---|---|
| up to 60 seconds | 0 | 0 |
| over 60 seconds, under 1 hour | 10 | 5 |
| 1 hour to under 6 hours | 60 | 30 |
| 6 hours to under 12 hours | 100 | 50 |
| 12 hours or more | 150 | 75 |

Each absence pays the row it reaches **once**. On every run the server adds only the difference between the row reached now and the row already paid at `last_calculated_at` (`accrued_since`). One absence therefore never gives more than 150 XP and 75 gold, however long it lasts. A new absence starts from zero, and its amount is added to whatever is still unclaimed. Several absences on the same day each pay.

Balances accumulated under the old rule, which paid the row again on every run, are kept.

### Reductions

- **No gold spent recently:** each added amount is multiplied by 0.9 from the 8th full day without spending gold, 0.75 from the 16th, and 0.5 from the 31st, rounded down. The count starts at account creation. Any gold spending resets it, except the automatic vehicle upkeep.
- **Repeated logins:** a login less than 300 seconds after the previous login counts as rapid. Two rapid logins in a row block new accumulation for 90 days. The balance already pending is kept and can still be claimed. The player is not told about the block.

### Claiming

- Nothing is paid automatically at login. The pending balance waits, with no expiry, until the player claims it.
- A claim pays the whole balance and zeroes it in the same server transaction. Gold and XP are recorded in the transaction history as `idle_gain`.
- The XP goes through the normal XP path: it can raise the level and receives the rested bonus if that is active at claim time (spec 017).
- In the Bevy client, the only place to see and claim it is the technical panel, hidden by default and opened with `F1` or `Z`. It shows `Idle pending: +{gold}G +{xp}XP` and the button "Claim Idle Gains". There is no welcome-back window, no time-away display, no claim key and no gamepad button for that panel.

### Related

Health also recovers for the time spent offline, at login. That is a separate rule and does not need a claim (spec 037).

## Where it lives

- `crates/idlecore-core/src/idle_config.rs`: `gains_for_time`, `accrued_since`, `MAX_IDLE_SECONDS`
- `crates/idlecore-server/src/idle.rs`: `accrue`, `claim`
- `crates/idlecore-server/src/scheduler.rs`: `idle_gains_tick_body`; armed in `init` in `crates/idlecore-server/src/lib.rs`
- `crates/idlecore-server/src/reducers/economy.rs`: reducer `claim_idle_gains`
- `crates/idlecore-server/src/player.rs`: `resolve_login`, `idle_gains_blocked`, `idle_decay_multiplier`, `logout`
- `crates/idlecore-server/src/movement.rs`: `heartbeat`, `ONLINE_WINDOW_SECS`
- `crates/idlecore-server/src/types/economy_tables.rs`: table `idle_gain` (`player`, `pending_xp`, `pending_gold`, `last_calculated_at`, `claimed_at`). `last_calculated_at` marks how far the current absence has been paid.
- `crates/idlecore-client/src/net/hud.rs`: `update_hud_text`, `HudAction::ClaimIdle`, `toggle_debug_hud`

Not wired (exists in core, never called by server or client):

- `idle_config.rs`: `idle_hours`, `is_idle_eligible`, `validate_idle_duration`, `format_offline_duration`
- `economy.rs`: `calculate_idle_gains`, `apply_idle_gains` (an older, different version of the formula)
- the in-memory scheduler in `crates/idlecore-core/src/scheduler.rs`

`idle::pending` in the server is also never called.

## Differences from the original spec

| Original requirement | Today |
|---|---|
| XP and gold based on offline duration | Kept: one payment per absence, by time bracket |
| Under 1 hour gives 10 XP / 5 gold | Changed: the first 60 seconds give nothing |
| Apply gains automatically on login | Never built: login pays nothing |
| Show pending gains to the player | Partial: only a line in the hidden technical panel; the login window was never built |
| Manual claim | Works, only from the technical panel |
| Cap at 24 hours (150 XP / 75 gold) | Kept per absence; the top row is already reached at 12 hours |
| Calculated on the server every 5 minutes | Kept |
| Atomic update | Kept |
| Pending fields inside the player state | Changed: separate table `idle_gain` |
| Speed-up with premium currency (open question) | Never built |
| Show progress such as "12.5h / 24h" (open question) | Never built |
| Not in the original | Added: reduction for not spending gold, and block for repeated logins |

## Acceptance criteria

- [x] The time bracket returns the values in the table (`idle_config.rs` tests `nothing_before_one_minute`, `bracket_one_hour`, `bracket_six_hours`, `bracket_twelve_hours`, `bracket_twenty_four_hours`, `capped_after_24h`)
- [x] Calculation runs on the server, every 5 minutes, for offline players only (no test)
- [x] A claim pays the full balance once and zeroes it (no test)
- [x] One absence never pays more than 150 XP and 75 gold (`one_absence_pays_the_table_once`, `a_new_absence_starts_from_zero`, `a_clock_going_back_pays_nothing`)
- [ ] Gains applied at login
- [ ] Pending gains shown in the normal game interface
- [ ] Claim available in the normal game interface
- [ ] Tests for spending reduction, login block and claim

## Dúvidas

**D1. Quanto o jogador deve ganhar por ficar fora?**
Quando a pergunta foi feita, o valor da tabela era somado de novo a cada 5 minutos: um dia fora rendia cerca de 32.660 XP e 16.330 de ouro, sem limite. O texto original previa no máximo 150 XP e 75 de ouro por ausência.
- a) (recomendado) Pagar uma vez por ausência, com limite de 24 horas, e depois ajustar os valores ao ritmo de meses do jogo.
- b) Manter a soma a cada 5 minutos, mas com um teto diário.
- c) Deixar como está.

**Resposta:** a). Pagar uma vez por ausência, com valor baixo. _(2026-12-22)_ Feito no código.

**D2. O ganho offline ainda combina com o jogo?**
O jogo agora é um RPG de ação e exploração com progressão de meses. Hoje ficar fora dá XP e ouro diretamente.
- a) (recomendado) Manter como um bônus pequeno de boas-vindas, que nunca compense mais do que jogar.
- b) Trocar por um bônus de descanso: o jogador volta ganhando mais XP por um tempo enquanto joga.
- c) Remover o ganho offline.

**Resposta:** a). Continua, como bônus pequeno; não é o foco do jogo. _(2026-12-22)_

**D3. Como o jogador recebe o que acumulou?**
Hoje só dá para ver e coletar no painel técnico escondido (F1 ou Z), então quase ninguém vai descobrir.
- a) (recomendado) Uma janela "Bem-vindo de volta" ao entrar, com o tempo fora, os valores e um botão de coletar.
- b) Pagar sozinho ao entrar, só com um aviso na tela.
- c) Um botão fixo na tela enquanto houver algo a coletar.

**Resposta:** _(aguardando)_

**D4. O bloqueio de 90 dias por entrar várias vezes seguidas deve continuar?**
Hoje, três entradas seguidas, cada uma a menos de 5 minutos da anterior, bloqueiam novos ganhos por 90 dias, sem avisar. Quem tem internet instável pode cair nisso.
- a) (recomendado) Remover o bloqueio: o primeiro minuto fora já não rende nada e, com um pagamento por ausência, entrar várias vezes traria pouca vantagem.
- b) Reduzir para algo curto, como 1 hora, e avisar o jogador.
- c) Manter os 90 dias.

**Resposta:** _(aguardando)_

**D5. Quem não gasta ouro deve ganhar menos enquanto está fora?**
Hoje o ganho cai 10% depois de 7 dias sem gastar, 25% depois de 15 e 50% depois de 30. O jogador não é avisado.
- a) (recomendado) Remover: pune quem está juntando ouro ou ficou um tempo longe, e um limite por ausência já controla o excesso.
- b) Manter e mostrar a redução na tela de coleta.

**Resposta:** _(aguardando)_
