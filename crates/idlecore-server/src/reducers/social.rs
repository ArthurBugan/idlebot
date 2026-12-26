use super::*;

#[reducer]
pub fn party_invite(ctx: &ReducerContext, target: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::party::invite(ctx, &address, &target)
}

#[reducer]
pub fn party_accept(ctx: &ReducerContext, from: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::party::accept(ctx, &address, &from)
}

#[reducer]
pub fn party_decline(ctx: &ReducerContext, from: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::party::decline(ctx, &address, &from)
}

#[reducer]
pub fn party_leave(ctx: &ReducerContext) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::party::leave(ctx, &address)
}

#[reducer]
pub fn revive_ally(ctx: &ReducerContext, target: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::party::revive(ctx, &address, &target)
}
