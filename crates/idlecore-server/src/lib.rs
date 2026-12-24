pub mod types;
pub mod retire;
pub mod buildings;
pub mod storage;
pub mod world;
pub mod economy;
pub mod player;
pub mod movement;
pub mod combat;
pub mod roam;
pub mod hunt;
pub mod loot;
pub mod interactions;
pub mod objects;
pub mod crafting;
pub mod fishing;
pub mod bots;
pub mod powers;
pub mod teleport;
pub mod vehicles;
pub mod shop;
pub mod farm;
pub mod makers;
pub mod pets;
pub mod cosmetics;
pub mod voice;
pub mod idle;
pub mod scheduler;
pub mod party;
pub mod world_boss;
pub mod scroll_market;
pub mod mastery;
pub mod upgrade;
pub mod stamina;
pub mod professions;
pub mod skills;
pub mod housing;
pub mod sites;
pub mod dig;
pub mod quests;
pub mod tales;
pub mod letters;
pub mod region_events;
pub mod villages;
pub mod shrines;
pub mod corruption;
pub mod constellation;
pub mod works;
pub mod depths;
pub mod steam;
pub mod presence;
pub mod social;
mod reducers;

use spacetimedb::{reducer, ReducerContext, ScheduleAt, TimeDuration, Table};
use crate::types::{scheduled_idle_gains, scheduled_plant_growth, scheduled_voice_cleanup, scheduled_market_cleanup, scheduled_eco_maintenance, scheduled_mob_tick, scheduled_combat_cleanup, scheduled_combat_tick };
use std::time::Duration;

fn address_of(ctx: &ReducerContext) -> Option<String> {
    let me = ctx.sender().to_string();
    if crate::steam::required(ctx) {
        return crate::steam::session_address(ctx, &me);
    }
    crate::player::address_of_identity(ctx, &me)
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

fn enter_world(ctx: &ReducerContext, address: &str) -> Result<(), String> {
    if crate::economy::find_player(ctx, address).is_none() && crate::social::taken(ctx, address, address) {
        return Err(format!("O nome {address} já está em uso"));
    }
    crate::player::login(ctx, address, &ctx.sender().to_string())?;
    crate::social::settle(ctx, address);
    crate::presence::arrive(ctx, address);
    tracing::info!("LOGIN: {address} (identity {})", ctx.sender());
    crate::loot::migrate_legacy(ctx, address);
    crate::skills::ensure_row(ctx, address);
    let _ = crate::quests::sync(ctx, address);
    if let Some(p) = crate::economy::find_player(ctx, address) {
        crate::world::ensure_tiles_around(ctx, p.hex_q, p.hex_r);
        crate::world::ensure_deco_around(ctx, p.hex_q, p.hex_r);
    }
    Ok(())
}

#[reducer]
pub fn login(ctx: &ReducerContext, name: String) -> Result<(), String> {
    if crate::steam::required(ctx) {
        return Err("Entre com a Steam para jogar".to_string());
    }
    enter_world(ctx, &name.trim().to_lowercase())
}

#[reducer]
pub fn login_steam(ctx: &ReducerContext, ticket: String, name: String) -> Result<(), String> {
    crate::steam::login(ctx, &ticket, &name)
}

#[reducer]
pub fn resume(ctx: &ReducerContext) -> Result<(), String> {
    crate::steam::resume(ctx)
}

#[reducer]
pub fn logout(ctx: &ReducerContext) {
    if let Some(address) = address_of(ctx) {
        crate::presence::leave(ctx, &address);
    }
    crate::steam::forget(ctx);
    crate::social::sign_out(ctx);
}

#[reducer(client_connected)]
pub fn client_connected(ctx: &ReducerContext) {
    tracing::debug!("CLIENT-CONNECTED: {}", ctx.sender());
}

#[reducer(client_disconnected)]
pub fn client_disconnected(ctx: &ReducerContext) {
    if let Some(address) = address_of(ctx) {
        crate::presence::leave(ctx, &address);
        tracing::info!("DISCONNECT: {address}");
    }
}

fn spend_for(ctx: &ReducerContext, address: &str, effort: Option<idlecore_core::stamina::Use>) -> Result<(), String> {
    match effort {
        Some(kind) => {
            let who = address.to_lowercase();
            let cost = kind.base_cost() * crate::objects::tool_effort(ctx, &who, kind);
            crate::stamina::try_spend_cost(ctx, &who, kind, cost, crate::types::now_ms(ctx))
        }
        None => Ok(()),
    }
}
