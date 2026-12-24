use idlecore_core::notices as nt;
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
pub fn buy_cosmetic(ctx: &ReducerContext, category: String, tier: String) {
    let Some(address) = address_of(ctx) else { return };
    match crate::cosmetics::buy_cosmetic(ctx, &address, &category, &tier) {
        Ok(msg) => tracing::info!("BUY-COSMETIC: {address} {msg}"),
        Err(e) => tracing::warn!("BUY-COSMETIC-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn equip_cosmetic(ctx: &ReducerContext, cosmetic_id: u32) {
    let Some(address) = address_of(ctx) else { return };
    let _ = crate::cosmetics::equip_cosmetic(ctx, &address, cosmetic_id);
}

#[reducer]
pub fn claim_idle_gains(ctx: &ReducerContext) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    let (xp, gold) = crate::idle::claim(ctx, &address)?;
    tracing::info!("IDLE-CLAIMED: {address} +{xp} XP +{gold}G");
    Ok(())
}
