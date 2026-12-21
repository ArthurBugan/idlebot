
mod mobs;
mod structures;
pub use mobs::*;
pub use structures::*;

pub const ITEM_CAPITAL_CORE: &str = crate::crafting::CAPITAL_CORE;
pub const ITEM_METAL_PART: &str = crate::crafting::METAL_PART;
pub const ITEM_BONE: &str = crate::crafting::BONE;
pub const ITEM_SLIME_GEL: &str = crate::crafting::SLIME_GEL;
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
pub const ITEM_WOOD: &str = crate::crafting::WOOD;
pub const ITEM_STONE: &str = crate::crafting::STONE;
pub const ITEM_GRASS: &str = crate::crafting::GRASS;
pub const ITEM_ARROW: &str = crate::crafting::ARROW;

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

#[cfg(test)]
mod tests;
