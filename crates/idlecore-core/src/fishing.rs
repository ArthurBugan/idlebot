#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Water {
    River,
    Sea,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fish {
    pub name: &'static str,
    pub label: &'static str,
    pub water: Water,
    pub weight: u32,
    pub cold_only: bool,
    pub xp: u64,
}

const fn f(name: &'static str, label: &'static str, water: Water, weight: u32, xp: u64) -> Fish {
    Fish { name, label, water, weight, cold_only: false, xp }
}

pub const FISH: &[Fish] = &[
    f("Carp", "Carpa", Water::River, 30, 3),
    f("Perch", "Perca", Water::River, 25, 3),
    f("Chub", "Cacho", Water::River, 20, 3),
    f("Sunfish", "Peixe-sol", Water::River, 18, 4),
    f("Large Mouth Bass", "Robalo-boca-grande", Water::River, 10, 6),
    f("Pike Fish", "Lúcio", Water::River, 8, 7),
    f("Tiger Trout", "Truta-tigre", Water::River, 6, 9),
    f("Sturgeon", "Esturjão", Water::River, 3, 14),
    f("Golden Fish", "Peixe dourado", Water::River, 1, 30),
    f("Sardine", "Sardinha", Water::Sea, 30, 3),
    f("Anchovy", "Anchova", Water::Sea, 25, 3),
    f("Herring", "Arenque", Water::Sea, 20, 3),
    f("Bream", "Pargo", Water::Sea, 15, 4),
    f("Red Mullet", "Salmonete", Water::Sea, 12, 5),
    f("Flounder", "Linguado", Water::Sea, 10, 6),
    f("Salmon", "Salmão", Water::Sea, 8, 7),
    f("Tuna", "Atum", Water::Sea, 4, 12),
    f("Anglerfish", "Peixe-pescador", Water::Sea, 2, 20),
    Fish { name: "Glacier Fish", label: "Peixe glacial", water: Water::Sea, weight: 6, cold_only: true, xp: 15 },
];

pub const FISHING_ROD: &str = "Fishing Rod";
pub const ANY_FISH: &str = "Fish";
pub const CAST_REACH: f64 = 7.0;
pub const BITE_MIN_MS: u64 = 2_200;
pub const BITE_SPREAD_MS: u64 = 4_800;
pub const REEL_WINDOW_MS: u64 = 1_300;
pub const RAW_FISH_HEAL: u32 = 5;

pub fn fish(name: &str) -> Option<&'static Fish> {
    FISH.iter().find(|f| f.name == name)
}

pub fn is_fish(item: &str) -> bool {
    fish(item).is_some()
}

pub fn water_of_biome(b: crate::earth::Biome) -> Option<Water> {
    match b {
        crate::earth::Biome::Water => Some(Water::Sea),
        crate::earth::Biome::Lake => Some(Water::River),
        _ => None,
    }
}

pub fn water_at_tile(q: i32, r: i32) -> Option<Water> {
    crate::earth::biome_at_tile(q, r).and_then(water_of_biome)
}

pub fn bite_delay_ms(roll: u64) -> u64 {
    BITE_MIN_MS + roll % BITE_SPREAD_MS
}

pub fn roll_fish(water: Water, cold: bool, roll: u64) -> &'static Fish {
    let pool: Vec<&Fish> = FISH.iter().filter(|f| f.water == water && (!f.cold_only || cold)).collect();
    let total: u64 = pool.iter().map(|f| f.weight as u64).sum();
    let mut pick = roll % total.max(1);
    for f in &pool {
        if pick < f.weight as u64 {
            return f;
        }
        pick -= f.weight as u64;
    }
    pool[0]
}

pub enum Reel {
    TooEarly,
    Caught,
    Escaped,
}

pub fn reel_result(now_ms: u64, bite_at_ms: u64) -> Reel {
    if now_ms < bite_at_ms {
        Reel::TooEarly
    } else if now_ms <= bite_at_ms + REEL_WINDOW_MS {
        Reel::Caught
    } else {
        Reel::Escaped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_waters_have_fish_and_rolls_stay_in_pool() {
        for water in [Water::River, Water::Sea] {
            for cold in [false, true] {
                for r in 0..2000 {
                    let f = roll_fish(water, cold, r * 7919);
                    assert_eq!(f.water, water);
                    assert!(cold || !f.cold_only);
                }
            }
        }
    }

    #[test]
    fn common_fish_are_more_common() {
        let mut carp = 0;
        let mut gold = 0;
        for r in 0..10_000u64 {
            match roll_fish(Water::River, false, r).name {
                "Carp" => carp += 1,
                "Golden Fish" => gold += 1,
                _ => {}
            }
        }
        assert!(carp > gold * 10 && gold > 0);
    }

    #[test]
    fn reel_window() {
        assert!(matches!(reel_result(999, 1000), Reel::TooEarly));
        assert!(matches!(reel_result(1000, 1000), Reel::Caught));
        assert!(matches!(reel_result(1000 + REEL_WINDOW_MS, 1000), Reel::Caught));
        assert!(matches!(reel_result(1001 + REEL_WINDOW_MS, 1000), Reel::Escaped));
        for r in 0..100 {
            let d = bite_delay_ms(r * 31);
            assert!((BITE_MIN_MS..BITE_MIN_MS + BITE_SPREAD_MS).contains(&d));
        }
    }
}
