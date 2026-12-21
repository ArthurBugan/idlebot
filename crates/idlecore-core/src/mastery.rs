use crate::player_combat::{WEA_KINDS, WEA_MATERIALS};

pub const TYPE_FISTS: u8 = 0;
pub const TYPE_SWORD: u8 = 1;
pub const TYPE_AXE: u8 = 2;
pub const TYPE_PICKAXE: u8 = 3;
pub const TYPE_HOE: u8 = 4;
pub const TYPE_SHOVEL: u8 = 5;
pub const TYPE_SICKLE: u8 = 6;
pub const TYPE_BOW: u8 = 7;
pub const TYPE_COUNT: u8 = 8;

pub const MAX_LEVEL: u32 = 30;
pub const XP_PER_LEVEL_SQ: u64 = 120;
pub const HIT_XP: u64 = 1;
pub const KILL_XP: u64 = 6;
pub const DMG_PCT_PER_LEVEL: u32 = 1;

pub const SPEED_LEVEL: u32 = 10;
pub const SPEED_RECOVERY_PCT: u64 = 90;
pub const CRIT_LEVEL: u32 = 25;
pub const CRIT_CHANCE_PCT: u32 = 10;
pub const MILESTONES: [u32; 2] = [SPEED_LEVEL, CRIT_LEVEL];

pub fn weapon_type(weapon_id: u8) -> u8 {
    if weapon_id == 0 {
        return TYPE_FISTS;
    }
    let kind = (weapon_id as usize - 1) / WEA_MATERIALS.len();
    if kind < WEA_KINDS.len() {
        kind as u8 + 1
    } else {
        TYPE_FISTS
    }
}

pub fn type_label(weapon_type: u8) -> &'static str {
    match weapon_type {
        TYPE_SWORD => "Espada",
        TYPE_AXE => "Machado",
        TYPE_PICKAXE => "Picareta",
        TYPE_HOE => "Enxada",
        TYPE_SHOVEL => "Pá",
        TYPE_SICKLE => "Foice",
        TYPE_BOW => "Arco",
        _ => "Punhos",
    }
}

pub fn row_key(player: &str, weapon_type: u8) -> String {
    format!("{player}|{weapon_type}")
}

pub fn xp_for_level(level: u32) -> u64 {
    let l = level.min(MAX_LEVEL) as u64;
    XP_PER_LEVEL_SQ * l * l
}

pub fn level_for(xp: u64) -> u32 {
    let mut level = 0;
    while level < MAX_LEVEL && xp >= xp_for_level(level + 1) {
        level += 1;
    }
    level
}

pub fn progress(xp: u64) -> f32 {
    let level = level_for(xp);
    if level >= MAX_LEVEL {
        return 1.0;
    }
    let lo = xp_for_level(level);
    let hi = xp_for_level(level + 1);
    ((xp - lo) as f32 / (hi - lo) as f32).clamp(0.0, 1.0)
}

pub fn xp_for_hit(killed: bool) -> u64 {
    if killed {
        HIT_XP + KILL_XP
    } else {
        HIT_XP
    }
}

pub fn damage_mult(level: u32) -> f32 {
    1.0 + (level.min(MAX_LEVEL) * DMG_PCT_PER_LEVEL) as f32 / 100.0
}

pub fn apply_damage(base: u32, level: u32) -> u32 {
    ((base as f32 * damage_mult(level)).round() as u32).max(1)
}

pub fn fast_attacks(level: u32) -> bool {
    level >= SPEED_LEVEL
}

pub fn recovery_ms(level: u32, base_ms: u64) -> u64 {
    if fast_attacks(level) {
        base_ms * SPEED_RECOVERY_PCT / 100
    } else {
        base_ms
    }
}

pub fn crit_unlocked(level: u32) -> bool {
    level >= CRIT_LEVEL
}

pub fn crit_hits(level: u32, roll: u32) -> bool {
    crit_unlocked(level) && roll % 100 < CRIT_CHANCE_PCT
}

pub fn milestone_crossed(old_level: u32, new_level: u32) -> Option<u32> {
    MILESTONES.iter().rev().copied().find(|m| old_level < *m && new_level >= *m)
}

pub fn milestone_effect(milestone: u32) -> &'static str {
    match milestone {
        SPEED_LEVEL => "ataques mais rápidos!",
        CRIT_LEVEL => "chance de golpe crítico!",
        _ => "",
    }
}

