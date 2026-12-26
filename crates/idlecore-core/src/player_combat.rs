use crate::crafting::ARROW;

use std::sync::OnceLock;

pub fn player_max_hp(level: u32) -> u32 {
    80u32.saturating_add(10u32.saturating_mul(level))
}

pub const PLAYER_REGEN_PER_TICK: u32 = 2;

pub const MOB_AGGRO_SECS: u64 = 20;

pub const DASH_CD_SECS: u64 = 2;
pub const DASH_TICKS: u64 = 1;
pub const DASH_SPEED_MULT: u32 = 5;
pub const DASH_DURATION_SECS: f32 = 0.2;

pub const DEATH_RESPAWN_SECS: u64 = 10;
pub const RESPAWN_GRACE_SECS: u64 = 60;

#[derive(Debug, Clone)]
pub struct Weapon {
    pub id: u8,
    pub name: String,
    pub dmg: u32,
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
    pub range_hexes: i32,
}

pub const WEA_KINDS: [WeaponKindDef; 7] = [
    WeaponKindDef { name: "Sword", anim: WeaponAnim::Sword, dmg_base: 8, dmg_step: 2, range_hexes: 1 },
    WeaponKindDef { name: crate::crafting::AXE, anim: WeaponAnim::Axe, dmg_base: 12, dmg_step: 2, range_hexes: 1 },
    WeaponKindDef { name: crate::crafting::PICKAXE, anim: WeaponAnim::Pickaxe, dmg_base: 9, dmg_step: 2, range_hexes: 1 },
    WeaponKindDef { name: crate::crafting::HOE, anim: WeaponAnim::Hoe, dmg_base: 7, dmg_step: 2, range_hexes: 2 },
    WeaponKindDef { name: crate::crafting::SHOVEL, anim: WeaponAnim::Shovel, dmg_base: 9, dmg_step: 2, range_hexes: 1 },
    WeaponKindDef { name: "Sickle", anim: WeaponAnim::Sickle, dmg_base: 8, dmg_step: 2, range_hexes: 2 },
    WeaponKindDef { name: "Bow", anim: WeaponAnim::Bow, dmg_base: 6, dmg_step: 2, range_hexes: 3 },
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

fn build_weapons() -> Vec<Weapon> {
    let mut out = vec![Weapon {
        id: 0,
        name: "Fists".to_string(),
        dmg: 4,
        range_hexes: 1,
        ammo: None,
        anim: WeaponAnim::Fists,
    }];
    for (kind_i, kind) in WEA_KINDS.iter().enumerate() {
        for (mat_i, (mat_name, _dir)) in WEA_MATERIALS.iter().enumerate() {
            let ammo = (kind.anim == WeaponAnim::Bow).then_some(ARROW);
            out.push(Weapon {
                id: (kind_i * 10 + mat_i + 1) as u8,
                name: format!("{mat_name} {}", kind.name),
                dmg: kind.dmg_base + kind.dmg_step * mat_i as u32,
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
    pub name: String,
    pub def: u32,
}

fn build_armors() -> Vec<ArmorDef> {
    let mut out = Vec::with_capacity(40);
    for (mat_i, (mat_name, _dir)) in WEA_MATERIALS.iter().enumerate() {
        for (piece, weight) in ARMOR_PIECES.iter() {
            out.push(ArmorDef {
                name: format!("{mat_name} {piece}"),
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

pub fn weapon(id: u8) -> Option<&'static Weapon> {
    weapons().iter().find(|w| w.id == id)
}

pub fn heading_index(angle_rad: f32) -> i32 {
    const STEP: f32 = std::f32::consts::PI / 4.0;
    let two_pi = std::f32::consts::TAU;
    let a = angle_rad.rem_euclid(two_pi);
    let idx = ((a / STEP).round() as i64).rem_euclid(8);
    idx as i32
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
        let bow = weapons()
            .iter()
            .find(|w| w.name == "Wood Bow")
            .expect("bow tier");
        assert_eq!(bow.dmg, 6);
        assert_eq!(bow.range_hexes, 3);
        assert_eq!(bow.ammo, Some(ARROW));
        for w in weapons() {
            assert!(w.range_hexes >= 1);
            if w.ammo.is_some() {
                assert_eq!(w.anim, WeaponAnim::Bow, "only bow tiers carry ammo");
            }
        }
        let axe = weapons().iter().find(|w| w.name == "Obsidian Axe").unwrap();
        assert_eq!(axe.anim, WeaponAnim::Axe);
        assert_eq!(axe.dmg, 12 + 2 * 9);
        let sickle = weapons().iter().find(|w| w.name == "Gold Sickle").unwrap();
        assert_eq!(sickle.anim, WeaponAnim::Sickle);
        assert_eq!(sickle.range_hexes, 2);
        assert_eq!(sickle.dmg, 8 + 2 * 3);
        assert_eq!(weapons().len(), 1 + WEA_KINDS.len() * WEA_MATERIALS.len());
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
            assert!(a.def >= 1);
        }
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
}
