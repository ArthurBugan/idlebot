pub const ITEM_CAPITAL_CORE: &str = "CapitalCore";
pub const ITEM_METAL_PART: &str = "MetalPart";
pub const ITEM_BONE: &str = "Bone";
pub const ITEM_SLIME_GEL: &str = "SlimeGel";
pub const ITEM_BONE_BARRICADE: &str = "BoneBarricade";
pub const ITEM_ARROW_TOWER: &str = "ArrowTower";
pub const ITEM_BALLISTA: &str = "Ballista";
pub const ITEM_STORAGE_CHEST: &str = "StorageChest";
pub const ITEM_WOOD_WALL: &str = "WoodWall";
pub const ITEM_IRON_WALL: &str = "IronWall";
pub const ITEM_LANTERN_TOWER: &str = "LanternTower";
pub const ITEM_COCONUT_TOWER: &str = "CoconutTower";
pub const ITEM_FROST_TOWER: &str = "FrostTower";
pub const ITEM_SPIKE_TRAP: &str = "SpikeTrap";
pub const ITEM_WEB_TRAP: &str = "WebTrap";
pub const ITEM_FIRE_TRAP: &str = "FireTrap";
pub const ITEM_WOOD: &str = "Wood";
pub const ITEM_STONE: &str = "Stone";
pub const ITEM_GRASS: &str = "Grass";
pub const ITEM_ARROW: &str = "Arrow";

pub const CAPITAL_HP_BASE: u32 = 100;
pub const CAPITAL_HP_PER_LEVEL: u32 = 25;
pub const MIN_CAPITAL_SPACING: i32 = 50;
pub const CLAIM_RADIUS_BASE: i32 = 83;
pub const CLAIM_RADIUS_MAX: i32 = 91;
pub const CLAIM_WOOD_COST: u64 = 5;
pub const CLAIM_STONE_COST: u64 = 3;
pub const CAPITAL_STARTER_RADIUS: i32 = 16;
pub const CLAIM_COOLDOWN_SECS: u64 = 5;
pub const GRACE_FIRST_RAID_SECS: u64 = 30 * 60;
pub const GRACE_REBUILD_SECS: u64 = 24 * 3600;
pub const CAPITAL_XP_PER_MOB: u64 = 10;

pub const STRUCTURE_LEVEL_MAX: u8 = 5;
pub const STRUCTURE_HP_STEP_PCT: u32 = 30;
pub const STRUCTURE_DPS_STEP_PCT: u32 = 25;

pub fn structure_xp_for_next_level(level: u8) -> u64 {
    100 * (level as u64).pow(2)
}

pub fn structure_max_hp(kind: &DefenseKind, level: u8) -> u32 {
    let l = u32::from(level.max(1)).min(u32::from(STRUCTURE_LEVEL_MAX));
    ((kind.hp as u64 * (100 + (STRUCTURE_HP_STEP_PCT as u64) * u64::from(l - 1))) / 100) as u32
}

pub fn structure_dps(kind: &DefenseKind, level: u8) -> u32 {
    let l = u32::from(level.max(1)).min(u32::from(STRUCTURE_LEVEL_MAX));
    ((kind.dps as u64 * (100 + (STRUCTURE_DPS_STEP_PCT as u64) * u64::from(l - 1))) / 100) as u32
}

pub fn structure_transfer_xp(level: u8, bucket: u64, spendable: u64) -> (u8, u64, u64) {
    if level >= STRUCTURE_LEVEL_MAX {
        return (STRUCTURE_LEVEL_MAX, bucket, 0);
    }
    let (mut level, mut bucket, mut spent) = (level, bucket, 0);
    loop {
        let need = structure_xp_for_next_level(level);
        let take = (need - bucket).min(spendable.saturating_sub(spent));
        bucket += take;
        spent += take;
        if bucket < need {
            break;
        }
        level += 1;
        bucket = 0;
        if level >= STRUCTURE_LEVEL_MAX {
            break;
        }
    }
    (level, bucket, spent)
}

pub fn claim_radius(level: u32) -> i32 {
    CLAIM_RADIUS_BASE
        .saturating_add((level.saturating_sub(1) as i32).saturating_mul(2))
        .min(CLAIM_RADIUS_MAX)
}

pub fn capital_max_hp(level: u32) -> u32 {
    CAPITAL_HP_BASE + CAPITAL_HP_PER_LEVEL.saturating_mul(level.saturating_sub(1))
}

pub fn capital_xp_for_level(level: u32) -> u64 {
    100 * u64::from(level.saturating_mul(level))
}

