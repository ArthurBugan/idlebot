use idlecore_core::combat_event::STATUS_OFFLINE;
use spacetimedb::{ReducerContext, ScheduleAt, Table, TimeDuration};
use crate::types::{player, hex_tile, scheduled_idle_gains, scheduled_plant_growth, scheduled_voice_cleanup, scheduled_market_cleanup, scheduled_eco_maintenance,
    now_secs, scheduled_log, ScheduledLog, combat_event,
};
use std::time::Duration;

pub fn audit(ctx: &ReducerContext, function: &str, detail: impl AsRef<str>) {
    ctx.db.scheduled_log().insert(ScheduledLog {
        id: 0,
        function_name: function.to_string(),
        timestamp: now_secs(ctx),
        detail: detail.as_ref().to_string(),
    });
}

fn count_players(ctx: &ReducerContext) -> usize {
    ctx.db.player().iter().count()
}

pub fn register_all(ctx: &ReducerContext) {
    ctx.db.scheduled_idle_gains().insert(crate::types::ScheduledIdleGains {
        scheduled_id: 0,
        scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(300))),
        payload: 0,
    });
    ctx.db.scheduled_plant_growth().insert(crate::types::ScheduledPlantGrowth {
        scheduled_id: 0,
        scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(10))),
        payload: 0,
    });
    ctx.db.scheduled_voice_cleanup().insert(crate::types::ScheduledVoiceCleanup {
        scheduled_id: 0,
        scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(60))),
        payload: 0,
    });
    ctx.db.scheduled_market_cleanup().insert(crate::types::ScheduledMarketCleanup {
        scheduled_id: 0,
        scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(3600))),
        payload: 0,
    });
    ctx.db.scheduled_eco_maintenance().insert(crate::types::ScheduledEcoMaintenance {
        scheduled_id: 0,
        scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(3600))),
        payload: 0,
    });
    tracing::info!("Scheduled functions registered: idle(5m), plant(10s), voice(1m), market(1h), eco(1h)");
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
    audit(ctx, "idle_gains", format!("{} players checked", count_players(ctx)));
}

pub fn plant_growth_tick_body(ctx: &ReducerContext) {
    crate::crafting::clear_regrown_stumps(ctx);
    let now = now_secs(ctx);
    let mature: usize = ctx
        .db
        .hex_tile()
        .iter()
        .filter(|h| {
            h.plant
                .as_deref()
                .and_then(crate::types::Plant::from_json)
                .map(|p| p.is_mature(now))
                .unwrap_or(false)
        })
        .count();
    audit(ctx, "plant_growth", format!("{mature} mature crops ready"));
}

pub fn voice_cleanup_tick_body(ctx: &ReducerContext) {
    crate::voice::cleanup(ctx);
    audit(ctx, "voice_cleanup", "voice channels swept");
}

pub fn market_cleanup_tick_body(ctx: &ReducerContext) {
    crate::market::cleanup(ctx);
    audit(ctx, "market_cleanup", "listings swept");
}

pub fn combat_cleanup_tick_body(ctx: &ReducerContext) {
    let now = now_secs(ctx);
    let stale: Vec<u64> = ctx
        .db
        .combat_event()
        .iter()
        .filter(|e| e.tick_at + 30 < now)
        .map(|e| e.event_id)
        .collect();
    let n = stale.len();
    for id in stale {
        ctx.db.combat_event().event_id().delete(id);
    }
    audit(ctx, "combat_cleanup", format!("scrubbed {n} fx rows"));
}

pub fn eco_maintenance_tick_body(ctx: &ReducerContext) {
    crate::eco::hourly_eco_tick(ctx);
    let epoch_day = (now_secs(ctx) / 86_400) as u32;
    crate::vehicles::charge_daily_maintenance(ctx, epoch_day);
    audit(ctx, "eco_maintenance", "eco decay + maintenance applied");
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
    crate::mobs::tick(ctx);
}

pub fn raid_tick_body(ctx: &ReducerContext) {
    crate::mobs::raid_tick(ctx);
}

pub fn combat_tick_body(ctx: &ReducerContext) {
    crate::combat::combat_tick(ctx);
}
