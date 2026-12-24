use crate::social::name_key;

pub const LAPSE_SECS: u64 = 183 * 86_400;
pub const HOMES_PER_RUN: usize = 3;
pub const ROWS_PER_RUN: usize = 300;

pub fn confirms(typed: &str, shown: &str) -> bool {
    let key = name_key(shown);
    !key.is_empty() && name_key(typed) == key
}

pub fn lapsed(online: bool, last_seen: u64, now: u64) -> bool {
    !online && last_seen > 0 && now.saturating_sub(last_seen) >= LAPSE_SECS
}

pub fn turn(mut homes: Vec<(u64, String)>) -> Vec<String> {
    homes.sort();
    homes.into_iter().take(HOMES_PER_RUN).map(|(_, who)| who).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    left: usize,
}

impl Budget {
    pub fn new(rows: usize) -> Budget {
        Budget { left: rows }
    }

    pub fn left(&self) -> usize {
        self.left
    }

    pub fn spend(&mut self, rows: usize) {
        self.left = self.left.saturating_sub(rows);
    }

    pub fn finished(&self) -> bool {
        self.left > 0
    }
}

pub fn left_home(pieces: usize, gold: u64) -> String {
    let house = if pieces > 0 { " Sua casa foi desmontada e o material voltou para a sua mochila." } else { "" };
    let land = if gold > 0 { format!(" Seus terrenos foram vendidos por {gold} de ouro.") } else { " Seus terrenos ficaram livres.".to_string() };
    format!("Você ficou mais de 6 meses sem entrar.{house}{land}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_exact_name_confirms() {
        assert!(confirms("Ana_1", "Ana_1") && confirms("  ana_1 ", "Ana_1") && confirms("ÉRICA", "Érica"));
        for bad in ["", " ", "ana", "ana_12", "ana 1", "outra"] {
            assert!(!confirms(bad, "Ana_1"), "{bad}");
        }
        assert!(!confirms("", "") && !confirms(" ", " "));
    }

    #[test]
    fn a_house_waits_six_whole_months() {
        let left = 1_000_000;
        assert!(!lapsed(false, left, left + LAPSE_SECS - 1));
        assert!(lapsed(false, left, left + LAPSE_SECS));
        assert!(!lapsed(true, left, left + 10 * LAPSE_SECS), "who is playing never lapses");
        assert!(!lapsed(false, left, left - 5), "a clock that went back never lapses anyone");
        assert!(!lapsed(false, 0, left + 10 * LAPSE_SECS), "a missing date never lapses anyone");
    }

    #[test]
    fn the_longest_absence_goes_first_and_in_small_groups() {
        let homes = (1..=5u64).rev().map(|n| (n * 100, format!("p{n}"))).collect();
        assert_eq!(turn(homes), ["p1", "p2", "p3"]);
        assert!(turn(Vec::new()).is_empty());
    }

    #[test]
    fn the_letter_tells_only_what_happened() {
        assert!(left_home(3, 40).contains("mochila") && left_home(3, 40).contains("40 de ouro"));
        assert!(!left_home(0, 40).contains("casa") && left_home(2, 0).contains("ficaram livres"));
    }

    #[test]
    fn a_run_ends_when_the_budget_is_gone() {
        let mut b = Budget::new(10);
        b.spend(4);
        assert!(b.finished() && b.left() == 6);
        b.spend(6);
        assert!(!b.finished() && b.left() == 0);
        b.spend(3);
        assert_eq!(b.left(), 0);
    }
}
