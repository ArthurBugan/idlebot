use bevy::prelude::*;
use idlecore_core::action_combat as ac;

use crate::inventory::Inventory;
use crate::skins::{IsoCharacter, PlayerSkins, FRAME_H, FRAME_W};

pub type Ramp = [[u8; 3]; 4];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ArmorLook {
    pub helmet: Option<u8>,
    pub chest: Option<u8>,
    pub legs: Option<u8>,
    pub boots: Option<u8>,
}

impl ArmorLook {
    pub fn is_empty(&self) -> bool {
        *self == ArmorLook::default()
    }

    pub fn from_packed(packed: u32) -> Self {
        let part = |slot| ac::armor_look_part(packed, slot).filter(|m| (*m as usize) < MATERIALS.len());
        ArmorLook {
            helmet: part(ac::SLOT_HELMET),
            chest: part(ac::SLOT_ARMOR),
            legs: part(ac::SLOT_LEGS),
            boots: part(ac::SLOT_BOOTS),
        }
    }
}

pub struct RemoteArmor {
    pub idle: Vec<Handle<Image>>,
    pub walk: Vec<Handle<Image>>,
    pub used: bool,
}

pub struct ArmoredCharacter {
    pub name: String,
    pub look: ArmorLook,
    pub character: IsoCharacter,
}

const MATERIALS: [(&str, Ramp); ac::ARMOR_LOOK_MATERIALS.len()] = [
    ("Leather", [[58, 30, 22], [110, 62, 38], [156, 96, 58], [196, 138, 88]]),
    ("Wood", [[64, 40, 24], [118, 78, 44], [164, 116, 70], [204, 160, 110]]),
    ("Copper", [[90, 40, 24], [168, 84, 44], [220, 128, 70], [250, 186, 120]]),
    ("Iron", [[52, 58, 72], [104, 114, 132], [160, 170, 186], [214, 222, 232]]),
    ("Gold", [[110, 70, 10], [200, 140, 20], [250, 200, 60], [255, 240, 150]]),
    ("Platinum", [[86, 104, 124], [150, 176, 198], [206, 226, 240], [246, 252, 255]]),
    ("Crimson", [[70, 10, 20], [140, 24, 36], [206, 46, 56], [250, 110, 110]]),
    ("Frost", [[24, 70, 110], [60, 140, 196], [130, 206, 240], [220, 248, 255]]),
    ("Shadow", [[24, 16, 40], [58, 40, 90], [100, 74, 146], [156, 126, 200]]),
    ("Fairy", [[120, 50, 110], [200, 96, 180], [244, 150, 220], [255, 214, 244]]),
    ("Obsidian", [[12, 8, 20], [36, 26, 52], [70, 52, 98], [120, 96, 160]]),
];

const OUTLINE: [[u8; 3]; 2] = [[28, 10, 24], [10, 5, 20]];
const FEET_ROW: usize = 25;
const HEAD_TOP: usize = 6;
const BODY_X: std::ops::Range<usize> = 8..25;

pub fn material_of(base: &str) -> Option<u8> {
    ac::armor_material(base)
}

fn skin_of(character: &str) -> [[u8; 3]; 2] {
    match character {
        "Josh" => [[239, 123, 85], [255, 198, 139]],
        "Lyria" => [[244, 157, 104], [255, 213, 154]],
        "Manu" => [[187, 81, 56], [230, 142, 91]],
        _ => [[249, 230, 207], [252, 186, 146]],
    }
}

fn shade(c: [u8; 3], ramp: &Ramp) -> [u8; 3] {
    let l = (0.299 * c[0] as f32 + 0.587 * c[1] as f32 + 0.114 * c[2] as f32) / 255.0;
    ramp[((l * 4.2) as usize).min(3)]
}

