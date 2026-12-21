use crate::defense_config::{
    ITEM_ARROW, ITEM_BONE, ITEM_GRASS, ITEM_METAL_PART, ITEM_SLIME_GEL, ITEM_STONE, ITEM_WOOD,
};

use std::sync::OnceLock;

pub fn player_max_hp(level: u32) -> u32 {
    80u32.saturating_add(10u32.saturating_mul(level))
}

pub const PLAYER_REGEN_PER_TICK: u32 = 2;

pub const MOB_AGGRO_SECS: u64 = 20;

pub const ROAMER_XP: u64 = 50;
pub const ROAMER_PACK_MIN: u32 = 2;
pub const ROAMER_PACK_MAX: u32 = 4;
pub const ROAMER_PACK_CAP: u32 = 6;
pub const ROAMER_LIFETIME_SECS: u64 = 300;
pub const ROAMER_SPAWN_PERIOD_SECS: u64 = 60;
pub const ROAMER_MIN_CAPITAL_DIST: i32 = 3;
pub const ROAMER_MAX_PLAYER_DIST: i32 = 20;
pub const ROAMER_WANDER_CADENCE: u32 = 4;
pub const ROAMER_CONTACT_DIST: i32 = 1;

pub const DASH_CD_SECS: u64 = 2;
pub const DASH_TICKS: u64 = 1;
pub const DASH_SPEED_MULT: u32 = 5;
pub const DASH_DURATION_SECS: f32 = 0.2;

pub const PLAYER_KILL_XP_ROAMER: u64 = ROAMER_XP;
pub const ROAMER_BONE_PCT: u64 = 25;
pub const DEATH_RESPAWN_SECS: u64 = 10;
pub const RESPAWN_GRACE_SECS: u64 = 60;

#[derive(Debug, Clone)]
pub struct Weapon {
    pub id: u8,
    pub name: String,
    pub cost: Vec<(&'static str, u32)>,
    pub dmg: u32,
    pub cd_secs: u64,
    pub range_hexes: i32,
    pub ammo: Option<&'static str>,
    pub anim: WeaponAnim,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponAnim {
    Sword,
    Bow,
    Axe,
    Sickle,
    Pickaxe,
    Hoe,
    Shovel,
    Fists,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeaponKindDef {
    pub name: &'static str,
    pub anim: WeaponAnim,
    pub dmg_base: u32,
    pub dmg_step: u32,
    pub cd_secs: u64,
    pub range_hexes: i32,
    pub primary: &'static str,
}

pub const WEA_KINDS: [WeaponKindDef; 7] = [
    WeaponKindDef { name: "Sword", anim: WeaponAnim::Sword, dmg_base: 8, dmg_step: 2, cd_secs: 1, range_hexes: 1, primary: ITEM_BONE },
    WeaponKindDef { name: crate::crafting::AXE, anim: WeaponAnim::Axe, dmg_base: 12, dmg_step: 2, cd_secs: 2, range_hexes: 1, primary: ITEM_WOOD },
    WeaponKindDef { name: crate::crafting::PICKAXE, anim: WeaponAnim::Pickaxe, dmg_base: 9, dmg_step: 2, cd_secs: 2, range_hexes: 1, primary: ITEM_STONE },
    WeaponKindDef { name: crate::crafting::HOE, anim: WeaponAnim::Hoe, dmg_base: 7, dmg_step: 2, cd_secs: 1, range_hexes: 2, primary: ITEM_WOOD },
    WeaponKindDef { name: crate::crafting::SHOVEL, anim: WeaponAnim::Shovel, dmg_base: 9, dmg_step: 2, cd_secs: 2, range_hexes: 1, primary: ITEM_STONE },
    WeaponKindDef { name: "Sickle", anim: WeaponAnim::Sickle, dmg_base: 8, dmg_step: 2, cd_secs: 1, range_hexes: 2, primary: ITEM_GRASS },
    WeaponKindDef { name: "Bow", anim: WeaponAnim::Bow, dmg_base: 6, dmg_step: 2, cd_secs: 2, range_hexes: 3, primary: ITEM_WOOD },
];

pub const WEA_MATERIALS: [(&str, &str); 10] = [
    ("Wood", "1._Wood"),
    ("Copper", "2._Cooper"),
    ("Iron", "3._Iron"),
    ("Gold", "4._Gold"),
    ("Platinum", "5._Platinum"),
    ("Crimson", "6._Crimson"),
    ("Frost", "7._Frost"),
    ("Shadow", "8._Shadow"),
    ("Fairy", "9._Fairy"),
    ("Obsidian", "9._Obsidian"),
];

pub const ARMOR_PIECES: [(&str, u32); 4] =
    [("Helmet", 1), ("Chestplate", 2), ("Leggings", 1), ("Boots", 1)];

pub const ARROW_COST: &[(&str, u32)] = &[(ITEM_WOOD, 2), (ITEM_STONE, 1)];
pub const ARROW_BATCH_CAP: u32 = 32;

fn build_weapons() -> Vec<Weapon> {
    let mut out = vec![Weapon {
        id: 0,
        name: "Fists".to_string(),
        cost: vec![],
        dmg: 4,
        cd_secs: 1,
        range_hexes: 1,
        ammo: None,
        anim: WeaponAnim::Fists,
    }];
    for (kind_i, kind) in WEA_KINDS.iter().enumerate() {
        for (mat_i, (mat_name, _dir)) in WEA_MATERIALS.iter().enumerate() {
            let mut cost: Vec<(&'static str, u32)> = if mat_i == 0 {
                vec![
                    (kind.primary, 2),
                    (ITEM_METAL_PART, 1),
                ]
            } else {
                let t = mat_i as u32;
                vec![
                    (ITEM_METAL_PART, t + 1),
                    (ITEM_BONE, t),
                    (ITEM_SLIME_GEL, 2 * t),
                ]
            };
            let mut ammo = None;
            if kind.anim == WeaponAnim::Bow {
                ammo = Some(ITEM_ARROW);
                cost.push((ITEM_GRASS, mat_i as u32 + 1));
            }
            out.push(Weapon {
                id: (kind_i * 10 + mat_i + 1) as u8,
                name: format!("{mat_name} {}", kind.name),
                cost,
                dmg: kind.dmg_base + kind.dmg_step * mat_i as u32,
                cd_secs: kind.cd_secs,
                range_hexes: kind.range_hexes,
                ammo,
                anim: kind.anim,
            });
        }
    }
    out
}

static WEAPONS_LOCK: OnceLock<Vec<Weapon>> = OnceLock::new();

pub fn weapons() -> &'static [Weapon] {
    WEAPONS_LOCK.get_or_init(build_weapons)
}

static ARMOR_LOCK: OnceLock<Vec<ArmorDef>> = OnceLock::new();

#[derive(Debug, Clone)]
pub struct ArmorDef {
    pub id: u8,
    pub name: String,
    pub cost: Vec<(&'static str, u32)>,
    pub def: u32,
}

fn build_armors() -> Vec<ArmorDef> {
    let mut out = Vec::with_capacity(40);
    for (mat_i, (mat_name, _dir)) in WEA_MATERIALS.iter().enumerate() {
        for (piece_i, (piece, weight)) in ARMOR_PIECES.iter().enumerate() {
            out.push(ArmorDef {
                id: (mat_i * 4 + piece_i) as u8,
                name: format!("{mat_name} {piece}"),
                cost: vec![
                    (ITEM_BONE, 2 * (mat_i as u32 + 1)),
                    (ITEM_STONE, weight * (mat_i as u32 + 1)),
                ],
                def: weight * (mat_i as u32 + 1),
            });
        }
    }
    out
}

pub fn armors() -> &'static [ArmorDef] {
    ARMOR_LOCK.get_or_init(build_armors)
}

pub fn armor(id: u8) -> Option<&'static ArmorDef> {
    armors().get(id as usize)
}

pub const WEAPONS_MATRIX_SIZE: usize = 70;

pub fn weapon(id: u8) -> Option<&'static Weapon> {
    weapons().iter().find(|w| w.id == id)
}

