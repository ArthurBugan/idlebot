use idlecore_core::notices as nt;
use super::*;

#[reducer]
pub fn travel_to_shrine(ctx: &ReducerContext, shrine: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::shrines::travel(ctx, &address, shrine)
}

#[reducer]
pub fn sail_to_village(ctx: &ReducerContext) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::shrines::sail(ctx, &address)
}

#[reducer]
pub fn place_for_test(ctx: &ReducerContext, q: i32, r: i32) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::teleport::place(ctx, &address, q, r)
}
