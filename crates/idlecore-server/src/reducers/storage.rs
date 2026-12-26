use idlecore_core::notices as nt;
use super::*;
use idlecore_core::bag::Stash;

#[reducer]
pub fn craft_batch(ctx: &ReducerContext, recipe_id: String, times: u32) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::storage::craft_many(ctx, &address, &recipe_id, times).map(|_| ())
}

#[reducer]
pub fn chest_quick_stack(ctx: &ReducerContext, chest_id: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::storage::stash(ctx, &address, chest_id, Stash::Matching)
}

#[reducer]
pub fn chest_store_materials(ctx: &ReducerContext, chest_id: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::storage::stash(ctx, &address, chest_id, Stash::Materials)
}

#[reducer]
pub fn toss_item(ctx: &ReducerContext, item: String, qty: u32) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::loot::toss(ctx, &address, &item, qty)
}

#[reducer]
pub fn set_item_lock(ctx: &ReducerContext, item: String, locked: bool) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::storage::set_lock(ctx, &address, &item, locked)
}
