use crate::blueprints;

pub const MIN_PRICE: u64 = 1;
pub const MAX_PRICE: u64 = 1_000_000;
pub const FEE_PCT: u64 = 5;
pub const MAX_LISTINGS: usize = 10;
pub const LISTING_TTL_SECS: u64 = 48 * 3600;
pub const PRICE_STEP: u64 = 10;

pub const TOO_FAR: &str = "Vá até o quadro do mercado de uma vila para comprar e vender";

pub fn at_board(x: f64, y: f64) -> bool {
    crate::villages::reaches(x, y, crate::villages::MARKET).is_some()
}

pub fn tradeable(item: &str) -> bool {
    blueprints::scroll_of(item).is_some()
}

pub fn suggested_price(item: &str) -> u64 {
    match blueprints::scroll_of(item) {
        Some(b) => {
            let base = 20 + b.level() as u64 * 6;
            if blueprints::boss_only(&b) {
                base * 3
            } else {
                base
            }
        }
        None => 0,
    }
}

pub fn fee(price: u64, pct: u64) -> u64 {
    (price * pct).div_ceil(100)
}

pub fn seller_gets(price: u64, pct: u64) -> u64 {
    price - fee(price, pct)
}

pub fn validate(item: &str, price: u64, active: usize) -> Result<(), &'static str> {
    if !tradeable(item) {
        return Err("Só pergaminhos podem ser vendidos no mercado");
    }
    if !(MIN_PRICE..=MAX_PRICE).contains(&price) {
        return Err("Preço inválido");
    }
    if active >= MAX_LISTINGS {
        return Err("Você já tem 10 anúncios ativos");
    }
    Ok(())
}

pub fn expired(listed_at: u64, now: u64) -> bool {
    now >= listed_at + LISTING_TTL_SECS
}

pub fn step_price(price: u64, up: bool) -> u64 {
    if up {
        (price + PRICE_STEP).min(MAX_PRICE)
    } else {
        price.saturating_sub(PRICE_STEP).max(MIN_PRICE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deals_only_happen_beside_a_village_board() {
        for v in &crate::villages::VILLAGES {
            let b = v.slot_of(crate::villages::MARKET);
            let (x, y) = crate::housing::slot_center_global(b.0, b.1);
            assert!(at_board(x, y) && at_board(x + crate::villages::REACH - 0.5, y));
            assert!(!at_board(x + crate::villages::REACH + 1.0, y));
        }
        assert!(!at_board(0.0, 0.0));
    }

    #[test]
    fn only_scrolls_trade() {
        assert!(tradeable(&blueprints::scroll_item("rope")));
        assert!(!tradeable("Wood"));
        assert_eq!(validate("Wood", 10, 0), Err("Só pergaminhos podem ser vendidos no mercado"));
    }

    #[test]
    fn prices_are_bounded_and_listing_count_capped() {
        let s = blueprints::scroll_item("rope");
        assert!(validate(&s, 0, 0).is_err());
        assert!(validate(&s, MAX_PRICE + 1, 0).is_err());
        assert!(validate(&s, 50, MAX_LISTINGS).is_err());
        assert!(validate(&s, 50, MAX_LISTINGS - 1).is_ok());
    }

    #[test]
    fn fee_is_a_small_gold_sink() {
        assert_eq!(fee(100, FEE_PCT), 5);
        assert_eq!(seller_gets(100, FEE_PCT), 95);
        assert_eq!(fee(1, FEE_PCT), 1);
        assert_eq!(seller_gets(1, FEE_PCT), 0);
        assert_eq!(seller_gets(21, FEE_PCT), 19);
    }

    #[test]
    fn rare_scrolls_suggest_higher_prices() {
        let rope = suggested_price(&blueprints::scroll_item("rope"));
        assert!(rope >= 20);
        let gold = blueprints::all().find(blueprints::boss_only).unwrap();
        assert!(suggested_price(&blueprints::scroll_item(gold.id)) > rope * 3);
        assert_eq!(suggested_price("Wood"), 0);
    }

    #[test]
    fn listings_expire_after_two_days_and_price_steps_clamp() {
        assert!(!expired(0, LISTING_TTL_SECS - 1));
        assert!(expired(0, LISTING_TTL_SECS));
        assert_eq!(step_price(5, false), MIN_PRICE);
        assert_eq!(step_price(MAX_PRICE, true), MAX_PRICE);
        assert_eq!(step_price(40, true), 50);
    }
}