pub fn weapon_shoves(anim: WeaponAnim) -> bool {
    matches!(
        anim,
        WeaponAnim::Axe | WeaponAnim::Pickaxe | WeaponAnim::Shovel
    )
}

pub const DIR_VECS: [(i32, i32); 8] = [
    (10, 0),
    (7, 7),
    (0, 10),
    (-7, 7),
    (-10, 0),
    (-7, -7),
    (0, -10),
    (7, -7),
];

pub fn heading_index(angle_rad: f32) -> i32 {
    const STEP: f32 = std::f32::consts::PI / 4.0;
    let two_pi = std::f32::consts::TAU;
    let a = angle_rad.rem_euclid(two_pi);
    let idx = ((a / STEP).round() as i64).rem_euclid(8);
    idx as i32
}

pub fn heading_allows(vx: f32, vy: f32, dir: i32) -> bool {
    let vec: (i64, i64) = ((vx * 100.0) as i64, (vy * 100.0) as i64);
    let len2 = vec.0 * vec.0 + vec.1 * vec.1;
    if len2 == 0 {
        return false;
    }
    let (dx, dy) = DIR_VECS[(((dir % 8) + 8) % 8) as usize];
    let dlen2 = (dx * dx + dy * dy) as i64;
    let dot = vec.0 * dx as i64 + vec.1 * dy as i64;
    if dot <= 0 {
        return false;
    }
    (dot as u64).pow(2) >= (len2 as u64).saturating_mul(dlen2 as u64) / 4
}

