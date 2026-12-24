use super::*;

#[reducer]
pub fn market_list_scroll(ctx: &ReducerContext, item: String, price: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::scroll_market::list(ctx, &address, &item, price)
}

#[reducer]
pub fn market_buy_scroll(ctx: &ReducerContext, listing_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::scroll_market::buy(ctx, &address, listing_id)
}

#[reducer]
pub fn market_cancel_scroll(ctx: &ReducerContext, listing_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::scroll_market::cancel(ctx, &address, listing_id)
}

#[reducer]
pub fn upgrade_gear(ctx: &ReducerContext, gear_id: u64) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::upgrade::upgrade(ctx, &address, gear_id)
}

#[reducer]
pub fn combine_arcane(ctx: &ReducerContext, item: String) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::upgrade::combine(ctx, &address, &item)
}

#[reducer]
pub fn market_list_gear(ctx: &ReducerContext, gear_id: u64, price: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or("Not logged in — connect first")?;
    crate::scroll_market::list_gear(ctx, &address, gear_id, price)
}

#[reducer]
pub fn market_buy_gear(ctx: &ReducerContext, gear_id: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or("Not logged in — connect first")?;
    crate::scroll_market::buy_gear(ctx, &address, gear_id)
}

#[reducer]
pub fn market_cancel_gear(ctx: &ReducerContext, gear_id: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or("Not logged in — connect first")?;
    crate::scroll_market::cancel_gear(ctx, &address, gear_id)
}

#[reducer]
pub fn read_letter(ctx: &ReducerContext, letter_id: u64) -> Result<(), String> {
    let address = address_of(ctx).ok_or("Not logged in — connect first")?;
    crate::letters::read(ctx, &address, letter_id)
}
