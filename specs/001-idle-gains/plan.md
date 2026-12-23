# Plan 001: Idle Gains Calculation

> Corrected on 2026-12-22 to match the code. Behaviour, values and open questions are in [spec.md](spec.md).

## Architecture

### SpacetimeDB table
`idle_gain` in `crates/idlecore-server/src/types/economy_tables.rs`: `player` (primary key, player account name or address), `pending_xp`, `pending_gold`, `last_calculated_at`, `claimed_at`.

### Scheduled function
- **Name:** `idle_gains_tick`, scheduled by the table `scheduled_idle_gains`
- **Interval:** every 5 minutes
- **Logic:** for each offline player, pick the bracket from the time since `last_seen` and add its value to the pending balance

### Client integration
- Built: pending line and "Claim Idle Gains" button in the technical panel (`F1` or `Z`)
- Not built: pending gains window at login

## Testing
1. Bracket calculation: unit tests exist in `idle_config.rs`
2. Scheduled run, reductions and claim: no tests
3. Claim interface: no tests

## Dependencies
- Player table and scheduled functions (both exist)