fn bands(look: &ArmorLook) -> Vec<(std::ops::RangeInclusive<usize>, u8, bool)> {
    let mut out = Vec::new();
    if let Some(m) = look.helmet {
        out.push((HEAD_TOP..=HEAD_TOP + 4, m, false));
    }
    if let Some(m) = look.chest {
        out.push((FEET_ROW - 8..=FEET_ROW - 5, m, false));
    }
    if let Some(m) = look.legs {
        out.push((FEET_ROW - 4..=FEET_ROW - 2, m, false));
    }
    if let Some(m) = look.boots {
        out.push((FEET_ROW - 1..=FEET_ROW, m, true));
    }
    out
}

pub fn armorize_pixels(data: &mut [u8], width: usize, skin: &[[u8; 3]; 2], look: &ArmorLook) {
    for (rows, mat, over_skin) in bands(look) {
        let ramp = &MATERIALS[mat as usize].1;
        for y in rows {
            for x in BODY_X {
                let i = (y * width + x) * 4;
                let Some(px) = data.get(i..i + 4) else { continue };
                if px[3] == 0 {
                    continue;
                }
                let c = [px[0], px[1], px[2]];
                if OUTLINE.contains(&c) || (!over_skin && skin.contains(&c)) {
                    continue;
                }
                let s = shade(c, ramp);
                data[i..i + 3].copy_from_slice(&s);
            }
        }
    }
}

fn armorize_set(
    images: &mut Assets<Image>,
    frames: &[Handle<Image>],
    skin: &[[u8; 3]; 2],
    look: &ArmorLook,
) -> Vec<Handle<Image>> {
    frames
        .iter()
        .map(|h| {
            let Some(src) = images.get(h) else { return h.clone() };
            if src.width() != FRAME_W || src.height() != FRAME_H {
                return h.clone();
            }
            let mut img = src.clone();
            if let Some(data) = img.data.as_mut() {
                armorize_pixels(data, FRAME_W as usize, skin, look);
            }
            images.add(img)
        })
        .collect()
}

fn build(images: &mut Assets<Image>, base: &IsoCharacter, look: &ArmorLook) -> IsoCharacter {
    let skin = skin_of(&base.name);
    let mut set = |v: &Vec<Handle<Image>>| armorize_set(images, v, &skin, look);
    IsoCharacter {
        name: base.name.clone(),
        idle: set(&base.idle),
        walk: set(&base.walk),
        run: set(&base.run),
        sword: set(&base.sword),
        bow: set(&base.bow),
        axe: set(&base.axe),
        sickle: set(&base.sickle),
        pickaxe: set(&base.pickaxe),
        hoe: set(&base.hoe),
        shovel: set(&base.shovel),
        fists: set(&base.fists),
        horse_idle: base.horse_idle.clone(),
        horse_run: base.horse_run.clone(),
        actions: std::array::from_fn(|k| if k == crate::skins::SWIM_SHEET { base.actions[k].clone() } else { set(&base.actions[k]) }),
    }
}

fn release(images: &mut Assets<Image>, base: &IsoCharacter, old: IsoCharacter) {
    let keep: std::collections::HashSet<AssetId<Image>> = base.all().map(|h| h.id()).collect();
    for h in old.all() {
        if !keep.contains(&h.id()) {
            images.remove(h.id());
        }
    }
}

pub fn equipped_look(inv: &Inventory) -> ArmorLook {
    let mat = |slot: u8| inv.equipped_in(slot).and_then(|g| material_of(&g.base));
    ArmorLook {
        helmet: mat(ac::SLOT_HELMET),
        chest: mat(ac::SLOT_ARMOR),
        legs: mat(ac::SLOT_LEGS),
        boots: mat(ac::SLOT_BOOTS),
    }
}

