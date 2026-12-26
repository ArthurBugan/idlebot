use super::*;

#[reducer]
pub fn player_strike(ctx: &ReducerContext, angle: f32) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::combat::player_strike(ctx, &address, angle)
}

#[reducer]
pub fn equip_skill(ctx: &ReducerContext, slot: u8, skill_id: String) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::skills::equip_skill(ctx, &address, slot, skill_id)
}

#[reducer]
pub fn use_skill(ctx: &ReducerContext, slot: u8, dir_x: f32, dir_y: f32) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::skills::use_skill(ctx, &address, slot, dir_x, dir_y)
}

#[reducer]
pub fn equip_gear(ctx: &ReducerContext, gear_id: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::loot::equip(ctx, &address, gear_id)
}

#[reducer]
pub fn unequip_gear(ctx: &ReducerContext, gear_id: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::loot::unequip(ctx, &address, gear_id)
}

#[reducer]
pub fn salvage_gear(ctx: &ReducerContext, gear_id: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::loot::salvage(ctx, &address, gear_id)
}

#[reducer]
pub fn player_dash(ctx: &ReducerContext, direction: i32) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::combat::player_dash(ctx, &address, direction)
}

#[reducer]
pub fn equip_weapon(ctx: &ReducerContext, tier: u8) -> Result<(), String> {
    let address = address_of(ctx).ok_or(nt::ENTER_FIRST)?;
    crate::combat::equip_weapon(ctx, &address, tier)
}
