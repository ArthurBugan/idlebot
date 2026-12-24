# Plan 001: Idle Gains Calculation

> Corrected on 2026-12-22 to match the code. Behaviour, values and open questions are in [spec.md](spec.md).

## Architecture

### SpacetimeDB table
`idle_gain` in `crates/idlecore-server/src/types/economy_tables.rs`: `player` (primary key, player account name or address), `pending_xp`, `pending_gold`, `last_calculated_at`, `claimed_at`, `away_secs`, `cut_pct`.

### Scheduled function
- **Name:** `idle_gains_tick`, scheduled by the table `scheduled_idle_gains`
- **Interval:** every 5 minutes
- **Logic:** for each offline player, pick the bracket from the time since `last_seen` and add its value to the pending balance

### Client integration
- Built: pending line and "Claim Idle Gains" button in the technical panel (`F1` or `Z`)
- Built: "Bem-vindo de volta" window (`crates/idlecore-client/src/welcome.rs`)

## Testing
1. Bracket calculation: unit tests exist in `idle_config.rs`
2. Job, login and reductions: unit tests in `crates/idlecore-server/src/idle.rs`; the claim reducer has no unit test
3. Window: unit tests in `welcome.rs`

## Dependencies
- Player table and scheduled functions (both exist)
