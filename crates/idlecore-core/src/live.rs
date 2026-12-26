pub const MAX_ACTIVE: usize = 200;
pub const ORDER_SECS: u64 = 180;
pub const FEED_KEEP: usize = 40;
pub const SAY_GAP_MS: u64 = 2500;
pub const NICK_MAX: usize = 16;
pub const TEXT_MAX: usize = 60;
pub const ADDRESS_PREFIX: &str = "tt-";
pub const SKINS: [&str; 5] = ["Alex", "Josh", "Lyria", "Manu", "Tori"];
pub const LEASH: f64 = 1600.0;
pub const FAR_FROM_HOST: f64 = LEASH;
pub const RING_MIN: f64 = 8.0;
pub const RING_MAX: f64 = 40.0;
pub const EXPLORE_STEP: f64 = 30.0;

pub const ORDER_FREE: u8 = 0;
pub const ORDER_FIGHT: u8 = 1;
pub const ORDER_GATHER: u8 = 2;
pub const ORDER_EXPLORE: u8 = 3;
pub const ORDER_FOLLOW: u8 = 4;
pub const ORDER_HOME: u8 = 5;
pub const ORDER_REST: u8 = 6;
pub const ORDER_CRAFT: u8 = 7;
pub const ORDER_DANCE: u8 = 8;
pub const ORDER_CAMERA: u8 = 9;
pub const ORDER_WHERE: u8 = 10;
pub const ORDER_DUEL: u8 = 11;
pub const ORDER_GROUP: u8 = 12;
pub const ORDER_GIVE: u8 = 13;
pub const CAMERA_SHOT_SECS: f64 = 5.0;
pub const CAMERA_KEEP_SECS: u64 = 600;
pub const CAMERA_AGAIN_SECS: u64 = 60;
pub const CAMERA_QUEUE_MAX: usize = 40;

const BLOCKED: [&str; 14] = ["porra", "caralho", "buceta", "puta", "viado", "cuzao", "arrombad", "fdp", "nazi", "hitler", "nigg", "fuck", "shit", "pinto"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub kind: u8,
    pub arg: String,
}

impl Order {
    fn of(kind: u8) -> Self {
        Order { kind, arg: String::new() }
    }
}

fn fold(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' => 'a',
            'é' | 'ê' | 'è' | 'É' | 'Ê' => 'e',
            'í' | 'ì' | 'Í' => 'i',
            'ó' | 'ô' | 'õ' | 'ò' | 'Ó' | 'Ô' | 'Õ' => 'o',
            'ú' | 'ù' | 'ü' | 'Ú' => 'u',
            'ç' | 'Ç' => 'c',
            c => c.to_ascii_lowercase(),
        })
        .collect()
}

pub fn direction(word: &str) -> Option<&'static str> {
    match word {
        "norte" | "cima" | "n" => Some("norte"),
        "sul" | "baixo" | "s" => Some("sul"),
        "leste" | "direita" | "l" => Some("leste"),
        "oeste" | "esquerda" | "o" => Some("oeste"),
        _ => None,
    }
}

pub fn heading(dir: &str) -> Option<(f64, f64)> {
    match dir {
        "norte" => Some((0.0, 1.0)),
        "sul" => Some((0.0, -1.0)),
        "leste" => Some((1.0, 0.0)),
        "oeste" => Some((-1.0, 0.0)),
        _ => None,
    }
}

pub fn parse(text: &str) -> Option<Order> {
    let folded = fold(text.trim());
    let mut words = folded.split_whitespace();
    let first = words.next()?.trim_start_matches(['!', '/']);
    let rest: Vec<&str> = words.collect();
    let said: Vec<&str> = text.split_whitespace().skip(1).collect();
    let order = match first {
        "lutar" | "luta" | "cacar" | "caca" | "atacar" | "matar" => Order::of(ORDER_FIGHT),
        "coletar" | "coleta" | "minerar" | "cortar" | "juntar" | "farmar" => Order::of(ORDER_GATHER),
        "explorar" | "explora" | "viajar" | "andar" => {
            let dir = rest.first().and_then(|w| direction(w)).unwrap_or("");
            Order { kind: ORDER_EXPLORE, arg: dir.to_string() }
        }
        "norte" | "sul" | "leste" | "oeste" => Order { kind: ORDER_EXPLORE, arg: direction(first)?.to_string() },
        "seguir" | "segue" | "siga" => Order { kind: ORDER_FOLLOW, arg: target(&said)? },
        "duelo" | "duelar" | "duela" | "desafiar" | "desafio" => Order { kind: ORDER_DUEL, arg: target(&said)? },
        "presente" | "presentear" | "dar" | "doar" => Order { kind: ORDER_GIVE, arg: target(&said)? },
        "grupo" | "juntos" | "equipe" | "time" => Order::of(ORDER_GROUP),
        "eu" | "onde" | "cade" => Order::of(ORDER_WHERE),
        "voltar" | "volta" | "casa" | "vila" => Order::of(ORDER_HOME),
        "descansar" | "descansa" | "parar" | "para" | "curar" => Order::of(ORDER_REST),
        "fabricar" | "criar" | "craft" | "construir" => Order::of(ORDER_CRAFT),
        "dancar" | "danca" | "festa" => Order::of(ORDER_DANCE),
        "livre" | "auto" | "sozinho" => Order::of(ORDER_FREE),
        "camera" | "cam" | "foco" | "aparecer" => Order::of(ORDER_CAMERA),
        _ => return None,
    };
    Some(order)
}

