use crate::player_combat::{WeaponAnim, ARMOR_PIECES, WEA_KINDS, WEA_MATERIALS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Shape {
    None = 0,
    Circle = 1,
    Cone = 2,
    Line = 3,
    Ring = 4,
    Donut = 5,
    Cross = 6,
}

impl Shape {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Shape::Circle,
            2 => Shape::Cone,
            3 => Shape::Line,
            4 => Shape::Ring,
            5 => Shape::Donut,
            6 => Shape::Cross,
            _ => Shape::None,
        }
    }
}

pub fn shape_hits(
    shape: Shape,
    origin: (f64, f64),
    aim: (f64, f64),
    size: f32,
    width: f32,
    p: (f64, f64),
    pad: f32,
) -> bool {
    let size = size as f64;
    let pad = pad as f64;
    match shape {
        Shape::None => false,
        Shape::Circle => dist(aim, p) <= size + pad,
        Shape::Ring => dist(origin, p) <= size + pad,
        Shape::Cone => {
            let d = dist(origin, p);
            if d > size + pad {
                return false;
            }
            if d <= pad.max(1.0) {
                return true;
            }
            let dir = unit(origin, aim);
            let to = ((p.0 - origin.0) / d, (p.1 - origin.1) / d);
            let cos = dir.0 * to.0 + dir.1 * to.1;
            let half = (width as f64).to_radians() + (pad / d).atan();
            cos >= half.min(std::f64::consts::PI).cos()
        }
        Shape::Donut => (width as f64 + pad..=size + pad).contains(&dist(origin, p)),
        Shape::Cross => {
            let dir = unit(origin, aim);
            let rel = (p.0 - origin.0, p.1 - origin.1);
            let along = (rel.0 * dir.0 + rel.1 * dir.1).abs();
            let across = (rel.0 * -dir.1 + rel.1 * dir.0).abs();
            along.max(across) <= size + pad && along.min(across) <= width as f64 / 2.0 + pad
        }
        Shape::Line => {
            let dir = unit(origin, aim);
            let rel = (p.0 - origin.0, p.1 - origin.1);
            let along = rel.0 * dir.0 + rel.1 * dir.1;
            let across = (rel.0 * -dir.1 + rel.1 * dir.0).abs();
            along >= -pad && along <= size + pad && across <= width as f64 / 2.0 + pad
        }
    }
}

pub fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

pub fn unit(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = (dx * dx + dy * dy).sqrt();
    if l < 1e-6 {
        (1.0, 0.0)
    } else {
        (dx / l, dy / l)
    }
}

pub const PLAYER_RADIUS: f32 = 0.5;
pub const MOB_RADIUS: f32 = 1.4;

