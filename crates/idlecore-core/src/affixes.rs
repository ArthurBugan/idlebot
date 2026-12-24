pub const POISON: u8 = 1;
pub const SWIFT: u8 = 2;
pub const SHIELD: u8 = 4;
pub const SUMMONER: u8 = 8;
pub const VOLATILE: u8 = 16;

pub const ALL: [(u8, &str); 5] = [
    (POISON, "Venenoso"),
    (SWIFT, "Veloz"),
    (SHIELD, "Escudo"),
    (SUMMONER, "Invocador"),
    (VOLATILE, "Explosivo"),
];

pub const SWIFT_SPEED_MULT: f64 = 1.35;
pub const SWIFT_RECOVER_PCT: u64 = 60;
pub const SHIELD_TAKEN_PCT: u32 = 50;
pub const POISON_SECS: u64 = 6;
pub const SUMMON_EVERY_BEATS: u32 = 3;
pub const SUMMON_MAX: usize = 2;
pub const SUMMON_CALLS: u32 = 3;

pub fn calls_help(beat: u32, every: u32) -> bool {
    beat > 0 && beat.is_multiple_of(every) && beat / every <= SUMMON_CALLS
}

pub const BLAST_RADIUS: f32 = 3.4;
pub const BLAST_DELAY_MS: u64 = 1500;
pub const BLAST_DMG_MULT: f32 = 2.2;

pub fn count_for_level(level: u32) -> usize {
    if level >= 20 {
        2
    } else {
        1
    }
}

pub fn roll(level: u32, mut below: impl FnMut(u64) -> u64) -> u8 {
    let mut mask = 0u8;
    let want = count_for_level(level);
    while (mask.count_ones() as usize) < want {
        mask |= ALL[below(ALL.len() as u64) as usize].0;
    }
    mask
}

pub fn has(mask: u8, affix: u8) -> bool {
    mask & affix != 0
}

pub fn bursts_on_death(mask: u8, casting: bool) -> bool {
    has(mask, VOLATILE) && !casting
}

pub fn names(mask: u8) -> Vec<&'static str> {
    ALL.iter().filter(|(a, _)| has(mask, *a)).map(|(_, n)| *n).collect()
}

pub fn poison_tick(max_hp: u32) -> u32 {
    (max_hp * 2 / 100).max(1)
}

pub fn shielded(hp: u32, max_hp: u32) -> bool {
    hp * 2 > max_hp
}

pub fn taken_damage(mask: u8, hp: u32, max_hp: u32, dmg: u32) -> u32 {
    if has(mask, SHIELD) && shielded(hp, max_hp) {
        (dmg * SHIELD_TAKEN_PCT / 100).max(1)
    } else {
        dmg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn killing_a_volatile_elite_mid_attack_stops_the_burst() {
        assert!(bursts_on_death(VOLATILE, false));
        assert!(bursts_on_death(VOLATILE | SWIFT, false));
        assert!(!bursts_on_death(VOLATILE, true));
        assert!(!bursts_on_death(POISON, false));
    }

    #[test]
    fn a_summoner_runs_out_of_helpers() {
        let calls = (0..1000).filter(|b| calls_help(*b, SUMMON_EVERY_BEATS)).count();
        assert_eq!(calls as u32, SUMMON_CALLS);
        assert!(!calls_help(0, 2) && calls_help(2, 2) && !calls_help(3, 2));
    }

    #[test]
    fn roll_gives_distinct_affixes_by_level() {
        let mut n = 0u64;
        let m = roll(5, |k| {
            n += 1;
            n % k
        });
        assert_eq!(m.count_ones(), 1);
        let mut n = 0u64;
        let m = roll(30, |k| {
            n += 1;
            n % k
        });
        assert_eq!(m.count_ones(), 2);
    }

    #[test]
    fn shield_halves_damage_only_above_half_hp() {
        assert_eq!(taken_damage(SHIELD, 80, 100, 10), 5);
        assert_eq!(taken_damage(SHIELD, 50, 100, 10), 10);
        assert_eq!(taken_damage(POISON, 80, 100, 10), 10);
        assert_eq!(taken_damage(SHIELD, 80, 100, 1), 1);
    }

    #[test]
    fn names_follow_mask() {
        assert_eq!(names(POISON | VOLATILE), vec!["Venenoso", "Explosivo"]);
        assert!(names(0).is_empty());
    }
}