fn target(said: &[&str]) -> Option<String> {
    let who = said.first()?.trim_start_matches('@');
    let who: String = who.chars().filter(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '-')).take(40).collect();
    (!who.is_empty()).then_some(who)
}

pub fn stored(kind: u8) -> bool {
    kind != ORDER_CAMERA && kind != ORDER_WHERE
}

pub fn news(kind: u8, arg: &str) -> String {
    match kind {
        ORDER_DUEL => format!("desafiou {arg} para um duelo!"),
        ORDER_GROUP => "chamou todo mundo para formar um grupo!".to_string(),
        ORDER_GIVE => format!("vai dar um presente para {arg}!"),
        _ => label(kind, arg),
    }
}

pub fn shout(kind: u8, arg: &str) -> Option<String> {
    match kind {
        ORDER_WHERE => Some("Estou aqui!".to_string()),
        ORDER_DUEL => Some(format!("{arg}, eu te desafio!")),
        ORDER_GROUP => Some("Vamos juntos, pessoal!".to_string()),
        ORDER_GIVE => Some(format!("{arg}, tenho um presente!")),
        _ => None,
    }
}

pub fn whereabouts(host: (f64, f64), at: (f64, f64), doing: &str) -> String {
    let (dx, dy) = (at.0 - host.0, at.1 - host.1);
    let far = dx.hypot(dy);
    let place = if far <= RING_MAX * 2.0 {
        "pertinho".to_string()
    } else {
        let side = if dx.abs() >= dy.abs() { if dx > 0.0 { "leste" } else { "oeste" } } else if dy > 0.0 { "norte" } else { "sul" };
        format!("a {} passos ao {side}", far.round() as u64)
    };
    format!("está {place}, {doing}")
}

pub const HELLO_JOIN: [&str; 4] = ["Oi, pessoal!", "Cheguei!", "Olá, aventureiros!", "Bora jogar!"];
pub const HELLO_BACK: [&str; 4] = ["Voltei!", "De volta à aventura!", "Saudades, gente!", "Cheguei de novo!"];

pub fn greeting(back: bool, seed: &str) -> &'static str {
    let list = if back { &HELLO_BACK } else { &HELLO_JOIN };
    list[(stamp(seed) % list.len() as u64) as usize]
}

pub fn label(kind: u8, arg: &str) -> String {
    match kind {
        ORDER_FIGHT => "caçando monstros".to_string(),
        ORDER_GATHER => "coletando".to_string(),
        ORDER_EXPLORE if arg.is_empty() => "explorando".to_string(),
        ORDER_EXPLORE => format!("explorando ao {arg}"),
        ORDER_FOLLOW => format!("seguindo {arg}"),
        ORDER_HOME => "voltando para a vila".to_string(),
        ORDER_REST => "descansando".to_string(),
        ORDER_CRAFT => "fabricando".to_string(),
        ORDER_DANCE => "dançando".to_string(),
        ORDER_CAMERA => "pediu a câmera".to_string(),
        ORDER_WHERE => "mostrando onde está".to_string(),
        ORDER_DUEL => format!("duelando com {arg}"),
        ORDER_GROUP => "juntando um grupo".to_string(),
        ORDER_GIVE => format!("levando um presente para {arg}"),
        _ => "vivendo a vida".to_string(),
    }
}

pub const HELP: &str = "Comente para entrar · !lutar · !coletar · !explorar norte · !seguir @nome · !duelo @nome · !grupo · !presente @nome · !eu · !câmera";
pub const HELP_MAX: usize = 150;

pub fn tag(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.'))
        .take(40)
        .collect::<String>()
        .to_lowercase()
}

pub const PLATFORM_TIKTOK: u8 = 0;
pub const PLATFORM_TWITCH: u8 = 1;
pub const PLATFORM_YOUTUBE: u8 = 2;
pub const PLATFORM_KICK: u8 = 3;
pub const PLATFORM_MARKS: [(u8, &str); 3] = [(PLATFORM_TWITCH, "tw-"), (PLATFORM_YOUTUBE, "yt-"), (PLATFORM_KICK, "kk-")];

pub fn address_of(viewer_id: &str) -> Option<String> {
    let lower = viewer_id.trim().to_lowercase();
    let (mark, rest) = PLATFORM_MARKS.iter().find_map(|(_, m)| lower.strip_prefix(m).map(|r| (*m, r))).unwrap_or(("", lower.as_str()));
    let tag = tag(rest);
    (!tag.is_empty()).then(|| format!("{ADDRESS_PREFIX}{mark}{tag}"))
}

