use super::*;

#[reducer]
pub fn voice_join(ctx: &ReducerContext, hex_id: u64) {
    let Some(address) = address_of(ctx) else { return };
    let _ = crate::voice::join(ctx, &address, hex_id);
}

#[reducer]
pub fn voice_leave(ctx: &ReducerContext, hex_id: u64) {
    let Some(address) = address_of(ctx) else { return };
    let _ = crate::voice::leave(ctx, &address, hex_id);
}

#[reducer]
pub fn party_invite(ctx: &ReducerContext, target: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::party::invite(ctx, &address, &target)
}

#[reducer]
pub fn party_accept(ctx: &ReducerContext, from: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::party::accept(ctx, &address, &from)
}

#[reducer]
pub fn party_decline(ctx: &ReducerContext, from: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::party::decline(ctx, &address, &from)
}

#[reducer]
pub fn party_leave(ctx: &ReducerContext) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::party::leave(ctx, &address)
}

#[reducer]
pub fn revive_ally(ctx: &ReducerContext, target: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::party::revive(ctx, &address, &target)
}