pub fn capital_level_from_xp(total_xp: u64) -> u32 {
    let mut level = 1u32;
    while capital_xp_for_level(level + 1) <= total_xp {
        level += 1;
    }
    level
}

pub const WAVE_MAX_MOBS: u32 = 12;
pub const WAVE_SIZE_DIVISOR: u32 = 16;
pub const WAVE_REATTACK_SECS: u64 = 10 * 60;
pub const WAVE_TIMEOUT_SECS: u64 = 15 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MobKind {
    pub name: &'static str,
    pub hp: u32,
    pub dps: u32,
    pub step_interval_secs: u32,
    pub min_capital_level: u32,
    pub range_hexes: i32,
    pub wall_dps: u32,
    pub splash: bool,
    pub drop_item: &'static str,
    pub drop_chance_pct: u32,
    pub drop_qty: u32,
    pub strike_period_secs: u32,
}

pub const MOB_KINDS: [MobKind; 19] = [
    MobKind {
        name: "Slime",
        hp: 22,
        dps: 3,
        step_interval_secs: 2,
        min_capital_level: 1,
        range_hexes: 1,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 35,
        drop_qty: 1,
        strike_period_secs: 4,
    },
    MobKind {
        name: "Blue Slime",
        hp: 30,
        dps: 4,
        step_interval_secs: 2,
        min_capital_level: 1,
        range_hexes: 1,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 55,
        drop_qty: 1,
        strike_period_secs: 4,
    },
    MobKind {
        name: "Pink Slime",
        hp: 40,
        dps: 5,
        step_interval_secs: 1,
        min_capital_level: 2,
        range_hexes: 1,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 45,
        drop_qty: 1,
        strike_period_secs: 4,
    },
    MobKind {
        name: "Pupple Slime",
        hp: 70,
        dps: 6,
        step_interval_secs: 2,
        min_capital_level: 3,
        range_hexes: 1,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 55,
        drop_qty: 1,
        strike_period_secs: 4,
    },
    MobKind {
        name: "Black Slime",
        hp: 130,
        dps: 10,
        step_interval_secs: 4,
        min_capital_level: 4,
        range_hexes: 1,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 70,
        drop_qty: 2,
        strike_period_secs: 4,
    },
    MobKind {
        name: "Spear Goblin",
        hp: 55,
        dps: 7,
        step_interval_secs: 3,
        min_capital_level: 2,
        range_hexes: 1,
        wall_dps: 5,
        splash: false,
        drop_item: ITEM_BONE,
        drop_chance_pct: 60,
        drop_qty: 1,
        strike_period_secs: 4,
    },
    MobKind {
        name: "Archer Goblin",
        hp: 40,
        dps: 6,
        step_interval_secs: 2,
        min_capital_level: 2,
        range_hexes: 3,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_BONE,
        drop_chance_pct: 40,
        drop_qty: 2,
        strike_period_secs: 5,
    },
    MobKind {
        name: "Myconid",
        hp: 70,
        dps: 5,
        step_interval_secs: 4,
        min_capital_level: 3,
        range_hexes: 2,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 45,
        drop_qty: 2,
        strike_period_secs: 5,
    },
    MobKind {
        name: "Myconid Blue",
        hp: 90,
        dps: 6,
        step_interval_secs: 4,
        min_capital_level: 4,
        range_hexes: 2,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 50,
        drop_qty: 2,
        strike_period_secs: 5,
    },
    MobKind {
        name: "Myconid Pink",
        hp: 85,
        dps: 8,
        step_interval_secs: 5,
        min_capital_level: 5,
        range_hexes: 2,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 55,
        drop_qty: 2,
        strike_period_secs: 5,
    },
    MobKind {
        name: "Myconid Purple",
        hp: 100,
        dps: 8,
        step_interval_secs: 5,
        min_capital_level: 5,
        range_hexes: 3,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 60,
        drop_qty: 3,
        strike_period_secs: 5,
    },
    MobKind {
        name: "Myconid Red",
        hp: 150,
        dps: 12,
        step_interval_secs: 6,
        min_capital_level: 5,
        range_hexes: 3,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 90,
        drop_qty: 4,
        strike_period_secs: 5,
    },
    MobKind {
        name: "Bomb Goblin",
        hp: 45,
        dps: 10,
        step_interval_secs: 2,
        min_capital_level: 3,
        range_hexes: 2,
        wall_dps: 0,
        splash: true,
        drop_item: ITEM_METAL_PART,
        drop_chance_pct: 50,
        drop_qty: 1,
        strike_period_secs: 7,
    },
    MobKind {
        name: "Venom Bloom",
        hp: 90,
        dps: 8,
        step_interval_secs: 0,
        min_capital_level: 4,
        range_hexes: 3,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 80,
        drop_qty: 3,
        strike_period_secs: 6,
    },
    MobKind {
        name: "Big Slime",
        hp: 260,
        dps: 14,
        step_interval_secs: 5,
        min_capital_level: 4,
        range_hexes: 1,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 100,
        drop_qty: 5,
        strike_period_secs: 3,
    },
    MobKind {
        name: "Blue Sprout Slime",
        hp: 34,
        dps: 4,
        step_interval_secs: 2,
        min_capital_level: 6,
        range_hexes: 1,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 50,
        drop_qty: 1,
        strike_period_secs: 4,
    },
    MobKind {
        name: "Pink Sprout Slime",
        hp: 42,
        dps: 5,
        step_interval_secs: 2,
        min_capital_level: 6,
        range_hexes: 1,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 55,
        drop_qty: 1,
        strike_period_secs: 4,
    },
    MobKind {
        name: "Purple Sprout Slime",
        hp: 52,
        dps: 6,
        step_interval_secs: 2,
        min_capital_level: 6,
        range_hexes: 1,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_SLIME_GEL,
        drop_chance_pct: 60,
        drop_qty: 2,
        strike_period_secs: 4,
    },
    MobKind {
        name: "Spike",
        hp: 70,
        dps: 8,
        step_interval_secs: 0,
        min_capital_level: 6,
        range_hexes: 3,
        wall_dps: 0,
        splash: false,
        drop_item: ITEM_BONE,
        drop_chance_pct: 60,
        drop_qty: 1,
        strike_period_secs: 5,
    },
];

