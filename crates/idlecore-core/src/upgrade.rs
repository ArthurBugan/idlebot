use crate::action_combat::{is_armor_slot, RARITY_COMMON, RARITY_EPIC, RARITY_RARE};

pub const MAX_LEVEL: u8 = 15;
pub const ITEM_PREFIX: &str = "Arcane:";
pub const FULL_PROGRESS: u32 = 100;
pub const COMBINE_COST: u64 = 3;

const SUCCESS_PCT: [u32; MAX_LEVEL as usize] = [100, 95, 90, 85, 80, 70, 60, 50, 40, 32, 25, 20, 15, 10, 6];
const PITY_GAIN: [u32; MAX_LEVEL as usize] = [100, 100, 50, 50, 34, 34, 25, 25, 20, 20, 17, 15, 13, 12, 10];
const BONUS_PCT: [u32; MAX_LEVEL as usize + 1] = [0, 4, 8, 12, 17, 22, 28, 35, 43, 52, 62, 74, 88, 105, 125, 150];
const WEAPON_PCT: u32 = 80;
const BONUS_FLAT: [u32; MAX_LEVEL as usize + 1] = [0, 1, 2, 3, 4, 5, 6, 8, 10, 12, 14, 17, 20, 24, 28, 33];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Grade {
    Baixo,
    Medio,
    Alto,
    Altissimo,
}

pub const GRADES: [Grade; 4] = [Grade::Baixo, Grade::Medio, Grade::Alto, Grade::Altissimo];

impl Grade {
    pub fn key(self) -> &'static str {
        match self {
            Grade::Baixo => "baixo",
            Grade::Medio => "medio",
            Grade::Alto => "alto",
            Grade::Altissimo => "altissimo",
        }
    }

    pub fn adjective(self) -> &'static str {
        match self {
            Grade::Baixo => "baixo",
            Grade::Medio => "médio",
            Grade::Alto => "alto",
            Grade::Altissimo => "altíssimo",
        }
    }

    pub fn item(self) -> String {
        format!("{ITEM_PREFIX}{}", self.key())
    }

    pub fn label(self) -> String {
        format!("Aprimoramento Arcano ({})", self.adjective())
    }

    pub fn tint(self) -> [f32; 3] {
        match self {
            Grade::Baixo => [0.55, 0.85, 0.55],
            Grade::Medio => [0.40, 0.65, 1.0],
            Grade::Alto => [0.78, 0.45, 1.0],
            Grade::Altissimo => [1.0, 0.70, 0.20],
        }
    }

    pub fn next(self) -> Option<Grade> {
        match self {
            Grade::Baixo => Some(Grade::Medio),
            Grade::Medio => Some(Grade::Alto),
            Grade::Alto => Some(Grade::Altissimo),
            Grade::Altissimo => None,
        }
    }

    pub fn prev(self) -> Option<Grade> {
        GRADES.iter().copied().find(|g| g.next() == Some(self))
    }
}

pub fn grade_of_item(item: &str) -> Option<Grade> {
    let key = item.strip_prefix(ITEM_PREFIX)?;
    GRADES.iter().copied().find(|g| g.key() == key)
}

pub fn grade_for_rarity(rarity: u8) -> Grade {
    match rarity {
        RARITY_COMMON => Grade::Baixo,
        RARITY_RARE => Grade::Medio,
        RARITY_EPIC => Grade::Alto,
        _ => Grade::Altissimo,
    }
}

pub fn success_pct(level: u8) -> u32 {
    SUCCESS_PCT.get(level as usize).copied().unwrap_or(0)
}

pub fn pity_gain(level: u8) -> u32 {
    PITY_GAIN.get(level as usize).copied().unwrap_or(0)
}

pub fn guaranteed(progress: u32) -> bool {
    progress >= FULL_PROGRESS
}

pub fn max_attempts(level: u8) -> u32 {
    match pity_gain(level) {
        0 => 0,
        g => FULL_PROGRESS.div_ceil(g) + 1,
    }
}

