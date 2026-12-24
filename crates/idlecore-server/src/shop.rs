use idlecore_core::notices as nt;
use spacetimedb::ReducerContext;

use idlecore_core::folk as fk;
use idlecore_core::shop as sh;

use crate::economy::{add_gold, find_player, spend_gold};
use crate::objects::{add_item, remove_item};

pub fn buy(ctx: &ReducerContext, address: &str, item: &str, lots: u32) -> Result<(), String> {
    let mut p = find_player(ctx, &address.to_lowercase()).ok_or(nt::NO_PLAYER)?;
    let good = sh::get(item).ok_or(nt::NO_VENDA)?;
    let who = sh::seller(item).ok_or(nt::NO_VENDA)?;
    if !fk::within(p.position_x, p.position_y, who) {
        return Err(nt::QUEM_VENDE.with(&[&who.title()]));
    }
    if let Some(why) = good.refusal(lots, p.level, p.gold) {
        return Err(why);
    }
    spend_gold(ctx, &mut p, good.total(lots), "vendor")?;
    add_item(ctx, &p.address, good.item, u64::from(good.qty * lots));
    Ok(())
}

pub fn sell(ctx: &ReducerContext, address: &str, item: &str, qty: u32) -> Result<(), String> {
    let mut p = find_player(ctx, &address.to_lowercase()).ok_or(nt::NO_PLAYER)?;
    let village = idlecore_core::villages::here(p.position_x, p.position_y).ok_or(nt::ESTAR_VILA)?;
    let who = fk::ALL.into_iter().find(|f| f.price_of(item).is_some()).ok_or(nt::NINGUEM_COMPRA_AQUI)?;
    if !fk::within(p.position_x, p.position_y, who) {
        return Err(nt::QUEM_COMPRA.with(&[&who.title()]));
    }
    if !(1..=fk::SELL_MAX).contains(&qty) {
        return Err(nt::VENDA_VEZ.with(&[&fk::SELL_MAX]));
    }
    let price = who.pays(item, village.id, crate::types::now_secs(ctx)).ok_or(nt::NINGUEM_COMPRA_AQUI)?;
    if !remove_item(ctx, &p.address, item, u64::from(qty)) {
        return Err(nt::NO_TEM_QUANTIDADE.wire());
    }
    add_gold(ctx, &mut p, price * u64::from(qty), "folk_sale");
    Ok(())
}
