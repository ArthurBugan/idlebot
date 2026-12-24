use crate::crafting as cr;
use crate::livestock as ls;
use crate::makers as mk;
use crate::shop::{self, Good};
use crate::villages as vl;

pub const SMITH_CUT_PCT: u32 = 10;
pub const WANTED_MULT: u64 = 2;
pub const DAY_SECS: u64 = 86_400;
pub const SELL_MAX: u32 = 999;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Folk {
    Merchant,
    Smith,
    Fisher,
    Cook,
    Witch,
    Farmer,
    Mayor,
}

pub const ALL: [Folk; 7] = [Folk::Merchant, Folk::Smith, Folk::Fisher, Folk::Cook, Folk::Witch, Folk::Farmer, Folk::Mayor];

const DISHES: [&str; 15] = [
    "Bread",
    "Baked Potato",
    "Corn on the Cob",
    "Fried Mushrooms",
    "Salad",
    "Vegetable Mix",
    "Rice Bowl",
    "Pumpkin Soup",
    "Baked Fish",
    "Maki Sushi",
    "Fish Stew",
    "Tarte aux fraises",
    "Tarte aux myrtilles",
    "Fried Egg",
    "Cake",
];

const PRODUCE: [(&str, u64); 8] = [(ls::EGG, 14), (ls::MILK, 30), (ls::WOOL, 45), (mk::HONEY, 20), (mk::BUTTER, 42), (mk::CHEESE, 55), (mk::JELLY, 48), (mk::CLOTH, 70)];

impl Folk {
    pub fn spot(self) -> &'static str {
        match self {
            Folk::Merchant => vl::VENDOR,
            Folk::Smith => "folk_smith",
            Folk::Fisher => "folk_fisher",
            Folk::Cook => "folk_cook",
            Folk::Witch => "folk_witch",
            Folk::Farmer => "folk_farmer",
            Folk::Mayor => "folk_mayor",
        }
    }

    pub fn of_spot(id: &str) -> Option<Folk> {
        ALL.into_iter().find(|f| f.spot() == id)
    }

    pub fn title(self) -> &'static str {
        match self {
            Folk::Merchant => "Mercador",
            Folk::Smith => "Ferreiro",
            Folk::Fisher => "Pescador",
            Folk::Cook => "Cozinheiro",
            Folk::Witch => "Bruxa",
            Folk::Farmer => "Fazendeira",
            Folk::Mayor => "Prefeito",
        }
    }

    pub fn the(self) -> String {
        let article = if matches!(self, Folk::Witch | Folk::Farmer) { "a" } else { "o" };
        format!("{article} {}", self.title())
    }

    pub fn name(self, village: u8) -> &'static str {
        let pair = match self {
            Folk::Merchant => ["Gideon", "Silas"],
            Folk::Smith => ["Oak", "Alaric"],
            Folk::Fisher => ["Gus", "Bob"],
            Folk::Cook => ["Gaston", "Jasper"],
            Folk::Witch => ["Raven", "Rowena"],
            Folk::Farmer => ["Molly", "Rosie"],
            Folk::Mayor => ["William", "Arthur"],
        };
        pair[usize::from(village % 2)]
    }

    pub fn lines(self) -> [&'static str; 3] {
        match self {
            Folk::Merchant => ["Montarias, cordas e coisas raras. O preço é o mesmo em toda vila.", "Um cavalo bem cuidado dura a vida toda.", "Volte quando a bolsa estiver mais cheia!"],
            Folk::Smith => ["Aqui o aprimoramento sai mais barato. Traga sua pedra arcana.", "Aço bom não quebra: fica mais forte a cada tentativa.", "Falta metal? Tenho carvão e lingotes."],
            Folk::Fisher => ["Compro qualquer peixe. O pedido do dia vale o dobro!", "Quando chove, eles mordem bem mais rápido.", "Com isca, os peixes raros aparecem mais."],
            Folk::Cook => ["Cozinhou algo? Eu pago bem. O prato do dia vale o dobro!", "Ovo fresco e leite fazem o melhor bolo.", "Comida cura e devolve o fôlego. Leve sempre um pouco."],
            Folk::Witch => ["Poções fresquinhas... quase todas seguras.", "Fôlego acabou no meio da luta? Tenho um tônico para isso.", "As estrelas falaram de você ontem à noite."],
            Folk::Farmer => ["Sementes, ração e bichos com saúde. O que vai ser?", "Animal alimentado produz mesmo com você longe.", "Cães e gatos também procuram um lar por aqui."],
            Folk::Mayor => ["Bem-vindo! Sempre há trabalho no quadro de missões.", "Cada obra terminada ajuda todos que passam pela vila.", "Esta vila cresce com quem ajuda."],
        }
    }

    pub fn goods(self) -> &'static [Good] {
        shop::STALLS.iter().find(|s| s.0 == self).map_or(&[], |s| s.1)
    }

    pub fn price_of(self, item: &str) -> Option<u64> {
        match self {
            Folk::Fisher => crate::fishing::fish(item).map(|f| f.xp),
            Folk::Cook => DISHES.contains(&item).then(|| cr::heal_of(item)).flatten().map(|h| u64::from(h) * 3 / 5),
            Folk::Farmer => PRODUCE.iter().find(|p| p.0 == item).map(|p| p.1),
            _ => None,
        }
    }

    pub fn wanted(self, village: u8, now_secs: u64) -> Option<&'static str> {
        let day = (now_secs / DAY_SECS) as i32;
        let roll = crate::scenery::slot_noise(day, i32::from(village), self as u32 ^ 0x3A7E_D001) as usize;
        match self {
            Folk::Fisher => Some(crate::fishing::FISH[roll % crate::fishing::FISH.len()].name),
            Folk::Cook => Some(DISHES[roll % DISHES.len()]),
            Folk::Farmer => Some(PRODUCE[roll % PRODUCE.len()].0),
            _ => None,
        }
    }

    pub fn pays(self, item: &str, village: u8, now_secs: u64) -> Option<u64> {
        let base = self.price_of(item)?;
        Some(if self.wanted(village, now_secs) == Some(item) { base * WANTED_MULT } else { base })
    }
}