pub fn platform_of(address: &str) -> u8 {
    let rest = address.strip_prefix(ADDRESS_PREFIX).unwrap_or("");
    PLATFORM_MARKS.iter().find(|(_, m)| rest.starts_with(m)).map_or(PLATFORM_TIKTOK, |(p, _)| *p)
}

pub fn platform_name(platform: u8) -> &'static str {
    match platform {
        PLATFORM_TWITCH => "Twitch",
        PLATFORM_YOUTUBE => "YouTube",
        PLATFORM_KICK => "Kick",
        _ => "TikTok",
    }
}

pub fn is_live(address: &str) -> bool {
    address.starts_with(ADDRESS_PREFIX)
}

fn unleet(c: char) -> Option<char> {
    match c {
        '0' => Some('o'),
        '3' => Some('e'),
        '4' => Some('a'),
        '5' | '$' => Some('s'),
        '7' => Some('t'),
        c if c.is_alphanumeric() || c == '@' => Some(c),
        _ => None,
    }
}

fn blocked(text: &str) -> bool {
    let squashed: String = fold(text).split_whitespace().filter(|w| w.chars().any(char::is_alphabetic)).flat_map(|w| w.chars().filter_map(unleet)).collect();
    [("i", "a"), ("i", "o"), ("l", "a"), ("l", "o")]
        .iter()
        .map(|(one, at)| squashed.replace('1', one).replace('@', at))
        .any(|s| BLOCKED.iter().any(|w| s.contains(w)))
}

pub(crate) fn stamp(seed: &str) -> u64 {
    seed.bytes().fold(1469598103934665603u64, |h, b| (h ^ u64::from(b)).wrapping_mul(1099511628211))
}

pub fn clean_nick(raw: &str, tiktok_id: &str) -> String {
    let kept: String = raw
        .chars()
        .filter(|c| c.is_alphanumeric() || pictograph(*c) || matches!(c, ' ' | '_' | '.' | '-'))
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let kept: String = kept.chars().take(NICK_MAX).collect();
    if kept.chars().filter(|c| !c.is_whitespace()).count() < 2 || blocked(raw) || blocked(&kept) {
        return format!("Viajante {}", stamp(tiktok_id) % 9000 + 1000);
    }
    kept
}

pub fn pictograph(c: char) -> bool {
    matches!(u32::from(c), 0x2190..=0x21FF | 0x2300..=0x23FF | 0x2460..=0x24FF | 0x25A0..=0x27BF | 0x2900..=0x2BFF | 0x3297 | 0x3299 | 0x1F000..=0x1FAFF)
}

pub fn clean_text(raw: &str) -> Option<String> {
    let kept: String = raw.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
    let kept: String = kept.chars().take(TEXT_MAX).collect();
    (!kept.is_empty() && !blocked(&kept)).then_some(kept)
}

pub fn skin_of(tiktok_id: &str) -> &'static str {
    SKINS[(stamp(tiktok_id) % SKINS.len() as u64) as usize]
}

pub fn ring_spot(host: (f64, f64), tiktok_id: &str) -> (f64, f64) {
    let h = stamp(tiktok_id);
    let angle = (h % 6283) as f64 / 1000.0;
    let reach = RING_MIN + ((h >> 16) % 1000) as f64 / 1000.0 * (RING_MAX - RING_MIN);
    (host.0 + angle.cos() * reach, host.1 + angle.sin() * reach)
}

pub fn leash(host: (f64, f64), spot: (f64, f64)) -> (f64, f64) {
    crate::live_mind::keep_in(host, spot, LEASH)
}

pub fn order_live(until: u64, now: u64) -> bool {
    until > now
}

pub fn to_park<'a>(active: impl Iterator<Item = (&'a str, u64)>, cap: usize) -> Vec<String> {
    let mut list: Vec<(&str, u64)> = active.collect();
    if list.len() < cap {
        return Vec::new();
    }
    list.sort_by_key(|(a, seen)| (*seen, *a));
    let extra = list.len() + 1 - cap;
    list.into_iter().take(extra).map(|(a, _)| a.to_string()).collect()
}

pub const IDLE_SECS: u64 = 300;
pub const EVENT_KEEP: usize = 30;
pub const EVENT_JOIN: u8 = 0;
pub const EVENT_BACK: u8 = 1;
pub const CHEER_LIKE: u8 = 2;
pub const CHEER_GIFT: u8 = 3;
pub const CHEER_FOLLOW: u8 = 4;
pub const CHEER_SHARE: u8 = 5;
pub const EVENT_LEVEL: u8 = 6;
pub const EVENT_GOAL: u8 = 7;
pub const EVENT_DUEL: u8 = 8;
pub const EVENT_DUEL_WON: u8 = 9;
pub const EVENT_RALLY: u8 = 10;
pub const EVENT_RALLY_WON: u8 = 11;
pub const EVENT_COMMUNITY: u8 = 12;
pub const EVENT_RESCUE: u8 = 13;
pub const SPEECH_KEEP: usize = 40;
pub const SPEECH_SHOWN_MS: u64 = 4500;
pub const BUBBLE_CHARS: usize = 48;

