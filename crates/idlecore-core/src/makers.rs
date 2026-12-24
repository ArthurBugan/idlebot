use crate::crafting::GREAT_POTION;
use crate::housing::slot_gap;
use crate::livestock::{self as ls, Trough, FEED, MILK, WOOL};

pub const HONEY: &str = "Honey";
pub const CHEESE: &str = "Cheese";
pub const BUTTER: &str = "Butter";
pub const JELLY: &str = "Jam";
pub const CLOTH: &str = "Cloth";

pub const BEEHIVE: &str = "beehive";
pub const CHURN: &str = "butter_churn";
pub const PRESS: &str = "cheese_press";
pub const JAM: &str = "jam_maker";
pub const LOOM: &str = "loom";
pub const ALCHEMY: &str = "alchemy_table";
pub const MILL: &str = "mill";
pub const COOP: &str = "coop";
pub const BARN: &str = "barn";
pub const STABLE: &str = "stable";
pub const SILO: &str = "silo";
pub const GREENHOUSE: &str = "greenhouse";

pub const LOAD: u8 = 3;
pub const REACH: f64 = 9.0;
pub const SHELTER_SLOTS: i32 = 12;
pub const SHELTER_ROOM: usize = 4;
pub const SHELTER_CUT_PCT: u64 = 25;
pub const SILO_FEED: u8 = 6;
pub const GREENHOUSE_SLOTS: i32 = 8;
pub const GREENHOUSE_CUT_PCT: u32 = 25;

#[derive(Debug, PartialEq)]
pub struct Maker {
    pub piece: &'static str,
    pub input: &'static [&'static str],
    pub need: u64,
    pub output: &'static str,
    pub gives: u64,
    pub secs: u64,
}

pub const MAKERS: [Maker; 7] = [
    Maker { piece: BEEHIVE, input: &[], need: 0, output: HONEY, gives: 1, secs: 45 * 60 },
    Maker { piece: CHURN, input: &[MILK], need: 1, output: BUTTER, gives: 1, secs: 15 * 60 },
    Maker { piece: PRESS, input: &[MILK], need: 1, output: CHEESE, gives: 1, secs: 40 * 60 },
    Maker { piece: JAM, input: &["Strawberry", "Blueberry"], need: 3, output: JELLY, gives: 1, secs: 20 * 60 },
    Maker { piece: LOOM, input: &[WOOL], need: 1, output: CLOTH, gives: 1, secs: 20 * 60 },
    Maker { piece: ALCHEMY, input: &["RareHerb"], need: 2, output: GREAT_POTION, gives: 1, secs: 30 * 60 },
    Maker { piece: MILL, input: &["Wheat"], need: 1, output: FEED, gives: 5, secs: 10 * 60 },
];

pub fn maker(kind: &str) -> Option<&'static Maker> {
    let id = crate::housing::split(kind).0;
    MAKERS.iter().find(|m| m.piece == id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Empty,
    Busy(u64),
    Ready(u8),
}

impl Maker {
    pub fn fresh(&self, now: u64) -> Trough {
        Trough { feed: if self.input.is_empty() { LOAD } else { 0 }, since: now }
    }

    pub fn state(&self, t: Trough, now: u64) -> State {
        match ls::made(self.secs, t, now) {
            0 => ls::left(self.secs, t, now).map_or(State::Empty, State::Busy),
            n => State::Ready(n),
        }
    }

    pub fn collect(&self, t: Trough, now: u64) -> (Trough, u8) {
        let (t, n) = ls::gather(self.secs, t, now);
        if !self.input.is_empty() {
            return (t, n);
        }
        let since = if t.feed == 0 { now } else { t.since };
        (Trough { feed: LOAD, since }, n)
    }

    pub fn load(&self, t: Trough, have: u64, now: u64) -> (Trough, u8) {
        if self.need == 0 {
            return (t, 0);
        }
        ls::fill(LOAD, t, have / self.need, now)
    }

    pub fn wants(&self) -> Option<&'static str> {
        self.input.first().copied()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shelter {
    pub coop: bool,
    pub barn: bool,
    pub stable: bool,
    pub silo: bool,
}

impl Shelter {
    pub fn around<'a>(spot: (i32, i32), built: impl Iterator<Item = (&'a str, (i32, i32))>) -> Shelter {
        let mut s = Shelter::default();
        for (kind, _) in built.filter(|b| slot_gap(b.1, spot) <= SHELTER_SLOTS) {
            match crate::housing::split(kind).0 {
                COOP => s.coop = true,
                BARN => s.barn = true,
                STABLE => s.stable = true,
                SILO => s.silo = true,
                _ => {}
            }
        }
        s
    }

    pub fn max_animals(self) -> usize {
        ls::MAX_ANIMALS + SHELTER_ROOM * [self.coop, self.barn, self.stable].into_iter().filter(|b| *b).count()
    }

    pub fn max_feed(self) -> u8 {
        if self.silo { SILO_FEED } else { ls::MAX_FEED }
    }

    pub fn secs(self, animal: &str, secs: u64) -> u64 {
        let housed = if animal == "Chicken" { self.coop } else { self.barn };
        if housed { secs - secs * SHELTER_CUT_PCT / 100 } else { secs }
    }
}

