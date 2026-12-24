use super::*;

#[reducer]
pub fn teleport_player(ctx: &ReducerContext, target_q: i32, target_r: i32) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    let (x, y) = crate::teleport::teleport(ctx, &address, target_q, target_r)?;
    tracing::info!("TELEPORT: {address} -> ({target_q},{target_r}) at ({x},{y})");
    Ok(())
}

#[reducer]
pub fn buy_vehicle(ctx: &ReducerContext, vehicle_type: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or("Entre no jogo primeiro")?;
    crate::vehicles::buy_vehicle(ctx, &address, &vehicle_type)
}

#[reducer]
pub fn care_vehicle(ctx: &ReducerContext, vehicle_type: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or("Entre no jogo primeiro")?;
    crate::vehicles::care(ctx, &address, &vehicle_type)
}

#[reducer]
pub fn equip_vehicle(ctx: &ReducerContext, vehicle_type: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or("Entre no jogo primeiro")?;
    crate::vehicles::equip_vehicle(ctx, &address, &vehicle_type)
}

#[reducer]
pub fn shop_buy(ctx: &ReducerContext, item: String, lots: u32) -> Result<(), String> {
    let address = address_of(ctx).ok_or("Entre no jogo primeiro")?;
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
pub fn claim_idle_gains(ctx: &ReducerContext) {
    let Some(address) = address_of(ctx) else { return };
    match crate::idle::claim(ctx, &address) {
        Ok((xp, gold)) => tracing::info!("IDLE-CLAIMED: {address} +{xp} XP +{gold}G"),
        Err(e) => tracing::warn!("IDLE-CLAIM-REJECTED {address}: {e}"),
    }
}
