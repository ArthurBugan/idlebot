use spacetimedb::{ReducerContext, Table};

use idlecore_core::professions::{self as pf, Prof};

use crate::types::{profession_xp, ProfessionXp};

fn key(address: &str, prof: Prof) -> String {
    format!("{address}|{}", prof as u8)
}

pub fn xp(ctx: &ReducerContext, address: &str, prof: Prof) -> u64 {
    ctx.db.profession_xp().key().find(key(address, prof)).map(|r| r.xp).unwrap_or(0)
}

pub fn level(ctx: &ReducerContext, address: &str, prof: Prof) -> u32 {
    pf::level_for(xp(ctx, address, prof))
}

pub fn gain(ctx: &ReducerContext, address: &str, prof: Prof, amount: u64) {
    if amount == 0 {
        return;
    }
    let more = crate::powers::of(ctx, address).of(idlecore_core::powers::Power::Craftsman);
    let amount = amount + (amount * u64::from(more)).div_ceil(100);
    let k = key(address, prof);
    match ctx.db.profession_xp().key().find(&k) {
        Some(mut row) => {
            row.xp = row.xp.saturating_add(amount);
            ctx.db.profession_xp().key().update(row);
        }
        None => {
            ctx.db.profession_xp().insert(ProfessionXp { key: k, player: address.to_string(), prof: prof as u8, xp: amount });
        }
    }
}

pub fn perk(ctx: &ReducerContext, address: &str, prof: Prof) -> bool {
    pf::perk_hits(prof, level(ctx, address, prof), ctx.random::<u64>())
}
