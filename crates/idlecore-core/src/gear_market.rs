use crate::scroll_market as sm;

pub const HOLDER: &str = "@mercado";

pub fn suggested_price(item_level: u32, rarity: u8, upgrade: u8) -> u64 {
    let base = 15 + u64::from(item_level) * 5;
    let rarity = [1, 3, 8, 20][usize::from(rarity.min(3))];
    base * rarity * (10 + u64::from(upgrade)) / 10
}

pub fn validate(price: u64, active: usize, equipped: bool, locked: bool) -> Result<(), &'static str> {
    if equipped {
        return Err("Desequipe o item antes de anunciar");
    }
    if locked {
        return Err("Item travado: destrave antes de anunciar");
    }
    if !(sm::MIN_PRICE..=sm::MAX_PRICE).contains(&price) {
        return Err("Preço inválido");
    }
    if active >= sm::MAX_LISTINGS {
        return Err("Você já tem 10 anúncios ativos");
    }
    Ok(())
}

pub fn step(price: u64, up: bool) -> u64 {
    let by = match price {
        0..=199 => 10,
        200..=1_999 => 50,
        _ => 250,
    };
    if up { (price + by).min(sm::MAX_PRICE) } else { price.saturating_sub(by).max(sm::MIN_PRICE) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn better_gear_is_worth_more() {
        assert!(suggested_price(10, 1, 0) > suggested_price(10, 0, 0));
        assert!(suggested_price(20, 1, 0) > suggested_price(10, 1, 0));
        assert!(suggested_price(10, 1, 5) > suggested_price(10, 1, 0));
        assert!(suggested_price(60, 9, 15) <= sm::MAX_PRICE);
    }

    #[test]
    fn worn_locked_or_mispriced_gear_stays_home() {
        assert!(validate(50, 0, false, false).is_ok());
        assert!(validate(50, 0, true, false).is_err() && validate(50, 0, false, true).is_err());
        assert!(validate(0, 0, false, false).is_err() && validate(50, sm::MAX_LISTINGS, false, false).is_err());
    }

    #[test]
    fn price_steps_grow_with_the_price() {
        assert_eq!((step(100, true), step(500, true), step(5_000, false)), (110, 550, 4_750));
        assert_eq!((step(3, false), step(sm::MAX_PRICE, true)), (sm::MIN_PRICE, sm::MAX_PRICE));
    }
}
