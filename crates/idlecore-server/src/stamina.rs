use spacetimedb::{ReducerContext, Table};

use idlecore_core::constellation as cs;
use idlecore_core::stamina::{self as st, Stamina, Strike, Use};

use crate::types::{now_secs, player, player_stamina, PlayerStamina};

fn rested(ctx: &ReducerContext, addr: &str) -> bool {
    ctx.db.player().address().find(addr.to_string()).is_some_and(|p| p.rested_until > now_secs(ctx))
}

fn row(ctx: &ReducerContext, addr: &str, now: u64) -> PlayerStamina {
    ctx.db.player_stamina().player().find(addr.to_string()).unwrap_or_else(|| fresh_row(addr, now))
}

pub fn fresh_row(addr: &str, now: u64) -> PlayerStamina {
    let s = Stamina::full(0, now);
    PlayerStamina { player: addr.to_string(), stamina: s.value, updated_ms: s.updated_ms, exhausted: false, vigor_xp: 0, moved_ms: 0 }
}

pub fn state_of(r: &PlayerStamina) -> Stamina {
    Stamina { value: r.stamina, updated_ms: r.updated_ms, exhausted: r.exhausted, extra: 0.0 }
}

pub fn with_state(mut r: PlayerStamina, s: Stamina, spent: f32) -> PlayerStamina {
    r.stamina = s.value;
    r.updated_ms = s.updated_ms;
    r.exhausted = s.exhausted;
    r.vigor_xp = st::bumped_xp(r.vigor_xp, st::xp_for_spent(spent));
    r
}

fn live(ctx: &ReducerContext, r: &PlayerStamina) -> Stamina {
    Stamina { extra: crate::constellation::bonus(ctx, &r.player, cs::BREATH) as f32, ..state_of(r) }
}

fn save(ctx: &ReducerContext, r: PlayerStamina) {
    if ctx.db.player_stamina().player().find(&r.player).is_some() {
        ctx.db.player_stamina().player().update(r);
    } else {
        ctx.db.player_stamina().insert(r);
    }
}

pub fn level_of(ctx: &ReducerContext, addr: &str) -> u32 {
    ctx.db.player_stamina().player().find(addr.to_string()).map(|r| st::level_for(r.vigor_xp)).unwrap_or(0)
}

pub fn current(ctx: &ReducerContext, addr: &str, now: u64) -> f32 {
    let r = row(ctx, addr, now);
    live(ctx, &r).current(now, st::level_for(r.vigor_xp), rested(ctx, addr))
}

pub fn try_spend(ctx: &ReducerContext, addr: &str, kind: Use, now: u64) -> Result<(), String> {
    let r = row(ctx, addr, now);
    let level = st::level_for(r.vigor_xp);
    let (next, spent) = live(ctx, &r).try_spend(kind, st::cost_of(kind, level), now, level, rested(ctx, addr)).map_err(str::to_string)?;
    save(ctx, with_state(r, next, spent));
    Ok(())
}

pub fn try_spend_cost(ctx: &ReducerContext, addr: &str, kind: Use, base_cost: f32, now: u64) -> Result<(), String> {
    let r = row(ctx, addr, now);
    let level = st::level_for(r.vigor_xp);
    let (next, spent) = live(ctx, &r).try_spend(kind, st::skill_cost(base_cost, level), now, level, rested(ctx, addr)).map_err(str::to_string)?;
    save(ctx, with_state(r, next, spent));
    Ok(())
}

pub fn spend_or_weaken(ctx: &ReducerContext, addr: &str, now: u64) -> f32 {
    let r = row(ctx, addr, now);
    let level = st::level_for(r.vigor_xp);
    match live(ctx, &r).spend_or_weaken(st::cost_of(Use::Strike, level), now, level, rested(ctx, addr)) {
        Strike::Full(next, spent) => {
            save(ctx, with_state(r, next, spent));
            1.0
        }
        Strike::Weak => st::WEAK_ATTACK_MULT,
    }
}