pub fn near(x: f64, y: f64) -> Option<(Folk, u8)> {
    let village = vl::here(x, y)?.id;
    let spots = ALL.map(Folk::spot);
    vl::nearest(x, y, &spots).and_then(Folk::of_spot).map(|f| (f, village))
}

pub fn upgrade_price(gold: u64, forge_done: bool, smith: bool) -> u64 {
    let gold = if forge_done { crate::constellation::cut(gold, crate::works::UPGRADE_CUT_PCT) } else { gold };
    if smith { crate::constellation::cut(gold, SMITH_CUT_PCT) } else { gold }
}

pub fn within(x: f64, y: f64, who: Folk) -> bool {
    vl::reaches(x, y, who.spot()).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_stands_in_every_village_with_a_name_and_something_to_say() {
        for v in &vl::VILLAGES {
            for f in ALL {
                let s = v.slot_of(f.spot());
                assert_eq!(vl::piece_at(s.0, s.1, crate::housing::Layer::Solid).unwrap().id, f.spot());
                let (x, y) = crate::housing::slot_center_global(s.0, s.1 - 1);
                assert_eq!(near(x, y), Some((f, v.id)), "{f:?}");
                assert!(within(x, y, f) && !f.name(v.id).is_empty());
            }
        }
        assert!(ALL.iter().all(|f| Folk::of_spot(f.spot()) == Some(*f) && f.lines().iter().all(|l| !l.is_empty())));
    }

    #[test]
    fn nothing_can_be_bought_and_sold_back_for_profit() {
        for g in shop::goods() {
            for f in ALL {
                if let Some(p) = f.price_of(g.item) {
                    assert!(p * WANTED_MULT * u64::from(g.qty) < g.price, "{}", g.item);
                }
            }
        }
    }

    #[test]
    fn the_order_of_the_day_pays_double_and_changes() {
        for f in [Folk::Fisher, Folk::Cook, Folk::Farmer] {
            let item = f.wanted(0, 0).unwrap();
            assert_eq!(f.pays(item, 0, DAY_SECS - 1), Some(f.price_of(item).unwrap() * 2));
            let orders: std::collections::HashSet<_> = (0..60).map(|d| f.wanted(0, d * DAY_SECS)).collect();
            assert!(orders.len() >= 3, "{f:?}");
        }
        assert_eq!(Folk::Smith.wanted(0, 0), None);
    }

    #[test]
    fn the_smith_and_the_finished_forge_both_cut_the_upgrade_price() {
        assert_eq!([(false, false), (true, false), (false, true), (true, true)].map(|(f, s)| upgrade_price(1_000, f, s)), [1_000, 900, 900, 810]);
    }

    #[test]
    fn each_buyer_takes_only_its_own_goods() {
        assert_eq!(Folk::Fisher.price_of("Carp"), Some(3));
        assert!(Folk::Fisher.price_of("Bread").is_none() && Folk::Mayor.price_of("Carp").is_none());
        assert!(DISHES.iter().all(|d| Folk::Cook.price_of(d).is_some_and(|p| p > 0)));
        assert!(Folk::Cook.price_of(cr::POTION).is_none() && Folk::Cook.price_of("Carp").is_none());
    }
}
