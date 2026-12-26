# Spec 001: Idle Gains Calculation

> **Objective:** while a player is offline, the server accumulates XP and gold that the player can claim later.

**Status:** Implemented
**Reviewed against code:** 2026-12-24

The server pays a small, limited amount per absence, and the "Bem-vindo de volta" window shows it and lets the player collect it.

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

A login after 300 seconds or more away also settles the absence on the spot, so the window is right even if the job has not run yet. Shorter absences are settled only by the job.

Each absence pays the row it reaches **once**. On every run the server adds only the difference between the row reached now and the row already paid at `last_calculated_at` (`accrued_since`). One absence therefore never gives more than 150 XP and 75 gold, however long it lasts. A new absence starts from zero, and its amount is added to whatever is still unclaimed. Several absences on the same day each pay.

Balances accumulated under the old rule, which paid the row again on every run, are kept.

### Reductions

- **No gold spent recently:** each added amount is multiplied by 0.9 from the 8th full day without spending gold, 0.75 from the 16th, and 0.5 from the 31st, rounded down. The count starts at account creation. Any gold spending resets it, except the automatic vehicle upkeep.
- The largest reduction applied since the last claim is stored with the balance (`cut_pct`), so the window can explain it.
- Logging in many times has no effect on the gain. The old 90-day block was removed; a block already stored on an account is ignored (its columns remain, unused).

### Claiming

- Nothing is paid automatically at login. The pending balance waits, with no expiry, until the player claims it.
- A claim pays the whole balance and zeroes it in the same server transaction. Gold and XP are recorded in the transaction history as `idle_gain`.
- The XP goes through the normal XP path: it can raise the level and receives the rested bonus if that is active at claim time (spec 017).
- **Window "Bem-vindo de volta":** shows the time away, the XP, the gold, and, when there was a reduction, one sentence saying why, by how much, and how to undo it.
  - Collect with the button, `T` or Enter, a tap, or the controller's confirm button. "Depois", Esc or the controller's back button closes it and keeps the balance.
  - It opens one second after the player is in the world with nothing else open (panel, map, menu, building, typing), once per entry; it comes back only if the balance grew.
  - It opens only when there is something to collect and either the player was away for 10 minutes or more, or at least 60 XP is waiting.
  - It never opens while the first-steps tips are still running.
- The technical panel (`F1` or `Z`) still has its own line and button.

### Related

Health also recovers for the time spent offline, at login. That is a separate rule and does not need a claim (spec 037).

## Where it lives

- `crates/idlecore-core/src/idle_config.rs`: `gains_for_time`, `accrued_since`, `settles_at_login`, `worth_showing`, `saving_cut_pct`, `after_cut`, `cut_reason`, `away_text`
- `crates/idlecore-server/src/idle.rs`: `grown`, `returned`, `accrue`, `settle`, `claim`
- `crates/idlecore-server/src/scheduler.rs`: `idle_gains_tick_body`; armed in `init` in `crates/idlecore-server/src/lib.rs`
- `crates/idlecore-server/src/reducers/economy.rs`: reducer `claim_idle_gains`
- `crates/idlecore-server/src/player.rs`: `login` (calls `settle`), `saving_cut_pct`, `logout`
- `crates/idlecore-server/src/movement.rs`: `heartbeat`, `ONLINE_WINDOW_SECS`
- `crates/idlecore-server/src/types/economy_tables.rs`: table `idle_gain` (`player`, `pending_xp`, `pending_gold`, `last_calculated_at`, `claimed_at`, `away_secs`, `cut_pct`). `last_calculated_at` marks how far the current absence has been paid.
- `crates/idlecore-client/src/welcome.rs`: the window
- `crates/idlecore-client/src/net/hud.rs`: `HudAction::ClaimIdle` (technical panel)

## Differences from the original spec

