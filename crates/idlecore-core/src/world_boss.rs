use crate::earth::Biome;

pub const FIRST_DELAY_SECS: u64 = 300;
pub const INTERVAL_SECS: u64 = 1800;
pub const LIFETIME_SECS: u64 = 1200;
pub const HP_MULT: u32 = 18;
pub const LEVEL_BONUS: u32 = 3;
pub const SPAWN_MIN_DIST: f64 = 55.0;
pub const SPAWN_MAX_DIST: f64 = 75.0;
pub const MIN_SHARE_PCT: u64 = 2;
pub const XP_MULT: u64 = 8;
pub const GEAR_PER_CONTRIBUTOR: u32 = 1;
pub const KIND: &str = "Big Slime";

pub fn boss_level(zone_level: u32) -> u32 {
    (zone_level + LEVEL_BONUS).min(crate::zones::LEVEL_CAP)
}

pub fn boss_hp(base_hp: u32) -> u32 {
    base_hp.saturating_mul(HP_MULT)
}

pub fn eligible(dmg: u64, total: u64) -> bool {
    total > 0 && dmg > 0 && dmg * 100 >= total * MIN_SHARE_PCT
}

pub fn next_spawn_at(now: u64, killed: bool) -> u64 {
    now + if killed { INTERVAL_SECS } else { INTERVAL_SECS / 2 }
}

pub fn boss_name(biome: Option<Biome>) -> String {
    let place = biome.map(crate::zones::zone_name).unwrap_or("Ermos");
    let article = match place {
        "Floresta" | "Taiga" | "Tundra" | "Selva" => "da",
        "Ruínas" | "Montanhas" | "Águas" => "das",
        _ => "dos",
    };
    format!("Slime Colossal {article} {place}")
}

pub fn spawn_offset(angle: f64, t: f64) -> (f64, f64) {
    let d = SPAWN_MIN_DIST + (SPAWN_MAX_DIST - SPAWN_MIN_DIST) * t.clamp(0.0, 1.0);
    (angle.cos() * d, angle.sin() * d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contributors_need_a_real_share() {
        assert!(eligible(20, 1000));
        assert!(!eligible(19, 1000));
        assert!(!eligible(0, 1000));
        assert!(!eligible(5, 0));
    }

    #[test]
    fn boss_is_tougher_than_its_zone() {
        assert_eq!(boss_level(10), 13);
        assert_eq!(boss_level(59), crate::zones::LEVEL_CAP);
        assert_eq!(boss_hp(100), 1800);
    }

    #[test]
    fn spawn_lands_in_the_ring_around_the_player() {
        for (a, t) in [(0.0, 0.0), (1.3, 0.5), (4.0, 1.0), (2.0, 9.0)] {
            let (x, y) = spawn_offset(a, t);
            let d = (x * x + y * y).sqrt();
            assert!((SPAWN_MIN_DIST - 1e-6..=SPAWN_MAX_DIST + 1e-6).contains(&d), "{d}");
        }
    }

    #[test]
    fn next_spawn_comes_sooner_when_the_boss_escaped() {
        assert_eq!(next_spawn_at(100, true), 100 + INTERVAL_SECS);
        assert!(next_spawn_at(100, false) < next_spawn_at(100, true));
    }

    #[test]
    fn names_read_naturally() {
        assert_eq!(boss_name(Some(Biome::Grass)), "Slime Colossal dos Campos");
        assert_eq!(boss_name(Some(Biome::Forest)), "Slime Colossal da Floresta");
        assert_eq!(boss_name(Some(Biome::City)), "Slime Colossal das Ruínas");
        assert_eq!(boss_name(None), "Slime Colossal dos Ermos");
    }
}