pub const AI_IDLE: u8 = 0;
pub const AI_CHASE: u8 = 1;
pub const AI_WINDUP: u8 = 2;
pub const AI_RECOVER: u8 = 3;
pub const AI_NOTICE: u8 = 4;
pub const AI_STAGGER: u8 = 5;
pub const NOTICE_MS: u64 = 450;
pub const FLINCH_MS: u64 = 220;
pub const POISE_BREAK_MS: u64 = 700;
pub const PUNISH_MULT: f32 = 1.5;
pub const AIM_TRACK_PCT: u64 = 40;
pub const ELITE_RECOVER_PCT: u64 = 60;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MobAttack {
    pub shape: Shape,
    pub size: f32,
    pub width: f32,
    pub windup_ms: u64,
    pub recover_ms: u64,
    pub dmg_mult: f32,
    pub trigger_range: f32,
    pub lunge: bool,
    pub at_target: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MobProfile {
    pub speed: f32,
    pub aggro_radius: f32,
    pub leash: f32,
    pub keep_away: f32,
    pub attack: MobAttack,
    pub interruptible: bool,
    pub rooted: bool,
}

const SLAM: MobAttack = MobAttack {
    shape: Shape::Circle,
    size: 3.0,
    width: 0.0,
    windup_ms: 1100,
    recover_ms: 900,
    dmg_mult: 1.4,
    trigger_range: 4.2,
    lunge: false,
    at_target: false,
};

pub const GIANT_SLIME: &str = "Giant Slime";
pub const GOLDEN_SLIME: &str = "Golden Slime";

pub fn is_colossal(kind: &str) -> bool {
    matches!(kind, "Big Slime" | GIANT_SLIME)
}

pub fn mob_profile(kind: &str) -> MobProfile {
    let base = MobProfile {
        speed: 6.0,
        aggro_radius: 22.0,
        leash: 60.0,
        keep_away: 0.0,
        attack: SLAM,
        interruptible: true,
        rooted: false,
    };
    match kind {
        "Spear Goblin" => MobProfile {
            speed: 7.5,
            attack: MobAttack {
                shape: Shape::Line,
                size: 9.5,
                width: 2.2,
                windup_ms: 1050,
                recover_ms: 1000,
                dmg_mult: 1.8,
                trigger_range: 8.0,
                lunge: true,
                at_target: false,
            },
            ..base
        },
        "Archer Goblin" => MobProfile {
            speed: 6.5,
            aggro_radius: 26.0,
            keep_away: 11.0,
            attack: MobAttack {
                shape: Shape::Line,
                size: 22.0,
                width: 1.4,
                windup_ms: 1200,
                recover_ms: 900,
                dmg_mult: 1.4,
                trigger_range: 18.0,
                lunge: false,
                at_target: false,
            },
            ..base
        },
        "Bomb Goblin" => MobProfile {
            speed: 6.0,
            aggro_radius: 26.0,
            keep_away: 9.0,
            attack: MobAttack {
                shape: Shape::Circle,
                size: 4.2,
                width: 0.0,
                windup_ms: 1500,
                recover_ms: 1000,
                dmg_mult: 1.6,
                trigger_range: 15.0,
                lunge: false,
                at_target: true,
            },
            ..base
        },
        k if k.starts_with("Myconid") => MobProfile {
            speed: 5.0,
            attack: MobAttack {
                shape: Shape::Cone,
                size: 6.0,
                width: 40.0,
                windup_ms: 1100,
                recover_ms: 900,
                dmg_mult: 1.5,
                trigger_range: 5.0,
                lunge: false,
                at_target: false,
            },
            ..base
        },
        "Venom Bloom" => MobProfile {
            speed: 0.0,
            aggro_radius: 12.0,
            leash: 26.0,
            rooted: true,
            attack: MobAttack {
                shape: Shape::Ring,
                size: 6.5,
                width: 0.0,
                windup_ms: 1300,
                recover_ms: 1300,
                dmg_mult: 1.5,
                trigger_range: 6.5,
                lunge: false,
                at_target: false,
            },
            ..base
        },
        "Big Slime" => MobProfile {
            speed: 4.5,
            aggro_radius: 26.0,
            leash: 80.0,
            interruptible: false,
            attack: MobAttack {
                shape: Shape::Circle,
                size: 5.5,
                width: 0.0,
                windup_ms: 1400,
                recover_ms: 1100,
                dmg_mult: 2.0,
                trigger_range: 6.5,
                lunge: false,
                at_target: true,
            },
            ..base
        },
        GIANT_SLIME => {
            let big = mob_profile("Big Slime");
            MobProfile { leash: 60.0, attack: MobAttack { size: 4.4, dmg_mult: 1.7, trigger_range: 5.4, ..big.attack }, ..big }
        }
        k if k.ends_with("Sprout Slime") => MobProfile {
            speed: 7.0,
            attack: MobAttack {
                shape: Shape::Circle,
                size: 3.6,
                width: 0.0,
                windup_ms: 1000,
                recover_ms: 800,
                dmg_mult: 1.3,
                trigger_range: 7.0,
                lunge: true,
                at_target: true,
            },
            ..base
        },
        "Spike" => MobProfile {
            speed: 0.0,
            aggro_radius: 18.0,
            leash: 30.0,
            rooted: true,
            attack: MobAttack {
                shape: Shape::Line,
                size: 16.0,
                width: 1.4,
                windup_ms: 1100,
                recover_ms: 1200,
                dmg_mult: 1.4,
                trigger_range: 14.0,
                lunge: false,
                at_target: false,
            },
            ..base
        },
        "Wolf" => MobProfile {
            speed: 8.0,
            aggro_radius: 25.0,
            attack: MobAttack { shape: Shape::Line, size: 7.5, width: 2.0, windup_ms: 1000, recover_ms: 900, dmg_mult: 1.4, trigger_range: 6.5, lunge: true, at_target: false },
            ..base
        },
        "Crow" => MobProfile {
            speed: 8.2,
            aggro_radius: 26.0,
            attack: MobAttack { shape: Shape::Circle, size: 2.4, width: 0.0, windup_ms: 1000, recover_ms: 1200, dmg_mult: 1.3, trigger_range: 9.0, lunge: true, at_target: true },
            ..base
        },
        "Pirate" => MobProfile {
            speed: 7.2,
            attack: MobAttack { shape: Shape::Cone, size: 5.4, width: 65.0, windup_ms: 1000, recover_ms: 850, dmg_mult: 1.6, trigger_range: 4.6, lunge: false, at_target: false },
            ..base
        },
        "Boar" => MobProfile {
            speed: 6.0,
            attack: MobAttack { shape: Shape::Line, size: 14.0, width: 2.8, windup_ms: 1250, recover_ms: 1700, dmg_mult: 2.0, trigger_range: 12.0, lunge: true, at_target: false },
            ..base
        },
        "Hippo" => MobProfile {
            speed: 4.8,
            aggro_radius: 16.0,
            leash: 40.0,
            interruptible: false,
            attack: MobAttack { shape: Shape::Line, size: 11.0, width: 4.4, windup_ms: 1500, recover_ms: 1900, dmg_mult: 2.2, trigger_range: 9.0, lunge: true, at_target: false },
            ..base
        },
        "Goblin Shaman" => MobProfile {
            speed: 5.8,
            aggro_radius: 26.0,
            keep_away: 11.0,
            attack: MobAttack { shape: Shape::Circle, size: 3.4, width: 0.0, windup_ms: 1400, recover_ms: 1400, dmg_mult: 1.3, trigger_range: 15.0, lunge: false, at_target: true },
            ..base
        },
        GOLDEN_SLIME => MobProfile { speed: 8.3, aggro_radius: 20.0, leash: 90.0, ..base },
        _ => base,
    }
}

pub fn slam_center(origin: (f64, f64), toward: (f64, f64), size: f32) -> (f64, f64) {
    let d = dist(origin, toward);
    let reach = (size as f64 * 0.6).min(d);
    let u = unit(origin, toward);
    (origin.0 + u.0 * reach, origin.1 + u.1 * reach)
}

pub fn enraged_attack(a: MobAttack) -> MobAttack {
    MobAttack {
        size: a.size * 1.3,
        windup_ms: a.windup_ms * 8 / 10,
        recover_ms: a.recover_ms * 8 / 10,
        ..a
    }
}

pub const ELITE_HP_MULT: u32 = 3;
pub const MAX_ATTACKERS_PER_PLAYER: usize = 3;
pub const ELITE_DMG_MULT: f32 = 1.3;
pub fn mob_hp_for_level(base_hp: u32, level: u32, elite: bool) -> u32 {
    let scaled = base_hp as f32 * (1.0 + 0.2 * level.saturating_sub(1) as f32);
    let hp = scaled.round() as u32;
    if elite {
        hp * ELITE_HP_MULT
    } else {
        hp
    }
}

pub const ROAM_DENSITY: usize = 4;
pub const ROAM_COUNT_RADIUS: f64 = 110.0;
pub const ROAM_REST_SECS: u64 = 180;
pub const ROAM_SPAWN_MIN: f64 = 45.0;
pub const ROAM_SPAWN_MAX: f64 = 85.0;
pub const ROAM_DESPAWN_RADIUS: f64 = 200.0;
pub const ELITE_CHANCE_PCT: u64 = 8;
pub const GIANT_CHANCE_PCT: u64 = 2;
pub const GOLDEN_CHANCE_PCT: u64 = 2;
pub const GOLDEN_GOLD_MULT: u64 = 15;
pub const PACK_CHANCE_PCT: u64 = 35;

pub fn biome_roster(biome: crate::earth::Biome) -> &'static [&'static str] {
    use crate::earth::Biome::*;
    match biome {
        Forest => &["Myconid", "Myconid", "Myconid Blue", "Slime", "Venom Bloom", "Spear Goblin", "Pink Sprout Slime", "Wolf", "Boar", "Goblin Shaman"],
        Taiga => &["Myconid", "Myconid Blue", "Blue Sprout Slime", "Spike", "Venom Bloom", "Spear Goblin", "Wolf", "Wolf", "Crow", "Goblin Shaman"],
        Rainforest => &["Myconid Pink", "Myconid Red", "Venom Bloom", "Pink Slime", "Myconid Purple", "Purple Sprout Slime", "Pink Sprout Slime", "Hippo", "Boar", "Goblin Shaman"],
        Desert => &["Bomb Goblin", "Archer Goblin", "Black Slime", "Spike", "Spike", "Spear Goblin", "Pirate", "Pirate", "Crow"],
        Mountain => &["Spike", "Pupple Slime", "Blue Sprout Slime", "Archer Goblin", "Spear Goblin", "Spike", "Crow", "Wolf", "Goblin Shaman"],
        Tundra | PolarIce => &["Blue Sprout Slime", "Blue Sprout Slime", "Pupple Slime", "Blue Slime", "Archer Goblin", "Spike", "Wolf", "Crow"],
        City => &["Spear Goblin", "Archer Goblin", "Bomb Goblin", "Black Slime", "Spike", "Pirate", "Goblin Shaman"],
        _ => &["Slime", "Slime", "Blue Slime", "Spear Goblin", "Archer Goblin", "Pink Slime", "Pink Sprout Slime", "Blue Sprout Slime", "Boar", "Crow"],
    }
}