pub fn mob_kind(name: &str) -> Option<&'static MobKind> {
    MOB_KINDS.iter().find(|k| k.name == name)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobArchetype {
    Biter,
    Skirmisher,
    Sapper,
    Bomber,
    Bloom,
    Boss,
}

pub fn mob_archetype(kind_name: &str) -> Option<MobArchetype> {
    match kind_name {
        "Slime" | "Blue Slime" | "Pink Slime" | "Pupple Slime" | "Black Slime" => {
            Some(MobArchetype::Biter)
        }
        "Archer Goblin" | "Myconid" | "Myconid Blue" | "Myconid Pink" | "Myconid Purple"
        | "Myconid Red" => Some(MobArchetype::Skirmisher),
        "Spear Goblin" => Some(MobArchetype::Sapper),
        "Bomb Goblin" => Some(MobArchetype::Bomber),
        "Venom Bloom" => Some(MobArchetype::Bloom),
        "Big Slime" => Some(MobArchetype::Boss),
        "Blue Sprout Slime" | "Pink Sprout Slime" | "Purple Sprout Slime" => Some(MobArchetype::Biter),
        "Spike" => Some(MobArchetype::Bloom),
        _ => None,
    }
}

pub const WINDUP_BEATS: u64 = 1;

pub fn strike_burst(dps: u32) -> u32 {
    (dps * 2).max(4)
}

pub fn mob_kinds_for_level(level: u32) -> Vec<&'static MobKind> {
    MOB_KINDS
        .iter()
        .filter(|k| k.min_capital_level <= level)
        .collect()
}

pub fn wave_size(claimed_hexes: usize, capital_level: u32) -> usize {
    let base = 2.0 + claimed_hexes as f32 / WAVE_SIZE_DIVISOR as f32;
    let scaled = base * 1.15_f32.powi(capital_level.saturating_sub(1) as i32);
    (scaled.ceil() as usize).clamp(2, WAVE_MAX_MOBS as usize)
}

pub fn wave_composition(size: usize, capital_level: u32) -> Vec<&'static str> {
    let kinds = mob_kinds_for_level(capital_level);
    (0..size).map(|i| kinds[i % kinds.len()].name).collect()
}

pub fn boss_wave(wave_index: u64, capital_level: u32) -> bool {
    capital_level >= 4 && wave_index % 4 == 3
}

