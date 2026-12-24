use idlecore_core::farming::{Crop, CROPS};
use idlecore_core::fishing::FISH;

pub const FOODS: [&str; 34] = [
    "Honey",
    "Cheese",
    "Butter",
    "Jam",
    "Fried Egg",
    "Cake",
    "Egg",
    "Milk",
    "Animal Feed",
    "Bread",
    "Baked Potato",
    "Corn on the Cob",
    "Fried Mushrooms",
    "Salad",
    "Vegetable Mix",
    "Rice Bowl",
    "Pumpkin Soup",
    "Baked Fish",
    "Maki Sushi",
    "Fish Stew",
    "Tarte aux fraises",
    "Tarte aux myrtilles",
    "Meat Skewer",
    "Farm Omelette",
    "Fish Pie",
    "Hunter Stew",
    "Honey Roast",
    "Harvest Cauldron",
    "Creamy Salmon",
    "Herb Tuna",
    "Mushroom Risotto",
    "Jungle Feast",
    "Glacier Sashimi",
    "Golden Banquet",
];
pub const GOODS: [&str; 10] = ["Meat", "Prime Meat", "Cloth", "Wool", "Bait", "Great Healing Potion", "Stamina Tonic", "Chicken", "Sheep", "Cow"];
pub const CROP_TALL: f32 = 2.0;

pub fn pet_icon(look: u8) -> String {
    format!("Pet {look}")
}

pub const POT_FRAMES: u32 = 5;
pub const SCROLL_ICON: &str = "Scroll";
pub const ARCANE_ICON: &str = "Arcane";
pub const BOBBER_KEY: &str = "fish_bobber";

pub fn crop_frame_key(c: &Crop, frame: u32) -> String {
    format!("crop_{}_{frame}", c.name)
}

pub const CAMPFIRE_FRAMES: u32 = 8;

pub fn campfire_key(frame: u32) -> String {
    format!("campfire_{frame}")
}

pub fn pot_key(frame: u32) -> String {
    format!("cooking_pot_{frame}")
}

pub fn item_key(item: &str) -> String {
    format!("item_{item}")
}

pub fn icon_items() -> Vec<String> {
    let mut items: Vec<String> = CROPS.iter().flat_map(|c| [c.seed.to_string(), c.name.to_string()]).collect();
    items.extend(FOODS.iter().chain(&GOODS).map(|i| i.to_string()));
    items.extend(idlecore_core::pets::LOOKS.iter().map(|l| pet_icon(l.id)));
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
    fn every_item_growth_stage_and_fire_frame_is_drawn() {
        let items = icon_items().into_iter().map(|i| item_key(&i));
        let crops = CROPS.iter().flat_map(|c| c.stages.iter().map(move |f| crop_frame_key(c, *f)));
        let fires = (0..CAMPFIRE_FRAMES).map(campfire_key).chain((0..POT_FRAMES).map(pot_key));
        for key in items.chain(crops).chain(fires).chain([BOBBER_KEY.to_string()]) {
            assert!(crate::art::find(&key).is_some(), "{key}");
        }
        for c in CROPS {
            assert!(c.stages.iter().all(|f| { let s = crate::art::size(&crop_frame_key(c, *f)); s.y / s.x == CROP_TALL }), "{}", c.name);
        }
    }

    #[test]
    fn every_cooked_food_has_an_icon_and_heals() {
        for r in idlecore_core::crafting::RECIPES.iter().filter(|r| r.station.is_cooking()) {
            assert!(FOODS.contains(&r.name), "{}", r.name);
            assert!(idlecore_core::crafting::heal_of(r.name).is_some(), "{}", r.name);
        }
    }
}
