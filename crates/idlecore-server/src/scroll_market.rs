use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};

use idlecore_core::action_combat::GEAR_BAG_CAP;
use idlecore_core::gear_market as gm;
use idlecore_core::scroll_market as sm;

use crate::economy::{add_gold, find_player, spend_gold};
use crate::objects::{add_item, count_item, remove_item};
use crate::types::{gear, gear_listing, gear_upgrade, now_secs, scroll_listing, Gear, GearListing, ScrollListing};

fn at_board(ctx: &ReducerContext, address: &str) -> Result<(), String> {
    let p = find_player(ctx, address).ok_or(nt::NO_PLAYER)?;
    if !crate::combat::is_alive(&p, now_secs(ctx)) {
        return Err(nt::DEAD.wire());
    }
    if sm::at_board(p.position_x, p.position_y) { Ok(()) } else { Err(sm::TOO_FAR.into()) }
}

pub fn list(ctx: &ReducerContext, seller: &str, item: &str, price: u64) -> Result<(), String> {
    at_board(ctx, seller)?;
    sm::validate(item, price, active(ctx, seller)).map_err(|e| e.to_string())?;
    if crate::storage::is_locked(ctx, seller, item) {
        return Err(nt::PERGAMINHO_TRAVADO.wire());
    }
    if count_item(ctx, seller, item) == 0 || !remove_item(ctx, seller, item, 1) {
        return Err(nt::NO_TEM_PERGAMINHO.wire());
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
    at_board(ctx, buyer)?;
    let l = ctx.db.scroll_listing().listing_id().find(listing_id).ok_or(nt::ANUNCIO_FOI_VENDIDO)?;
    if l.seller == buyer {
        return Err(nt::ANUNCIO.wire());
    }
    let mut b = find_player(ctx, buyer).ok_or(nt::NO_PLAYER)?;
    if b.gold < l.price {
        return Err(nt::GOLD_SHORT.with(&[&l.price]));
    }
    spend_gold(ctx, &mut b, l.price, "market_buy")?;
    ctx.db.scroll_listing().listing_id().delete(listing_id);
    add_item(ctx, buyer, &l.item, 1);
    if let Some(mut s) = find_player(ctx, &l.seller) {
        let paid = sm::seller_gets(l.price, crate::works::market_fee_pct(ctx));
        add_gold(ctx, &mut s, paid, "market_sale");
        crate::letters::send(ctx, &l.seller, sold_text(&scroll_name(&l.item), paid));
    }
    Ok(())
}

fn scroll_name(item: &str) -> String {
    idlecore_core::blueprints::scroll_of(item).map_or_else(|| item.to_string(), |b| format!("Pergaminho de {}", b.label))
}

pub fn unsold_text(what: &str, price: u64) -> String {
    format!("Anúncio encerrado: {what} não foi vendido em 2 dias por {price} de ouro e voltou para a mochila")
}

pub fn sold_text(what: &str, paid: u64) -> String {
    format!("Vendido no mercado: {what}. Você recebeu {paid} de ouro")
}

fn active(ctx: &ReducerContext, seller: &str) -> usize {
    ctx.db.scroll_listing().listings_by_seller().filter(seller).count() + ctx.db.gear_listing().gear_listings_by_seller().filter(seller).count()
}

fn hand_over(ctx: &ReducerContext, gear_id: u64, to: &str) -> Option<Gear> {
    let mut g = ctx.db.gear().gear_id().find(gear_id)?;
    crate::ledger::gear(ctx, &g.owner, &g.name, -1);
    crate::ledger::gear(ctx, to, &g.name, 1);
    g.owner = to.to_string();
    g.equipped = false;
    let g = ctx.db.gear().gear_id().update(g);
    if let Some(mut u) = ctx.db.gear_upgrade().gear_id().find(gear_id) {
        u.owner = to.to_string();
        ctx.db.gear_upgrade().gear_id().update(u);
    }
    Some(g)
}

pub fn list_gear(ctx: &ReducerContext, seller: &str, gear_id: u64, price: u64) -> Result<(), String> {
    at_board(ctx, seller)?;
    let g = ctx.db.gear().gear_id().find(gear_id).filter(|g| g.owner == seller).ok_or(nt::NO_TEM_EQUIPAMENTO)?;
    gm::validate(price, active(ctx, seller), g.equipped, crate::storage::gear_locked(ctx, seller, gear_id))?;
    let upgrade = crate::upgrade::level_of(ctx, gear_id);
    let g = hand_over(ctx, gear_id, gm::HOLDER).ok_or(nt::NO_TEM_EQUIPAMENTO)?;
    ctx.db.gear_listing().insert(GearListing {
        gear_id,
        seller: seller.to_string(),
        price,
        listed_at: now_secs(ctx),
        base: g.base,
        name: g.name,
        slot: g.slot,
        weapon_id: g.weapon_id,
        rarity: g.rarity,
        item_level: g.item_level,
        dmg: g.dmg,
        def: g.def,
        hp: g.hp,
        crit_pct: g.crit_pct,
        upgrade,
    });
    Ok(())
}

pub fn buy_gear(ctx: &ReducerContext, buyer: &str, gear_id: u64) -> Result<(), String> {
    at_board(ctx, buyer)?;
    let l = ctx.db.gear_listing().gear_id().find(gear_id).ok_or(nt::ANUNCIO_FOI_VENDIDO)?;
    if l.seller == buyer {
        return Err(nt::ANUNCIO.wire());
    }
    let mut b = find_player(ctx, buyer).ok_or(nt::NO_PLAYER)?;
    if ctx.db.gear().gear_by_owner().filter(buyer).filter(|g| !g.equipped).count() >= GEAR_BAG_CAP {
        return Err(nt::MOCHILA_EQUIPAMENTOS.wire());
    }
    if b.gold < l.price {
        return Err(nt::GOLD_SHORT.with(&[&l.price]));
    }
    spend_gold(ctx, &mut b, l.price, "market_buy")?;
    ctx.db.gear_listing().gear_id().delete(gear_id);
    hand_over(ctx, gear_id, buyer);
    if let Some(mut s) = find_player(ctx, &l.seller) {
        let paid = sm::seller_gets(l.price, crate::works::market_fee_pct(ctx));
        add_gold(ctx, &mut s, paid, "market_sale");
        crate::letters::send(ctx, &l.seller, sold_text(&format!("[{}]", l.name), paid));
    }
    Ok(())
}

pub fn cancel_gear(ctx: &ReducerContext, seller: &str, gear_id: u64) -> Result<(), String> {
    at_board(ctx, seller)?;
    let l = ctx.db.gear_listing().gear_id().find(gear_id).ok_or(nt::NO_ANUNCIO_EXISTE)?;
    if l.seller != seller {
        return Err(nt::NO_ANUNCIO.wire());
    }
    ctx.db.gear_listing().gear_id().delete(gear_id);
    hand_over(ctx, gear_id, seller);
    Ok(())
}

pub fn cancel(ctx: &ReducerContext, seller: &str, listing_id: u64) -> Result<(), String> {
    at_board(ctx, seller)?;
    let l = ctx.db.scroll_listing().listing_id().find(listing_id).ok_or(nt::NO_ANUNCIO_EXISTE)?;
    if l.seller != seller {
        return Err(nt::NO_ANUNCIO.wire());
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
        crate::letters::send(ctx, &l.seller, unsold_text(&scroll_name(&l.item), l.price));
    }
    let old: Vec<GearListing> = ctx.db.gear_listing().iter().filter(|l| sm::expired(l.listed_at, now)).collect();
    for l in old {
        ctx.db.gear_listing().gear_id().delete(l.gear_id);
        hand_over(ctx, l.gear_id, &l.seller);
        crate::letters::send(ctx, &l.seller, unsold_text(&format!("[{}]", l.name), l.price));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seller_reads_what_came_back_and_for_how_much() {
        let t = unsold_text(&scroll_name("Scroll:rope"), 26);
        assert!(t.contains("Pergaminho de Corda") && t.contains("26 de ouro") && t.contains("voltou para a mochila"));
        assert_eq!(scroll_name("Wood"), "Wood");
    }
}
