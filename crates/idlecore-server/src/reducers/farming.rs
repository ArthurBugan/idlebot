use super::*;

#[reducer]
pub fn till(
    ctx: &ReducerContext,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    let result = crate::interactions::till(ctx, &address, hex_id, slot_x, slot_y);
    crate::player::log_outcome(ctx, &address, "till", result.clone());
    result.into_result()?;
    spend_for(ctx, &address, Some(idlecore_core::stamina::Use::Till))
}

#[reducer]
pub fn plant_plot(
    ctx: &ReducerContext,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
    kind: Option<String>,
) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    let result = crate::interactions::plant_plot(ctx, &address, hex_id, slot_x, slot_y, kind);
    crate::player::log_outcome(ctx, &address, "plant", result.clone());
    result.into_result()?;
    spend_for(ctx, &address, Some(idlecore_core::stamina::Use::Plant))
}

#[reducer]
pub fn water_plot(
    ctx: &ReducerContext,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    let result = crate::interactions::water_plot(ctx, &address, hex_id, slot_x, slot_y);
    crate::player::log_outcome(ctx, &address, "water", result.clone());
    result.into_result()
}

#[reducer]
pub fn harvest_plot(
    ctx: &ReducerContext,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    let result = crate::interactions::harvest_plot(ctx, &address, hex_id, slot_x, slot_y);
    crate::player::log_outcome(ctx, &address, "harvest", result.clone());
    result.into_result()
}