pub fn greenhouse_near<'a>(slot: (i32, i32), built: impl Iterator<Item = (&'a str, (i32, i32))>) -> bool {
    built.into_iter().any(|(k, at)| crate::housing::split(k).0 == GREENHOUSE && slot_gap(at, slot) <= GREENHOUSE_SLOTS)
}

pub fn about(piece: &str) -> Option<&'static str> {
    Some(match piece {
        BEEHIVE => "Faz 1 mel a cada 45 min, sozinha",
        CHURN => "1 leite vira 1 manteiga em 15 min",
        PRESS => "1 leite vira 1 queijo em 40 min",
        JAM => "3 morangos ou mirtilos viram 1 geleia em 20 min",
        LOOM => "1 lã vira 1 tecido em 20 min",
        ALCHEMY => "2 ervas raras viram 1 grande poção em 30 min",
        MILL => "1 trigo vira 5 rações em 10 min",
        COOP => "Galinhas por perto produzem 25% mais rápido. Cria mais 4 animais",
        BARN => "Vacas e ovelhas por perto produzem 25% mais rápido. Cria mais 4 animais",
        STABLE => "Cria mais 4 animais",
        SILO => "Cada animal por perto guarda 6 rações em vez de 3",
        GREENHOUSE => "Plantações a até 8 espaços crescem 25% mais rápido",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const M: u64 = 60;

    #[test]
    fn every_maker_can_be_built_and_explained() {
        for m in &MAKERS {
            assert!(crate::housing::buildable(m.piece).is_some(), "{}", m.piece);
            assert!(about(m.piece).unwrap().contains(&format!("{} min", m.secs / M)), "{}", m.piece);
            assert_eq!(m.input.is_empty(), m.need == 0);
        }
        for b in [COOP, BARN, STABLE, SILO, GREENHOUSE] {
            assert!(about(b).is_some() && crate::housing::buildable(b).unwrap().big());
        }
        assert_eq!(maker("mill#1").map(|m| m.piece), Some(MILL));
        assert!(maker("bed").is_none());
    }

    #[test]
    fn a_beehive_works_alone_and_fills_up() {
        let hive = maker(BEEHIVE).unwrap();
        let t = hive.fresh(0);
        assert_eq!(hive.state(t, 44 * M), State::Busy(M));
        assert_eq!(hive.state(t, 900 * M), State::Ready(LOAD));
        let (t, n) = hive.collect(t, 50 * M);
        assert_eq!((t, n), (Trough { feed: LOAD, since: 45 * M }, 1));
        assert_eq!(hive.collect(t, 900 * M), (Trough { feed: LOAD, since: 900 * M }, LOAD));
        assert_eq!(hive.load(t, 99, 0).1, 0);
    }

    #[test]
    fn a_press_needs_milk_and_stops_when_it_ends() {
        let press = maker(PRESS).unwrap();
        assert_eq!(press.state(press.fresh(0), 900 * M), State::Empty);
        let (t, used) = press.load(press.fresh(0), 9, 100);
        assert_eq!((t.feed, used), (LOAD, LOAD));
        let (t, n) = press.collect(t, 100 + 900 * M);
        assert_eq!((t.feed, n), (0, LOAD));
        assert_eq!(press.state(t, 99_999_999), State::Empty);
    }

    #[test]
    fn jam_uses_three_fruits_a_batch() {
        let jam = maker(JAM).unwrap();
        assert_eq!(jam.load(jam.fresh(0), 2, 5).1, 0);
        assert_eq!(jam.load(jam.fresh(0), 7, 5).1, 2);
    }

    #[test]
    fn shelters_only_help_animals_nearby() {
        let built = [("barn#1", (0, 0)), (COOP, (40, 0)), (SILO, (3, 3))];
        let near = Shelter::around((5, 5), built.iter().copied());
        assert_eq!(near, Shelter { barn: true, silo: true, ..Default::default() });
        assert_eq!((near.max_animals(), near.max_feed()), (12, SILO_FEED));
        assert_eq!((near.secs("Cow", 400), near.secs("Chicken", 400)), (300, 400));
        assert_eq!(Shelter::default().max_feed(), ls::MAX_FEED);
        assert!(greenhouse_near((8, 0), [(GREENHOUSE, (0, 0))].into_iter()));
        assert!(!greenhouse_near((9, 0), [(GREENHOUSE, (0, 0))].into_iter()));
    }
}
