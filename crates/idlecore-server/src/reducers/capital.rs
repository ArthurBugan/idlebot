use super::*;

#[reducer]
pub fn place_capital(ctx: &ReducerContext, hex_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::capital::place_capital(ctx, &address, hex_id)
}

#[reducer]
pub fn claim_land(ctx: &ReducerContext, hex_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::capital::claim_land(ctx, &address, hex_id)
}

#[reducer]
pub fn build_defense(
    ctx: &ReducerContext,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
    kind: String,
) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::defense::build_defense(ctx, &address, hex_id, slot_x, slot_y, &kind)
}

#[reducer]
pub fn remove_defense(ctx: &ReducerContext, structure_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::defense::remove_defense(ctx, &address, structure_id)
}

#[reducer]
pub fn debug_force_wave(ctx: &ReducerContext) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::mobs::debug_force_wave(ctx, &address)
}
