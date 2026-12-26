use super::*;

#[reducer]
pub fn gather_object(ctx: &ReducerContext, object_id: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    let effort = crate::objects::gather_effort(ctx, object_id);
    crate::objects::gather_object(ctx, &address, object_id)?;
    spend_for(ctx, &address, effort)
}

#[reducer]
pub fn pick_up_station(ctx: &ReducerContext, object_id: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::objects::pick_up_station(ctx, &address, object_id)
}

#[reducer]
pub fn dig(ctx: &ReducerContext) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::dig::dig(ctx, &address)?;
    spend_for(ctx, &address, Some(idlecore_core::stamina::Use::Dig))
}

#[reducer]
pub fn plant_tree(
    ctx: &ReducerContext,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::objects::plant_tree(ctx, &address, hex_id, slot_x, slot_y)
}

#[reducer]
pub fn plant_grass(
    ctx: &ReducerContext,
    hex_id: u64,
    slot_x: i32,
    slot_y: i32,
) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::objects::plant_grass(ctx, &address, hex_id, slot_x, slot_y)
}

#[reducer]
pub fn place_station(ctx: &ReducerContext, hex_id: u64, slot_x: i32, slot_y: i32, item: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::crafting::place_station(ctx, &address, hex_id, slot_x, slot_y, &item)
}

#[reducer]
pub fn write_scroll(ctx: &ReducerContext, recipe_id: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::crafting::write_scroll(ctx, &address, &recipe_id)
}

#[reducer]
pub fn read_scroll(ctx: &ReducerContext, item: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::crafting::read_scroll(ctx, &address, &item).map(|_| ())
}

#[reducer]
pub fn gather_deco(ctx: &ReducerContext, deco_id: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::crafting::gather_deco(ctx, &address, deco_id)?;
    spend_for(ctx, &address, Some(idlecore_core::stamina::Use::Forage))
}

#[reducer]
pub fn chop_scenery(ctx: &ReducerContext, slot_x: i32, slot_y: i32) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::crafting::chop_scenery(ctx, &address, slot_x, slot_y)?;
    spend_for(ctx, &address, Some(idlecore_core::stamina::Use::Chop))
}

#[reducer]
pub fn fish_cast(ctx: &ReducerContext, x: f64, y: f64) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::fishing::cast(ctx, &address, x, y)?;
    spend_for(ctx, &address, Some(idlecore_core::stamina::Use::FishCast))
}

#[reducer]
pub fn fish_reel(ctx: &ReducerContext) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::fishing::reel(ctx, &address).map(|_| ())
}

#[reducer]
pub fn use_item(ctx: &ReducerContext, item: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::crafting::use_item(ctx, &address, &item)
}