pub fn biome_packs(biome: crate::earth::Biome) -> &'static [&'static [&'static str]] {
    use crate::earth::Biome::*;
    match biome {
        Forest => &[&["Spear Goblin", "Spear Goblin", "Archer Goblin"], &["Myconid", "Myconid", "Myconid Blue"], &["Wolf", "Wolf", "Wolf"], &["Spear Goblin", "Spear Goblin", "Goblin Shaman"]],
        Taiga => &[&["Spear Goblin", "Spear Goblin", "Archer Goblin", "Archer Goblin"], &["Myconid Blue", "Myconid Blue", "Myconid"], &["Wolf", "Wolf", "Wolf"], &["Spear Goblin", "Spear Goblin", "Goblin Shaman"]],
        Rainforest => &[&["Myconid Red", "Myconid Pink", "Myconid Purple"], &["Pink Slime", "Purple Sprout Slime", "Pink Sprout Slime"], &["Boar", "Boar", "Goblin Shaman"], &["Hippo", "Hippo"]],
        Desert => &[&["Spear Goblin", "Spear Goblin", "Bomb Goblin"], &["Black Slime", "Archer Goblin", "Archer Goblin"], &["Pirate", "Pirate", "Pirate"], &["Pirate", "Pirate", "Archer Goblin"]],
        Mountain => &[&["Spear Goblin", "Spear Goblin", "Archer Goblin"], &["Pupple Slime", "Blue Sprout Slime", "Blue Sprout Slime"], &["Spear Goblin", "Spear Goblin", "Goblin Shaman"], &["Crow", "Crow", "Crow"]],
        Tundra | PolarIce => &[&["Pupple Slime", "Blue Slime", "Blue Slime", "Blue Sprout Slime"], &["Spear Goblin", "Archer Goblin", "Archer Goblin"], &["Wolf", "Wolf", "Wolf", "Wolf"]],
        City => &[&["Spear Goblin", "Spear Goblin", "Archer Goblin", "Bomb Goblin"], &["Black Slime", "Bomb Goblin"], &["Pirate", "Pirate", "Pirate"], &["Spear Goblin", "Spear Goblin", "Goblin Shaman"]],
        _ => &[&["Spear Goblin", "Archer Goblin"], &["Pink Slime", "Slime", "Blue Slime"], &["Boar", "Boar"]],
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponClass {
    Arc,
    Thrust,
    Ranged,
    Reap,
}

pub fn strike_angle(raw: f32) -> Option<f32> {
    use std::f32::consts::{PI, TAU};
    raw.is_finite().then(|| (raw + PI).rem_euclid(TAU) - PI)
}

pub fn weapon_class(anim: WeaponAnim) -> WeaponClass {
    match anim {
        WeaponAnim::Bow => WeaponClass::Ranged,
        WeaponAnim::Sickle => WeaponClass::Reap,
        WeaponAnim::Hoe | WeaponAnim::Pickaxe => WeaponClass::Thrust,
        _ => WeaponClass::Arc,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing {
    pub shape: Shape,
    pub size: f32,
    pub width: f32,
    pub dmg_mult: f32,
    pub knockback: f32,
    pub recovery_ms: u64,
    pub commit_ms: u64,
    pub staggers: bool,
    pub single_target: bool,
}

pub const COMBO_WINDOW_MS: u64 = 600;
pub const COMBO_LEN: u8 = 3;

pub fn is_heavy(anim: WeaponAnim) -> bool {
    matches!(anim, WeaponAnim::Axe | WeaponAnim::Pickaxe | WeaponAnim::Shovel)
}

#[allow(clippy::too_many_arguments)]
const fn hit(shape: Shape, size: f32, width: f32, dmg_mult: f32, knockback: f32, recovery_ms: u64, commit_ms: u64) -> Swing {
    Swing { shape, size, width, dmg_mult, knockback, recovery_ms, commit_ms, staggers: false, single_target: false }
}

const fn last(sw: Swing) -> Swing {
    Swing { staggers: true, ..sw }
}

pub fn weapon_swing(anim: WeaponAnim, step: u8) -> Swing {
    use Shape::{Cone, Line, Ring};
    let (normal, finisher) = match anim {
        WeaponAnim::Axe => (hit(Cone, 5.0, 70.0, 1.0, 2.0, 420, 220), last(hit(Ring, 6.0, 0.0, 1.9, 8.0, 720, 380))),
        WeaponAnim::Shovel => (hit(Cone, 4.8, 90.0, 1.0, 3.0, 400, 210), last(hit(Cone, 5.6, 110.0, 1.6, 10.0, 680, 340))),
        WeaponAnim::Pickaxe => (hit(Line, 6.2, 1.8, 1.05, 2.0, 430, 230), last(hit(Line, 8.0, 3.0, 2.2, 7.0, 740, 380))),
        WeaponAnim::Hoe => (hit(Line, 7.4, 1.6, 0.95, 1.0, 320, 170), last(hit(Line, 9.6, 2.2, 1.7, -4.5, 520, 260))),
        WeaponAnim::Sickle => (hit(Cone, 6.2, 70.0, 0.95, 1.0, 310, 160), last(hit(Ring, 6.8, 0.0, 1.6, 4.0, 540, 260))),
        WeaponAnim::Bow => (
            Swing { single_target: true, ..hit(Line, 24.0, 1.3, 1.0, 0.8, 513, 216) },
            last(hit(Line, 24.0, 2.0, 1.6, 4.0, 756, 297)),
        ),
        WeaponAnim::Fists => (hit(Cone, 3.8, 50.0, 0.85, 0.8, 220, 110), last(hit(Cone, 4.2, 60.0, 2.0, 5.0, 420, 210))),
        _ => (hit(Cone, 4.6, 60.0, 1.0, 1.0, 300, 160), last(hit(Line, 7.4, 2.6, 1.8, 5.0, 500, 260))),
    };
    if step >= COMBO_LEN - 1 { finisher } else { normal }
}

pub const SPECIAL_CD_MS: u64 = 6000;
pub fn special_swing(class: WeaponClass) -> Swing {
    match class {
        WeaponClass::Ranged => Swing {
            shape: Shape::Cone,
            size: 22.0,
            width: 25.0,
            dmg_mult: 1.6,
            knockback: 5.0,
            recovery_ms: 500,
            commit_ms: 300,
            staggers: true,
            single_target: false,
        },
        _ => Swing {
            shape: Shape::Ring,
            size: 7.5,
            width: 0.0,
            dmg_mult: 2.5,
            knockback: 7.0,
            recovery_ms: 550,
            commit_ms: 380,
            staggers: true,
            single_target: false,
        },
    }
}
pub const SPECIAL_IFRAME_MS: u64 = 300;

pub const DODGE_IFRAME_MS: u64 = 400;
pub const DODGE_CD_MS: u64 = 750;

pub fn next_combo_step(stored: u8, combo_until_ms: u64, now_ms: u64) -> u8 {
    if now_ms <= combo_until_ms && stored + 1 < COMBO_LEN {
        stored + 1
    } else {
        0
    }
}

pub fn hit_damage(weapon_dmg: u32, gear_dmg: u32, mult: f32, crit: bool) -> u32 {
    let base = (weapon_dmg + gear_dmg) as f32 * mult;
    let d = if crit { base * 2.0 } else { base };
    (d.round() as u32).max(1)
}

pub const ARMOR_LOOK_MATERIALS: [&str; 11] =
    ["Leather", "Wood", "Copper", "Iron", "Gold", "Platinum", "Crimson", "Frost", "Shadow", "Fairy", "Obsidian"];

pub fn armor_material(base: &str) -> Option<u8> {
    let word = base.split_whitespace().next()?;
    ARMOR_LOOK_MATERIALS.iter().position(|m| *m == word).map(|i| i as u8)
}

pub fn armor_look_shift(slot: u8) -> Option<u32> {
    match slot {
        SLOT_HELMET => Some(0),
        SLOT_ARMOR => Some(8),
        SLOT_LEGS => Some(16),
        SLOT_BOOTS => Some(24),
        _ => None,
    }
}

pub fn armor_look_part(packed: u32, slot: u8) -> Option<u8> {
    let shift = armor_look_shift(slot)?;
    let v = (packed >> shift) & 0xff;
    (v > 0).then(|| (v - 1) as u8)
}

pub const SLOT_WEAPON: u8 = 0;
pub const SLOT_ARMOR: u8 = 1;
pub const SLOT_CHARM: u8 = 2;
pub const SLOT_HELMET: u8 = 3;
pub const SLOT_LEGS: u8 = 4;
pub const SLOT_BOOTS: u8 = 5;
pub const EQUIP_SLOTS: [u8; 6] = [SLOT_WEAPON, SLOT_HELMET, SLOT_ARMOR, SLOT_LEGS, SLOT_BOOTS, SLOT_CHARM];

pub fn slot_name(slot: u8) -> &'static str {
    match slot {
        SLOT_WEAPON => "Arma",
        SLOT_HELMET => "Capacete",
        SLOT_ARMOR => "Peitoral",
        SLOT_LEGS => "Calças",
        SLOT_BOOTS => "Botas",
        _ => "Amuleto",
    }
}

pub fn armor_slot(base: &str) -> u8 {
    if base.ends_with("Helmet") {
        SLOT_HELMET
    } else if base.ends_with("Leggings") {
        SLOT_LEGS
    } else if base.ends_with("Boots") {
        SLOT_BOOTS
    } else {
        SLOT_ARMOR
    }
}

pub fn is_armor_slot(slot: u8) -> bool {
    matches!(slot, SLOT_ARMOR | SLOT_HELMET | SLOT_LEGS | SLOT_BOOTS)
}

pub const RARITY_COMMON: u8 = 0;
pub const RARITY_RARE: u8 = 1;
pub const RARITY_EPIC: u8 = 2;
pub const RARITY_LEGENDARY: u8 = 3;

pub fn rarity_name(r: u8) -> &'static str {
    match r {
        RARITY_RARE => "Rare",
        RARITY_EPIC => "Epic",
        RARITY_LEGENDARY => "Legendary",
        _ => "Common",
    }
}

pub fn rarity_color(r: u8) -> [f32; 3] {
    match r {
        RARITY_RARE => [0.30, 0.62, 1.0],
        RARITY_EPIC => [0.72, 0.36, 1.0],
        RARITY_LEGENDARY => [1.0, 0.64, 0.12],
        _ => [0.86, 0.86, 0.86],
    }
}

fn rarity_mult(r: u8) -> f32 {
    match r {
        RARITY_RARE => 1.4,
        RARITY_EPIC => 1.9,
        RARITY_LEGENDARY => 2.6,
        _ => 1.0,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GearRoll {
    pub slot: u8,
    pub weapon_id: u8,
    pub base: String,
    pub name: String,
    pub rarity: u8,
    pub item_level: u32,
    pub dmg: u32,
    pub def: u32,
    pub hp: u32,
    pub crit_pct: u32,
}

pub struct Roller(u64);
impl Roller {
    pub fn new(seed: u64) -> Self {
        Roller(seed)
    }
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            0
        } else {
            self.next() % n
        }
    }
}

pub fn roll_rarity(r: &mut Roller, luck: u32) -> u8 {
    let roll = r.below(1000) as u32;
    let shift = luck * 120;
    let legendary = 20 + luck * 40;
    let epic = 120 + shift;
    let rare = 400 + shift;
    if roll < legendary {
        RARITY_LEGENDARY
    } else if roll < legendary + epic {
        RARITY_EPIC
    } else if roll < legendary + epic + rare {
        RARITY_RARE
    } else {
        RARITY_COMMON
    }
}

pub fn roll_gear(r: &mut Roller, item_level: u32, luck: u32) -> GearRoll {
    let ilvl = item_level.max(1);
    let rarity = roll_rarity(r, luck);
    let mat = ((ilvl / 3) + rarity as u32 + r.below(2) as u32).min(WEA_MATERIALS.len() as u32 - 1) as usize;
    let slot_roll = r.below(100);
    let slot = if slot_roll < 45 {
        SLOT_WEAPON
    } else if slot_roll < 85 {
        SLOT_ARMOR
    } else {
        SLOT_CHARM
    };
    let (base, weapon_id) = match slot {
        SLOT_WEAPON => {
            let kind = r.below(WEA_KINDS.len() as u64) as usize;
            (format!("{} {}", WEA_MATERIALS[mat].0, WEA_KINDS[kind].name), (kind * WEA_MATERIALS.len() + mat + 1) as u8)
        }
        SLOT_ARMOR => {
            let piece = r.below(ARMOR_PIECES.len() as u64) as usize;
            (format!("{} {}", WEA_MATERIALS[mat].0, ARMOR_PIECES[piece].0), 0)
        }
        _ => ("Charm".to_string(), 0),
    };
    let slot = if slot == SLOT_ARMOR { armor_slot(&base) } else { slot };
    GearRoll { weapon_id, ..stat_gear(r, slot, &base, ilvl, rarity) }
}

pub fn stat_gear(r: &mut Roller, slot: u8, base: &str, ilvl: u32, rarity: u8) -> GearRoll {
    let m = rarity_mult(rarity);
    let mut g = GearRoll {
        slot,
        weapon_id: 0,
        base: base.to_string(),
        name: base.to_string(),
        rarity,
        item_level: ilvl,
        dmg: 0,
        def: 0,
        hp: 0,
        crit_pct: 0,
    };
    match slot {
        SLOT_WEAPON => {
            g.dmg = ((2.0 + ilvl as f32 * 0.6) * m).round() as u32;
            g.crit_pct = if rarity >= RARITY_RARE { 3 + r.below(4 + 3 * rarity as u64) as u32 } else { 0 };
        }
        SLOT_CHARM => {
            g.dmg = ((1.0 + ilvl as f32 * 0.25) * m).round() as u32;
            g.crit_pct = 5 + r.below(6 + 4 * rarity as u64) as u32;
        }
        _ => {
            let weight = ARMOR_PIECES.iter().find(|p| base.ends_with(p.0)).map_or(1, |p| p.1);
            g.def = ((weight as f32 * (1.0 + ilvl as f32 * 0.25)) * m).round() as u32 + crate::materials::armor_bonus(base);
            g.hp = ((5.0 + ilvl as f32 * 2.0) * m).round() as u32;
        }
    }
    if rarity >= RARITY_EPIC {
        g.name = format!("{base} {}", crate::powers::MARKS[r.below(crate::powers::MARKS.len() as u64) as usize].suffix);
    }
    g
}

pub fn gear_score(dmg: u32, def: u32, hp: u32, crit_pct: u32) -> u32 {
    dmg * 10 + def * 8 + hp * 2 + crit_pct * 6
}

pub const GEAR_DROP_PCT: u64 = 30;
pub const DROP_LOCK_SECS: u64 = 20;
pub const DROP_LIFETIME_SECS: u64 = 180;
pub const PICKUP_RADIUS: f64 = 2.5;
pub const GEAR_BAG_CAP: usize = 20;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn armor_pieces_get_their_own_slots() {
        assert_eq!(armor_slot("Iron Helmet"), SLOT_HELMET);
        assert_eq!(armor_slot("Gold Chestplate"), SLOT_ARMOR);
        assert_eq!(armor_slot("Wood Leggings"), SLOT_LEGS);
        assert_eq!(armor_slot("Iron Boots"), SLOT_BOOTS);
        let mut r = Roller::new(7);
        for _ in 0..400 {
            let g = roll_gear(&mut r, 5, 1);
            if g.slot != SLOT_WEAPON && g.slot != SLOT_CHARM {
                assert!(is_armor_slot(g.slot));
                assert_eq!(g.slot, armor_slot(&g.base), "{}", g.base);
            }
        }
    }

    #[test]
    fn shapes_hit_what_they_cover() {
        let o = (0.0, 0.0);
        let east = (10.0, 0.0);
        assert!(shape_hits(Shape::Circle, o, east, 3.0, 0.0, (11.0, 1.0), 0.0));
        assert!(!shape_hits(Shape::Circle, o, east, 3.0, 0.0, (0.0, 0.0), 0.0));
        assert!(shape_hits(Shape::Ring, o, east, 5.0, 0.0, (-3.0, 3.0), 0.0));
        assert!(shape_hits(Shape::Cone, o, east, 6.0, 45.0, (4.0, 2.0), 0.0));
        assert!(!shape_hits(Shape::Cone, o, east, 6.0, 45.0, (-4.0, 0.0), 0.0));
        assert!(!shape_hits(Shape::Cone, o, east, 6.0, 45.0, (2.0, 4.0), 0.0));
        assert!(shape_hits(Shape::Line, o, east, 10.0, 2.0, (8.0, 0.9), 0.0));
        assert!(!shape_hits(Shape::Line, o, east, 10.0, 2.0, (8.0, 1.5), 0.0));
        assert!(!shape_hits(Shape::Line, o, east, 10.0, 2.0, (12.0, 0.0), 0.0));
        assert!(shape_hits(Shape::Line, o, east, 10.0, 2.0, (8.0, 1.5), 0.6));
        assert!(!shape_hits(Shape::Donut, o, east, 10.0, 4.0, (0.0, 4.2), 0.5));
        assert!(shape_hits(Shape::Donut, o, east, 10.0, 4.0, (0.0, 7.0), 0.5));
        assert!(!shape_hits(Shape::Donut, o, east, 10.0, 4.0, (0.0, 11.0), 0.5));
        for arm in [(8.0, 0.5), (-8.0, 0.5), (0.5, 8.0), (0.5, -8.0)] {
            assert!(shape_hits(Shape::Cross, o, east, 10.0, 2.0, arm, 0.0), "{arm:?}");
        }
        assert!(!shape_hits(Shape::Cross, o, east, 10.0, 2.0, (5.0, 5.0), 0.5));
        for v in 0..=6 {
            assert_eq!(Shape::from_u8(v) as u8, v);
        }
    }

    #[test]
    fn combo_chains_then_resets() {
        assert_eq!(next_combo_step(0, 1000, 900), 1);
        assert_eq!(next_combo_step(1, 1000, 900), 2);
        assert_eq!(next_combo_step(2, 1000, 900), 0, "finisher wraps");
        assert_eq!(next_combo_step(1, 1000, 1001), 0, "window lapsed");
    }

    const KINDS: [WeaponAnim; 8] =
        [WeaponAnim::Fists, WeaponAnim::Sword, WeaponAnim::Axe, WeaponAnim::Pickaxe, WeaponAnim::Hoe, WeaponAnim::Shovel, WeaponAnim::Sickle, WeaponAnim::Bow];

    #[test]
    fn every_weapon_fights_its_own_way() {
        for (i, a) in KINDS.iter().enumerate() {
            let (one, end) = (weapon_swing(*a, 0), weapon_swing(*a, 2));
            assert_eq!(one, weapon_swing(*a, 1));
            assert!(end.staggers && !one.staggers && end.dmg_mult > one.dmg_mult && end.recovery_ms > one.recovery_ms);
            for b in &KINDS[i + 1..] {
                assert_ne!((one.shape, one.size as u32, one.recovery_ms), (weapon_swing(*b, 0).shape, weapon_swing(*b, 0).size as u32, weapon_swing(*b, 0).recovery_ms), "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn heavy_weapons_are_slower_and_push_farther() {
        let (heavy, light): (Vec<_>, Vec<_>) = KINDS.into_iter().filter(|k| *k != WeaponAnim::Bow).partition(|k| is_heavy(*k));
        assert_eq!(heavy.len(), 3);
        for h in &heavy {
            for l in &light {
                for step in [0, 2] {
                    assert!(weapon_swing(*h, step).knockback > weapon_swing(*l, step).knockback && weapon_swing(*h, step).recovery_ms > weapon_swing(*l, step).recovery_ms);
                }
            }
        }
    }

    #[test]
    fn no_weapon_leaves_the_others_behind() {
        let per_sec = |a: WeaponAnim, base: f32| {
            let s: Vec<Swing> = (0..3).map(|i| weapon_swing(a, i)).collect();
            base * s.iter().map(|w| w.dmg_mult).sum::<f32>() / s.iter().map(|w| w.recovery_ms).sum::<u64>() as f32
        };
        let dps: Vec<f32> = crate::player_combat::WEA_KINDS.iter().map(|k| per_sec(k.anim, (k.dmg_base + 5 * k.dmg_step) as f32)).collect();
        let (lo, hi) = (dps.iter().copied().fold(f32::MAX, f32::min), dps.iter().copied().fold(0.0, f32::max));
        assert!(hi / lo < 2.0, "{dps:?}");
    }

    #[test]
    fn the_sickle_reaches_farther_than_the_sword() {
        let (sword, sickle) = (weapon_swing(WeaponAnim::Sword, 0), weapon_swing(WeaponAnim::Sickle, 0));
        assert!(sickle.size > sword.size + 1.0 && sickle.width > sword.width);
    }

    #[test]
    fn made_up_packs_use_real_mobs_with_a_fighter_in_front() {
        use crate::earth::Biome::*;
        for b in [Forest, Taiga, Rainforest, Desert, Tundra, Mountain, City, Grassland, Grass, PolarIce] {
            assert!(!biome_packs(b).is_empty());
            for p in biome_packs(b) {
                assert!((2..=4).contains(&p.len()));
                assert!(p.iter().all(|k| crate::mob_config::mob_kind(k).is_some() && !mob_profile(k).rooted));
                assert_eq!(mob_profile(p[0]).keep_away, 0.0, "{p:?}");
            }
        }
    }

    #[test]
    fn new_enemies_live_in_the_wild_and_the_golden_one_is_only_a_lucky_find() {
        use crate::earth::Biome::*;
        let wild: Vec<&str> = [Forest, Taiga, Rainforest, Desert, Tundra, Mountain, City, Grassland].into_iter().flat_map(|b| biome_roster(b).iter().copied()).collect();
        for k in ["Wolf", "Boar", "Hippo", "Crow", "Pirate", "Goblin Shaman"] {
            assert!(wild.contains(&k), "{k}");
        }
        assert!(!wild.contains(&GOLDEN_SLIME) && !wild.contains(&GIANT_SLIME));
        assert!(GIANT_CHANCE_PCT + GOLDEN_CHANCE_PCT + PACK_CHANCE_PCT < 50);
    }

    #[test]
    fn a_strike_direction_is_kept_inside_one_turn() {
        use std::f32::consts::{PI, TAU};
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(strike_angle(bad), None);
        }
        for a in [0.0, 1.2, -1.2, 3.0, -3.0] {
            assert!((strike_angle(a).unwrap() - a).abs() < 1e-5);
            assert!((strike_angle(a + TAU).unwrap() - a).abs() < 1e-5);
        }
        assert!(strike_angle(1.0e9).unwrap().abs() <= PI);
    }

    #[test]
    fn the_giant_slime_is_a_smaller_colossus() {
        assert!(is_colossal(GIANT_SLIME) && is_colossal("Big Slime") && !is_colossal("Slime"));
        assert!(mob_profile(GIANT_SLIME).attack.size < mob_profile("Big Slime").attack.size);
        assert!(!mob_profile(GIANT_SLIME).interruptible);
    }

    #[test]
    fn every_roster_kind_is_a_real_mob() {
        use crate::earth::Biome::*;
        for b in [Forest, Taiga, Rainforest, Desert, Tundra, Mountain, City, Grassland, Grass] {
            for k in biome_roster(b) {
                assert!(crate::mob_config::mob_kind(k).is_some(), "{k}");
            }
        }
    }

    #[test]
    fn gear_rolls_are_valid_and_rarity_scales() {
        let mut r = Roller::new(42);
        let mut seen = [0u32; 4];
        for _ in 0..4000 {
            let g = roll_gear(&mut r, 5, 0);
            seen[g.rarity as usize] += 1;
            assert!(!g.name.is_empty());
            match g.slot {
                SLOT_WEAPON => {
                    let w = crate::player_combat::weapon(g.weapon_id).expect("ladder weapon");
                    assert_eq!(w.name, g.base);
                    assert!(g.dmg > 0);
                }
                s if is_armor_slot(s) => assert!(g.def > 0 && g.hp > 0),
                _ => assert!(g.crit_pct > 0),
            }
        }
        assert!(seen[0] > seen[1] && seen[1] > seen[2] && seen[2] > seen[3] && seen[3] > 0, "{seen:?}");
        let mut lucky = [0u32; 4];
        for _ in 0..4000 {
            lucky[roll_gear(&mut r, 5, 2).rarity as usize] += 1;
        }
        assert!(lucky[3] > seen[3] * 2, "bosses roll rarer: {lucky:?} vs {seen:?}");
    }

    #[test]
    fn profiles_have_sane_windows() {
        for k in crate::mob_config::MOB_KINDS.iter() {
            let p = mob_profile(k.name);
            assert!(p.attack.windup_ms >= 1000, "{} must be dodgeable", k.name);
            assert!(p.attack.trigger_range > 0.0);
            assert!(p.speed < 10.0, "{} must be slower than a walking player", k.name);
        }
    }
}
