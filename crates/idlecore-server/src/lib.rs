macro_rules! upsert {
    ($ctx:expr, $table:ident . $col:ident, $row:expr) => {{
        let row = $row;
        if $ctx.db.$table().$col().find(&row.$col).is_some() {
            $ctx.db.$table().$col().update(row);
        } else {
            $ctx.db.$table().insert(row);
        }
    }};
}

pub mod types;
pub mod account;
pub mod jobs;
pub mod ledger;
pub mod buildings;
pub mod storage;
pub mod world;
pub mod tidy;
pub mod explored;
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
pub mod minds;
pub mod live;
pub mod powers;
pub mod meals;
pub mod teleport;
pub mod vehicles;
pub mod shop;
pub mod farm;
pub mod makers;
pub mod pets;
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
pub mod land;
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
pub mod announce;
pub mod live_events;
mod reducers;

use idlecore_core::notices as nt;
use spacetimedb::{reducer, ReducerContext};

fn address_of(ctx: &ReducerContext) -> Option<String> {
    let me = ctx.sender().to_string();
    if crate::steam::required(ctx) {
        return crate::steam::session_address(ctx, &me);
    }
    crate::player::address_of_identity(ctx, &me)
}

#[reducer(init)]
pub fn init(ctx: &ReducerContext) {
    spacetimedb::log::info!("IdleBot module initializing");

    let (sq, sr) = idlecore_core::earth::resolve_spawn_tile();
    let count = crate::world::ensure_tiles_around(ctx, sq, sr);
    spacetimedb::log::info!("Spawn area seeded at ({sq},{sr}): {count} hexes");

    crate::jobs::ensure(ctx);
    spacetimedb::log::info!("IdleBot schedulers registered");
}

fn enter_world(ctx: &ReducerContext, address: &str) -> Result<(), String> {
    if crate::account::closing(ctx, address) {
        return Err(nt::ACCOUNT_CLOSING.into());
    }
    if crate::economy::find_player(ctx, address).is_none() && crate::social::taken(ctx, address, address) {
        return Err(nt::NAME_TAKEN.with(&[&address]));
    }
    crate::player::login(ctx, address, &ctx.sender().to_string())?;
    crate::social::settle(ctx, address);
    crate::presence::arrive(ctx, address);
    spacetimedb::log::info!("LOGIN: {address} (identity {})", ctx.sender());
    crate::loot::migrate_legacy(ctx, address);
    crate::skills::ensure_row(ctx, address);
    let _ = crate::quests::sync(ctx, address);
    crate::shrines::ensure_log(ctx, address);
    if let Some(p) = crate::economy::find_player(ctx, address) {
        crate::world::ensure_tiles_around(ctx, p.hex_q, p.hex_r);
        crate::world::ensure_deco_around(ctx, p.hex_q, p.hex_r);
    }
    Ok(())
}

#[reducer]
pub fn login(ctx: &ReducerContext, name: String) -> Result<(), String> {
    if crate::steam::required(ctx) {
        return Err(nt::ENTER_STEAM.into());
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
    spacetimedb::log::debug!("CLIENT-CONNECTED: {}", ctx.sender());
    crate::jobs::ensure(ctx);
}

#[reducer(client_disconnected)]
pub fn client_disconnected(ctx: &ReducerContext) {
    if let Some(address) = address_of(ctx) {
        crate::presence::leave(ctx, &address);
        spacetimedb::log::info!("DISCONNECT: {address}");
    }
}

fn spend_for(ctx: &ReducerContext, address: &str, effort: Option<idlecore_core::stamina::Use>) -> Result<(), String> {
    match effort {
        Some(kind) => {
            let who = address.to_lowercase();
            let cost = kind.base_cost() * crate::objects::tool_effort(ctx, &who, kind) * (1.0 - crate::powers::of(ctx, &who).pct(idlecore_core::powers::Power::LightWork));
            crate::stamina::try_spend_cost(ctx, &who, kind, cost, crate::types::now_ms(ctx))
        }
        None => Ok(()),
    }
}