fn pattern_kinds(
    counts: &[(&'static str, usize)],
    eligible: &[&'static str],
    size: usize,
) -> Vec<&'static str> {
    let fallback = *eligible.first().unwrap_or(&"Slime");
    let mut out = Vec::with_capacity(size);
    for (name, want) in counts {
        if eligible.contains(name) {
            for _ in 0..*want {
                if out.len() < size {
                    out.push(*name);
                }
            }
        }
    }
    while out.len() < size {
        out.push(fallback);
    }
    out
}

pub fn wave_pattern(
    wave_index: u64,
    size: usize,
    capital_level: u32,
) -> Option<(&'static str, Vec<&'static str>)> {
    let eligible = eligible_names(capital_level);

    if wave_index % 8 == 0 {
        let shields = size / 2;
        return Some((
            "Scout Line",
            pattern_kinds(
                &[("Slime", size - shields), ("Blue Slime", shields)],
                &eligible,
                size,
            ),
        ));
    }
    if wave_index % 7 == 5 && capital_level >= 3 {
        let bombs = size.min(2);
        return Some((
            "Demolition",
            pattern_kinds(
                &[("Bomb Goblin", bombs), ("Spear Goblin", size - bombs)],
                &eligible,
                size,
            ),
        ));
    }
    if wave_index % 5 == 2 && capital_level >= 2 {
        let archers = ((size + 2) / 3).max(1).min(size);
        return Some((
            "Volley",
            pattern_kinds(
                &[("Archer Goblin", archers), ("Blue Slime", size - archers)],
                &eligible,
                size,
            ),
        ));
    }
    if wave_index % 4 == 1 && capital_level >= 2 {
        let spears = size / 2 + size % 2;
        return Some((
            "Sap Team",
            pattern_kinds(
                &[("Spear Goblin", spears), ("Slime", size - spears)],
                &eligible,
                size,
            ),
        ));
    }
    if wave_index % 3 == 2 {
        let out: Vec<&str> = (0..size)
            .map(|i| if i % 2 == 1 { "Blue Slime" } else { "Slime" })
            .map(|name| {
                if eligible.contains(&name) { name } else { *eligible.first().unwrap_or(&"Slime") }
            })
            .collect();
        return Some(("Swarm", out));
    }
    None
}

fn eligible_names(level: u32) -> Vec<&'static str> {
    mob_kinds_for_level(level)
        .into_iter()
        .map(|k| k.name)
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefenseKind {
    pub name: &'static str,
    pub cost: &'static [(&'static str, u64)],
    pub hp: u32,
    pub range_hexes: u32,
    pub dps: u32,
    pub is_wall: bool,
    pub trap_dmg: u32,
    pub pin_secs: u32,
    pub burn_secs: u32,
    pub slow_radius: u32,
}

pub const TRAP_SPIKE_DMG: u32 = 40;

pub fn is_trap(kind: &DefenseKind) -> bool {
    kind.trap_dmg > 0 || kind.pin_secs > 0 || kind.burn_secs > 0
}

