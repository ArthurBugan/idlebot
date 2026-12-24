use idlecore_core::combat_event::STATUS_OFFLINE;
use idlecore_core::jobs as jb;
use spacetimedb::{ReducerContext, Table};
use crate::jobs;
use crate::types::{combat_event, now_secs, player, scheduled_log, ScheduledLog};

pub fn audit(ctx: &ReducerContext, function: &str, detail: impl AsRef<str>) {
    ctx.db.scheduled_log().insert(ScheduledLog {
        id: 0,
        function_name: function.to_string(),
        timestamp: now_secs(ctx),
        detail: detail.as_ref().to_string(),
    });
}

pub const LOG_KEEP_SECS: u64 = 7 * 86_400;
pub const PRUNE_BATCH: usize = 2_000;

pub fn stale(at: u64, now: u64, keep_secs: u64) -> bool {
    at + keep_secs < now
}

fn prune_logs(ctx: &ReducerContext) -> usize {
    let now = now_secs(ctx);
    let logs: Vec<u64> = ctx.db.scheduled_log().iter().filter(|l| stale(l.timestamp, now, LOG_KEEP_SECS)).map(|l| l.id).take(PRUNE_BATCH).collect();
    for id in &logs {
        ctx.db.scheduled_log().id().delete(id);
    }
    logs.len()
}

pub fn idle_gains_tick_body(ctx: &ReducerContext) {
    jobs::ran(ctx, jb::IDLE);
    let players: Vec<String> = ctx
        .db
        .player()
        .status()
        .filter(STATUS_OFFLINE)
        .map(|p| p.address)
        .collect();
    for address in players {
        crate::idle::accrue(ctx, &address);
    }
}

pub fn plant_growth_tick_body(ctx: &ReducerContext) {
    jobs::ran(ctx, jb::PLANTS);
    crate::crafting::clear_regrown_stumps(ctx);
    crate::objects::regrow_deco(ctx);
    crate::tidy::step(ctx);
}

pub fn voice_cleanup_tick_body(ctx: &ReducerContext) {
    jobs::ran(ctx, jb::RAIN);
    crate::voice::cleanup(ctx);
    crate::interactions::water_by_rain(ctx);
    crate::ledger::prune(ctx);
}

pub fn market_cleanup_tick_body(ctx: &ReducerContext) {
    jobs::ran(ctx, jb::HISTORY);
    let gone = prune_logs(ctx) + crate::ledger::prune_transactions(ctx);
    if gone > 0 {
        audit(ctx, "history_cleanup", format!("{gone} old rows removed"));
    }
}

pub fn combat_cleanup_tick_body(ctx: &ReducerContext) {
    jobs::ran(ctx, jb::EVENTS);
    let now = now_secs(ctx);
    let old: Vec<u64> = ctx
        .db
        .combat_event()
        .iter()
        .filter(|e| e.tick_at + 30 < now)
        .map(|e| e.event_id)
        .collect();
    crate::social::sweep(ctx);
    for id in old {
        ctx.db.combat_event().event_id().delete(id);
    }
}

pub fn eco_maintenance_tick_body(ctx: &ReducerContext) {
    jobs::ran(ctx, jb::UPKEEP);
    crate::vehicles::retire_old(ctx);
    crate::interactions::retire_old_planting(ctx);
    crate::interactions::reclaim_plots(ctx);
    crate::social::forget_absent(ctx);
    crate::account::retire_homes(ctx);
}

pub fn mob_tick_body(ctx: &ReducerContext) {
    jobs::ran(ctx, jb::WORLD);
    crate::combat::tick(ctx);
    crate::account::tick(ctx);
}

pub fn combat_tick_body(ctx: &ReducerContext) {
    jobs::ran(ctx, jb::COMBAT);
    crate::combat::combat_tick(ctx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_is_dropped_only_after_its_keep_time() {
        let now = 200 * 86_400;
        assert!(!stale(now, now, LOG_KEEP_SECS));
        assert!(!stale(now - LOG_KEEP_SECS, now, LOG_KEEP_SECS));
        assert!(stale(now - LOG_KEEP_SECS - 1, now, LOG_KEEP_SECS));
    }
}
