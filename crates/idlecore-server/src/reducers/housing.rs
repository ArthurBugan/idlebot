use super::*;

#[reducer]
pub fn place_block(ctx: &ReducerContext, slot_x: i32, slot_y: i32, kind: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or("Not logged in — connect first")?;
    crate::housing::place(ctx, &address, slot_x, slot_y, &kind)
}

#[reducer]
pub fn remove_block(ctx: &ReducerContext, slot_x: i32, slot_y: i32, layer: u8) -> Result<(), String> {
    let address = address_of(ctx).ok_or("Not logged in — connect first")?;
    crate::housing::remove(ctx, &address, slot_x, slot_y, layer)
}

#[reducer]
pub fn rest_in_bed(ctx: &ReducerContext, slot_x: i32, slot_y: i32) -> Result<(), String> {
    let address = address_of(ctx).ok_or("Not logged in — connect first")?;
    crate::housing::rest_in_bed(ctx, &address, slot_x, slot_y)
}
