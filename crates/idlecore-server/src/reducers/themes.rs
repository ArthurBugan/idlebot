use super::*;


#[reducer]
pub fn purify(ctx: &ReducerContext, spot_id: u64) -> Result<(), String> {
    crate::corruption::purify(ctx, &address_of(ctx).ok_or(nt::ENTER_FIRST)?, spot_id)
}

#[reducer]
pub fn light_star(ctx: &ReducerContext, node: u8) -> Result<(), String> {
    crate::constellation::light(ctx, &address_of(ctx).ok_or(nt::ENTER_FIRST)?, node)
}

#[reducer]
pub fn reset_stars(ctx: &ReducerContext) -> Result<(), String> {
    crate::constellation::reset(ctx, &address_of(ctx).ok_or(nt::ENTER_FIRST)?)
}

#[reducer]
pub fn pick_talent(ctx: &ReducerContext, tier: u8, option: u8) -> Result<(), String> {
    crate::powers::pick(ctx, &address_of(ctx).ok_or(nt::ENTER_FIRST)?, tier, option)
}

#[reducer]
pub fn reset_talents(ctx: &ReducerContext) -> Result<(), String> {
    crate::powers::reset(ctx, &address_of(ctx).ok_or(nt::ENTER_FIRST)?)
}

#[reducer]
pub fn donate(ctx: &ReducerContext, work: u8, item: String, qty: u64) -> Result<(), String> {
    crate::works::donate(ctx, &address_of(ctx).ok_or(nt::ENTER_FIRST)?, work, &item, qty)
}

#[reducer]
pub fn pray(ctx: &ReducerContext) -> Result<(), String> {
    crate::works::pray(ctx, &address_of(ctx).ok_or(nt::ENTER_FIRST)?)
}

#[reducer]
pub fn depth_enter(ctx: &ReducerContext, from_checkpoint: bool) -> Result<(), String> {
    crate::depths::enter(ctx, &address_of(ctx).ok_or(nt::ENTER_FIRST)?, from_checkpoint)
}

#[reducer]
pub fn depth_next(ctx: &ReducerContext) -> Result<(), String> {
    crate::depths::next(ctx, &address_of(ctx).ok_or(nt::ENTER_FIRST)?)
}

#[reducer]
pub fn depth_leave(ctx: &ReducerContext) -> Result<(), String> {
    crate::depths::leave(ctx, &address_of(ctx).ok_or(nt::ENTER_FIRST)?)
}