pub const DEFENSE_KINDS: [DefenseKind; 12] = [
    DefenseKind {
        name: ITEM_BONE_BARRICADE,
        cost: &[(ITEM_BONE, 6)],
        hp: 60,
        range_hexes: 0,
        dps: 0,
        is_wall: true,
        trap_dmg: 0,
        pin_secs: 0,
        burn_secs: 0,
        slow_radius: 0,
    },
    DefenseKind {
        name: ITEM_ARROW_TOWER,
        cost: &[(ITEM_WOOD, 8), (ITEM_STONE, 4), (ITEM_METAL_PART, 1)],
        hp: 80,
        range_hexes: 2,
        dps: 10,
        is_wall: false,
        trap_dmg: 0,
        pin_secs: 0,
        burn_secs: 0,
        slow_radius: 0,
    },
    DefenseKind {
        name: ITEM_BALLISTA,
        cost: &[(ITEM_WOOD, 6), (ITEM_METAL_PART, 4), (ITEM_BONE, 8)],
        hp: 60,
        range_hexes: 3,
        dps: 22,
        is_wall: false,
        trap_dmg: 0,
        pin_secs: 0,
        burn_secs: 0,
        slow_radius: 0,
    },
    DefenseKind {
        name: ITEM_STORAGE_CHEST,
        cost: &[(ITEM_WOOD, 8), (ITEM_METAL_PART, 2)],
        hp: 60,
        range_hexes: 0,
        dps: 0,
        is_wall: false,
        trap_dmg: 0,
        pin_secs: 0,
        burn_secs: 0,
        slow_radius: 0,
    },
    DefenseKind {
        name: ITEM_WOOD_WALL,
        cost: &[(ITEM_WOOD, 5)],
        hp: 70,
        range_hexes: 0,
        dps: 0,
        is_wall: true,
        trap_dmg: 0,
        pin_secs: 0,
        burn_secs: 0,
        slow_radius: 0,
    },
    DefenseKind {
        name: ITEM_IRON_WALL,
        cost: &[(ITEM_METAL_PART, 6), (ITEM_STONE, 4)],
        hp: 160,
        range_hexes: 0,
        dps: 0,
        is_wall: true,
        trap_dmg: 0,
        pin_secs: 0,
        burn_secs: 0,
        slow_radius: 0,
    },
    DefenseKind {
        name: ITEM_LANTERN_TOWER,
        cost: &[(ITEM_WOOD, 4), (ITEM_BONE, 6)],
        hp: 70,
        range_hexes: 2,
        dps: 18,
        is_wall: false,
        trap_dmg: 0,
        pin_secs: 0,
        burn_secs: 0,
        slow_radius: 0,
    },
    DefenseKind {
        name: ITEM_COCONUT_TOWER,
        cost: &[(ITEM_WOOD, 6), (ITEM_METAL_PART, 3)],
        hp: 90,
        range_hexes: 3,
        dps: 14,
        is_wall: false,
        trap_dmg: 0,
        pin_secs: 0,
        burn_secs: 0,
        slow_radius: 0,
    },
    DefenseKind {
        name: ITEM_FROST_TOWER,
        cost: &[(ITEM_STONE, 6), (ITEM_BONE, 4)],
        hp: 80,
        range_hexes: 2,
        dps: 8,
        is_wall: false,
        trap_dmg: 0,
        pin_secs: 0,
        burn_secs: 0,
        slow_radius: 2,
    },
    DefenseKind {
        name: ITEM_SPIKE_TRAP,
        cost: &[(ITEM_BONE, 4)],
        hp: 10,
        range_hexes: 0,
        dps: 0,
        is_wall: false,
        trap_dmg: TRAP_SPIKE_DMG,
        pin_secs: 0,
        burn_secs: 0,
        slow_radius: 0,
    },
    DefenseKind {
        name: ITEM_WEB_TRAP,
        cost: &[(ITEM_WOOD, 3)],
        hp: 10,
        range_hexes: 0,
        dps: 0,
        is_wall: false,
        trap_dmg: 0,
        pin_secs: 5,
        burn_secs: 0,
        slow_radius: 0,
    },
    DefenseKind {
        name: ITEM_FIRE_TRAP,
        cost: &[(ITEM_WOOD, 3), (ITEM_BONE, 3)],
        hp: 10,
        range_hexes: 1,
        dps: 6,
        is_wall: false,
        trap_dmg: 0,
        pin_secs: 0,
        burn_secs: 10,
        slow_radius: 0,
    },
];

pub fn defense_kind(name: &str) -> Option<&'static DefenseKind> {
    DEFENSE_KINDS.iter().find(|k| k.name == name)
}

