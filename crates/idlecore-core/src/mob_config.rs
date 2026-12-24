#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MobKind {
    pub name: &'static str,
    pub hp: u32,
    pub dps: u32,
    pub step_interval_secs: u32,
}

const fn mob(name: &'static str, hp: u32, dps: u32, step_interval_secs: u32) -> MobKind {
    MobKind { name, hp, dps, step_interval_secs }
}

pub const MOB_KINDS: [MobKind; 27] = [
    mob("Slime", 22, 3, 2),
    mob("Blue Slime", 30, 4, 2),
    mob("Pink Slime", 40, 5, 1),
    mob("Pupple Slime", 70, 6, 2),
    mob("Black Slime", 130, 10, 4),
    mob("Spear Goblin", 55, 7, 3),
    mob("Archer Goblin", 40, 6, 2),
    mob("Myconid", 70, 5, 4),
    mob("Myconid Blue", 90, 6, 4),
    mob("Myconid Pink", 85, 8, 5),
    mob("Myconid Purple", 100, 8, 5),
    mob("Myconid Red", 150, 12, 6),
    mob("Bomb Goblin", 45, 10, 2),
    mob("Venom Bloom", 90, 8, 0),
    mob("Big Slime", 260, 14, 5),
    mob("Giant Slime", 200, 12, 5),
    mob("Blue Sprout Slime", 34, 4, 2),
    mob("Pink Sprout Slime", 42, 5, 2),
    mob("Purple Sprout Slime", 52, 6, 2),
    mob("Spike", 70, 8, 0),
    mob("Wolf", 48, 7, 1),
    mob("Boar", 85, 9, 2),
    mob("Hippo", 170, 12, 3),
    mob("Crow", 28, 5, 1),
    mob("Pirate", 75, 9, 2),
    mob("Goblin Shaman", 55, 6, 2),
    mob("Golden Slime", 60, 1, 1),
];

pub fn mob_kind(name: &str) -> Option<&'static MobKind> {
    MOB_KINDS.iter().find(|k| k.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_are_found_by_name() {
        for k in &MOB_KINDS {
            assert_eq!(mob_kind(k.name), Some(k));
        }
        assert!(mob_kind("Skeleton").is_none());
    }

    #[test]
    fn only_plants_stay_rooted_and_the_colossal_slime_is_the_toughest() {
        let boss = mob_kind("Big Slime").unwrap();
        for k in &MOB_KINDS {
            assert_eq!(k.step_interval_secs == 0, ["Venom Bloom", "Spike"].contains(&k.name), "{}", k.name);
            assert!(k.hp <= boss.hp && k.dps > 0, "{}", k.name);
        }
    }
}