pub fn named_items(text: &str, name: impl Fn(&str) -> String) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else { break };
        out.push_str(&rest[..open]);
        out.push_str(&name(&rest[open + 1..open + close]));
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out
}

pub fn bubble_text(text: &str) -> String {
    let clean = named_items(text, str::to_string);
    let clean = clean.trim();
    if clean.chars().count() <= BUBBLE_CHARS {
        return clean.to_string();
    }
    let cut: String = clean.chars().take(BUBBLE_CHARS - 1).collect();
    format!("{}…", cut.trim_end())
}
pub const AURA_REGEN_PCT: u32 = 3;
pub const AURA_REGEN_MS: u64 = 1000;

pub fn online_now(online_secs: u64, since: u64, now: u64) -> u64 {
    online_secs + if since == 0 { 0 } else { now.saturating_sub(since) }
}

pub fn leave_session(online_secs: u64, since: u64, now: u64) -> u64 {
    online_now(online_secs, since, now)
}

pub fn clock_text(secs: u64) -> String {
    let (h, m) = (secs / 3600, secs / 60 % 60);
    if h > 0 { format!("{h}h{m:02}") } else { format!("{}min", m.max(1)) }
}

pub const BADGES: [(u32, u64, &str); 5] = [(0, 0, ""), (5, 1, "✦"), (10, 10, "★"), (20, 50, "♛"), (35, 200, "👑")];

pub fn badge(level: u32, gifts: u64) -> u8 {
    BADGES.iter().rposition(|(l, g, _)| level >= *l || (*g > 0 && gifts >= *g)).unwrap_or(0) as u8
}

pub fn badged_name(name: &str, level: u32, gifts: u64) -> String {
    let icon = BADGES[badge(level, gifts) as usize].2;
    let base = format!("{name} · Nv {}", level.max(1));
    if icon.is_empty() { base } else { format!("{icon} {base} {icon}") }
}

pub const RANK_SHOWN: usize = 3;
pub const RANK_LEVEL: u8 = 0;
pub const RANK_TIME: u8 = 1;
pub const RANK_GIFTS: u8 = 2;

pub fn rank_title(kind: u8) -> &'static str {
    match kind {
        RANK_TIME => "Mais tempo no jogo",
        RANK_GIFTS => "Mais presentes",
        _ => "Maiores níveis",
    }
}

pub fn rank_value(kind: u8, value: u64) -> String {
    match kind {
        RANK_TIME => clock_text(value),
        RANK_GIFTS => value.to_string(),
        _ => format!("Nv {value}"),
    }
}

pub fn top(mut entries: Vec<(String, u64)>, n: usize) -> Vec<(String, u64)> {
    entries.retain(|e| e.1 > 0);
    entries.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    entries.truncate(n);
    entries
}

pub fn rank_line(kind: u8, entries: &[(String, u64)]) -> Option<String> {
    if entries.is_empty() {
        return None;
    }
    let names: Vec<String> = entries.iter().enumerate().map(|(i, (n, v))| format!("{}º {n} {}", i + 1, rank_value(kind, *v))).collect();
    Some(format!("{}: {}", rank_title(kind), names.join("  ·  ")))
}

pub fn aura_heals_now(now_ms: u64, tick_ms: u64) -> bool {
    now_ms % AURA_REGEN_MS < tick_ms
}
pub const LIKE_QUIET_SECS: u64 = 30;

pub fn loud(kind: u8, last_same: Option<u64>, now: u64) -> bool {
    kind != CHEER_LIKE || last_same.is_none_or(|at| now >= at + LIKE_QUIET_SECS)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gift {
    pub heal_pct: u32,
    pub aura_secs: u64,
    pub potions: u64,
    pub xp: u64,
    pub empower_ms: u64,
}

pub fn gift_of(kind: u8, amount: u32) -> Option<Gift> {
    let n = u64::from(amount.clamp(1, 1000));
    match kind {
        CHEER_LIKE => Some(Gift { heal_pct: 15, aura_secs: 45, potions: 0, xp: n.min(30), empower_ms: 0 }),
        CHEER_GIFT => Some(Gift { heal_pct: 100, aura_secs: (120 + n * 20).min(900), potions: (1 + n / 5).min(5), xp: (50 * n).min(2000), empower_ms: 20_000 }),
        CHEER_FOLLOW => Some(Gift { heal_pct: 50, aura_secs: 120, potions: 1, xp: 40, empower_ms: 10_000 }),
        CHEER_SHARE => Some(Gift { heal_pct: 50, aura_secs: 90, potions: 1, xp: 30, empower_ms: 0 }),
        _ => None,
    }
}

pub fn wants_camera(pending: &[(String, u64)], address: &str, now: u64) -> bool {
    !pending.iter().any(|(a, at)| a == address && now < at + CAMERA_AGAIN_SECS)
}

pub fn shared_drop(owner: &str, taker: &str) -> bool {
    is_live(owner) && is_live(taker)
}

pub fn idle(last_seen: u64, now: u64) -> bool {
    now >= last_seen + IDLE_SECS
}

pub fn cheer_text(kind: u8) -> &'static str {
    match kind {
        CHEER_LIKE => "mandou curtidas e ganhou uma aura de cura",
        CHEER_GIFT => "enviou um presente e ganhou a aura dourada",
        CHEER_FOLLOW => "seguiu o canal e ganhou uma aura",
        CHEER_SHARE => "compartilhou a live e ganhou uma aura",
        EVENT_BACK => "voltou para o jogo",
        _ => "entrou no jogo",
    }
}

