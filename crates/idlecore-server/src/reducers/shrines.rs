use super::*;

#[reducer]
pub fn travel_to_shrine(ctx: &ReducerContext, shrine: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or("Not logged in — connect first")?;
    crate::shrines::travel(ctx, &address, shrine)
}
