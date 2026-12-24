use crate::action_combat::RARITY_LEGENDARY;

pub const CHANNEL: u8 = 2;
pub const SPEAKER: &str = "Aviso";
pub const HIGH_UPGRADE: u8 = 12;
pub const WINDOW_SECS: u64 = 60;
pub const PER_WINDOW: u32 = 4;
pub const SAME_PERSON_SECS: u64 = 60;
pub const PARTY_GAP_SECS: u64 = 15;
pub const NAMES_SHOWN: usize = 3;

pub fn loud_item(rarity: u8) -> bool {
    rarity >= RARITY_LEGENDARY
}

pub fn loud_upgrade(level: u8) -> bool {
    level >= HIGH_UPGRADE
}

pub fn pace(window: u64, count: u32, now: u64) -> Option<(u64, u32)> {
    if now >= window + WINDOW_SECS {
        Some((now, 1))
    } else {
        (count < PER_WINDOW).then_some((window, count + 1))
    }
}

pub fn rested(last: u64, gap: u64, now: u64) -> bool {
    last == 0 || now >= last + gap
}

pub fn names(all: &[String]) -> String {
    let head = &all[..all.len().min(NAMES_SHOWN)];
    let more = all.len() - head.len();
    match (head, more) {
        ([], _) => String::new(),
        ([one], 0) => one.clone(),
        (_, 0) => format!("{} e {}", head[..head.len() - 1].join(", "), head[head.len() - 1]),
        (_, 1) => format!("{} e mais 1 pessoa", head.join(", ")),
        (_, n) => format!("{} e mais {n} pessoas", head.join(", ")),
    }
}

pub fn quoted(item: &str) -> String {
    format!("{{{}}}", item.replace(['{', '}'], ""))
}

pub fn fill(text: &str, label: impl Fn(&str) -> String) -> String {
    let Some((head, rest)) = text.split_once('{') else { return text.to_string() };
    let Some((item, tail)) = rest.split_once('}') else { return text.to_string() };
    format!("{head}{}{tail}", label(item))
}

pub fn level_line(who: &str, level: u32) -> String {
    format!("{who} chegou ao nível {level}!")
}

pub fn boss_line(boss: &str, who: &[String]) -> String {
    if who.is_empty() {
        format!("{boss} foi derrotado!")
    } else {
        format!("{boss} foi derrotado por {}!", names(who))
    }
}

pub fn item_line(who: &str, item: &str) -> String {
    format!("{who} conseguiu um item lendário: {}!", quoted(item))
}

pub fn upgrade_line(who: &str, item: &str, level: u8) -> String {
    format!("{who} aprimorou {} para +{level}!", quoted(item))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn people(n: usize) -> Vec<String> {
        ["Ana", "Beto", "Caio", "Davi", "Eva"].iter().take(n).map(|s| s.to_string()).collect()
    }

    #[test]
    fn only_great_deeds_are_told_to_everyone() {
        assert!(loud_item(RARITY_LEGENDARY) && !loud_item(crate::action_combat::RARITY_EPIC));
        assert!(loud_upgrade(12) && loud_upgrade(15) && !loud_upgrade(11));
    }

    #[test]
    fn a_long_list_of_names_is_cut_short() {
        assert_eq!(names(&people(1)), "Ana");
        assert_eq!(names(&people(2)), "Ana e Beto");
        assert_eq!(names(&people(3)), "Ana, Beto e Caio");
        assert_eq!(names(&people(4)), "Ana, Beto, Caio e mais 1 pessoa");
        assert_eq!(names(&people(5)), "Ana, Beto, Caio e mais 2 pessoas");
        assert_eq!(boss_line("Slime Colossal da Taiga", &[]), "Slime Colossal da Taiga foi derrotado!");
        assert_eq!(boss_line("Slime Colossal da Taiga", &people(2)), "Slime Colossal da Taiga foi derrotado por Ana e Beto!");
    }

    #[test]
    fn news_never_floods() {
        let mut state = (0, 0);
        let told = (0..600u64).filter(|s| pace(state.0, state.1, 1_000 + s).map(|n| state = n).is_some()).count();
        assert_eq!(told, 10 * PER_WINDOW as usize);
        assert!(rested(0, 60, 5) && !rested(100, 60, 159) && rested(100, 60, 160));
    }

    #[test]
    fn the_channel_is_not_one_players_can_talk_on() {
        assert!(CHANNEL != crate::social::NEAR && CHANNEL != crate::social::PARTY);
    }

    #[test]
    fn the_reader_sees_the_item_in_their_own_words() {
        let line = upgrade_line("Ana", "Iron Sword", 12);
        assert_eq!(fill(&line, |i| if i == "Iron Sword" { "Espada de ferro".into() } else { i.into() }), "Ana aprimorou Espada de ferro para +12!");
        assert_eq!(fill("sem item", |_| "x".into()), "sem item");
        assert_eq!(fill("quebrado {", |_| "x".into()), "quebrado {");
    }

    #[test]
    fn lines_fit_the_chat() {
        let who = "a2345678901234567890";
        for l in [level_line(who, 60), item_line(who, "Espada de ferro do Relâmpago"), upgrade_line(who, "Espada de ferro do Relâmpago", 15)] {
            assert!(l.chars().count() <= 120, "{l}");
        }
    }
}
