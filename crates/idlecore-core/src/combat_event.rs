#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CombatEventKind {
    Shot,
    Melee,
    Bomb,
    Splash,
    PlayerHit,
    PlayerHurt,
    MobFell,
    MobWind,
    PlayerDodge,
    Pickup,
    Shove,
    LastStand,
}

impl CombatEventKind {
    pub const ALL: [CombatEventKind; 12] = [
        CombatEventKind::Shot,
        CombatEventKind::Melee,
        CombatEventKind::Bomb,
        CombatEventKind::Splash,
        CombatEventKind::PlayerHit,
        CombatEventKind::PlayerHurt,
        CombatEventKind::MobFell,
        CombatEventKind::MobWind,
        CombatEventKind::PlayerDodge,
        CombatEventKind::Pickup,
        CombatEventKind::Shove,
        CombatEventKind::LastStand,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            CombatEventKind::Shot => "shot",
            CombatEventKind::Melee => "melee",
            CombatEventKind::Bomb => "bomb",
            CombatEventKind::Splash => "splash",
            CombatEventKind::PlayerHit => "player_hit",
            CombatEventKind::PlayerHurt => "player_hurt",
            CombatEventKind::MobFell => "mob_fell",
            CombatEventKind::MobWind => "mob_wind",
            CombatEventKind::PlayerDodge => "player_dodge",
            CombatEventKind::Pickup => "pickup",
            CombatEventKind::Shove => "shove",
            CombatEventKind::LastStand => "last_stand",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s)
    }
}

pub const CE_SHOT: &str = CombatEventKind::Shot.as_str();
pub const CE_MELEE: &str = CombatEventKind::Melee.as_str();
pub const CE_BOMB: &str = CombatEventKind::Bomb.as_str();
pub const CE_SPLASH: &str = CombatEventKind::Splash.as_str();
pub const CE_PLAYER_HIT: &str = CombatEventKind::PlayerHit.as_str();
pub const CE_PLAYER_HURT: &str = CombatEventKind::PlayerHurt.as_str();
pub const CE_MOB_FELL: &str = CombatEventKind::MobFell.as_str();
pub const CE_MOB_WIND: &str = CombatEventKind::MobWind.as_str();
pub const CE_PLAYER_DODGE: &str = CombatEventKind::PlayerDodge.as_str();
pub const CE_PICKUP: &str = CombatEventKind::Pickup.as_str();
pub const CE_SHOVE: &str = CombatEventKind::Shove.as_str();
pub const CE_LAST_STAND: &str = CombatEventKind::LastStand.as_str();

pub fn splash_detail(from: (f64, f64), dmg: u32, actor: &str) -> String {
    format!("{:.2},{:.2}|{dmg}|@{actor}", from.0, from.1)
}

