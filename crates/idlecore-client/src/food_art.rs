use idlecore_core::farming::{Crop, CROPS};
use idlecore_core::fishing::{Water, FISH};

pub struct Slice {
    pub key: String,
    pub path: String,
    pub rect: (u32, u32, u32, u32),
}

pub const FOODS: [(&str, &str); 22] = [
    ("Honey", "Honey.png"),
    ("Cheese", "Cheese.png"),
    ("Butter", "Butter.png"),
    ("Jam", "Jam.png"),
    ("Fried Egg", "Fried_Egg.png"),
    ("Cake", "Cake.png"),
    ("Egg", "Chicken_Egg.png"),
    ("Milk", "Large_Cow_Milk.png"),
    ("Animal Feed", "Animal_Feed.png"),
    ("Bread", "Bread.png"),
    ("Baked Potato", "Baked_Potato.png"),
    ("Corn on the Cob", "Corn_on_the_Cob.png"),
    ("Fried Mushrooms", "Fried_Mushrooms.png"),
    ("Salad", "Salad.png"),
    ("Vegetable Mix", "Vegetable_Mix.png"),
    ("Rice Bowl", "Rice_Bowl.png"),
    ("Pumpkin Soup", "Pumpkin_Soup.png"),
    ("Baked Fish", "Baked_Fish.png"),
    ("Maki Sushi", "Maki_Sushi.png"),
    ("Fish Stew", "Fish_Stew.png"),
    ("Tarte aux fraises", "Tarte_aux_fraises.png"),
    ("Tarte aux myrtilles", "Tarte_aux_myrtilles.png"),
];

pub const GOODS: [(&str, &str, (u32, u32, u32, u32)); 8] = [
    ("Cloth", "models/Icons/RPG_icons/Extras/Cloth.png", (16, 32, 16, 16)),
    ("Wool", "models/Icons/Farm_Animals/Wool.png", (0, 0, 16, 16)),
    ("Bait", "models/Icons/Fish/Worm_bait.png", (0, 0, 16, 16)),
    ("Great Healing Potion", "models/Icons/RPG_icons/Extras/Potions.png", (32, 80, 16, 16)),
    ("Stamina Tonic", "models/Icons/RPG_icons/Extras/Potions.png", (16, 48, 16, 16)),
    ("Chicken", "models/Animals/Farm/Chicken/Chicken_White.png", (0, 0, 16, 16)),
    ("Sheep", "models/Animals/Farm/Sheep/Sheep_Female.png", (0, 0, 32, 32)),
    ("Cow", "models/Animals/Farm/Cow/Common_Cow/Female_Cow_Black.png", (0, 0, 32, 32)),
];

pub const PET_SHEETS: [&str; 6] = [
    "models/Animals/Pets/Cats/1/Ginger.png",
    "models/Animals/Pets/Cats/1/Black.png",
    "models/Animals/Pets/Cats/1/White.png",
    "models/Animals/Pets/Dogs/1/2.png",
    "models/Animals/Pets/Dogs/4/1.png",
    "models/Animals/Pets/Dogs/2/1.png",
];

pub fn pet_icon(look: u8) -> String {
    format!("Pet {look}")
}

pub const POT_FRAMES: u32 = 5;
pub const SCROLL_ICON: &str = "Scroll";
pub const SCROLL_PATH: &str = "models/Icons/RPG_icons/Extras/Books.png";
pub const ARCANE_ICON: &str = "Arcane";
pub const ARCANE_PATH: &str = "models/Icons/RPG_icons/Extras/Gemstones.png";
pub const BOBBER_KEY: &str = "fish_bobber";

pub fn asset_name(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join("_")
}

pub fn crop_path(c: &Crop) -> String {
    let sheet: Vec<String> = c.sheet.split('/').map(asset_name).collect();
    format!("models/Crops/{}.png", sheet.join("/"))
}

pub fn crop_frame_key(c: &Crop, frame: u32) -> String {
    format!("crop_{}_{frame}", c.name)
}

pub const CAMPFIRE_FRAMES: u32 = 6;
const CAMPFIRE_PATH: &str = "models/Objects/Exterior/Mine_and_Dungeon/bonfire.png";

pub fn campfire_key(frame: u32) -> String {
    format!("campfire_{frame}")
}

