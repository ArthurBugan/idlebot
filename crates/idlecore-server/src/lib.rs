pub mod types;
pub mod capital;
pub mod defense;
pub mod buildings;
pub mod world;
pub mod economy;
pub mod player;
pub mod movement;
pub mod combat;
pub mod roam;
pub mod loot;
pub mod interactions;
pub mod objects;
pub mod crafting;
pub mod fishing;
pub mod bots;
pub mod mobs;
pub mod teleport;
pub mod vehicles;
pub mod cosmetics;
pub mod market;
pub mod voice;
pub mod idle;
pub mod eco;
pub mod scheduler;
pub mod party;
pub mod world_boss;
pub mod scroll_market;
pub mod mastery;
pub mod upgrade;
pub mod stamina;
pub mod professions;
pub mod skills;
mod reducers;

use spacetimedb::{reducer, ReducerContext, ScheduleAt, TimeDuration, Table};
use crate::types::{scheduled_idle_gains, scheduled_plant_growth, scheduled_voice_cleanup, scheduled_market_cleanup, scheduled_eco_maintenance, scheduled_mob_tick, scheduled_raid_tick, scheduled_combat_cleanup, scheduled_combat_tick };
use std::time::Duration;

fn address_of(ctx: &ReducerContext) -> Option<String> {
    crate::player::address_of_identity(ctx, &ctx.sender().to_string())
}

#[reducer(init)]
pub fn init(ctx: &ReducerContext) {
    tracing::info!("IdleBot module initializing");

    let (sq, sr) = idlecore_core::earth::resolve_spawn_tile();
    let count = crate::world::ensure_tiles_around(ctx, sq, sr);
    tracing::info!("Spawn area seeded at ({sq},{sr}): {count} hexes");

    if ctx.db.scheduled_idle_gains().iter().next().is_none() {
        ctx.db.scheduled_idle_gains().insert(crate::types::ScheduledIdleGains {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(300))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_plant_growth().iter().next().is_none() {
        ctx.db.scheduled_plant_growth().insert(crate::types::ScheduledPlantGrowth {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(10))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_voice_cleanup().iter().next().is_none() {
        ctx.db.scheduled_voice_cleanup().insert(crate::types::ScheduledVoiceCleanup {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(60))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_market_cleanup().iter().next().is_none() {
        ctx.db.scheduled_market_cleanup().insert(crate::types::ScheduledMarketCleanup {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(3600))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_eco_maintenance().iter().next().is_none() {
        ctx.db.scheduled_eco_maintenance().insert(crate::types::ScheduledEcoMaintenance {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(3600))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_mob_tick().iter().next().is_none() {
        ctx.db.scheduled_mob_tick().insert(crate::types::ScheduledMobTick {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(1))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_raid_tick().iter().next().is_none() {
        ctx.db.scheduled_raid_tick().insert(crate::types::ScheduledRaidTick {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(30))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_combat_cleanup().iter().next().is_none() {
        ctx.db.scheduled_combat_cleanup().insert(crate::types::ScheduledCombatCleanup {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_duration(Duration::from_secs(30))),
            payload: 0,
        });
    }
    if ctx.db.scheduled_combat_tick().iter().next().is_none() {
        ctx.db.scheduled_combat_tick().insert(crate::types::ScheduledCombatTick {
            scheduled_id: 0,
            scheduled_at: ScheduleAt::Interval(TimeDuration::from_micros(
                250_000,
            )),
            payload: 0,
        });
    }
    tracing::info!("IdleBot schedulers registered");
}

#[reducer]
pub fn login(ctx: &ReducerContext, wallet_address: String) {
    let address = wallet_address.to_lowercase();
    match crate::player::login(ctx, &address, &ctx.sender().to_string()) {
        Ok(_) => {
            tracing::info!("LOGIN: {address} (identity {})", ctx.sender());
            crate::loot::migrate_legacy(ctx, &address);
            crate::skills::ensure_row(ctx, &address);
            if let Some(p) = crate::economy::find_player(ctx, &address) {
                let count = crate::world::ensure_tiles_around(ctx, p.hex_q, p.hex_r);
                crate::world::ensure_deco_around(ctx, p.hex_q, p.hex_r);
                tracing::info!("LOGIN ensured {count} tiles around ({},{})", p.hex_q, p.hex_r);
            }
        }
        Err(e) => tracing::warn!("LOGIN-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn logout(ctx: &ReducerContext, wallet_address: String) {
    crate::player::logout(ctx, &wallet_address.to_lowercase());
}

#[reducer(client_connected)]
pub fn client_connected(ctx: &ReducerContext) {
    tracing::debug!("CLIENT-CONNECTED: {}", ctx.sender());
}

#[reducer(client_disconnected)]
pub fn client_disconnected(ctx: &ReducerContext) {
    let sender = ctx.sender().to_string();
    if let Some(address) = crate::player::address_of_identity(ctx, &sender) {
        crate::player::logout(ctx, &address);
        tracing::info!("DISCONNECT: {address}");
    }
}

fn spend_for(ctx: &ReducerContext, address: &str, effort: Option<idlecore_core::stamina::Use>) -> Result<(), String> {
    match effort {
        Some(kind) => crate::stamina::try_spend(ctx, &address.to_lowercase(), kind, crate::types::now_ms(ctx)),
        None => Ok(()),
    }
}
