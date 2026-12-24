use idlecore_core::notices as nt;
use super::*;

#[reducer]
pub fn place_block(ctx: &ReducerContext, slot_x: i32, slot_y: i32, kind: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::housing::place(ctx, &address, slot_x, slot_y, &kind)
}

#[reducer]
pub fn remove_block(ctx: &ReducerContext, slot_x: i32, slot_y: i32, layer: u8) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::housing::remove(ctx, &address, slot_x, slot_y, layer)
}

#[reducer]
pub fn rest_in_bed(ctx: &ReducerContext, slot_x: i32, slot_y: i32) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::housing::rest_in_bed(ctx, &address, slot_x, slot_y)
}

#[reducer]
pub fn buy_land(ctx: &ReducerContext, qs: Vec<i32>, rs: Vec<i32>, price: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    if qs.len() != rs.len() {
        return Err(nt::TERRENO_INVALIDO.wire());
    }
    let want: Vec<(i32, i32)> = qs.into_iter().zip(rs).collect();
    crate::land::buy(ctx, &address, &want, price)
}

#[reducer]
pub fn sell_land(ctx: &ReducerContext, q: i32, r: i32) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::land::sell(ctx, &address, (q, r))
}