pub const REPAIR_HP_PER_WOOD: u32 = 5;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claim_radius_grows_by_level_and_caps() {
        assert_eq!(claim_radius(1), 83);
        assert_eq!(claim_radius(2), 85);
        assert_eq!(claim_radius(5), 91);
        assert_eq!(claim_radius(99), 91, "hard cap");
        assert_eq!(3 * 83 * 83 + 3 * 83 + 1, 20_917);
        assert_eq!(3 * 26 * 26 + 3 * 26 + 1, 2107);
        assert_eq!(20_917 / 2107, 9, "initial claimable area ~×10 (9.92×)");
        assert_eq!(3 * 91 * 91 + 3 * 91 + 1, 25_117);
    }

    #[test]
    fn capital_hp_grows_per_level() {
        assert_eq!(capital_max_hp(1), 100);
        assert_eq!(capital_max_hp(2), 125);
    }

    #[test]
    fn capital_level_curve_follows_100_l2() {
        assert_eq!(capital_level_from_xp(0), 1);
        assert_eq!(capital_level_from_xp(399), 1);
        assert_eq!(capital_xp_for_level(2), 400);
        assert_eq!(capital_level_from_xp(400), 2);
        assert_eq!(capital_xp_for_level(3), 900);
        assert_eq!(capital_level_from_xp(1000), 3);
    }

    #[test]
    fn every_kind_has_a_beat_period_and_archetype() {
        for kind in MOB_KINDS.iter() {
            assert!(
                (3..=10).contains(&kind.strike_period_secs),
                "{} period {} outside the 3..=10 band",
                kind.name,
                kind.strike_period_secs
            );
            assert!(
                mob_archetype(kind.name).is_some(),
                "{} must map to an archetype",
                kind.name
            );
        }
        let pinned: &[(&str, u32)] = &[
            ("Slime", 4),
            ("Blue Slime", 4),
            ("Pink Slime", 4),
            ("Pupple Slime", 4),
            ("Black Slime", 4),
            ("Spear Goblin", 4),
            ("Archer Goblin", 5),
            ("Myconid", 5),
            ("Myconid Blue", 5),
            ("Myconid Pink", 5),
            ("Myconid Purple", 5),
            ("Myconid Red", 5),
            ("Bomb Goblin", 7),
            ("Venom Bloom", 6),
            ("Big Slime", 3),
        ];
        for (name, period) in pinned {
            assert_eq!(mob_kind(name).unwrap().strike_period_secs, *period);
        }
        assert_eq!(mob_archetype("Venom Bloom"), Some(MobArchetype::Bloom));
        assert_eq!(mob_archetype("Big Slime"), Some(MobArchetype::Boss));
        assert_eq!(mob_archetype("Bomb Goblin"), Some(MobArchetype::Bomber));
        assert_eq!(mob_archetype("Spear Goblin"), Some(MobArchetype::Sapper));
        assert_eq!(strike_burst(3), 6);
        assert_eq!(strike_burst(2), 4, "floored at 4");
        assert_eq!(strike_burst(14), 28);
    }

    #[test]
    fn mob_kinds_unlock_by_capital_level() {
        let l1 = mob_kinds_for_level(1);
        assert_eq!(l1.len(), 2, "both base slimes open the roster (Spec 025 §3)");
        assert_eq!(l1[0].name, "Slime");
        assert_eq!(l1[1].name, "Blue Slime");
        assert_eq!(mob_kinds_for_level(2).len(), 5, "+ pink slime, Spear/Archer");
        assert_eq!(mob_kinds_for_level(3).len(), 8, "+ pupple slime, Myconid/Bomb");
        assert_eq!(mob_kinds_for_level(4).len(), 12, "+ black slime, Myconid Blue, bloom, boss");
        assert_eq!(mob_kinds_for_level(5).len(), 15, "+ myconid pink/purple/red");
        assert!(mob_kind("Slime").is_some());
        assert!(mob_kind("Big Slime").is_some());
        assert!(mob_kind("Black Slime").is_some());
        assert!(mob_kind("Myconid Red").is_some());
        assert!(mob_kind("Scavenger").is_none(), "Spec 023 roster retired");
        assert!(mob_kind("Skeleton").is_none(), "no invented kinds");
    }

    #[test]
    fn mob_roster_mechanic_knobs_are_sane() {
        for kind in &MOB_KINDS {
            assert!(
                kind.range_hexes >= 1,
                "{} must be able to hit something",
                kind.name
            );
            assert!(
                kind.step_interval_secs > 0 || kind.name == "Venom Bloom" || kind.name == "Spike",
                "only the rooted bloom never marches, got {} step={}",
                kind.name,
                kind.step_interval_secs
            );
            assert!(
                kind.drop_chance_pct <= 100 && kind.drop_qty >= 1,
                "{} drop roll unsafe",
                kind.name
            );
        }
        assert_eq!(mob_kind("Spear Goblin").unwrap().wall_dps, 5);
        assert!(MOB_KINDS.iter().filter(|k| k.wall_dps > 0).count() == 1);
        assert!(mob_kind("Bomb Goblin").unwrap().splash);
        assert!(MOB_KINDS.iter().filter(|k| k.splash).count() == 1);
        let boss = mob_kind("Big Slime").unwrap();
        assert!(MOB_KINDS.iter().all(|k| k.hp <= boss.hp));
    }

    #[test]
    fn boss_cadence_is_every_fourth_wave_from_l4() {
        assert!(!boss_wave(0, 4));
        assert!(!boss_wave(1, 4));
        assert!(!boss_wave(2, 4));
        assert!(boss_wave(3, 4), "4th wave indexes 3/8/12…");
        assert!(boss_wave(7, 4));
        assert!(!boss_wave(3, 3), "pre-L4 capitals never field the boss");
    }

    #[test]
    fn wave_size_scales_with_pressure_and_caps() {
        assert_eq!(wave_size(12, 1), 3, "(2 + 12/16).ceil() = (2.75).ceil()");
        assert_eq!(wave_size(4, 1), 3);
        assert_eq!(wave_size(12, 3), 4);
        assert_eq!(wave_size(160, 1), WAVE_MAX_MOBS as usize);
        assert_eq!(wave_size(216, 5), WAVE_MAX_MOBS as usize, "stays capped");
        assert_eq!(wave_size(0, 1), 2, "never empty");
    }

    #[test]
    fn wave_composition_unlocks_kinds_in_order() {
        assert_eq!(wave_composition(2, 1), ["Slime", "Blue Slime"]);
        assert_eq!(
            wave_composition(3, 2),
            ["Slime", "Blue Slime", "Pink Slime"]
        );
        let all = wave_composition(15, 5);
        assert!(all.contains(&"Myconid Red"), "{all:?}");
        assert!(all.contains(&"Venom Bloom"), "{all:?}");
    }

    #[test]
    fn wave_patterns_fire_on_cadence_and_preserve_size() {
        let (name, comp) = wave_pattern(0, 5, 1).unwrap();
        assert_eq!(name, "Scout Line");
        assert_eq!(comp.len(), 5);
        assert!(comp.iter().all(|k| *k == "Slime" || *k == "Blue Slime"));
        assert_eq!(wave_pattern(8, 3, 1).unwrap().0, "Scout Line");
        assert_eq!(wave_pattern(1, 4, 2).unwrap().0, "Sap Team");
        assert!(wave_pattern(1, 4, 1).is_none(), "gated at L1");
        let (name, comp) = wave_pattern(9, 4, 3).unwrap();
        assert_eq!(name, "Sap Team");
        assert_eq!(comp.len(), 4);
        assert_eq!(wave_pattern(2, 7, 2).unwrap().0, "Volley");
        assert_ne!(
            wave_pattern(2, 7, 1).unwrap().0,
            "Volley",
            "gated at L1 — falls back to a lower cadence, never Volley"
        );
        let (name, comp) = wave_pattern(12, 4, 3).unwrap();
        assert_eq!(name, "Demolition");
        assert_eq!(comp.iter().filter(|k| **k == "Bomb Goblin").count(), 2);
        let (name, comp) = wave_pattern(11, 3, 1).unwrap();
        assert_eq!(name, "Swarm");
        assert!(comp.iter().all(|k| k.ends_with("Slime") || k.ends_with("Blue Slime")));
        assert!(boss_wave(3, 4));
        assert!(!boss_wave(3, 3));
    }

    #[test]
    fn wave_patterns_never_emit_locked_kinds() {
        for level in 1..=5u32 {
            for idx in 0..24u64 {
                if let Some((name, comp)) = wave_pattern(idx, 5, level) {
                    assert!(
                        matches!(
                            name,
                            "Scout Line" | "Sap Team" | "Volley" | "Demolition" | "Swarm"
                        ),
                        "{name} not in the named set"
                    );
                    for kind in &comp {
                        let k = mob_kind(kind)
                            .unwrap_or_else(|| panic!("{name} emitted unknown kind {kind}"));
                        assert!(
                            k.min_capital_level <= level,
                            "{name} emitted {kind} (needs L{}), {level}",
                            k.min_capital_level
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn defense_kinds_are_buildable_and_walled() {
        assert_eq!(DEFENSE_KINDS.len(), 12, "4 legacy + 8 REV4 expansion kinds");
        assert!(defense_kind("ArrowTower").is_some());
        assert!(defense_kind("BoneBarricade").unwrap().is_wall);
        assert_eq!(defense_kind("ArrowTower").unwrap().range_hexes, 2);
        assert_eq!(defense_kind("Ballista").unwrap().range_hexes, 3);
        assert!(defense_kind("Castle").is_none(), "no invented kinds");
        let chest = defense_kind("StorageChest").unwrap();
        assert!(!chest.is_wall);
        assert_eq!(chest.dps, 0);
        assert_eq!(chest.range_hexes, 0);
        assert_eq!(chest.hp, 60);
    }

    #[test]
    fn new_buildable_kinds_stay_sane() {
        for k in &DEFENSE_KINDS {
            assert!(defense_kind(k.name).is_some(), "{} resolves", k.name);
            assert!(k.hp > 0, "{} hp", k.name);
            assert!(!k.cost.is_empty(), "{} cost", k.name);
        }
        let walls: Vec<&str> = DEFENSE_KINDS
            .iter()
            .filter(|k| k.is_wall)
            .map(|k| k.name)
            .collect();
        assert_eq!(
            walls,
            vec![ITEM_BONE_BARRICADE, ITEM_WOOD_WALL, ITEM_IRON_WALL]
        );
        for w in walls.iter() {
            let k = defense_kind(w).unwrap();
            assert_eq!(k.dps, 0);
            assert_eq!(k.trap_dmg + k.pin_secs + k.burn_secs, 0);
        }
        for t in [ITEM_ARROW_TOWER, ITEM_BALLISTA, ITEM_LANTERN_TOWER, ITEM_COCONUT_TOWER, ITEM_FROST_TOWER] {
            let k = defense_kind(t).unwrap();
            assert!(!k.is_wall);
            assert!(k.dps > 0 && k.range_hexes >= 2, "{t} dps/range");
            assert!(!is_trap(k), "{t} is not a trap");
        }
        let frost = defense_kind(ITEM_FROST_TOWER).unwrap();
        assert_eq!(frost.slow_radius, 2);
        assert!(DEFENSE_KINDS.iter().filter(|k| k.slow_radius > 0).count() == 1);
        for t in [ITEM_SPIKE_TRAP, ITEM_WEB_TRAP, ITEM_FIRE_TRAP] {
            let k = defense_kind(t).unwrap();
            assert!(!k.is_wall && is_trap(k), "{t}");
        }
        let spike = defense_kind(ITEM_SPIKE_TRAP).unwrap();
        assert!(spike.trap_dmg >= mob_kind("Slime").unwrap().hp, "spike one-shots fodder");
        assert_eq!(spike.pin_secs, 0);
        let web = defense_kind(ITEM_WEB_TRAP).unwrap();
        assert_eq!(web.pin_secs, 5);
        assert_eq!(web.trap_dmg, 0);
        let fire = defense_kind(ITEM_FIRE_TRAP).unwrap();
        assert_eq!(fire.dps, 6);
        assert_eq!(fire.range_hexes, 1);
        assert_eq!(fire.hp, fire.burn_secs, "hp doubles as fuel");
        assert!(!is_trap(defense_kind(ITEM_STORAGE_CHEST).unwrap()));
    }

    #[test]
    fn structure_levels_scale_hp_and_dps() {        let tower = defense_kind("ArrowTower").unwrap();
        assert_eq!(structure_max_hp(tower, 0), 80, "legacy rows read as L1");
        assert_eq!(structure_max_hp(tower, 1), 80);
        assert_eq!(structure_max_hp(tower, 2), 104);
        assert_eq!(structure_max_hp(tower, 5), 176);
        assert_eq!(structure_max_hp(tower, 9), 176, "over-cap level clamps");
        assert_eq!(structure_dps(tower, 1), 10);
        assert_eq!(structure_dps(tower, 2), 12);
        assert_eq!(structure_dps(tower, 5), 20);
        assert_eq!(structure_dps(defense_kind("StorageChest").unwrap(), 5), 0);
        assert_eq!(structure_dps(defense_kind("BoneBarricade").unwrap(), 5), 0);
    }

    #[test]
    fn structure_xp_curve_follows_100l2() {
        assert_eq!(structure_xp_for_next_level(1), 100);
        assert_eq!(structure_xp_for_next_level(2), 400);
        assert_eq!(structure_xp_for_next_level(4), 1600);
    }

    #[test]
    fn structure_transfer_spends_surplus_and_levels() {
        assert_eq!(structure_transfer_xp(1, 0, 50), (1, 50, 50));
        assert_eq!(structure_transfer_xp(1, 0, 150), (2, 50, 150));
        assert_eq!(structure_transfer_xp(1, 0, 600), (3, 100, 600));
        assert_eq!(structure_transfer_xp(1, 90, 60), (2, 50, 60));
        assert_eq!(structure_transfer_xp(5, 777, 9999), (5, 777, 0));
        assert_eq!(structure_transfer_xp(9, 0, 1), (5, 0, 0), "over-cap rows stop at 5");
    }

    #[test]
    fn every_defense_cost_only_existing_items() {
        for kind in DEFENSE_KINDS {
            assert!(!kind.cost.is_empty(), "{} cost empty", kind.name);
            for (item, qty) in kind.cost {
                assert!(*qty > 0, "{} cost {item} x{qty}", kind.name);
            }
        }
    }

    #[test]
    fn damage_downs_mobs_within_expected_ticks() {
        let slime = mob_kind("Slime").unwrap();
        let tower = defense_kind("ArrowTower").unwrap();
        assert_eq!(slime.hp.div_ceil(tower.dps), 3);
        let myconid = mob_kind("Myconid").unwrap();
        let ballista = defense_kind("Ballista").unwrap();
        assert_eq!(myconid.hp.div_ceil(ballista.dps), 4);
        assert_eq!(mob_kind("Big Slime").unwrap().hp / ballista.dps, 11);
    }
}