pub const TIPS: &[&str] = &[
    "Comente qualquer coisa para ganhar um personagem",
    "!lutar caça monstros e !coletar junta materiais",
    "!explorar norte leva seu personagem a novos lugares",
    "!seguir @nome faz você andar junto com um amigo",
    "!câmera mostra seu personagem por 5 segundos",
    "!eu mostra onde seu personagem está e o que faz",
    "!duelo @nome desafia outro personagem para um duelo",
    "!grupo junta os personagens por perto para caçar juntos",
    "!presente @nome leva um presente para um amigo",
    "!voltar, !descansar, !fabricar e !dançar também funcionam",
    "Escreva qualquer frase e seu personagem fala no balão",
    "Curtidas curam seu personagem e dão uma aura",
    "Presentes dão a aura dourada, poções e muita experiência",
    "Sem comandos, seu personagem joga sozinho do jeito dele",
    "Fique 5 minutos sem interagir e seu personagem descansa",
];

pub const CAMERA: &str = "aovivo_camera";
pub const CAMERA_WIDE: &str = "aovivo_horizontal";

pub fn is_camera(name: &str) -> bool {
    name == CAMERA || name == CAMERA_WIDE
}

pub fn next_host<'a>(open: impl Iterator<Item = &'a str>, current: &str) -> Option<String> {
    let open: Vec<&str> = open.collect();
    if open.contains(&current) { Some(current.to_string()) } else { open.first().map(|h| h.to_string()) }
}
pub const CAMERA_GRACE_SECS: u64 = 60 * 60 * 24 * 365;
pub const OUTSIDE_STEP: f64 = 20.0;
pub const OUTSIDE_MARGIN: f64 = 100.0;

pub fn outside(at: (f64, f64), safe: impl Fn(f64, f64) -> bool) -> (f64, f64) {
    if !safe(at.0, at.1) {
        return at;
    }
    let mut x = at.0;
    for _ in 0..200 {
        x += OUTSIDE_STEP;
        if !safe(x, at.1) {
            return (x + OUTSIDE_MARGIN, at.1);
        }
    }
    at
}