pub fn splash_from(detail: &str) -> Option<(f64, f64)> {
    let (x, y) = detail.split('|').next()?.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

pub fn strike_detail(source: &str, crit: bool, dmg: u32, actor: Option<&str>) -> String {
    let bang = if crit { "!" } else { "" };
    match actor {
        Some(a) => format!("{source}{bang}|{dmg}|@{a}"),
        None => format!("{source}{bang}|{dmg}"),
    }
}

pub fn dodge_detail(source: &str, actor: &str) -> String {
    format!("{source}|@{actor}")
}

pub fn detail_actor(detail: &str) -> Option<&str> {
    detail.rsplit_once("|@").map(|(_, a)| a)
}

pub fn detail_body(detail: &str) -> &str {
    detail.rsplit_once("|@").map(|(d, _)| d).unwrap_or(detail)
}

pub fn detail_damage(detail: &str) -> Option<u32> {
    detail_body(detail).rsplit_once('|')?.1.trim().parse::<u32>().ok()
}

pub fn detail_is_crit(detail: &str) -> bool {
    detail.split('|').next().is_some_and(|w| w.trim_end().ends_with('!'))
}

pub fn detail_mentions(detail: &str, address: &str) -> bool {
    detail.split('|').any(|part| part.strip_prefix('@') == Some(address))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickupDetail<'a> {
    pub name: &'a str,
    pub rarity: u8,
    pub qty: u32,
    pub player: &'a str,
    pub upgrade: bool,
}

pub fn pickup_detail(name: &str, rarity: u8, qty: u32, player: &str, upgrade: bool) -> String {
    format!("{name}|{rarity}|{qty}|{player}|{}", if upgrade { "up" } else { "" })
}

pub fn pickup_player(detail: &str) -> Option<&str> {
    detail.split('|').nth(3)
}

pub fn parse_pickup(detail: &str) -> Option<PickupDetail<'_>> {
    let parts: Vec<&str> = detail.split('|').collect();
    if parts.len() < 4 {
        return None;
    }
    Some(PickupDetail {
        name: parts[0],
        rarity: parts[1].parse().unwrap_or(0),
        qty: parts[2].parse().unwrap_or(1),
        player: parts[3],
        upgrade: parts.get(4) == Some(&"up"),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayerStatus {
    Online,
    Offline,
}

impl PlayerStatus {
    pub const ALL: [PlayerStatus; 2] = [PlayerStatus::Online, PlayerStatus::Offline];

    pub const fn as_str(self) -> &'static str {
        match self {
            PlayerStatus::Online => "online",
            PlayerStatus::Offline => "offline",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s)
    }

    pub fn is_online(status: &str) -> bool {
        status == PlayerStatus::Online.as_str()
    }
}

pub const STATUS_ONLINE: &str = PlayerStatus::Online.as_str();
pub const STATUS_OFFLINE: &str = PlayerStatus::Offline.as_str();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dodge_names_who_dodged() {
        let d = dodge_detail("Slime", "ana");
        assert_eq!(detail_actor(&d), Some("ana"));
        assert_eq!(detail_body(&d), "Slime");
        assert_eq!(detail_actor("Slime"), None);
    }

    #[test]
    fn kinds_round_trip_through_strings() {
        for k in CombatEventKind::ALL {
            assert_eq!(CombatEventKind::parse(k.as_str()), Some(k));
        }
        assert_eq!(CombatEventKind::parse("spore"), None);
        assert_eq!(CombatEventKind::parse(""), None);
    }

    #[test]
    fn kind_strings_are_unique() {
        let mut seen: Vec<&str> = CombatEventKind::ALL.iter().map(|k| k.as_str()).collect();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), CombatEventKind::ALL.len());
    }

    #[test]
    fn wire_strings_stay_stable() {
        assert_eq!(CE_PLAYER_HIT, "player_hit");
        assert_eq!(CE_PLAYER_HURT, "player_hurt");
        assert_eq!(CE_PLAYER_DODGE, "player_dodge");
        assert_eq!(CE_MOB_FELL, "mob_fell");
        assert_eq!(CE_MOB_WIND, "mob_wind");
        assert_eq!(CE_PICKUP, "pickup");
        assert_eq!(CE_SHOT, "shot");
        assert_eq!(CE_MELEE, "melee");
        assert_eq!(CE_BOMB, "bomb");
        assert_eq!(CE_SPLASH, "splash");
    }

    #[test]
    fn strike_detail_matches_legacy_formats() {
        assert_eq!(strike_detail("Sword", false, 10, None), "Sword|10");
        assert_eq!(strike_detail("Sword", true, 20, Some("0xab")), "Sword!|20|@0xab");
        assert_eq!(strike_detail("bite", false, 3, Some("0xab")), "bite|3|@0xab");
    }

    #[test]
    fn strike_detail_parses_back() {
        let d = strike_detail("Iron Sword", true, 30, Some("me"));
        assert_eq!(detail_actor(&d), Some("me"));
        assert_eq!(detail_body(&d), "Iron Sword!|30");
        assert_eq!(detail_damage(&d), Some(30));
        assert!(detail_is_crit(&d));
        assert!(detail_mentions(&d, "me"));
        assert!(!detail_mentions(&d, "you"));
        let plain = strike_detail("Slime", false, 4, None);
        assert_eq!(detail_actor(&plain), None);
        assert_eq!(detail_body(&plain), plain);
        assert_eq!(detail_damage(&plain), Some(4));
        assert!(!detail_is_crit(&plain));
    }

    #[test]
    fn pickup_detail_round_trips() {
        let d = pickup_detail("Iron Sword", 2, 1, "0xab", true);
        assert_eq!(d, "Iron Sword|2|1|0xab|up");
        assert_eq!(pickup_player(&d), Some("0xab"));
        let p = parse_pickup(&d).unwrap();
        assert_eq!(p, PickupDetail { name: "Iron Sword", rarity: 2, qty: 1, player: "0xab", upgrade: true });
        let plain = pickup_detail("Wood", 0, 3, "0xab", false);
        assert_eq!(plain, "Wood|0|3|0xab|");
        assert!(!parse_pickup(&plain).unwrap().upgrade);
        assert_eq!(parse_pickup("Wood|0|3"), None);
    }

    #[test]
    fn status_round_trips() {
        for s in PlayerStatus::ALL {
            assert_eq!(PlayerStatus::parse(s.as_str()), Some(s));
        }
        assert_eq!(STATUS_ONLINE, "online");
        assert_eq!(STATUS_OFFLINE, "offline");
        assert!(PlayerStatus::is_online("online"));
        assert!(!PlayerStatus::is_online("offline"));
        assert_eq!(PlayerStatus::parse("away"), None);
    }

    #[test]
    fn a_splash_says_where_it_came_from() {
        let d = splash_detail((12.5, -3.25), 40, "ana");
        assert_eq!(splash_from(&d), Some((12.5, -3.25)));
        assert_eq!((detail_damage(&d), detail_actor(&d)), (Some(40), Some("ana")));
        assert_eq!(splash_from("Espada|4"), None);
    }
}