pub fn roamer_wander_dir(mob_id: u64, now: u64, q: i32, r: i32) -> usize {
    let seed = mob_id
        .wrapping_mul(2654435761)
        ^ now.wrapping_mul(977)
        ^ (q as u64).wrapping_mul(7)
        ^ (r as u64).wrapping_mul(13);
    (seed % 6) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_hp_grows_ten_per_level() {
        assert_eq!(player_max_hp(1), 90);
        assert_eq!(player_max_hp(0), 80, "L0 fallback floors at base");
        assert_eq!(player_max_hp(5), 130);
        assert_eq!(player_max_hp(u32::MAX), u32::MAX, "saturating at top");
    }

    #[test]
    fn weapon_table_matches_the_spec_sheet() {
        assert_eq!(weapon(0).unwrap().name, "Fists");
        assert_eq!(weapon(0).unwrap().dmg, 4);
        let fist = weapon(0).unwrap();
        assert_eq!(fist.cost.len(), 0);
        let bow = weapons()
            .iter()
            .find(|w| w.name == "Wood Bow")
            .expect("bow tier");
        assert_eq!(bow.dmg, 6);
        assert_eq!(bow.cd_secs, 2);
        assert_eq!(bow.range_hexes, 3);
        assert_eq!(
            bow.cost,
            vec![(ITEM_WOOD, 2), (ITEM_METAL_PART, 1), (ITEM_GRASS, 1)]
        );
        assert_eq!(bow.ammo, Some(ITEM_ARROW));
        for w in weapons() {
            assert!(w.cd_secs >= 1);
            assert!(w.range_hexes >= 1);
            if w.ammo.is_some() {
                assert_eq!(w.anim, WeaponAnim::Bow, "only bow tiers carry ammo");
            }
        }
        let axe = weapons().iter().find(|w| w.name == "Obsidian Axe").unwrap();
        assert_eq!(axe.anim, WeaponAnim::Axe);
        assert_eq!(axe.dmg, 12 + 2 * 9);
        assert_eq!(axe.cd_secs, 2);
        let sickle = weapons().iter().find(|w| w.name == "Gold Sickle").unwrap();
        assert_eq!(sickle.anim, WeaponAnim::Sickle);
        assert_eq!(sickle.range_hexes, 2);
        assert_eq!(sickle.dmg, 8 + 2 * 3);
        assert_eq!(weapons().len(), 71);
        assert_eq!(
            WEAPONS_MATRIX_SIZE,
            7 * WEA_MATERIALS.len()
        );
    }

    #[test]
    fn armor_table_grants_flat_defense() {
        assert_eq!(armors().len(), 40);
        let wood_set: u32 = armors()[..4].iter().map(|a| a.def).sum();
        assert_eq!(wood_set, 5);
        let obsi_chest = armors().iter().find(|a| a.name == "Obsidian Chestplate").unwrap();
        assert_eq!(obsi_chest.def, 20);
        let names: std::collections::HashSet<&String> = armors().iter().map(|a| &a.name).collect();
        assert_eq!(names.len(), 40);
        for a in armors() {
            assert!(!a.cost.is_empty());
            assert!(a.def >= 1);
        }
    }

    #[test]
    fn arrow_recipes_and_batches_are_bounded() {
        assert_eq!(ARROW_COST, &[(ITEM_WOOD, 2), (ITEM_STONE, 1)]);
        assert!(ARROW_BATCH_CAP >= 10, "the UI crafts ×10 per press");
        let (worst_wood, worst_stone) = (
            ARROW_COST[0].1 * ARROW_BATCH_CAP,
            ARROW_COST[1].1 * ARROW_BATCH_CAP,
        );
        assert_eq!(worst_wood, 64);
        assert_eq!(worst_stone, 32);
    }

    #[test]
    fn heading_arc_is_a_120_cone() {
        assert!(heading_allows(10.0, 0.0, 0));
        assert!(heading_allows(1.0, 1.0, 0), "NE is 45° < 60° off east");
        assert!(!heading_allows(0.0, 10.0, 0), "north is 90° off east");
        assert!(!heading_allows(-10.0, 0.0, 0), "behind is out");
        assert!(!heading_allows(1.0, 2.5, 0), "68° > 60° half-angle");
        assert!(!heading_allows(0.0, 0.0, 0));
    }

    #[test]
    fn heading_index_wraps_clockwise_and_back() {
        assert_eq!(heading_index(0.0), 0);
        assert_eq!(heading_index(std::f32::consts::PI / 4.0), 1);
        assert_eq!(heading_index(std::f32::consts::FRAC_PI_2), 2);
        assert_eq!(heading_index(-std::f32::consts::FRAC_PI_2), 6);
        assert_eq!(heading_index(-3.0 * std::f32::consts::PI / 4.0), 5);
        assert_eq!(heading_index(9.0 * std::f32::consts::PI), 4, "full spins wrap");
    }

    #[test]
    fn roamer_wander_is_deterministic_and_bounded() {
        for mob_id in [1u64, 42, 12345] {
            for now in [10u64, 999] {
                let d = roamer_wander_dir(mob_id, now, 3, -2);
                assert!(d < 6, "a hex has 6 neighbors");
                assert_eq!(
                    d,
                    roamer_wander_dir(mob_id, now, 3, -2),
                    "same inputs same step"
                );
            }
        }
        let set: std::collections::HashSet<i64> =
            (0..64u64).map(|t| roamer_wander_dir(7, t, 0, 0) as i64).collect();
        assert!(set.len() >= 2, "64 ticks should remap at least two dirs");
    }
}
