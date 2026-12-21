use super::*;

#[reducer]
pub fn update_profile(
    ctx: &ReducerContext,
    display_name: Option<String>,
    avatar: Option<String>,
    bio: Option<String>,
) {
    let Some(address) = address_of(ctx) else { return };
    let _ = crate::player::update_profile(ctx, &address, display_name, avatar, bio);
}

#[reducer]
pub fn move_player(
    ctx: &ReducerContext,
    dir_x: f32,
    dir_y: f32,
    intended_speed: f32,
    dt: f32,
    to_x: f64,
    to_y: f64,
) {
    let Some(address) = address_of(ctx) else { return };
    if let Err(e) =
        crate::movement::move_player(ctx, &address, dir_x, dir_y, intended_speed, dt, to_x, to_y)
    {
        spacetimedb::log::warn!("MOVE-REJECTED {address}: {e}");
    }
}

#[reducer]
pub fn ping(_ctx: &ReducerContext) {}

#[reducer]
pub fn heartbeat(ctx: &ReducerContext) {
    let Some(address) = address_of(ctx) else { return };
    let _ = crate::movement::heartbeat(ctx, &address);
}
