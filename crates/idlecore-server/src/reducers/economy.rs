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
pub fn buy_vehicle(ctx: &ReducerContext, vehicle_type: String) {
    let Some(address) = address_of(ctx) else { return };
    match crate::vehicles::buy_vehicle(ctx, &address, &vehicle_type) {
        Ok(msg) => tracing::info!("BUY-VEHICLE: {address} {msg}"),
        Err(e) => tracing::warn!("BUY-VEHICLE-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn equip_vehicle(ctx: &ReducerContext, vehicle_type: String) {
    let Some(address) = address_of(ctx) else { return };
    let _ = crate::vehicles::equip_vehicle(ctx, &address, &vehicle_type);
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
pub fn publish_listing(
    ctx: &ReducerContext,
    title: String,
    description: String,
    github_url: String,
    price_usdt: u64,
    category: String,
) {
    let Some(address) = address_of(ctx) else { return };
    match crate::market::publish(ctx, &address, title, description, github_url, price_usdt, category) {
        Ok(id) => tracing::info!("LISTING-PUBLISHED: {address} #{id}"),
        Err(e) => tracing::warn!("LISTING-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn buy_listing(ctx: &ReducerContext, listing_id: u64) {
    let Some(address) = address_of(ctx) else { return };
    match crate::market::buy(ctx, &address, listing_id) {
        Ok(()) => tracing::info!("LISTING-BOUGHT: {address} #{listing_id}"),
        Err(e) => tracing::warn!("LISTING-BUY-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn renew_listing(ctx: &ReducerContext, listing_id: u64) {
    let Some(address) = address_of(ctx) else { return };
    match crate::market::renew(ctx, &address, listing_id) {
        Ok(()) => tracing::info!("LISTING-RENEWED: {address} #{listing_id}"),
        Err(e) => tracing::warn!("LISTING-RENEW-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn release_escrow(ctx: &ReducerContext, listing_id: u64) {
    match crate::market::release_escrow(ctx, listing_id) {
        Ok(()) => tracing::info!("ESCROW-RELEASED #{listing_id}"),
        Err(e) => tracing::warn!("ESCROW-REJECTED #{listing_id}: {e}"),
    }
}

#[reducer]
pub fn dispute_listing(ctx: &ReducerContext, listing_id: u64) {
    let Some(address) = address_of(ctx) else { return };
    match crate::market::dispute(ctx, &address, listing_id) {
        Ok(()) => tracing::info!("DISPUTE: {address} #{listing_id}"),
        Err(e) => tracing::warn!("DISPUTE-REJECTED {address}: {e}"),
    }
}

#[reducer]
pub fn claim_idle_gains(ctx: &ReducerContext) {
    let Some(address) = address_of(ctx) else { return };
    match crate::idle::claim(ctx, &address) {
        Ok((xp, gold)) => tracing::info!("IDLE-CLAIMED: {address} +{xp} XP +{gold}G"),
        Err(e) => tracing::warn!("IDLE-CLAIM-REJECTED {address}: {e}"),
    }
}
