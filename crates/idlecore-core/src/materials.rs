use crate::action_combat::{self as ac, GearRoll, Roller, SLOT_WEAPON};
use crate::player_combat::{weapon, WeaponAnim, ARMOR_PIECES, WEA_MATERIALS};

pub const CRAFT_LEVELS: [u32; 10] = [1, 8, 18, 30, 36, 42, 47, 52, 56, 60];
pub const LEATHER_LEVEL: u32 = 3;
pub const SMITH_NEEDS: [u32; 10] = [0, 0, 5, 12, 18, 24, 30, 36, 42, 48];

pub const CHILL_MS: u64 = 2000;
pub const CHILL_SPEED: f64 = 0.6;
pub const BOSS_CHILL_SPEED: f64 = 0.85;
pub const LEECH_PCT: u32 = 4;
pub const LEECH_MAX_PCT: u32 = 3;
pub const EXECUTE_BELOW_PCT: u32 = 30;
pub const EXECUTE_MULT: f32 = 1.3;
pub const BREATH_PER_HIT: f32 = 3.0;
pub const SHATTER_PCT: u32 = 15;
pub const SHATTER_MULT: f32 = 1.6;

pub fn index_of(name: &str) -> Option<usize> {
    let word = name.split_whitespace().next()?;
    WEA_MATERIALS.iter().position(|m| m.0 == word)
}

pub fn craft_level(name: &str) -> u32 {
    index_of(name).map_or(LEATHER_LEVEL, |i| CRAFT_LEVELS[i])
}

pub fn armor_bonus(base: &str) -> u32 {
    let Some(mat) = index_of(base) else { return 0 };
    let weight = ARMOR_PIECES.iter().find(|p| base.ends_with(p.0)).map_or(0, |p| p.1);
    (mat as u32 * weight).div_ceil(2)
}

pub fn craft_rarity(smith_level: u32, roll: u64) -> u8 {
    let l = u64::from(smith_level.min(crate::professions::MAX_LEVEL));
    let (legendary, epic, rare) = (l / 5, 5 + l * 2, 80 + l * 7);
    match roll % 1000 {
        r if r < legendary => ac::RARITY_LEGENDARY,
        r if r < legendary + epic => ac::RARITY_EPIC,
        r if r < legendary + epic + rare => ac::RARITY_RARE,
        _ => ac::RARITY_COMMON,
    }
}

pub fn craft_gear(r: &mut Roller, slot: u8, weapon_id: u8, base: &str, min_def: u32, smith_level: u32) -> GearRoll {
    let rarity = craft_rarity(smith_level, r.next());
    let level = craft_level(base);
    let mut g = ac::stat_gear(r, slot, base, level, rarity);
    g.weapon_id = weapon_id;
    if slot != SLOT_WEAPON {
        g.def = g.def.max(min_def);
    }
    g
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Leech,
    Chill,
    Execute,
    Breath,
    Shatter,
}

impl Effect {
    pub fn describe(self) -> String {
        match self {
            Effect::Leech => format!("Carmesim: cura {LEECH_PCT}% do dano causado"),
            Effect::Chill => format!("Gelo: deixa o inimigo lento por {} s", CHILL_MS / 1000),
            Effect::Execute => format!("Sombra: +{:.0}% de dano em inimigos com pouca vida", (EXECUTE_MULT - 1.0) * 100.0),
            Effect::Breath => format!("Fada: recupera {BREATH_PER_HIT:.0} de fôlego por golpe"),
            Effect::Shatter => format!("Obsidiana: {SHATTER_PCT}% de chance de +{:.0}% de dano", (SHATTER_MULT - 1.0) * 100.0),
        }
    }
}

pub fn effect_of(weapon_id: u8) -> Option<Effect> {
    let material = usize::from(weapon_id.checked_sub(1)?) % WEA_MATERIALS.len();
    match WEA_MATERIALS[material].0 {
        "Crimson" => Some(Effect::Leech),
        "Frost" => Some(Effect::Chill),
        "Shadow" => Some(Effect::Execute),
        "Fairy" => Some(Effect::Breath),
        "Obsidian" => Some(Effect::Shatter),
        _ => None,
    }
}

pub fn effect_mult(effect: Option<Effect>, hp: u32, max_hp: u32, roll: u32) -> f32 {
    match effect {
        Some(Effect::Execute) if u64::from(hp) * 100 <= u64::from(max_hp) * u64::from(EXECUTE_BELOW_PCT) => EXECUTE_MULT,
        Some(Effect::Shatter) if roll % 100 < SHATTER_PCT => SHATTER_MULT,
        _ => 1.0,
    }
}

pub fn leech(damage: u32, max_hp: u32) -> u32 {
    (damage * LEECH_PCT / 100).clamp(1, (max_hp * LEECH_MAX_PCT / 100).max(1))
}

pub fn chilled_speed(slow_until_ms: u64, now_ms: u64, boss: bool) -> f64 {
    if slow_until_ms <= now_ms {
        1.0
    } else if boss {
        BOSS_CHILL_SPEED
    } else {
        CHILL_SPEED
    }
}

pub fn tool_tier(owned: impl Iterator<Item = u8>, kind: WeaponAnim) -> Option<u8> {
    owned.filter(|id| *id != 0 && weapon(*id).is_some_and(|w| w.anim == kind)).map(|id| (id - 1) % WEA_MATERIALS.len() as u8).max()
}

pub fn chop_power(axe: Option<u8>) -> u8 {
    match axe {
        None => 1,
        Some(0 | 1) => 2,
        Some(_) => 3,
    }
}

pub fn extra_pct(tier: Option<u8>) -> u64 {
    tier.map_or(0, |t| u64::from(t) * 10)
}

