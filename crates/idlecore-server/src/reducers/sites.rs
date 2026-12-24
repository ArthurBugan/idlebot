use idlecore_core::notices as nt;
use super::*;

#[reducer]
pub fn open_site_chest(ctx: &ReducerContext) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::sites::open_chest(ctx, &address)
}
