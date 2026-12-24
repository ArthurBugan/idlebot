use idlecore_core::notices as nt;
use super::*;

#[reducer]
pub fn refresh_quests(ctx: &ReducerContext) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::quests::sync(ctx, &address)
}

#[reducer]
pub fn claim_chapter(ctx: &ReducerContext, chapter: u8) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::quests::claim_chapter(ctx, &address, chapter)
}

#[reducer]
pub fn claim_daily(ctx: &ReducerContext, slot: u8) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::quests::claim_daily(ctx, &address, slot)
}

#[reducer]
pub fn reroll_daily(ctx: &ReducerContext, slot: u8) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::quests::reroll_daily(ctx, &address, slot)
}

#[reducer]
pub fn claim_collection(ctx: &ReducerContext, set_id: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::quests::claim_set(ctx, &address, &set_id)
}

#[reducer]
pub fn accept_tale(ctx: &ReducerContext) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::tales::accept(ctx, &address)
}

#[reducer]
pub fn finish_tale(ctx: &ReducerContext) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::tales::finish(ctx, &address)
}