pub fn header_text(weapon_type: u8, level: u32) -> String {
    format!("Maestria {} Nv {}", type_label(weapon_type), level)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player_combat::weapons;

    #[test]
    fn fists_and_unknown_ids_map_to_fists() {
        assert_eq!(weapon_type(0), TYPE_FISTS);
        assert_eq!(weapon_type(250), TYPE_FISTS);
    }

    #[test]
    fn every_real_weapon_maps_to_its_kind() {
        for w in weapons().iter().skip(1) {
            let t = weapon_type(w.id);
            assert!(t >= TYPE_SWORD && t < TYPE_COUNT, "{} -> {t}", w.name);
            assert!(w.name.ends_with(WEA_KINDS[t as usize - 1].name), "{} -> {t}", w.name);
        }
    }

    #[test]
    fn first_and_last_material_share_the_type() {
        assert_eq!(weapon_type(1), TYPE_SWORD);
        assert_eq!(weapon_type(10), TYPE_SWORD);
        assert_eq!(weapon_type(11), TYPE_AXE);
        assert_eq!(weapon_type(70), TYPE_BOW);
    }

    #[test]
    fn labels_are_portuguese_and_distinct() {
        let labels: Vec<&str> = (0..TYPE_COUNT).map(type_label).collect();
        assert_eq!(labels, ["Punhos", "Espada", "Machado", "Picareta", "Enxada", "Pá", "Foice", "Arco"]);
    }

    #[test]
    fn row_key_joins_player_and_type() {
        assert_eq!(row_key("0xabc", TYPE_BOW), "0xabc|7");
    }

    #[test]
    fn thresholds_are_quadratic() {
        assert_eq!(xp_for_level(0), 0);
        assert_eq!(xp_for_level(1), 120);
        assert_eq!(xp_for_level(10), 12_000);
        assert_eq!(xp_for_level(25), 75_000);
        assert_eq!(xp_for_level(30), 108_000);
        assert_eq!(xp_for_level(99), xp_for_level(MAX_LEVEL));
    }

    #[test]
    fn level_for_walks_the_thresholds() {
        assert_eq!(level_for(0), 0);
        assert_eq!(level_for(119), 0);
        assert_eq!(level_for(120), 1);
        assert_eq!(level_for(479), 1);
        assert_eq!(level_for(480), 2);
        assert_eq!(level_for(11_999), 9);
        assert_eq!(level_for(12_000), 10);
        assert_eq!(level_for(108_000), MAX_LEVEL);
        assert_eq!(level_for(u64::MAX), MAX_LEVEL);
    }

    #[test]
    fn level_is_monotonic_in_xp() {
        let mut last = 0;
        for xp in (0..120_000).step_by(37) {
            let l = level_for(xp);
            assert!(l >= last);
            last = l;
        }
    }

    #[test]
    fn progress_spans_zero_to_one_within_a_level() {
        assert_eq!(progress(0), 0.0);
        assert!((progress(60) - 0.5).abs() < 1e-6);
        assert_eq!(progress(120), 0.0);
        assert!((progress(300) - 0.5).abs() < 1e-6);
        assert_eq!(progress(xp_for_level(MAX_LEVEL)), 1.0);
        assert_eq!(progress(u64::MAX), 1.0);
    }

    #[test]
    fn kills_grant_more_than_hits() {
        assert_eq!(xp_for_hit(false), 1);
        assert_eq!(xp_for_hit(true), 7);
    }

    #[test]
    fn maxing_takes_many_thousands_of_hits() {
        let kills_needed = xp_for_level(MAX_LEVEL) / xp_for_hit(true);
        assert!(kills_needed > 15_000);
    }

    #[test]
    fn damage_grows_one_percent_per_level() {
        assert_eq!(damage_mult(0), 1.0);
        assert!((damage_mult(10) - 1.10).abs() < 1e-6);
        assert!((damage_mult(30) - 1.30).abs() < 1e-6);
        assert!((damage_mult(80) - 1.30).abs() < 1e-6);
    }

    #[test]
    fn apply_damage_rounds_and_never_zero() {
        assert_eq!(apply_damage(100, 0), 100);
        assert_eq!(apply_damage(100, 7), 107);
        assert_eq!(apply_damage(10, 25), 13);
        assert_eq!(apply_damage(0, 0), 1);
    }

    #[test]
    fn speed_milestone_trims_recovery_from_level_ten() {
        assert!(!fast_attacks(9));
        assert!(fast_attacks(10));
        assert_eq!(recovery_ms(9, 300), 300);
        assert_eq!(recovery_ms(10, 300), 270);
        assert_eq!(recovery_ms(30, 520), 468);
    }

    #[test]
    fn crit_requires_level_twenty_five() {
        assert!(!crit_hits(24, 0));
        assert!(crit_hits(25, 0));
        assert!(crit_hits(25, 9));
        assert!(!crit_hits(25, 10));
        assert!(crit_hits(30, 109));
        assert!(!crit_hits(30, 199));
    }

    #[test]
    fn crit_rate_is_ten_percent() {
        let hits = (0..1000u32).filter(|r| crit_hits(25, *r)).count();
        assert_eq!(hits, 100);
    }

    #[test]
    fn milestones_fire_once_when_crossed() {
        assert_eq!(milestone_crossed(8, 9), None);
        assert_eq!(milestone_crossed(9, 10), Some(10));
        assert_eq!(milestone_crossed(10, 11), None);
        assert_eq!(milestone_crossed(24, 25), Some(25));
        assert_eq!(milestone_crossed(5, 26), Some(25));
        assert_eq!(milestone_crossed(25, 25), None);
    }

    #[test]
    fn milestone_effects_are_described() {
        assert_eq!(milestone_effect(SPEED_LEVEL), "ataques mais rápidos!");
        assert_eq!(milestone_effect(CRIT_LEVEL), "chance de golpe crítico!");
        assert_eq!(milestone_effect(3), "");
    }

    #[test]
    fn header_names_type_and_level() {
        assert_eq!(header_text(TYPE_SWORD, 7), "Maestria Espada Nv 7");
        assert_eq!(header_text(TYPE_FISTS, 0), "Maestria Punhos Nv 0");
    }
}