pub fn gold_cost(level: u8) -> u64 {
    let n = u64::from(level) + 1;
    25 * n * n
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Success { level: u8 },
    Fail { level: u8, progress: u32 },
    Maxed,
}

pub fn attempt(level: u8, progress: u32, roll: u32) -> Outcome {
    if level >= MAX_LEVEL {
        return Outcome::Maxed;
    }
    if guaranteed(progress) || roll % 100 < success_pct(level) {
        Outcome::Success { level: level + 1 }
    } else {
        Outcome::Fail { level, progress: (progress + pity_gain(level)).min(FULL_PROGRESS) }
    }
}

pub fn stat_bonus(base: u32, level: u8) -> u32 {
    let i = level.min(MAX_LEVEL) as usize;
    base * BONUS_PCT[i] / 100 + BONUS_FLAT[i]
}

pub fn boosts_damage(slot: u8) -> bool {
    !is_armor_slot(slot)
}

pub fn damage_bonus(weapon_dmg: u32, dmg: u32, level: u8) -> u32 {
    if weapon_dmg == 0 {
        return stat_bonus(dmg, level);
    }
    let i = level.min(MAX_LEVEL) as usize;
    (weapon_dmg + dmg) * BONUS_PCT[i] * WEAPON_PCT / 10_000 + BONUS_FLAT[i]
}

pub fn apply(slot: u8, weapon_dmg: u32, dmg: u32, def: u32, level: u8) -> (u32, u32) {
    if boosts_damage(slot) {
        (dmg + damage_bonus(weapon_dmg, dmg, level), def)
    } else {
        (dmg, def + stat_bonus(def, level))
    }
}

pub fn drop_grade(mob_level: u32) -> Grade {
    match mob_level {
        0..=9 => Grade::Baixo,
        10..=19 => Grade::Medio,
        20..=34 => Grade::Alto,
        _ => Grade::Altissimo,
    }
}

pub const DROP_PCT: u64 = 5;
pub const ELITE_DROP_PCT: u64 = 35;
pub const BOSS_DROP_QTY: u32 = 2;

pub fn mob_drop(mob_level: u32, elite: bool, mut rand: impl FnMut() -> u64) -> Option<(Grade, u32)> {
    let pct = if elite { ELITE_DROP_PCT } else { DROP_PCT };
    if rand() % 100 >= pct {
        return None;
    }
    let grade = drop_grade(mob_level);
    if elite {
        let bumped = if rand() % 100 < 15 { grade.next().unwrap_or(grade) } else { grade };
        Some((bumped, 1 + (rand() % 2) as u32))
    } else {
        Some((grade, 1))
    }
}

pub fn boss_drops(mob_level: u32) -> Vec<(Grade, u32)> {
    let grade = drop_grade(mob_level);
    let mut out = vec![(grade, BOSS_DROP_QTY)];
    if let Some(up) = grade.next() {
        out.push((up, 1));
    }
    out
}

pub fn combine_target(from: Grade) -> Option<Grade> {
    from.next()
}