pub fn sprint_allowed(ctx: &ReducerContext, addr: &str, now: u64) -> bool {
    let r = row(ctx, addr, now);
    live(ctx, &r).allows(Use::Sprint, now, st::level_for(r.vigor_xp), rested(ctx, addr))
}

pub fn dodge_cost(ctx: &ReducerContext, addr: &str) -> f32 {
    st::cost_of(Use::Dodge, level_of(ctx, addr))
}

pub fn refund_dodge(ctx: &ReducerContext, addr: &str, now: u64) {
    restore(ctx, addr, dodge_cost(ctx, addr), now);
}

pub fn drain_sprint(ctx: &ReducerContext, addr: &str, fighting: bool, now: u64) -> bool {
    let mut r = row(ctx, addr, now);
    let level = st::level_for(r.vigor_xp);
    let rest = rested(ctx, addr);
    let elapsed = sprint_elapsed(r.moved_ms, now);
    r.moved_ms = now;
    let s = live(ctx, &r);
    if !s.allows(Use::Sprint, now, level, rest) {
        save(ctx, r);
        return false;
    }
    let (next, spent) = s.drained(st::run_cost(elapsed, level, fighting) * (100 - crate::constellation::bonus(ctx, addr, cs::STRIDE)) as f32 / 100.0, now, level, rest);
    save(ctx, with_state(r, next, spent));
    true
}

pub fn mark_walking(ctx: &ReducerContext, addr: &str) {
    if let Some(mut r) = ctx.db.player_stamina().player().find(addr.to_string()) {
        if r.moved_ms != 0 {
            r.moved_ms = 0;
            ctx.db.player_stamina().player().update(r);
        }
    }
}

pub fn sprint_elapsed(moved_ms: u64, now: u64) -> u64 {
    if moved_ms == 0 {
        return st::MAX_SPRINT_STEP_MS / 2;
    }
    now.saturating_sub(moved_ms).min(st::MAX_SPRINT_STEP_MS)
}

pub fn restore(ctx: &ReducerContext, addr: &str, amount: f32, now: u64) -> bool {
    let r = row(ctx, addr, now);
    let level = st::level_for(r.vigor_xp);
    let rest = rested(ctx, addr);
    let s = live(ctx, &r);
    if s.current(now, level, rest) >= s.max(level) {
        return false;
    }
    let next = s.restored(amount, now, level, rest);
    save(ctx, with_state(r, next, 0.0));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_rows_start_full_without_xp() {
        let r = fresh_row("0xabc", 5_000);
        assert_eq!(r.stamina, st::BASE_MAX);
        assert_eq!(r.updated_ms, 5_000);
        assert!(!r.exhausted);
        assert_eq!(r.vigor_xp, 0);
    }

    #[test]
    fn with_state_copies_and_grants_vigor_xp() {
        let r = fresh_row("a", 0);
        let s = Stamina { value: 40.0, updated_ms: 9_000, exhausted: true, extra: 0.0 };
        let out = with_state(r, s, 6.0);
        assert_eq!(state_of(&out), s);
        assert_eq!(out.vigor_xp, 6);
        let capped = with_state(PlayerStamina { vigor_xp: u64::MAX, ..out }, s, 10.0);
        assert_eq!(capped.vigor_xp, st::xp_for_level(st::MAX_LEVEL));
    }

    #[test]
    fn sprint_elapsed_is_bounded() {
        assert_eq!(sprint_elapsed(0, 10_000), st::MAX_SPRINT_STEP_MS / 2);
        assert_eq!(sprint_elapsed(9_940, 10_000), 60);
        assert_eq!(sprint_elapsed(1_000, 10_000), st::MAX_SPRINT_STEP_MS);
        assert_eq!(sprint_elapsed(20_000, 10_000), 0);
    }
}