pub fn bridge_allowed(listed: bool, steam_login: bool) -> bool {
    listed || !steam_login
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cheers_bring_bigger_gifts_for_bigger_gestures() {
        let like = gift_of(CHEER_LIKE, 5).unwrap();
        let gift = gift_of(CHEER_GIFT, 5).unwrap();
        assert!(gift.aura_secs > like.aura_secs && gift.xp > like.xp && gift.heal_pct == 100);
        assert!(gift_of(CHEER_GIFT, 1_000_000).unwrap().aura_secs <= 900);
        assert!(gift_of(CHEER_GIFT, 1_000_000).unwrap().potions <= 5);
        assert_eq!(gift_of(EVENT_JOIN, 1), None);
        assert!(cheer_text(CHEER_GIFT).contains("presente"));
    }

    #[test]
    fn likes_speak_up_once_in_a_while_but_gifts_always() {
        assert!(loud(CHEER_LIKE, None, 100));
        assert!(!loud(CHEER_LIKE, Some(90), 100));
        assert!(loud(CHEER_LIKE, Some(60), 100));
        assert!(loud(CHEER_GIFT, Some(99), 100));
    }

    #[test]
    fn camera_requests_queue_once_per_person() {
        assert_eq!(parse("!câmera").unwrap().kind, ORDER_CAMERA);
        assert_eq!(parse("camera").unwrap().kind, ORDER_CAMERA);
        assert!(HELP.contains("!câmera"));
        let pending = vec![("tt-ana".to_string(), 100)];
        assert!(!wants_camera(&pending, "tt-ana", 150));
        assert!(wants_camera(&pending, "tt-bia", 150));
        assert!(wants_camera(&pending, "tt-ana", 100 + CAMERA_AGAIN_SECS));
    }

    #[test]
    fn names_keep_their_emojis_and_fancy_letters() {
        assert_eq!(clean_nick("🔥Lia🔥", "lia"), "🔥Lia🔥");
        assert_eq!(clean_nick("🅕🅐🅡🅘🅐", "f"), "🅕🅐🅡🅘🅐");
        assert_eq!(clean_nick("Zoë ✨", "z"), "Zoë ✨");
        assert_eq!(clean_nick("a\u{202e}b\u{200b}", "x"), "ab");
        assert!(clean_nick("🔥", "solo").starts_with("Viajante"));
    }

    #[test]
    fn live_characters_share_their_drops() {
        assert!(shared_drop("tt-ana", "tt-bia"));
        assert!(!shared_drop("tt-ana", "arthur"));
        assert!(!shared_drop("arthur", "tt-bia"));
    }

    #[test]
    fn quiet_viewers_rest_after_five_minutes() {
        assert!(!idle(1000, 1000 + IDLE_SECS - 1));
        assert!(idle(1000, 1000 + IDLE_SECS));
        assert!(TIPS.len() >= 5);
    }

    #[test]
    fn the_camera_stands_just_outside_a_village() {
        let village = |x: f64, _y: f64| x.abs() < 150.0;
        assert_eq!(outside((500.0, 3.0), village), (500.0, 3.0));
        let out = outside((0.0, 3.0), village);
        assert!(!village(out.0, out.1) && out.0 >= 150.0 + OUTSIDE_MARGIN && out.1 == 3.0);
        assert_eq!(outside((0.0, 0.0), |_, _| true), (0.0, 0.0));
    }

    #[test]
    fn only_listed_bridges_drive_a_steam_server() {
        assert!(bridge_allowed(true, true));
        assert!(!bridge_allowed(false, true));
        assert!(bridge_allowed(false, false));
    }

    #[test]
    fn chat_words_become_orders_with_or_without_the_mark() {
        assert_eq!(parse("!lutar").unwrap().kind, ORDER_FIGHT);
        assert_eq!(parse("Caçar agora").unwrap().kind, ORDER_FIGHT);
        assert_eq!(parse("  /COLETAR ").unwrap().kind, ORDER_GATHER);
        assert_eq!(parse("!dançar").unwrap().kind, ORDER_DANCE);
        assert_eq!(parse("!explorar norte").unwrap(), Order { kind: ORDER_EXPLORE, arg: "norte".into() });
        assert_eq!(parse("oeste").unwrap(), Order { kind: ORDER_EXPLORE, arg: "oeste".into() });
        assert_eq!(parse("!explorar").unwrap().arg, "");
        assert_eq!(parse("!seguir @Maria_99!").unwrap(), Order { kind: ORDER_FOLLOW, arg: "Maria_99".into() });
        assert!(parse("!seguir").is_none());
        assert!(parse("oi gente").is_none());
        assert!(parse("").is_none());
    }

    #[test]
    fn social_commands_name_their_target() {
        assert_eq!(parse("!eu").unwrap().kind, ORDER_WHERE);
        assert_eq!(parse("Onde").unwrap().kind, ORDER_WHERE);
        assert_eq!(parse("!cadê").unwrap().kind, ORDER_WHERE);
        assert_eq!(parse("!duelo @Bia_7").unwrap(), Order { kind: ORDER_DUEL, arg: "Bia_7".into() });
        assert_eq!(parse("/DUELAR caio").unwrap(), Order { kind: ORDER_DUEL, arg: "caio".into() });
        assert!(parse("!duelo").is_none());
        assert_eq!(parse("!grupo").unwrap().kind, ORDER_GROUP);
        assert_eq!(parse("!presente @Ana!").unwrap(), Order { kind: ORDER_GIVE, arg: "Ana".into() });
        assert_eq!(parse("!dar lu.ma").unwrap(), Order { kind: ORDER_GIVE, arg: "lu.ma".into() });
        assert!(parse("!presente").is_none());
        assert!(!stored(ORDER_WHERE) && !stored(ORDER_CAMERA) && stored(ORDER_DUEL) && stored(ORDER_GROUP) && stored(ORDER_GIVE));
    }

    #[test]
    fn the_help_line_lists_the_new_commands_and_fits() {
        for cmd in ["!eu", "!duelo @nome", "!grupo", "!presente @nome", "!câmera"] {
            assert!(HELP.contains(cmd), "{cmd}");
        }
        assert!(HELP.chars().count() <= HELP_MAX);
        assert!(TIPS.iter().any(|t| t.contains("!duelo")) && TIPS.iter().any(|t| t.contains("balão")));
    }

    #[test]
    fn feed_news_for_social_orders() {
        assert_eq!(news(ORDER_DUEL, "Bia"), "desafiou Bia para um duelo!");
        assert_eq!(news(ORDER_GIVE, "Ana"), "vai dar um presente para Ana!");
        assert!(news(ORDER_GROUP, "").contains("grupo"));
        assert_eq!(news(ORDER_FIGHT, ""), label(ORDER_FIGHT, ""));
        assert_eq!(shout(ORDER_WHERE, "").as_deref(), Some("Estou aqui!"));
        assert!(shout(ORDER_DUEL, "Bia").unwrap().starts_with("Bia"));
        assert_eq!(shout(ORDER_FIGHT, ""), None);
    }

    #[test]
    fn whereabouts_tell_side_and_distance() {
        assert_eq!(whereabouts((0.0, 0.0), (10.0, 5.0), "caçando"), "está pertinho, caçando");
        assert_eq!(whereabouts((0.0, 0.0), (300.0, 20.0), "pescando"), "está a 301 passos ao leste, pescando");
        assert!(whereabouts((0.0, 0.0), (0.0, -500.0), "x").contains("ao sul"));
        assert!(whereabouts((0.0, 0.0), (-20.0, 400.0), "x").contains("ao norte"));
    }

    #[test]
    fn greetings_are_stable_per_person() {
        assert_eq!(greeting(false, "ana"), greeting(false, "ana"));
        assert!(HELLO_JOIN.contains(&greeting(false, "bia")));
        assert!(HELLO_BACK.contains(&greeting(true, "bia")));
    }

    #[test]
    fn every_order_has_a_caption() {
        for kind in 0..=ORDER_GIVE {
            assert!(!label(kind, "norte").is_empty());
        }
        assert_eq!(label(ORDER_EXPLORE, "sul"), "explorando ao sul");
        assert_eq!(label(ORDER_FOLLOW, "ana"), "seguindo ana");
    }

    #[test]
    fn viewers_get_a_stable_address_apart_from_real_players() {
        assert_eq!(address_of("Maria.Silva_9").as_deref(), Some("tt-maria.silva_9"));
        assert_eq!(address_of("ﾟ✿ﾟ"), None);
        assert!(is_live("tt-ana") && !is_live("ana"));
    }

    #[test]
    fn names_on_stream_are_short_and_clean() {
        assert_eq!(clean_nick("  Ana   Lu  ", "x"), "Ana Lu");
        assert_eq!(clean_nick("✨Bia✨", "x"), "✨Bia✨");
        assert_eq!(clean_nick("UmNomeMuitoMuitoComprido", "x").chars().count(), NICK_MAX);
        for rude in ["porra", "PoRRa", "Pórra"] {
            assert!(clean_nick(rude, "x").starts_with("Viajante"), "{rude}");
        }
        assert_eq!(clean_nick("✨", "abc"), clean_nick("", "abc"));
    }

    #[test]
    fn look_alike_spellings_of_bad_words_are_blocked() {
        assert_eq!(clean_text("5 hits seguidos").as_deref(), Some("5 hits seguidos"));
        assert_eq!(clean_text("tenho 70 pontos").as_deref(), Some("tenho 70 pontos"));
        for rude in ["P0rra", "p@rr4", "PORR4", "pu7a", "$hit", "5hit", "f0da-se fdp", "h1tler", "cara1ho", "n4z1"] {
            assert!(clean_nick(rude, "x").starts_with("Viajante"), "{rude}");
        }
        assert_eq!(clean_text("vai t0m4r, p0rra"), None);
        for fine in ["Ana2024", "Lia_07", "Bia 3000", "Rafa1", "Leo 45", "Zé1990"] {
            assert_eq!(clean_nick(fine, "x"), fine, "{fine}");
        }
        assert_eq!(clean_nick("p@ul0", "x"), "pul0");
        assert_eq!(clean_text("oi\n\tgente"), Some("oi gente".into()));
        assert_eq!(clean_text("vai se fuder fdp"), None);
        assert_eq!(clean_text("   "), None);
    }

    #[test]
    fn viewers_spread_around_the_host() {
        for id in ["a", "b", "carla", "d1"] {
            let (x, y) = ring_spot((100.0, 50.0), id);
            let d = (x - 100.0).hypot(y - 50.0);
            assert!((RING_MIN - 1e-9..=RING_MAX + 1e-9).contains(&d), "{d}");
        }
        assert_ne!(ring_spot((0.0, 0.0), "a"), ring_spot((0.0, 0.0), "b"));
    }

    #[test]
    fn the_quietest_viewers_make_room_when_full() {
        let list = [("a", 5), ("b", 1), ("c", 9)];
        assert!(to_park(list.iter().map(|(a, s)| (*a, *s)), 4).is_empty());
        assert_eq!(to_park(list.iter().map(|(a, s)| (*a, *s)), 3), ["b"]);
        assert_eq!(to_park(list.iter().map(|(a, s)| (*a, *s)), 2), ["b", "a"]);
    }

    #[test]
    fn viewers_stay_inside_what_the_camera_can_show() {
        assert_eq!(leash((0.0, 0.0), (10.0, 0.0)), (10.0, 0.0));
        let (x, y) = leash((5.0, 5.0), (5.0, 5.0 + 3.0 * LEASH));
        assert!((x - 5.0).abs() < 1e-9 && (y - 5.0 - LEASH).abs() < 1e-9);
    }

    #[test]
    fn orders_wear_off() {
        assert!(order_live(10, 9) && !order_live(10, 10));
        assert_eq!(heading("norte"), Some((0.0, 1.0)));
        assert_eq!(heading(""), None);
    }

    #[test]
    fn item_marks_become_names() {
        assert_eq!(named_items("deu 4 {Fiber} para {Wood}", |i| if i == "Fiber" { "Fibra".into() } else { i.to_string() }), "deu 4 Fibra para Wood");
        assert_eq!(named_items("sem marca", str::to_string), "sem marca");
        assert_eq!(named_items("quebrado {Fiber", str::to_string), "quebrado {Fiber");
    }

    #[test]
    fn bubbles_drop_item_marks_and_stay_short() {
        assert_eq!(bubble_text("deu 4 {Madeira} para Ana"), "deu 4 Madeira para Ana");
        let long = "a".repeat(80);
        assert_eq!(bubble_text(&long).chars().count(), BUBBLE_CHARS);
        assert!(bubble_text(&long).ends_with('…'));
    }

    #[test]
    fn online_time_adds_the_running_session() {
        assert_eq!(online_now(100, 0, 999), 100);
        assert_eq!(online_now(100, 50, 80), 130);
        assert_eq!(leave_session(0, 10, 5), 0);
        assert_eq!(clock_text(30), "1min");
        assert_eq!(clock_text(25 * 60), "25min");
        assert_eq!(clock_text(2 * 3600 + 5 * 60), "2h05");
    }

    #[test]
    fn badges_grow_with_level_or_gifts() {
        assert_eq!(badge(1, 0), 0);
        assert_eq!(badge(5, 0), 1);
        assert_eq!(badge(1, 1), 1);
        assert_eq!(badge(12, 0), 2);
        assert_eq!(badge(2, 60), 3);
        assert_eq!(badge(40, 0), 4);
        assert_eq!(badge(1, 500), 4);
        assert_eq!(badged_name("Ana", 0, 0), "Ana · Nv 1");
        assert_eq!(badged_name("Ana", 22, 0), "♛ Ana · Nv 22 ♛");
    }

    #[test]
    fn rankings_show_the_top_three_and_skip_zero() {
        let t = top(vec![("ana".into(), 3), ("bia".into(), 9), ("caio".into(), 0), ("duda".into(), 9), ("enzo".into(), 1)], RANK_SHOWN);
        assert_eq!(t, vec![("bia".to_string(), 9), ("duda".to_string(), 9), ("ana".to_string(), 3)]);
        assert_eq!(rank_line(RANK_LEVEL, &t).unwrap(), "Maiores níveis: 1º bia Nv 9  ·  2º duda Nv 9  ·  3º ana Nv 3");
        assert!(rank_line(RANK_TIME, &[("a".into(), 3700)]).unwrap().ends_with("1º a 1h01"));
        assert_eq!(rank_line(RANK_GIFTS, &[]), None);
    }

    #[test]
    fn the_aura_heals_once_a_second_not_every_tick() {
        let beats = (0..4000).step_by(250).filter(|t| aura_heals_now(*t, 250)).count();
        assert_eq!(beats, 4);
    }

    #[test]
    fn each_platform_gets_its_own_addresses() {
        assert_eq!(address_of("ana").as_deref(), Some("tt-ana"));
        assert_eq!(address_of("tw-Ana_99").as_deref(), Some("tt-tw-ana_99"));
        assert_eq!(address_of("yt-UCx9-Ab").as_deref(), Some("tt-yt-ucx9ab"));
        assert_eq!(address_of("tw-"), None);
        assert_eq!(platform_of("tt-ana"), PLATFORM_TIKTOK);
        assert_eq!(platform_of("tt-tw-ana"), PLATFORM_TWITCH);
        assert_eq!(platform_of("tt-yt-ucx"), PLATFORM_YOUTUBE);
        assert_eq!(address_of("kk-Lia_7").as_deref(), Some("tt-kk-lia_7"));
        assert_eq!(platform_of("tt-kk-lia_7"), PLATFORM_KICK);
        assert_eq!(platform_name(PLATFORM_KICK), "Kick");
        assert!(is_live("tt-tw-ana") && is_live("tt-yt-ucx"));
        assert_ne!(address_of("tw.ana"), address_of("tw-ana"), "a TikTok name can never look like a Twitch one");
    }

    #[test]
    fn both_cameras_are_cameras_and_the_show_keeps_a_host() {
        assert!(is_camera(CAMERA) && is_camera(CAMERA_WIDE) && !is_camera("ana"));
        assert_eq!(next_host(["a", "b"].into_iter(), "b").as_deref(), Some("b"));
        assert_eq!(next_host(["b"].into_iter(), "a").as_deref(), Some("b"));
        assert_eq!(next_host(std::iter::empty(), "a"), None);
        assert_eq!(platform_name(PLATFORM_YOUTUBE), "YouTube");
    }
}
