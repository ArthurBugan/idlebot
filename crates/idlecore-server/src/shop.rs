use spacetimedb::ReducerContext;

use idlecore_core::shop as sh;

pub fn buy(ctx: &ReducerContext, address: &str, item: &str, lots: u32) -> Result<(), String> {
    let mut p = crate::economy::find_player(ctx, &address.to_lowercase()).ok_or("Player not found")?;
    crate::vehicles::at_vendor(&p)?;
    let good = sh::get(item).ok_or("Isso não está à venda")?;
    if let Some(why) = good.refusal(lots, p.level, p.gold) {
        return Err(why);
    }
    crate::economy::spend_gold(ctx, &mut p, good.total(lots), "vendor")?;
    crate::objects::add_item(ctx, &p.address, good.item, u64::from(good.qty * lots));
    Ok(())
}
