use super::*;

#[reducer]
pub fn buy_vehicle(ctx: &ReducerContext, vehicle_type: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::vehicles::buy_vehicle(ctx, &address, &vehicle_type)
}

#[reducer]
pub fn care_vehicle(ctx: &ReducerContext, vehicle_type: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::vehicles::care(ctx, &address, &vehicle_type)
}

#[reducer]
pub fn equip_vehicle(ctx: &ReducerContext, vehicle_type: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::vehicles::equip_vehicle(ctx, &address, &vehicle_type)
}

#[reducer]
pub fn shop_buy(ctx: &ReducerContext, item: String, lots: u32) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::shop::buy(ctx, &address, &item, lots)
}

#[reducer]
pub fn claim_idle_gains(ctx: &ReducerContext) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    let (xp, gold) = crate::idle::claim(ctx, &address)?;
    spacetimedb::log::info!("IDLE-CLAIMED: {address} +{xp} XP +{gold}G");
    Ok(())
}
