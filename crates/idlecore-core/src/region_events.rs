use crate::earth::Biome;
use crate::zones;

pub const FIRST_DELAY_SECS: u64 = 600;
pub const INTERVAL_SECS: u64 = 1500;
pub const LIFETIME_SECS: u64 = 720;
pub const RADIUS: f64 = 34.0;
pub const NEAR: f64 = 120.0;
pub const MIN_DIST: f64 = 60.0;
pub const MAX_DIST: f64 = 95.0;
pub const PACK_BIT: u64 = 1 << 58;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Horde = 0,
    Golden = 1,
    Captains = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prize {
    pub gold: u64,
    pub xp: u64,
    pub stones: u32,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Horde, Kind::Golden, Kind::Captains];

    pub fn from_u8(v: u8) -> Kind {
        Self::ALL.into_iter().find(|k| *k as u8 == v).unwrap_or(Kind::Horde)
    }

    pub fn need(self, people: usize) -> u32 {
        let n = people.clamp(1, 12) as u32;
        match self {
            Kind::Horde => 12 + 8 * n,
            Kind::Golden => 5 + 3 * n,
            Kind::Captains => 2 + 2 * n,
        }
    }

    pub fn at_once(self, people: usize) -> usize {
        let n = people.clamp(1, 12);
        match self {
            Kind::Horde => 5 + 2 * n,
            Kind::Golden => 3 + n,
            Kind::Captains => 1 + n,
        }
        .min(18)
    }

    pub fn elite(self) -> bool {
        self == Kind::Captains
    }

    pub fn title(self, mob: &str, place: &str) -> String {
        match self {
            Kind::Horde => format!("Horda: {} ({place})", crate::collection::mob_label(mob)),
            Kind::Golden => format!("Chuva de ouro ({place})"),
            Kind::Captains => format!("Capitães à solta ({place})"),
        }
    }

    pub fn call(self) -> &'static str {
        match self {
            Kind::Horde => "Derrotem a horda juntos",
            Kind::Golden => "Alcancem as gosmas douradas antes que sumam",
            Kind::Captains => "Vençam os inimigos de elite",
        }
    }
}

pub fn horde_kind(biome: Biome, roll: usize) -> &'static str {
    let packs = crate::action_combat::biome_packs(biome);
    packs[roll % packs.len()][0]
}

pub fn prize(level: u32, deeds: u32) -> Option<Prize> {
    if deeds == 0 {
        return None;
    }
    let share = u64::from(deeds.min(10));
    let l = level.clamp(1, zones::LEVEL_CAP);
    Some(Prize { gold: zones::kill_gold(l, 12 + 2 * share), xp: zones::base_kill_xp(l) * (10 + share), stones: 1 + u32::from(deeds >= 5) })
}

pub fn next_at(now: u64) -> u64 {
    now + INTERVAL_SECS
}

pub fn pack(id: u64) -> u64 {
    PACK_BIT | (id & (PACK_BIT - 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_people_means_a_bigger_fight() {
        for k in Kind::ALL {
            assert!(k.need(4) > k.need(1) && k.need(500) == k.need(12) && k.need(0) == k.need(1));
            assert!(k.at_once(1) as u32 <= k.need(1) && k.at_once(99) <= 18, "{k:?}");
            assert_eq!(Kind::from_u8(k as u8), k);
            assert!(!k.title("Wolf", "Taiga").is_empty() && !k.call().is_empty());
        }
    }

    #[test]
    fn only_who_helped_is_paid_and_helping_more_pays_more() {
        assert_eq!(prize(20, 0), None);
        let (one, many) = (prize(20, 1).unwrap(), prize(20, 9).unwrap());
        assert!(many.gold > one.gold && many.xp > one.xp && many.stones > one.stones);
        assert_eq!(prize(20, 10), prize(20, 99));
        assert!(prize(50, 5).unwrap().gold > prize(5, 5).unwrap().gold);
    }

    #[test]
    fn hordes_walk_and_packs_are_not_mistaken_for_others() {
        for b in [Biome::Grass, Biome::Forest, Biome::Desert, Biome::Taiga, Biome::Tundra, Biome::Mountain, Biome::Rainforest, Biome::PolarIce, Biome::City] {
            for i in 0..5 {
                assert!(!crate::action_combat::mob_profile(horde_kind(b, i)).rooted);
            }
        }
        assert!(crate::landmarks::site_of_pack(pack(7)).is_none());
        assert_ne!(pack(7), crate::depths::pack(7));
    }
}
