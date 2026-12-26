use idlecore_core::combat_event::STATUS_OFFLINE;
use idlecore_core::jobs as jb;
use spacetimedb::{ReducerContext, Table};
use crate::jobs;
use crate::types::{combat_event, now_secs, player};

pub fn idle_gains_tick(ctx: &ReducerContext) {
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

pub fn plant_growth_tick(ctx: &ReducerContext) {
    jobs::ran(ctx, jb::PLANTS);
    crate::crafting::clear_regrown_stumps(ctx);
    crate::objects::regrow_deco(ctx);
    crate::tidy::step(ctx);
}

pub fn rain_tick(ctx: &ReducerContext) {
    jobs::ran(ctx, jb::RAIN);
    crate::interactions::water_by_rain(ctx);
    crate::ledger::prune(ctx);
}

pub fn combat_cleanup_tick(ctx: &ReducerContext) {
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

pub fn eco_maintenance_tick(ctx: &ReducerContext) {
    jobs::ran(ctx, jb::UPKEEP);
    crate::interactions::reclaim_plots(ctx);
    crate::social::forget_absent(ctx);
    crate::account::retire_homes(ctx);
}

pub fn mob_tick(ctx: &ReducerContext) {
    jobs::ran(ctx, jb::WORLD);
    crate::combat::tick(ctx);
    crate::account::tick(ctx);
}

pub fn combat_tick(ctx: &ReducerContext) {
    jobs::ran(ctx, jb::COMBAT);
    crate::combat::combat_tick(ctx);
}
