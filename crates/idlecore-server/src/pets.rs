use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};

use idlecore_core::pets as pt;

use crate::economy::{add_xp, find_player, spend_gold};
use crate::types::{now_secs, pet, Pet};

pub fn adopt(ctx: &ReducerContext, who: &str, look: u8, name: &str) -> Result<(), String> {
    let mut p = find_player(ctx, &who.to_lowercase()).ok_or(nt::NO_PLAYER)?;
    if !idlecore_core::folk::within(p.position_x, p.position_y, idlecore_core::folk::Folk::Farmer) {
        return Err(nt::FALE_FAZENDEIRA_VILA.wire());
    }
    let look = pt::get(look).ok_or(nt::BICHO_DESCONHECIDO)?;
    let name = pt::clean_name(name).ok_or(nt::USE_NOME_ATE_16_LETRAS)?;
    let old = ctx.db.pet().owner().find(&p.address);
    if old.as_ref().is_some_and(|o| o.look == look.id) {
        return Err(nt::COMPANHEIRO.wire());
    }
    if p.gold < pt::PRICE {
        return Err(nt::GOLD_SHORT.with(&[&pt::PRICE]));
    }
    spend_gold(ctx, &mut p, pt::PRICE, "pet")?;
    let next = Pet { owner: p.address, look: look.id, name, out: true, cuddled_at: old.as_ref().map_or(0, |o| o.cuddled_at) };
    if old.is_some() {
        ctx.db.pet().owner().update(next);
    } else {
        ctx.db.pet().insert(next);
    }
    Ok(())
}

pub fn call(ctx: &ReducerContext, who: &str, out: bool) -> Result<(), String> {
    let mut row = ctx.db.pet().owner().find(who.to_lowercase()).ok_or(nt::NO_TEM_BICHO)?;
    row.out = out;
    ctx.db.pet().owner().update(row);
    Ok(())
}

pub fn cuddle(ctx: &ReducerContext, who: &str) -> Result<(), String> {
    let mut row = ctx.db.pet().owner().find(who.to_lowercase()).ok_or(nt::NO_TEM_BICHO)?;
    let now = now_secs(ctx);
    if !row.out {
        return Err(nt::CHAME_BICHO_PRIMEIRO.wire());
    }
    if !pt::can_cuddle(row.cuddled_at, now) {
        return Ok(());
    }
    let mut p = find_player(ctx, &row.owner).ok_or(nt::NO_PLAYER)?;
    row.cuddled_at = now;
    ctx.db.pet().owner().update(row);
    let xp = pt::cuddle_xp(p.level);
    add_xp(ctx, &mut p, xp, "pet");
    Ok(())
}

pub fn reach(ctx: &ReducerContext, who: &str) -> f64 {
    let out = ctx.db.pet().owner().find(who.to_string()).is_some_and(|r| r.out);
    if out { pt::FETCH_RADIUS } else { idlecore_core::action_combat::PICKUP_RADIUS }
}