pub fn extra_unit(tier: Option<u8>, roll: u64) -> u32 {
    u32::from(roll % 100 < extra_pct(tier))
}

pub fn effort_mult(tier: Option<u8>) -> f32 {
    1.0 - 0.05 * f32::from(tier.unwrap_or(0))
}

pub fn reap_pct(sickle: Option<u8>) -> u64 {
    sickle.map_or(0, |t| 25 + u64::from(t) * 8)
}

pub fn furrows(hoe: Option<u8>) -> usize {
    match hoe {
        None => 0,
        Some(0 | 1) => 1,
        Some(2 | 3) => 2,
        Some(4..=6) => 3,
        Some(_) => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action_combat::{SLOT_ARMOR, RARITY_COMMON, RARITY_LEGENDARY};

    #[test]
    fn better_materials_need_more_level_and_smithing() {
        assert!(CRAFT_LEVELS.windows(2).all(|w| w[0] < w[1]));
        assert!(SMITH_NEEDS.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(craft_level("Obsidian Sword"), 60);
        assert_eq!(craft_level("Leather Boots"), LEATHER_LEVEL);
    }

    #[test]
    fn crafted_gear_follows_its_material() {
        let mut last = 0;
        for (i, m) in WEA_MATERIALS.iter().enumerate() {
            let g = craft_gear(&mut Roller::new(3), SLOT_WEAPON, i as u8 + 1, &format!("{} Sword", m.0), 0, 0);
            assert_eq!(g.item_level, CRAFT_LEVELS[i]);
            assert!(g.dmg > last || g.rarity != RARITY_COMMON, "{}", m.0);
            last = g.dmg;
        }
        let chest = craft_gear(&mut Roller::new(3), SLOT_ARMOR, 0, "Gold Chestplate", 11, 0);
        assert!(chest.def >= 17 && chest.hp > 0, "{chest:?}");
    }

    #[test]
    fn smithing_raises_the_chance_of_rare_pieces() {
        let rare = |level| (0..1000).filter(|r| craft_rarity(level, *r) != RARITY_COMMON).count();
        assert!(rare(1) < 120 && rare(25) > rare(1) && rare(50) > rare(25));
        assert!((0..1000).all(|r| craft_rarity(1, r) != RARITY_LEGENDARY));
        assert_eq!((0..1000).filter(|r| craft_rarity(50, *r) == RARITY_LEGENDARY).count(), 10);
    }

    #[test]
    fn armor_material_adds_defense() {
        assert_eq!(armor_bonus("Wood Chestplate"), 0);
        assert_eq!(armor_bonus("Leather Chestplate"), 0);
        assert_eq!(armor_bonus("Obsidian Chestplate"), 9);
        assert!(armor_bonus("Obsidian Boots") > armor_bonus("Copper Boots"));
    }

    #[test]
    fn only_special_materials_have_an_effect() {
        let of = |name: &str| effect_of(crate::player_combat::weapons().iter().find(|w| w.name == name).unwrap().id);
        assert_eq!(of("Fists"), None);
        assert_eq!(of("Platinum Sword"), None);
        assert_eq!(of("Crimson Axe"), Some(Effect::Leech));
        assert_eq!(of("Frost Sickle"), Some(Effect::Chill));
        assert_eq!(of("Shadow Bow"), Some(Effect::Execute));
        assert_eq!(of("Fairy Hoe"), Some(Effect::Breath));
        assert_eq!(of("Obsidian Shovel"), Some(Effect::Shatter));
    }

    #[test]
    fn effects_change_damage_only_when_they_should() {
        assert_eq!(effect_mult(Some(Effect::Execute), 30, 100, 0), EXECUTE_MULT);
        assert_eq!(effect_mult(Some(Effect::Execute), 31, 100, 0), 1.0);
        assert_eq!(effect_mult(Some(Effect::Shatter), 100, 100, 14), SHATTER_MULT);
        assert_eq!(effect_mult(Some(Effect::Shatter), 100, 100, 15), 1.0);
        assert_eq!(effect_mult(None, 1, 100, 0), 1.0);
    }

    #[test]
    fn leech_heals_a_little_and_is_capped() {
        assert_eq!(leech(5, 200), 1);
        assert_eq!(leech(100, 1000), 4);
        assert_eq!(leech(10_000, 1000), 30);
    }

    #[test]
    fn chill_wears_off_and_bosses_resist() {
        assert_eq!(chilled_speed(1000, 1000, false), 1.0);
        assert_eq!(chilled_speed(1001, 1000, false), CHILL_SPEED);
        assert!(chilled_speed(1001, 1000, true) > CHILL_SPEED);
    }

    #[test]
    fn tools_get_better_with_their_material() {
        assert_eq!(tool_tier([1, 11, 14, 21].into_iter(), WeaponAnim::Axe), Some(3));
        assert_eq!(tool_tier([0, 1].into_iter(), WeaponAnim::Axe), None);
        assert_eq!((chop_power(None), chop_power(Some(0)), chop_power(Some(3))), (1, 2, 3));
        assert_eq!((extra_unit(None, 0), extra_unit(Some(0), 0), extra_unit(Some(9), 89), extra_unit(Some(9), 90)), (0, 0, 1, 0));
        assert!(effort_mult(Some(9)) > 0.5 && effort_mult(Some(9)) < effort_mult(Some(1)));
        assert!(reap_pct(None) == 0 && reap_pct(Some(9)) <= 100 && reap_pct(Some(1)) > reap_pct(Some(0)));
        assert_eq!((furrows(None), furrows(Some(0)), furrows(Some(3)), furrows(Some(9))), (0, 1, 2, 4));
    }
}