| Original requirement | Today |
|---|---|
| XP and gold based on offline duration | Kept: one payment per absence, by time bracket |
| Under 1 hour gives 10 XP / 5 gold | Changed: the first 60 seconds give nothing |
| Apply gains automatically on login | Changed: login settles the balance and the player collects it |
| Show pending gains to the player | Kept: the "Bem-vindo de volta" window |
| Manual claim | Kept, in the window |
| Cap at 24 hours (150 XP / 75 gold) | Kept per absence; the top row is already reached at 12 hours |
| Calculated on the server every 5 minutes | Kept |
| Atomic update | Kept |
| Pending fields inside the player state | Changed: separate table `idle_gain` |
| Speed-up with premium currency (open question) | Never built |
| Show progress such as "12.5h / 24h" (open question) | Never built |
| Not in the original | Added: reduction for not spending gold, shown in the window |

## Acceptance criteria

- [x] The time bracket returns the values in the table (`idle_config.rs` tests `nothing_before_one_minute`, `bracket_one_hour`, `bracket_six_hours`, `bracket_twelve_hours`, `bracket_twenty_four_hours`, `capped_after_24h`)
- [x] Calculation runs on the server, every 5 minutes, for offline players only (no test)
- [x] A claim pays the full balance once and zeroes it (no test)
- [x] One absence never pays more than 150 XP and 75 gold (`one_absence_pays_the_table_once`, `a_new_absence_starts_from_zero`, `a_clock_going_back_pays_nothing`)
- [x] The login settles the absence and never pays the same hours twice (`the_job_and_the_login_never_pay_the_same_hours_twice`, `settles_at_login` in `the_window_only_opens_for_something_worth_collecting`)
- [x] An old block, or many logins in a row, does not stop the gain (`an_old_block_no_longer_stops_the_gain`, `coming_back_fast_never_blocks_anyone`)
- [x] The reduction is applied, remembered and explained (`saving_gold_for_long_cuts_the_gain_and_says_why`, `the_cut_is_applied_and_remembered_until_the_claim`)
- [x] The window opens once per absence and never for nothing (`the_window_comes_once_per_absence_and_never_for_nothing`)
- [x] Collecting works with keyboard, touch and controller, and the key does not reach the game (`collecting_and_leaving_for_later_do_not_leak_the_key_to_the_game`)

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

**Resposta:** a). Janela "Bem-vindo de volta" com botão de coletar. _(2026-12-24)_

**D4. O bloqueio de 90 dias por entrar várias vezes seguidas deve continuar?**
Hoje, três entradas seguidas, cada uma a menos de 5 minutos da anterior, bloqueiam novos ganhos por 90 dias, sem avisar. Quem tem internet instável pode cair nisso.
- a) (recomendado) Remover o bloqueio: o primeiro minuto fora já não rende nada e, com um pagamento por ausência, entrar várias vezes traria pouca vantagem.
- b) Reduzir para algo curto, como 1 hora, e avisar o jogador.
- c) Manter os 90 dias.

**Resposta:** a). Remover o bloqueio. _(2026-12-24)_

**D5. Quem não gasta ouro deve ganhar menos enquanto está fora?**
Hoje o ganho cai 10% depois de 7 dias sem gastar, 25% depois de 15 e 50% depois de 30. O jogador não é avisado.
- a) (recomendado) Remover: pune quem está juntando ouro ou ficou um tempo longe, e um limite por ausência já controla o excesso.
- b) Manter e mostrar a redução na tela de coleta.

**Resposta:** b). Manter a redução e mostrá-la na janela de coleta. _(2026-12-24)_

**D6. O ganho offline deve acompanhar o nível?**
Hoje o valor é fixo: no máximo 150 XP e 75 de ouro por ausência. No começo isso ajuda, mas no nível 30 um único inimigo do mesmo nível já dá 192 XP, e a janela "Bem-vindo de volta" passa a mostrar quase nada.
- a) (recomendado) Escalar com o nível: valer o mesmo que poucos minutos de luta no nível do jogador (por exemplo, até 10 minutos), continuando pequeno mas perceptível.
- b) Trocar por um pacote pequeno pelo nível, como pedras de aprimoramento ou material, em vez de XP e ouro.
- c) Deixar fixo.

**Resposta:**