pub fn plus_name(name: &str, level: u8) -> String {
    if level == 0 {
        name.to_string()
    } else {
        format!("{name} +{level}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action_combat::{SLOT_ARMOR, SLOT_BOOTS, SLOT_CHARM, SLOT_HELMET, SLOT_LEGS, SLOT_WEAPON};

    #[test]
    fn grades_follow_rarity() {
        assert_eq!(grade_for_rarity(RARITY_COMMON), Grade::Baixo);
        assert_eq!(grade_for_rarity(RARITY_RARE), Grade::Medio);
        assert_eq!(grade_for_rarity(RARITY_EPIC), Grade::Alto);
        assert_eq!(grade_for_rarity(3), Grade::Altissimo);
        assert_eq!(grade_for_rarity(9), Grade::Altissimo);
    }

    #[test]
    fn item_names_round_trip() {
        for g in GRADES {
            assert_eq!(grade_of_item(&g.item()), Some(g));
            assert!(g.item().starts_with(ITEM_PREFIX));
            assert!(g.label().starts_with("Aprimoramento Arcano"));
        }
        assert_eq!(Grade::Altissimo.item(), "Arcane:altissimo");
        assert_eq!(Grade::Medio.label(), "Aprimoramento Arcano (médio)");
        assert_eq!(grade_of_item("Arcane:nope"), None);
        assert_eq!(grade_of_item("Wood"), None);
    }

    #[test]
    fn grade_chain_is_linear() {
        assert_eq!(Grade::Baixo.prev(), None);
        assert_eq!(Grade::Altissimo.next(), None);
        for g in GRADES {
            if let Some(n) = g.next() {
                assert_eq!(n.prev(), Some(g));
                assert!(n > g);
            }
        }
    }

    #[test]
    fn success_chance_decreases_with_level() {
        assert_eq!(success_pct(0), 100);
        for l in 1..MAX_LEVEL {
            assert!(success_pct(l) < success_pct(l - 1), "level {l}");
            assert!(success_pct(l) > 0);
        }
        assert_eq!(success_pct(MAX_LEVEL), 0);
    }

    #[test]
    fn never_goes_above_max() {
        assert_eq!(attempt(MAX_LEVEL, 0, 0), Outcome::Maxed);
        assert_eq!(attempt(MAX_LEVEL, FULL_PROGRESS, 0), Outcome::Maxed);
        assert_eq!(attempt(MAX_LEVEL - 1, FULL_PROGRESS, 99), Outcome::Success { level: MAX_LEVEL });
        let mut level = 0u8;
        let mut progress = 0u32;
        for i in 0..10_000u32 {
            match attempt(level, progress, i.wrapping_mul(7919) % 100) {
                Outcome::Success { level: l } => {
                    level = l;
                    progress = 0;
                }
                Outcome::Fail { level: l, progress: p } => {
                    level = l;
                    progress = p;
                }
                Outcome::Maxed => break,
            }
            assert!(level <= MAX_LEVEL);
        }
        assert_eq!(level, MAX_LEVEL);
    }

    #[test]
    fn failure_never_reduces_level_and_adds_progress() {
        for l in 0..MAX_LEVEL {
            for roll in 0..100 {
                match attempt(l, 0, roll) {
                    Outcome::Success { level } => assert_eq!(level, l + 1),
                    Outcome::Fail { level, progress } => {
                        assert_eq!(level, l);
                        assert_eq!(progress, pity_gain(l));
                        assert!(progress > 0);
                    }
                    Outcome::Maxed => panic!("not maxed at {l}"),
                }
            }
        }
    }

    #[test]
    fn pity_guarantees_success() {
        for l in 0..MAX_LEVEL {
            let mut progress = 0;
            let mut tries = 0;
            loop {
                tries += 1;
                match attempt(l, progress, 99) {
                    Outcome::Success { level } => {
                        assert_eq!(level, l + 1);
                        break;
                    }
                    Outcome::Fail { progress: p, .. } => {
                        assert!(p > progress || p == FULL_PROGRESS);
                        progress = p;
                    }
                    Outcome::Maxed => unreachable!(),
                }
                assert!(tries <= max_attempts(l), "level {l} exceeded {}", max_attempts(l));
            }
        }
        assert!(guaranteed(FULL_PROGRESS));
        assert!(!guaranteed(FULL_PROGRESS - 1));
        assert_eq!(max_attempts(MAX_LEVEL - 1), 11);
    }

    #[test]
    fn progress_is_capped() {
        assert_eq!(attempt(14, 95, 99), Outcome::Fail { level: 14, progress: FULL_PROGRESS });
    }

    #[test]
    fn upgrading_counts_the_base_damage_of_the_weapon() {
        assert_eq!(damage_bonus(26, 0, 0), 0);
        assert!(damage_bonus(26, 0, 15) > stat_bonus(0, 15) + 20, "a crafted weapon gains from its base");
        let (old, new) = (stat_bonus(99, 15), damage_bonus(26, 99, 15));
        assert!(new.abs_diff(old) <= old / 10, "the best weapons stay where they were: {old} vs {new}");
        assert_eq!(damage_bonus(0, 20, 15), stat_bonus(20, 15), "charms have no base");
    }

    #[test]
    fn stat_bonus_is_monotonic() {
        for base in [0u32, 1, 5, 20, 100, 999] {
            assert_eq!(stat_bonus(base, 0), 0);
            for l in 1..=MAX_LEVEL {
                assert!(stat_bonus(base, l) > stat_bonus(base, l - 1), "base {base} level {l}");
            }
            assert_eq!(stat_bonus(base, MAX_LEVEL + 3), stat_bonus(base, MAX_LEVEL));
        }
        assert_eq!(stat_bonus(20, 15), 63);
        assert_eq!(stat_bonus(0, 5), 5);
    }

    #[test]
    fn jumps_grow_at_high_levels() {
        let step = |l: u8| stat_bonus(100, l) - stat_bonus(100, l - 1);
        assert!(step(15) > step(1));
        assert!(step(14) >= step(7));
    }

    #[test]
    fn main_stat_by_slot() {
        assert!(boosts_damage(SLOT_WEAPON));
        assert!(boosts_damage(SLOT_CHARM));
        for s in [SLOT_ARMOR, SLOT_HELMET, SLOT_LEGS, SLOT_BOOTS] {
            assert!(!boosts_damage(s));
        }
        assert_eq!(apply(SLOT_WEAPON, 8, 10, 3, 2), (10 + damage_bonus(8, 10, 2), 3));
        assert_eq!(apply(SLOT_HELMET, 0, 10, 3, 2), (10, 3 + stat_bonus(3, 2)));
        assert_eq!(apply(SLOT_ARMOR, 0, 4, 9, 0), (4, 9));
    }

    #[test]
    fn gold_cost_scales() {
        assert_eq!(gold_cost(0), 25);
        assert_eq!(gold_cost(14), 5625);
        for l in 1..MAX_LEVEL {
            assert!(gold_cost(l) > gold_cost(l - 1));
        }
    }

    #[test]
    fn drop_grade_scales_with_mob_level() {
        assert_eq!(drop_grade(1), Grade::Baixo);
        assert_eq!(drop_grade(10), Grade::Medio);
        assert_eq!(drop_grade(25), Grade::Alto);
        assert_eq!(drop_grade(60), Grade::Altissimo);
        let mut last = Grade::Baixo;
        for l in 0..100 {
            assert!(drop_grade(l) >= last);
            last = drop_grade(l);
        }
    }

    #[test]
    fn elites_drop_more_than_regular_mobs() {
        let count = |elite: bool| {
            let mut s = 1u64;
            (0..10_000)
                .filter_map(|_| {
                    mob_drop(5, elite, || {
                        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                        s >> 33
                    })
                })
                .map(|(_, q)| q)
                .sum::<u32>()
        };
        let (normal, elite) = (count(false), count(true));
        assert!(normal > 0);
        assert!(elite > normal * 4, "normal {normal} elite {elite}");
    }

    #[test]
    fn regular_drop_uses_level_grade() {
        assert_eq!(mob_drop(12, false, || 0), Some((Grade::Medio, 1)));
        assert_eq!(mob_drop(12, false, || 99), None);
        assert_eq!(mob_drop(12, true, || 0), Some((Grade::Alto, 1)));
    }

    #[test]
    fn bosses_always_drop() {
        let d = boss_drops(3);
        assert_eq!(d, vec![(Grade::Baixo, BOSS_DROP_QTY), (Grade::Medio, 1)]);
        assert_eq!(boss_drops(80), vec![(Grade::Altissimo, BOSS_DROP_QTY)]);
    }

    #[test]
    fn combine_goes_up_one_grade() {
        assert_eq!(combine_target(Grade::Baixo), Some(Grade::Medio));
        assert_eq!(combine_target(Grade::Altissimo), None);
        assert_eq!(COMBINE_COST, 3);
    }

    #[test]
    fn plus_names() {
        assert_eq!(plus_name("Espada", 0), "Espada");
        assert_eq!(plus_name("Espada", 7), "Espada +7");
    }
}
