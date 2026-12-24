pub const PRICE: u64 = 800;
pub const FETCH_RADIUS: f64 = 16.0;
pub const DAY_SECS: u64 = 86_400;
pub const MAX_NAME: usize = 16;

#[derive(Debug, PartialEq)]
pub struct Look {
    pub id: u8,
    pub label: &'static str,
    pub name: &'static str,
    pub cat: bool,
}

const fn look(id: u8, label: &'static str, name: &'static str, cat: bool) -> Look {
    Look { id, label, name, cat }
}

pub const LOOKS: [Look; 6] = [
    look(0, "Gato laranja", "Mel", true),
    look(1, "Gato preto", "Breu", true),
    look(2, "Gato branco", "Nuvem", true),
    look(3, "Cão branco", "Algodão", false),
    look(4, "Cão preto e branco", "Dominó", false),
    look(5, "Cão caramelo", "Caramelo", false),
];

pub fn get(id: u8) -> Option<&'static Look> {
    LOOKS.iter().find(|l| l.id == id)
}

pub fn cuddle_xp(level: u32) -> u64 {
    20 + 10 * u64::from(level)
}

pub fn can_cuddle(last: u64, now: u64) -> bool {
    last == 0 || now / DAY_SECS > last / DAY_SECS
}

pub fn clean_name(name: &str) -> Option<String> {
    let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let ok = (1..=MAX_NAME).contains(&name.chars().count()) && name.chars().all(|c| c.is_alphanumeric() || c == ' ');
    ok.then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_cuddle_a_day_counts() {
        assert!(can_cuddle(0, 5));
        assert!(!can_cuddle(DAY_SECS + 10, DAY_SECS * 2 - 1));
        assert!(can_cuddle(DAY_SECS * 2 - 1, DAY_SECS * 2));
        assert!(cuddle_xp(30) > cuddle_xp(1));
    }

    #[test]
    fn there_are_cats_and_dogs_with_their_own_numbers() {
        assert!(LOOKS.iter().enumerate().all(|(i, l)| l.id as usize == i && get(l.id) == Some(l) && clean_name(l.name).as_deref() == Some(l.name)));
        assert_eq!(LOOKS.iter().filter(|l| l.cat).count(), 3);
        assert!(get(9).is_none());
        assert!(FETCH_RADIUS > crate::action_combat::PICKUP_RADIUS);
    }

    #[test]
    fn pet_names_are_short_and_plain() {
        assert_eq!(clean_name("  Pão   de Mel "), Some("Pão de Mel".to_string()));
        assert!(clean_name("").is_none() && clean_name("<b>").is_none() && clean_name(&"a".repeat(17)).is_none());
    }
}
