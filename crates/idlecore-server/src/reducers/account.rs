use super::*;

#[reducer]
pub fn delete_account(ctx: &ReducerContext, typed: String) -> Result<(), String> {
    let me = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::account::ask(ctx, &me, &typed)
}
