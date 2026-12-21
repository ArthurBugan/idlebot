use super::*;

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

pub(super) fn pattern_kinds(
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

pub(super) fn eligible_names(level: u32) -> Vec<&'static str> {
    mob_kinds_for_level(level)
        .into_iter()
        .map(|k| k.name)
        .collect()
}
