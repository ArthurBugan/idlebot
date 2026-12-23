use spacetimedb::{ReducerContext, Table};

use idlecore_core::scroll_market as sm;

use crate::economy::{add_gold, find_player, spend_gold};
use crate::objects::{add_item, count_item, remove_item};
use crate::types::{now_secs, scroll_listing, ScrollListing};

pub fn list(ctx: &ReducerContext, seller: &str, item: &str, price: u64) -> Result<(), String> {
    let active = ctx.db.scroll_listing().listings_by_seller().filter(seller).count();
    sm::validate(item, price, active).map_err(|e| e.to_string())?;
    if crate::storage::is_locked(ctx, seller, item) {
        return Err("Pergaminho travado: destrave antes de anunciar".into());
    }
    if count_item(ctx, seller, item) == 0 || !remove_item(ctx, seller, item, 1) {
        return Err("Você não tem esse pergaminho".into());
    }
    ctx.db.scroll_listing().insert(ScrollListing {
        listing_id: 0,
        seller: seller.to_string(),
        item: item.to_string(),
        price,
        listed_at: now_secs(ctx),
    });
    Ok(())
}

pub fn buy(ctx: &ReducerContext, buyer: &str, listing_id: u64) -> Result<(), String> {
    let l = ctx.db.scroll_listing().listing_id().find(listing_id).ok_or("Esse anúncio já foi vendido")?;
    if l.seller == buyer {
        return Err("Esse anúncio é seu".into());
    }
    let mut b = find_player(ctx, buyer).ok_or("Jogador não encontrado")?;
    if b.gold < l.price {
        return Err(format!("Ouro insuficiente: precisa de {}", l.price));
    }
    spend_gold(ctx, &mut b, l.price, "market_buy")?;
    ctx.db.scroll_listing().listing_id().delete(listing_id);
    add_item(ctx, buyer, &l.item, 1);
    if let Some(mut s) = find_player(ctx, &l.seller) {
        add_gold(ctx, &mut s, sm::seller_gets(l.price, crate::works::market_fee_pct(ctx)), "market_sale");
    }
    Ok(())
}

pub fn cancel(ctx: &ReducerContext, seller: &str, listing_id: u64) -> Result<(), String> {
    let l = ctx.db.scroll_listing().listing_id().find(listing_id).ok_or("Esse anúncio não existe mais")?;
    if l.seller != seller {
        return Err("Esse anúncio não é seu".into());
    }
    ctx.db.scroll_listing().listing_id().delete(listing_id);
    add_item(ctx, seller, &l.item, 1);
    Ok(())
}

pub fn expire(ctx: &ReducerContext, now: u64) {
    let old: Vec<ScrollListing> = ctx.db.scroll_listing().iter().filter(|l| sm::expired(l.listed_at, now)).collect();
    for l in old {
        ctx.db.scroll_listing().listing_id().delete(l.listing_id);
        add_item(ctx, &l.seller, &l.item, 1);
    }
}
