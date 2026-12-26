use crate::ticket::clean_name;

pub const HEROES: [&str; 5] = ["Alex", "Josh", "Lyria", "Manu", "Tori"];
pub const RENAME_SECS: u64 = 30 * 86_400;
pub const MAX_FRIENDS: usize = 50;
pub const MAX_MUTED: usize = 200;
pub const CHAT_LETTERS: usize = 120;
pub const CHAT_REACH: f64 = 140.0;
pub const CHAT_KEEP_MS: u64 = 10 * 60_000;
pub const CHAT_WINDOW_MS: u64 = 10_000;
pub const CHAT_PER_WINDOW: u32 = 5;
pub const NEAR: u8 = 0;
pub const PARTY: u8 = 1;
pub const ASKED: u8 = 0;
pub const WAITING: u8 = 1;
pub const FRIENDS: u8 = 2;
pub const PLAY_GAP_SECS: u64 = 60;

pub fn hero_of(address: &str, avatar: &str) -> &'static str {
    HEROES.iter().find(|h| avatar.eq_ignore_ascii_case(h)).copied().unwrap_or_else(|| {
        let h = address.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
        HEROES[h as usize % HEROES.len()]
    })
}

pub const HERO_PRICE: u64 = 500;

pub fn hero_cost(chosen: bool) -> u64 {
    if chosen { HERO_PRICE } else { 0 }
}

pub fn hero_named(raw: &str) -> Option<&'static str> {
    HEROES.iter().find(|h| **h == raw).copied()
}

pub fn hero_refusal(hero: &str, now: &str, chosen: bool, gold: u64) -> Option<String> {
    if hero_named(hero).is_none() {
        Some("Esse personagem não existe".into())
    } else if chosen && hero == now {
        Some("Você já usa esse personagem".into())
    } else if gold < hero_cost(chosen) {
        Some(format!("Trocar de personagem custa {HERO_PRICE} de ouro"))
    } else {
        None
    }
}

pub fn name_key(raw: &str) -> String {
    raw.trim().to_lowercase()
}

pub fn shown_name(raw: &str) -> Result<String, &'static str> {
    clean_name(raw)?;
    let name = raw.trim();
    if !name.chars().all(|c| c < '\u{250}') {
        return Err("Use só letras, números e _ no nome");
    }
    Ok(name.to_string())
}

pub fn rename_wait(changed_at: u64, now: u64) -> u64 {
    if changed_at == 0 { 0 } else { (changed_at + RENAME_SECS).saturating_sub(now) }
}

pub fn days(secs: u64) -> u64 {
    secs.div_ceil(86_400)
}

fn hidden(c: char) -> bool {
    c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
}

pub fn clean_text(raw: &str) -> Option<String> {
    let plain: String = raw.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).filter(|c| !hidden(*c)).collect();
    let text: String = plain.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ").chars().take(CHAT_LETTERS).collect();
    let text = text.trim_end().to_string();
    (!text.is_empty()).then_some(text)
}

pub fn windowed(window: u64, count: u32, now: u64, span: u64, max: u32) -> Option<(u64, u32)> {
    if now >= window + span {
        Some((now, 1))
    } else {
        (count < max).then_some((window, count + 1))
    }
}

pub fn pace(window: u64, count: u32, now_ms: u64) -> Option<(u64, u32)> {
    windowed(window, count, now_ms, CHAT_WINDOW_MS, CHAT_PER_WINDOW)
}

pub fn played(last_seen: u64, now: u64) -> u64 {
    now.saturating_sub(last_seen).min(PLAY_GAP_SECS)
}

pub fn play_time(secs: u64) -> String {
    let (h, m) = (secs / 3600, secs / 60 % 60);
    if h == 0 { format!("{m} min") } else { format!("{h} h {m:02} min") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_sees_the_same_hero() {
        assert_eq!(hero_of("ana", "Lyria"), "Lyria");
        assert_eq!(hero_of("ana", "tori"), "Tori");
        assert_eq!(hero_of("ana", "Tetrahedron"), hero_of("ana", ""));
        assert!(HEROES.contains(&hero_of("beto", "?")));
    }

    #[test]
    fn the_first_hero_is_free_and_the_next_ones_cost_gold() {
        assert_eq!((hero_cost(false), hero_cost(true)), (0, HERO_PRICE));
        assert_eq!(hero_refusal("Tori", "Alex", false, 0), None);
        assert_eq!(hero_refusal("Alex", "Alex", false, 0), None);
        assert!(hero_refusal("Alex", "Alex", true, 9_999).is_some());
        assert!(hero_refusal("Tori", "Alex", true, HERO_PRICE - 1).unwrap().contains("500"));
        assert_eq!(hero_refusal("Tori", "Alex", true, HERO_PRICE), None);
        assert!(hero_refusal("tori", "Alex", false, 0).is_some() && hero_refusal("Rei", "Alex", true, 9_999).is_some());
    }

    #[test]
    fn names_keep_their_case_but_not_their_disguises() {
        assert_eq!(shown_name(" Ana_1 ").unwrap(), "Ana_1");
        assert_eq!(shown_name("João").unwrap(), "João");
        assert_eq!(name_key(" AnA "), "ana");
        for bad in ["", "ab", "ana maria", "bot-1", "Bot1", "\u{430}na", "a234567890123456789012"] {
            assert!(shown_name(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_name_changes_once_a_month() {
        assert_eq!(rename_wait(0, 100), 0);
        assert_eq!(rename_wait(100, 100), RENAME_SECS);
        assert_eq!(rename_wait(100, 100 + RENAME_SECS), 0);
        assert_eq!((days(1), days(RENAME_SECS)), (1, 30));
    }

    #[test]
    fn chat_text_is_tidy_and_short() {
        assert_eq!(clean_text("  oi \n  gente\t "), Some("oi gente".into()));
        assert_eq!(clean_text(" \u{200b}\u{202e} "), None);
        assert_eq!(clean_text(&"é".repeat(500)).unwrap().chars().count(), CHAT_LETTERS);
    }

    #[test]
    fn nobody_floods_the_chat() {
        let mut state = (0, 0);
        for _ in 0..CHAT_PER_WINDOW {
            state = pace(state.0, state.1, 50_000).unwrap();
        }
        assert_eq!(pace(state.0, state.1, 50_001), None);
        assert_eq!(pace(state.0, state.1, 50_000 + CHAT_WINDOW_MS), Some((60_000, 1)));
    }

    #[test]
    fn only_time_in_the_game_counts() {
        assert_eq!(played(100, 110), 10);
        assert_eq!(played(100, 90_000), PLAY_GAP_SECS);
        assert_eq!(play_time(59 * 60), "59 min");
        assert_eq!(play_time(3 * 3600 + 300), "3 h 05 min");
    }
}
