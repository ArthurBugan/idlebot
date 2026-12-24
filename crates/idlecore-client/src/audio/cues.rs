use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Surface {
    Grass,
    Dirt,
    Sand,
    Snow,
    Stone,
}

impl Surface {
    pub fn of_biome(biome: Option<Biome>) -> Surface {
        match biome {
            Some(Biome::Forest | Biome::Rainforest) => Surface::Dirt,
            Some(Biome::Desert) => Surface::Sand,
            Some(Biome::Tundra | Biome::PolarIce | Biome::Taiga) => Surface::Snow,
            Some(Biome::Mountain | Biome::City) => Surface::Stone,
            _ => Surface::Grass,
        }
    }

    pub fn cue(self) -> Cue {
        match self {
            Surface::Grass => Cue::StepGrass,
            Surface::Dirt => Cue::StepDirt,
            Surface::Sand => Cue::StepSand,
            Surface::Snow => Cue::StepSnow,
            Surface::Stone => Cue::StepStone,
        }
    }
}

pub fn swing_cue(anim: WeaponAnim) -> Cue {
    match anim {
        WeaponAnim::Sword | WeaponAnim::Sickle => Cue::SwingBlade,
        WeaponAnim::Axe | WeaponAnim::Pickaxe | WeaponAnim::Hoe | WeaponAnim::Shovel => Cue::SwingHeavy,
        WeaponAnim::Bow => Cue::BowShot,
        WeaponAnim::Fists => Cue::SwingLight,
    }
}

pub fn craft_cue(station: Station) -> Cue {
    match station {
        Station::Workbench => Cue::CraftWood,
        Station::Anvil => Cue::CraftMetal,
        Station::Furnace | Station::Campfire => Cue::CraftFire,
        Station::Kitchen => Cue::CraftCook,
        Station::Hand => Cue::CraftHand,
    }
}

pub fn use_cue(item: &str) -> Cue {
    let lower = item.to_lowercase();
    if item == idlecore_core::crafting::BANDAGE {
        Cue::Bandage
    } else if item == idlecore_core::crafting::RETURN_SCROLL {
        Cue::ScrollRead
    } else if item == idlecore_core::crafting::POTION || ["soup", "stew", "potion", "tonic", "tea", "milk", "water"].iter().any(|w| lower.contains(w)) {
        Cue::Drink
    } else {
        Cue::Eat
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shot {
    pub cue: Cue,
    pub volume: f32,
    pub delay: f32,
}

pub(super) fn now(cue: Cue, volume: f32) -> Shot {
    Shot { cue, volume, delay: 0.0 }
}

pub(super) fn later(cue: Cue, volume: f32, delay: f32) -> Shot {
    Shot { cue, volume, delay }
}

pub fn sent_shots(label: &str) -> Vec<Shot> {
    match label {
        "chop" => vec![now(Cue::SwingHeavy, 0.32), later(Cue::Chop, 0.75, 0.18)],
        "mine" => vec![now(Cue::SwingHeavy, 0.32), later(Cue::Mine, 0.7, 0.2)],
        "gather" | "till" | "clean" | "dig" => vec![now(Cue::SwingHeavy, 0.25), later(Cue::Dig, 0.65, 0.2)],
        "harvest" => vec![now(Cue::SwingBlade, 0.3), later(Cue::Harvest, 0.6, 0.12)],
        "harvest_tree" | "forage" => vec![now(Cue::Forage, 0.55)],
        "gather_log" | "pickup_bench" => vec![now(Cue::Pickup, 0.5)],
        "water" => vec![later(Cue::Water, 0.5, 0.15)],
        "plant" | "plant_tree" | "plant_grass" => vec![later(Cue::Plant, 0.6, 0.1)],
        "place_station" | "place_block" => vec![later(Cue::Place, 0.6, 0.1)],
        "remove_block" => vec![now(Cue::Salvage, 0.45)],
        "salvage" => vec![now(Cue::SwingHeavy, 0.2), later(Cue::Salvage, 0.55, 0.15)],
        "cast" => vec![now(Cue::SwingLight, 0.4), later(Cue::FishPlop, 0.5, 0.55)],
        "fish" => vec![now(Cue::FishReel, 0.45)],
        "read_scroll" => vec![now(Cue::ScrollRead, 0.5)],
        "scroll" => vec![now(Cue::ScrollWrite, 0.5)],
        "rest" => vec![now(Cue::Rest, 0.45), now(Cue::CraftFire, 0.3)],
        "revive" => vec![now(Cue::Respawn, 0.4)],
        "dodge" => vec![now(Cue::Dash, 0.45)],
        "upgrade_gear" => vec![now(Cue::CraftMetal, 0.55)],
        "chest_deposit" | "chest_withdraw" => vec![now(Cue::Pickup, 0.45)],
        _ => Vec::new(),
    }
}

pub fn result_shots(label: &str, ok: bool) -> Vec<Shot> {
    if !ok {
        return match label {
            "craft" | "equip" | "equip_weapon" | "unequip" | "upgrade_gear" | "combine_arcane" | "salvage" | "market_buy" | "folk" | "tale" | "farm"
            | "lock" | "use" | "read_scroll" | "scroll" | "place_station" | "place_block" | "remove_block" | "buy_land" | "sell_land" | "chest_deposit" | "chest_withdraw" | "site_chest" | "equip_skill"
            | "party_invite" | "party_accept" => vec![now(Cue::UiError, 0.35)],
            _ => Vec::new(),
        };
    }
    match label {
        "craft" => vec![now(Cue::CraftHand, 0.55)],
        "equip" => vec![now(Cue::Equip, 0.5)],
        "equip_weapon" => vec![now(Cue::EquipWeapon, 0.5)],
        "unequip" => vec![now(Cue::Unequip, 0.5)],
        "lock" | "combine_arcane" | "equip_skill" | "party_accept" | "party_invite" => vec![now(Cue::UiConfirm, 0.35)],
        "farm" => vec![now(Cue::Pickup, 0.5)],
        "pet" => vec![now(Cue::UiConfirm, 0.3)],
        "buy_land" | "sell_land" | "market_buy" | "folk" | "tale" | "site_chest" | "dig" => vec![now(Cue::Coins, 0.5)],
        "skill" => vec![now(Cue::Skill, 0.55)],
        "use" => vec![now(Cue::Eat, 0.55)],
        _ => Vec::new(),
    }
}

pub fn quiets_inventory(label: &str) -> bool {
    matches!(
        label,
        "craft" | "equip" | "equip_weapon" | "unequip" | "salvage" | "market_buy" | "folk" | "farm" | "use" | "read_scroll" | "scroll"
            | "place_station" | "place_block" | "remove_block" | "pickup_bench" | "chest_deposit" | "chest_withdraw" | "combine_arcane" | "upgrade_gear"
            | "plant" | "plant_tree" | "plant_grass"
    )
}

pub fn anim_shots(anim: AttackAnim) -> Vec<Shot> {
    match anim {
        AttackAnim::Caught => vec![now(Cue::FishCatch, 0.6), later(Cue::FishJingle, 0.4, 0.25)],
        AttackAnim::Missed => vec![now(Cue::FishMiss, 0.5)],
        _ => Vec::new(),
    }
}