pub fn bake_player_armor(
    inv: Res<Inventory>,
    mut skins: ResMut<PlayerSkins>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(name) = skins.selected.clone() else { return };
    let look = equipped_look(&inv);
    let current = skins.armored.as_ref().map(|a| (a.name.clone(), a.look));
    let wanted = (!look.is_empty()).then(|| (name.clone(), look));
    if current == wanted {
        return;
    }
    let Some(base) = skins.characters.get(&name) else { return };
    let fresh = wanted.map(|_| ArmoredCharacter { name: name.clone(), look, character: build(&mut images, base, &look) });
    let old = std::mem::replace(&mut skins.armored, fresh);
    if let Some(old) = old {
        if let Some(old_base) = skins.characters.get(&old.name) {
            release(&mut images, old_base, old.character);
        }
    }
}

pub fn bake_remote_armor(
    mut skins: ResMut<PlayerSkins>,
    mut images: ResMut<Assets<Image>>,
    remotes: Query<&crate::skins::RemoteSkin>,
) {
    for entry in skins.remote_armored.values_mut() {
        entry.used = false;
    }
    for rs in &remotes {
        if rs.look == 0 {
            continue;
        }
        let key = (rs.character.clone(), rs.look);
        if let Some(entry) = skins.remote_armored.get_mut(&key) {
            entry.used = true;
            continue;
        }
        let Some(base) = skins.characters.get(&rs.character) else { continue };
        let look = ArmorLook::from_packed(rs.look);
        let skin = skin_of(&base.name);
        let idle = armorize_set(&mut images, &base.idle, &skin, &look);
        let walk = armorize_set(&mut images, &base.walk, &skin, &look);
        skins.remote_armored.insert(key, RemoteArmor { idle, walk, used: true });
    }
    let stale: Vec<(String, u32)> = skins.remote_armored.iter().filter(|(_, e)| !e.used).map(|(k, _)| k.clone()).collect();
    for key in stale {
        if let Some(entry) = skins.remote_armored.remove(&key) {
            for h in entry.idle.iter().chain(entry.walk.iter()) {
                images.remove(h.id());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_look_round_trips() {
        let packed = (4u32 << 0) | (1u32 << 8) | (11u32 << 24);
        let look = ArmorLook::from_packed(packed);
        assert_eq!(look, ArmorLook { helmet: Some(3), chest: Some(0), legs: None, boots: Some(10) });
        assert!(ArmorLook::from_packed(0).is_empty());
    }

    #[test]
    fn materials_resolve_from_item_names() {
        assert_eq!(material_of("Leather Helmet"), Some(0));
        assert_eq!(material_of("Iron Chestplate"), Some(3));
        assert_eq!(material_of("Obsidian Boots"), Some(10));
        assert_eq!(material_of("Charm"), None);
    }

    #[test]
    fn armor_recolors_body_but_not_skin_or_outline() {
        let w = FRAME_W as usize;
        let mut data = vec![0u8; w * FRAME_H as usize * 4];
        let put = |d: &mut Vec<u8>, x: usize, y: usize, c: [u8; 3]| {
            let i = (y * w + x) * 4;
            d[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        };
        let skin = skin_of("Alex");
        put(&mut data, 16, FEET_ROW - 6, [40, 110, 208]);
        put(&mut data, 15, FEET_ROW - 6, skin[0]);
        put(&mut data, 14, FEET_ROW - 6, OUTLINE[0]);
        put(&mut data, 2, FEET_ROW - 6, [40, 110, 208]);
        let look = ArmorLook { chest: Some(3), ..default() };
        armorize_pixels(&mut data, w, &skin, &look);
        let at = |x: usize, y: usize| {
            let i = (y * w + x) * 4;
            [data[i], data[i + 1], data[i + 2]]
        };
        assert!(MATERIALS[3].1.contains(&at(16, FEET_ROW - 6)));
        assert_eq!(at(15, FEET_ROW - 6), skin[0]);
        assert_eq!(at(14, FEET_ROW - 6), OUTLINE[0]);
        assert_eq!(at(2, FEET_ROW - 6), [40, 110, 208]);
    }
}
