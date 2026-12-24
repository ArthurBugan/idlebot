use super::*;

const OUT: &str = "Entre no jogo primeiro";

#[reducer]
pub fn folk_sell(ctx: &ReducerContext, item: String, qty: u32) -> Result<(), String> {
    crate::shop::sell(ctx, &address_of(ctx).ok_or(OUT)?, &item, qty)
}

#[reducer]
pub fn place_animal(ctx: &ReducerContext, item: String, slot_x: i32, slot_y: i32) -> Result<(), String> {
    crate::farm::place(ctx, &address_of(ctx).ok_or(OUT)?, &item, slot_x, slot_y)
}

#[reducer]
pub fn tend_animal(ctx: &ReducerContext, animal_id: u64) -> Result<(), String> {
    crate::farm::tend(ctx, &address_of(ctx).ok_or(OUT)?, animal_id)
}

#[reducer]
pub fn take_animal(ctx: &ReducerContext, animal_id: u64) -> Result<(), String> {
    crate::farm::take_back(ctx, &address_of(ctx).ok_or(OUT)?, animal_id)
}

#[reducer]
pub fn adopt_pet(ctx: &ReducerContext, look: u8, name: String) -> Result<(), String> {
    crate::pets::adopt(ctx, &address_of(ctx).ok_or(OUT)?, look, &name)
}

#[reducer]
pub fn call_pet(ctx: &ReducerContext, out: bool) -> Result<(), String> {
    crate::pets::call(ctx, &address_of(ctx).ok_or(OUT)?, out)
}

#[reducer]
pub fn cuddle_pet(ctx: &ReducerContext) -> Result<(), String> {
    crate::pets::cuddle(ctx, &address_of(ctx).ok_or(OUT)?)
}

#[reducer]
pub fn tend_maker(ctx: &ReducerContext, slot_x: i32, slot_y: i32) -> Result<(), String> {
    crate::makers::tend(ctx, &address_of(ctx).ok_or(OUT)?, slot_x, slot_y)
}
