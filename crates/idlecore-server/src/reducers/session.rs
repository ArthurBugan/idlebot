use super::*;

const OUT: nt::Notice = nt::ENTER_FIRST;

#[reducer]
pub fn rename_hero(ctx: &ReducerContext, name: String) -> Result<(), String> {
    crate::social::rename(ctx, &address_of(ctx).ok_or(OUT)?, &name)
}

#[reducer]
pub fn choose_hero(ctx: &ReducerContext, hero: String) -> Result<(), String> {
    crate::social::choose_hero(ctx, &address_of(ctx).ok_or(OUT)?, &hero, false)
}

#[reducer]
pub fn change_hero(ctx: &ReducerContext, hero: String) -> Result<(), String> {
    crate::social::choose_hero(ctx, &address_of(ctx).ok_or(OUT)?, &hero, true)
}

#[reducer]
pub fn say(ctx: &ReducerContext, channel: u8, text: String) -> Result<(), String> {
    crate::social::say(ctx, &address_of(ctx).ok_or(OUT)?, channel, &text)
}

#[reducer]
pub fn befriend(ctx: &ReducerContext, name: String) -> Result<(), String> {
    crate::social::befriend(ctx, &address_of(ctx).ok_or(OUT)?, &name)
}

#[reducer]
pub fn unfriend(ctx: &ReducerContext, player: String) -> Result<(), String> {
    crate::social::unfriend(ctx, &address_of(ctx).ok_or(OUT)?, &player)
}

#[reducer]
pub fn silence(ctx: &ReducerContext, player: String, on: bool) -> Result<(), String> {
    crate::social::silence(ctx, &address_of(ctx).ok_or(OUT)?, &player, on)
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
