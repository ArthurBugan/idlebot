use super::*;

#[reducer]
pub fn open_site_chest(ctx: &ReducerContext) -> Result<(), String> {
    let address = address_of(ctx).ok_or("Not logged in — connect first")?;
    crate::sites::open_chest(ctx, &address)
}