pub fn pot_key(frame: u32) -> String {
    format!("cooking_pot_{frame}")
}

pub fn item_key(item: &str) -> String {
    format!("item_{item}")
}

fn fish_path(name: &str, water: Water) -> String {
    let dir = if water == Water::River { "River" } else { "Sea" };
    format!("models/Icons/Fish/{dir}/{}.png", asset_name(name))
}

pub fn slices() -> Vec<Slice> {
    let mut out = Vec::new();
    let mut push = |key: String, path: String, rect: (u32, u32, u32, u32)| out.push(Slice { key, path, rect });
    for c in CROPS {
        let path = crop_path(c);
        let top = c.frame_h - 16;
        for f in c.stages.iter().copied() {
            push(crop_frame_key(c, f), path.clone(), (f * 16, 0, 16, c.frame_h));
        }
        push(item_key(c.seed), path.clone(), (0, top, 16, 16));
        push(item_key(c.name), path, (c.produce_frame * 16, top, 16, 16));
    }
    for (item, file) in FOODS {
        push(item_key(item), format!("models/Icons/Food_Icons/{file}"), (0, 0, 16, 16));
    }
    for (item, path, rect) in GOODS {
        push(item_key(item), path.to_string(), rect);
    }
    for (i, path) in PET_SHEETS.iter().enumerate() {
        push(item_key(&pet_icon(i as u8)), path.to_string(), (0, 0, 32, 32));
    }
    for f in FISH {
        push(item_key(f.name), fish_path(f.name, f.water), (0, 0, 16, 16));
    }
    push(
        item_key(idlecore_core::crafting::FISHING_ROD),
        "models/Icons/RPG_icons/Weapons_and_Armor/1._Wood/Fishing_Rod.png".into(),
        (0, 0, 16, 16),
    );
    let pot = "models/Objects/Work_Benches/Kitchen_pot.png".to_string();
    for f in 0..POT_FRAMES {
        push(pot_key(f), pot.clone(), (f * 32, 0, 32, 32));
    }
    push(item_key(idlecore_core::crafting::COOKING_POT), pot, (0, 0, 32, 32));
    for f in 0..CAMPFIRE_FRAMES {
        push(campfire_key(f), CAMPFIRE_PATH.into(), (f * 16, 0, 16, 32));
    }
    push(item_key(idlecore_core::crafting::CAMPFIRE), CAMPFIRE_PATH.into(), (0, 14, 16, 16));
    push(BOBBER_KEY.into(), "models/Icons/Fish/Worm_bait.png".into(), (0, 0, 16, 16));
    push(item_key(SCROLL_ICON), SCROLL_PATH.into(), (16, 48, 16, 16));
    push(item_key(ARCANE_ICON), ARCANE_PATH.into(), (0, 0, 16, 16));
    out
}

pub fn icon_items() -> Vec<String> {
    let mut items: Vec<String> = CROPS.iter().flat_map(|c| [c.seed.to_string(), c.name.to_string()]).collect();
    items.extend(FOODS.iter().map(|(i, _)| i.to_string()));
    items.extend(GOODS.iter().map(|g| g.0.to_string()));
    items.extend((0..PET_SHEETS.len()).map(|i| pet_icon(i as u8)));
    items.extend(FISH.iter().map(|f| f.name.to_string()));
    items.push(idlecore_core::crafting::FISHING_ROD.to_string());
    items.push(idlecore_core::crafting::COOKING_POT.to_string());
    items.push(idlecore_core::crafting::CAMPFIRE.to_string());
    items.push(SCROLL_ICON.to_string());
    items.push(ARCANE_ICON.to_string());
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_slice_file_exists_with_exact_case() {
        for s in slices() {
            assert!(crate::skins::exists_exact_case(&s.path), "{}", s.path);
        }
    }

    #[test]
    fn every_cooked_food_has_an_icon_and_heals() {
        for r in idlecore_core::crafting::RECIPES.iter().filter(|r| r.station.is_cooking()) {
            assert!(FOODS.iter().any(|(i, _)| *i == r.name), "{}", r.name);
            assert!(idlecore_core::crafting::heal_of(r.name).is_some(), "{}", r.name);
        }
    }
}
