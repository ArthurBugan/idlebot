use idlecore_core::combat_event::STATUS_OFFLINE;
use spacetimedb::{ReducerContext, Table};
use crate::types::{combat_event, now_secs, player, scheduled_log, transaction, ScheduledLog};

pub fn audit(ctx: &ReducerContext, function: &str, detail: impl AsRef<str>) {
    ctx.db.scheduled_log().insert(ScheduledLog {
        id: 0,
        function_name: function.to_string(),
        timestamp: now_secs(ctx),
        detail: detail.as_ref().to_string(),
    });
}

pub const LOG_KEEP_SECS: u64 = 7 * 86_400;
pub const HISTORY_KEEP_SECS: u64 = 90 * 86_400;
pub const PRUNE_BATCH: usize = 20_000;

pub fn stale(at: u64, now: u64, keep_secs: u64) -> bool {
    at + keep_secs < now
}

fn prune_history(ctx: &ReducerContext) -> usize {
    let now = now_secs(ctx);
    let logs: Vec<u64> = ctx.db.scheduled_log().iter().filter(|l| stale(l.timestamp, now, LOG_KEEP_SECS)).map(|l| l.id).take(PRUNE_BATCH).collect();
    let moves: Vec<u64> = ctx.db.transaction().iter().filter(|t| stale(t.timestamp, now, HISTORY_KEEP_SECS)).map(|t| t.tx_id).take(PRUNE_BATCH).collect();
    let gone = logs.len() + moves.len();
    for id in logs {
        ctx.db.scheduled_log().id().delete(id);
    }
    for id in moves {
        ctx.db.transaction().tx_id().delete(id);
    }
    gone
}

pub fn idle_gains_tick_body(ctx: &ReducerContext) {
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
    audit(ctx, "idle_gains", format!("{} players checked", ctx.db.player().count()));
}

pub fn plant_growth_tick_body(ctx: &ReducerContext) {
    crate::crafting::clear_regrown_stumps(ctx);
    crate::objects::regrow_deco(ctx);
}

pub fn voice_cleanup_tick_body(ctx: &ReducerContext) {
    crate::voice::cleanup(ctx);
    crate::interactions::water_by_rain(ctx);
}

pub fn market_cleanup_tick_body(ctx: &ReducerContext) {
    audit(ctx, "market_cleanup", format!("{} old history rows removed", prune_history(ctx)));
}

pub fn combat_cleanup_tick_body(ctx: &ReducerContext) {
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
    crate::vehicles::retire_old(ctx);
    crate::interactions::retire_old_planting(ctx);
    crate::interactions::reclaim_plots(ctx);
    crate::social::forget_absent(ctx);
    audit(ctx, "eco_maintenance", "abandoned plots reclaimed");
}

pub fn mob_tick_body(ctx: &ReducerContext) {
    use crate::types::scheduled_combat_tick;
    if ctx.db.scheduled_combat_tick().iter().next().is_none() {
        ctx.db
            .scheduled_combat_tick()
            .insert(crate::types::ScheduledCombatTick {
                scheduled_id: 0,
                scheduled_at: spacetimedb::ScheduleAt::Interval(
                    spacetimedb::TimeDuration::from_micros(250_000),
                ),
                payload: 0,
            });
        audit(ctx, "combat_tick_bootstrap", "250 ms fine clock armed");
    }
    crate::combat::tick(ctx);
}

pub fn raid_tick_body(ctx: &ReducerContext) {
    crate::retire::run(ctx);
}

pub fn combat_tick_body(ctx: &ReducerContext) {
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
        assert!(HISTORY_KEEP_SECS > LOG_KEEP_SECS);
    }
}
