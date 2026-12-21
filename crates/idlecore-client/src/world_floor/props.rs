use super::*;

#[derive(Resource, Default)]
pub struct PropTextures {
    pub ready: bool,
    pub grass: Handle<Image>,
    pub grass_aspect: f32,
    pub grass_mature: Handle<Image>,
    pub grass_mature_aspect: f32,
    pub tree: Handle<Image>,
    pub tree_aspect: f32,
    pub sapling: Handle<Image>,
    pub sapling_aspect: f32,
    pub rock: Handle<Image>,
    pub rock_aspect: f32,
    pub log: Handle<Image>,
    pub log_aspect: f32,
    pub bench: Handle<Image>,
    pub bench_aspect: f32,
    pub icon_seed: Handle<Image>,
    pub icon_wood: Handle<Image>,
    pub icon_stone: Handle<Image>,
    pub icon_grass: Handle<Image>,
    pub icon_log: Handle<Image>,
    pub icon_pickaxe: Handle<Image>,
    pub icon_axe: Handle<Image>,
    pub icon_shovel: Handle<Image>,
    pub icon_hoe: Handle<Image>,
    pub icon_watering_can: Handle<Image>,
    pub icon_car: Handle<Image>,
    pub icon_horse: Handle<Image>,
    pub icon_arrow_item: Handle<Image>,
    pub weapon_icons: std::collections::HashMap<String, Handle<Image>>,
    pub armor_icons: std::collections::HashMap<String, Handle<Image>>,
    pub plot_tilled: Handle<Image>,
    pub plot_wet: Handle<Image>,
    pub crop_stages: [Handle<Image>; 3],
}

pub(super) fn grass_aspect() -> f32 { 1.0 }
pub(super) fn grass_mature_aspect() -> f32 { 1.0 }
pub(super) fn tree_aspect() -> f32 { 38.0 / 34.0 }
pub(super) fn sapling_aspect() -> f32 { 1.0 }
pub(super) fn rock_aspect() -> f32 { 1.0 }
pub(super) fn log_aspect() -> f32 { 2.0 }
pub(super) fn bench_aspect() -> f32 { 1.0 }

pub(super) fn leak_path(path: String) -> &'static str {
    Box::leak(path.into_boxed_str())
}

pub fn enqueue_model_slices(
    mut requests: ResMut<crate::slice::SliceRequests>,
    asset_server: Res<AssetServer>,
) {
    use crate::slice::{request, CropRect as C};
    let mut r = |key: &str, path: &'static str, x: u32, y: u32, w: u32, h: u32| {
        request(&mut requests, &asset_server, key, path, C::new(x, y, w, h));
    };
    for f in crate::food_art::slices() {
        let (x, y, w, h) = f.rect;
        r(&f.key, leak_path(f.path), x, y, w, h);
    }
    for v in crate::village::all_sprites() {
        let (x, y, w, h) = v.rect;
        r(v.key, v.path, x, y, w, h);
    }
    for t in crate::nature_art::TREE_SPRITES {
        r(t.key, leak_path(crate::nature_art::tree_sprite_path(t.file)), t.x, t.y, 32, 48);
        if let Some((file, row)) = t.hit {
            let path = leak_path(crate::nature_art::tree_sprite_path(file));
            for f in 0..crate::nature_art::TREE_HIT_FRAMES {
                r(&crate::nature_art::hit_key(t.key, f), path, f * 32, row * 48, 32, 48);
            }
        }
        let (file, x, y) = t.stump;
        r(&crate::nature_art::stump_key(t.key), leak_path(crate::nature_art::tree_sprite_path(file)), x, y, 32, 48);
    }
    r(crate::nature_art::LOGS_KEY, crate::nature_art::LOGS_PATH, 0, 0, 32, 16);
    r(atlas::GRASS, "models/Crops/Summer/Wheat.png", 0, 0, 16, 16);
    r(atlas::GRASS_MATURE, "models/Crops/Summer/Wheat.png", 80, 0, 16, 16);
    r(atlas::TREE, "models/Objects/Tree/Common/Shadow/Mahogany_Tree.png", 123, 60, 38, 34);
    r(atlas::SAPLING, "models/Crops/Summer/Wheat.png", 0, 0, 16, 16);
    r(atlas::ROCK, "models/Objects/Props/Spring/Ground_stones.png", 16, 16, 16, 16);
    r(atlas::LOG, "models/Objects/Tree/TREE_TRUNKS_copiar.png", 0, 0, 32, 16);
    r(atlas::BENCH, "models/Objects/Work_Benches/Workbench.png", 0, 0, 32, 32);

    r(atlas::ICON_SEED, "models/Crops/Summer/Adzuki_Bean.png", 0, 16, 16, 16);
    r(atlas::ICON_WOOD, "models/Icons/RPG_icons/Extras/Wood.png", 0, 0, 32, 16);
    r(atlas::ICON_STONE, "models/Objects/Props/Spring/Ground_stones.png", 0, 0, 16, 16);
    r(atlas::ICON_GRASS, "models/Crops/Summer/Wheat.png", 80, 0, 16, 16);
    r(atlas::ICON_LOG, "models/Objects/Tree/TREE_TRUNKS_copiar.png", 0, 0, 32, 16);
    r(atlas::ICON_PICKAXE, "models/Icons/RPG_icons/Weapons_and_Armor/1._Wood/Pickaxe.png", 2, 2, 28, 13);
    r(atlas::ICON_AXE, "models/Icons/RPG_icons/Weapons_and_Armor/1._Wood/Axe.png", 2, 0, 27, 15);
    r(atlas::ICON_SHOVEL, "models/Icons/RPG_icons/Weapons_and_Armor/1._Wood/Shovel.png", 2, 2, 28, 13);
    r(atlas::ICON_HOE, "models/Icons/RPG_icons/Weapons_and_Armor/1._Wood/Hoe.png", 2, 2, 28, 13);
    r(atlas::ICON_WATERING_CAN, "models/Icons/RPG_icons/Weapons_and_Armor/1._Wood/Watering_can.png", 2, 2, 28, 13);
    r(atlas::ICON_CAR, "models/Objects/Exterior/Bus.png", 8, 6, 99, 55);
    r(atlas::ICON_STICK, "models/Icons/RPG_icons/Weapons_and_Armor/1._Wood/Staff.png", 0, 0, 16, 16);
    r(atlas::ICON_PEBBLE, "models/Icons/RPG_icons/Extras/Stones.png", 0, 0, 16, 16);
    r(atlas::ICON_ROPE, "models/Icons/RPG_icons/Extras/Rope_of_vines.png", 0, 0, 16, 16);
    r(atlas::ICON_LEATHER, "models/Icons/RPG_icons/Extras/Leather.png", 0, 0, 16, 16);
    r(atlas::ICON_FEATHER, "models/Icons/RPG_icons/Extras/Duck_feather.png", 32, 0, 16, 16);
    r(atlas::ICON_SPORE, "models/Icons/RPG_icons/Extras/Gemstones.png", 80, 0, 16, 16);
    r(atlas::ICON_COAL, "models/Icons/RPG_icons/Extras/Coal.png", 0, 0, 16, 16);
    r(atlas::ICON_COPPER_ORE, "models/Icons/RPG_icons/Extras/Bars_and_ores.png", 16, 0, 16, 16);
    r(atlas::ICON_IRON_ORE, "models/Icons/RPG_icons/Extras/Bars_and_ores.png", 48, 16, 16, 16);
    r(atlas::ICON_COPPER_INGOT, "models/Icons/RPG_icons/Extras/Bars_and_ores.png", 0, 0, 16, 16);
    r(atlas::ICON_IRON_INGOT, "models/Icons/RPG_icons/Extras/Bars_and_ores.png", 32, 0, 16, 16);
    r(atlas::ICON_GOLD_INGOT, "models/Icons/RPG_icons/Extras/Bars_and_ores.png", 0, 16, 16, 16);
    r(atlas::ICON_GOLD_ORE, "models/Icons/RPG_icons/Extras/Bars_and_ores.png", 16, 16, 16, 16);
    r(atlas::ICON_BANDAGE, "models/Icons/RPG_icons/Extras/Cloth.png", 16, 32, 16, 16);
    r(atlas::ICON_POTION, "models/Icons/RPG_icons/Extras/Potions.png", 32, 32, 16, 16);
    r(atlas::FURNACE, "models/Objects/Work_Benches/Furnace.png", 32, 0, 32, 32);
    r(atlas::ANVIL, "models/Objects/Work_Benches/Anvil.png", 0, 0, 32, 32);
    r(atlas::ICON_HORSE, "models/Character/Character/Pre-made/Alex/Horse/Horse_idle.png", 32, 0, 32, 48);

    r(atlas::TD_SLIME, "models/Enemy/Slimes/Green/Slime/Idle.png", 0, 0, 32, 32);
    r(atlas::TD_SLIME_W0, "models/Enemy/Slimes/Green/Slime/Walk.png", 0, 0, 32, 32);
    r(atlas::TD_SLIME_W1, "models/Enemy/Slimes/Green/Slime/Walk.png", 32, 0, 32, 32);
    r(atlas::TD_SLIME_BLUE, "models/Enemy/Slimes/Blue/Slime/Idle.png", 0, 0, 32, 32);
    r(atlas::TD_SLIME_BLUE_W0, "models/Enemy/Slimes/Blue/Slime/Walk.png", 0, 0, 32, 32);
    r(atlas::TD_SLIME_BLUE_W1, "models/Enemy/Slimes/Blue/Slime/Walk.png", 32, 0, 32, 32);
    r(atlas::TD_SLIME_PINK, "models/Enemy/Slimes/Pink/Slime/Idle.png", 0, 0, 32, 32);
    r(atlas::TD_SLIME_PINK_W0, "models/Enemy/Slimes/Pink/Slime/Walk.png", 0, 0, 32, 32);
    r(atlas::TD_SLIME_PINK_W1, "models/Enemy/Slimes/Pink/Slime/Walk.png", 32, 0, 32, 32);
    r(atlas::TD_SLIME_PUPPLE, "models/Enemy/Slimes/Pupple/Slime/Idle.png", 0, 0, 32, 32);
    r(atlas::TD_SLIME_PUPPLE_W0, "models/Enemy/Slimes/Pupple/Slime/Walk.png", 0, 0, 32, 32);
    r(atlas::TD_SLIME_PUPPLE_W1, "models/Enemy/Slimes/Pupple/Slime/Walk.png", 32, 0, 32, 32);
    r(atlas::TD_SLIME_BLACK, "models/Enemy/Slimes/Black/Slime/Idle.png", 0, 0, 32, 32);
    r(atlas::TD_SLIME_BLACK_W0, "models/Enemy/Slimes/Black/Slime/Walk.png", 0, 0, 32, 32);
    r(atlas::TD_SLIME_BLACK_W1, "models/Enemy/Slimes/Black/Slime/Walk.png", 32, 0, 32, 32);
    r(atlas::TD_BIG_SLIME, "models/Enemy/Slimes/Golden/Big_Slime/Idle.png", 0, 0, 32, 32);
    r(atlas::TD_BIG_SLIME_W0, "models/Enemy/Slimes/Golden/Big_Slime/Walk.png", 0, 0, 32, 32);
    r(atlas::TD_BIG_SLIME_W1, "models/Enemy/Slimes/Golden/Big_Slime/Walk.png", 32, 0, 32, 32);
    r(atlas::TD_GOBLIN_SPEAR, "models/Enemy/Goblins/Spear_Goblin/Idle.png", 0, 0, 32, 32);
    r(atlas::TD_GOBLIN_SPEAR_W0, "models/Enemy/Goblins/Spear_Goblin/Walk.png", 0, 0, 32, 32);
    r(atlas::TD_GOBLIN_SPEAR_W1, "models/Enemy/Goblins/Spear_Goblin/Walk.png", 32, 0, 32, 32);
    r(atlas::TD_GOBLIN_ARCHER, "models/Enemy/Goblins/Archer_Goblin/Idle.png", 0, 0, 32, 32);
    r(atlas::TD_GOBLIN_ARCHER_W0, "models/Enemy/Goblins/Archer_Goblin/Walk.png", 0, 0, 32, 32);
    r(atlas::TD_GOBLIN_ARCHER_W1, "models/Enemy/Goblins/Archer_Goblin/Walk.png", 32, 0, 32, 32);
    r(atlas::TD_GOBLIN_BOMB, "models/Enemy/Goblins/Bomb_Goblin/Idle.png", 0, 0, 32, 32);
    r(atlas::TD_GOBLIN_BOMB_W0, "models/Enemy/Goblins/Bomb_Goblin/Walk_bomb.png", 0, 0, 32, 32);
    r(atlas::TD_GOBLIN_BOMB_W1, "models/Enemy/Goblins/Bomb_Goblin/Walk_bomb.png", 32, 0, 32, 32);
    r(atlas::TD_MYCONID, "models/Enemy/Myconid/Green/Idle.png", 0, 0, 32, 32);
    r(atlas::TD_MYCONID_W0, "models/Enemy/Myconid/Green/Walk.png", 0, 0, 32, 32);
    r(atlas::TD_MYCONID_W1, "models/Enemy/Myconid/Green/Walk.png", 32, 0, 32, 32);
    r(atlas::TD_MYCONID_BLUE, "models/Enemy/Myconid/Blue/Idle.png", 0, 0, 32, 32);
    r(atlas::TD_MYCONID_BLUE_W0, "models/Enemy/Myconid/Blue/Walk.png", 0, 0, 32, 32);
    r(atlas::TD_MYCONID_BLUE_W1, "models/Enemy/Myconid/Blue/Walk.png", 32, 0, 32, 32);
    r(atlas::TD_MYCONID_PINK, "models/Enemy/Myconid/Pink/Idle.png", 0, 0, 32, 32);
    r(atlas::TD_MYCONID_PINK_W0, "models/Enemy/Myconid/Pink/Walk.png", 0, 0, 32, 32);
    r(atlas::TD_MYCONID_PINK_W1, "models/Enemy/Myconid/Pink/Walk.png", 32, 0, 32, 32);
    r(atlas::TD_MYCONID_PURPLE, "models/Enemy/Myconid/Purple/Idle.png", 0, 0, 32, 32);
    r(atlas::TD_MYCONID_PURPLE_W0, "models/Enemy/Myconid/Purple/Walk.png", 0, 0, 32, 32);
    r(atlas::TD_MYCONID_PURPLE_W1, "models/Enemy/Myconid/Purple/Walk.png", 32, 0, 32, 32);
    r(atlas::TD_MYCONID_RED, "models/Enemy/Myconid/Red/Idle.png", 0, 0, 32, 32);
    r(atlas::TD_MYCONID_RED_W0, "models/Enemy/Myconid/Red/Walk.png", 0, 0, 32, 32);
    r(atlas::TD_MYCONID_RED_W1, "models/Enemy/Myconid/Red/Walk.png", 32, 0, 32, 32);
    r(atlas::TD_VENOM_BLOOM, "models/Enemy/Venom_Bloom/Purple/Idle.png", 0, 0, 48, 48);
    r(atlas::TD_BLUE_SPROUT, "models/Enemy/Sprout_Slime/Blue/Idle.png", 0, 0, 16, 32);
    r(atlas::TD_BLUE_SPROUT_W0, "models/Enemy/Sprout_Slime/Blue/Walk.png", 0, 0, 16, 32);
    r(atlas::TD_BLUE_SPROUT_W1, "models/Enemy/Sprout_Slime/Blue/Walk.png", 16, 0, 16, 32);
    r(atlas::TD_PINK_SPROUT, "models/Enemy/Sprout_Slime/Pink/Idle.png", 0, 0, 16, 32);
    r(atlas::TD_PINK_SPROUT_W0, "models/Enemy/Sprout_Slime/Pink/Walk.png", 0, 0, 16, 32);
    r(atlas::TD_PINK_SPROUT_W1, "models/Enemy/Sprout_Slime/Pink/Walk.png", 16, 0, 16, 32);
    r(atlas::TD_PURPLE_SPROUT, "models/Enemy/Sprout_Slime/Purple/Idle.png", 0, 0, 16, 32);
    r(atlas::TD_PURPLE_SPROUT_W0, "models/Enemy/Sprout_Slime/Purple/Walk.png", 0, 0, 16, 32);
    r(atlas::TD_PURPLE_SPROUT_W1, "models/Enemy/Sprout_Slime/Purple/Walk.png", 16, 0, 16, 32);
    r(atlas::TD_SPIKE, "models/Enemy/Spike/idle.png", 0, 0, 32, 32);
    r(atlas::TD_SPIKE_W0, "models/Enemy/Spike/idle.png", 0, 0, 32, 32);
    r(atlas::TD_SPIKE_W1, "models/Enemy/Spike/idle.png", 32, 0, 32, 32);
    r(atlas::TD_CAPITAL, "models/Objects/Exterior/Houses/1.png", 0, 0, 128, 112);
    r(atlas::TD_BARRICADE, "models/Objects/Exterior/Fence_and_Bridge/Fence_Stone.png", 8, 20, 32, 18);
    r(atlas::TD_ARROW_TOWER, "models/Objects/Exterior/Scarescrow.png", 4, 0, 24, 32);
    r(atlas::TD_BALLISTA, "models/Objects/Exterior/Hay_Bales.png", 0, 0, 16, 16);
    r(atlas::ICON_CAPITAL_CORE, "models/Objects/Exterior/Houses/1.png", 0, 0, 128, 112);
    r(atlas::ICON_METAL_PART, "models/Icons/RPG_icons/Extras/Bars_and_ores.png", 16, 0, 16, 16);
    r(atlas::ICON_BONE, "models/Icons/RPG_icons/Extras/Bones.png", 0, 0, 16, 16);
    r(atlas::ICON_SLIME_GEL, "models/Icons/RPG_icons/Extras/Potions.png", 16, 16, 16, 16);
    r(atlas::ICON_BONE_BARRICADE, "models/Objects/Exterior/Fence_and_Bridge/Fence_Stone.png", 8, 20, 32, 18);
    r(atlas::ICON_ARROW_TOWER, "models/Objects/Exterior/Scarescrow.png", 4, 0, 24, 32);
    r(atlas::ICON_BALLISTA, "models/Objects/Exterior/Hay_Bales.png", 0, 0, 16, 16);
    r(atlas::ICON_ARROW_ITEM, "models/Icons/RPG_icons/Weapons_and_Armor/1._Wood/Arrow.png", 0, 0, 16, 16);
    {
        use idlecore_core::player_combat::{WEA_KINDS, WEA_MATERIALS};
        let dirs = WEA_MATERIALS.iter().map(|(_, d)| *d).collect::<Vec<_>>();
        for (mi, dir) in dirs.iter().enumerate() {
            for ki in 0..WEA_KINDS.len() {
                let stem = WEA_KINDS[ki].name;
                let path = format!("models/Icons/RPG_icons/Weapons_and_Armor/{}/{stem}.png", dir.to_string());
                r(
                    &format!("wae_{mi}_{ki}"),
                    leak_path(path),
                    0,
                    0,
                    16,
                    16,
                );
            }
        }
    }
    {
        use idlecore_core::player_combat::{ARMOR_PIECES, WEA_MATERIALS};
        for (mi, (_, dir)) in WEA_MATERIALS.iter().enumerate() {
            for (pi, (piece, _)) in ARMOR_PIECES.iter().enumerate() {
                let path = format!("models/Icons/RPG_icons/Weapons_and_Armor/{}/{piece}.png", dir.to_string());
                r(
                    &format!("wae_armor_{mi}_{pi}"),
                    leak_path(path),
                    0,
                    0,
                    16,
                    16,
                );
            }
        }
    }
    r(atlas::TD_WOOD_WALL, "models/Objects/Exterior/Fence_and_Bridge/Fence_Wood.png", 48, 0, 32, 32);
    r(atlas::TD_IRON_WALL, "models/Objects/Exterior/Fence_and_Bridge/Fence_Iron.png", 0, 0, 16, 32);
    r(atlas::TD_LANTERN, "models/Objects/Exterior/Street_Lamp.png", 32, 0, 32, 48);
    r(atlas::TD_COCONUT, "models/Objects/Exterior/Beach/Coconut_Tree.png", 0, 0, 48, 48);
    r(atlas::TD_SNOWMAN, "models/Objects/Exterior/Snowman.png", 0, 8, 16, 24);
    r(atlas::TD_TRAP, "models/Objects/Exterior/Mine_and_Dungeon/Trap.png", 32, 0, 16, 32);
    r(atlas::TD_WEB, "models/Objects/Exterior/Mine_and_Dungeon/web_spider.png", 0, 0, 16, 16);
    r(atlas::TD_FIRE, "models/Objects/Exterior/Mine_and_Dungeon/bonfire.png", 16, 0, 16, 32);
    r(atlas::ICON_WOOD_WALL, "models/Objects/Exterior/Fence_and_Bridge/Fence_Wood.png", 48, 0, 32, 32);
    r(atlas::ICON_IRON_WALL, "models/Objects/Exterior/Fence_and_Bridge/Fence_Iron.png", 0, 0, 16, 32);
    r(atlas::ICON_LANTERN, "models/Objects/Exterior/Street_Lamp.png", 32, 0, 32, 48);
    r(atlas::ICON_COCONUT, "models/Objects/Exterior/Beach/Coconut_Tree.png", 0, 0, 48, 48);
    r(atlas::ICON_SNOWMAN, "models/Objects/Exterior/Snowman.png", 0, 8, 16, 24);
    r(atlas::ICON_SPIKE_TRAP, "models/Objects/Exterior/Mine_and_Dungeon/Trap.png", 32, 0, 16, 32);
    r(atlas::ICON_WEB_TRAP, "models/Objects/Exterior/Mine_and_Dungeon/web_spider.png", 0, 0, 16, 16);
    r(atlas::ICON_FIRE_TRAP, "models/Objects/Exterior/Mine_and_Dungeon/bonfire.png", 16, 0, 16, 32);

    r(atlas::FLOOR_GRASS, "models/Tileset/Tileset_Grass_Summer.png", 144, 32, 16, 16);
    r(atlas::FLOOR_SAND, "models/Tileset/Tileset_Grass_Summer.png", 144, 224, 16, 16);
    r(atlas::FLOOR_SNOW, "models/Tileset/Tileset_Grass_Winter.png", 144, 32, 16, 16);
    r(atlas::FLOOR_STONE, "models/Tileset/Dungeon_tileset.png", 144, 128, 16, 16);
    r(atlas::FLOOR_GRASS_SUMMER2, "models/Tileset/Tileset_Grass_Summer.png", 336, 32, 16, 16);
    r(atlas::FLOOR_GRASS_SPRING, "models/Tileset/Tileset_Grass_Spring.png", 144, 32, 16, 16);
    r(atlas::FLOOR_GRASS_SPRING2, "models/Tileset/Tileset_Grass_Spring.png", 336, 32, 16, 16);
    r(atlas::FLOOR_GRASS_FALL, "models/Tileset/Tileset_Grass_Fall.png", 144, 32, 16, 16);
    r(atlas::FLOOR_GRASS_FALL2, "models/Tileset/Tileset_Grass_Fall.png", 336, 32, 16, 16);
    r(atlas::FLOOR_SNOW2, "models/Tileset/Tileset_Grass_Winter.png", 336, 32, 16, 16);
    r(atlas::FLOOR_DIRT, "models/Tileset/Tilled_Soil_and_wet_soil.png", 64, 0, 16, 16);
    r(atlas::G_TUFT, atlas::GARNISH_SHEET, 17, 65, 5, 7);
    r(atlas::G_FLOWERS_PINK, atlas::GARNISH_SHEET, 146, 65, 13, 15);
    r(atlas::G_FLOWERS_PURPLE, atlas::GARNISH_SHEET, 208, 65, 16, 15);
    r(atlas::G_FLOWER_WHITE, atlas::GARNISH_SHEET, 131, 72, 9, 4);
    r(atlas::G_BLUE_BUSH, atlas::GARNISH_SHEET, 98, 66, 13, 12);
    r(atlas::G_BUSH, atlas::GARNISH_SHEET, 65, 68, 13, 9);
    r(atlas::G_MUSH_TAN, atlas::GARNISH_SHEET, 272, 65, 16, 15);
    r(atlas::G_MUSH_TAN2, atlas::GARNISH_SHEET, 304, 65, 16, 15);
    r(atlas::G_MUSH_BLUE, atlas::GARNISH_SHEET, 289, 82, 15, 13);
    r(atlas::G_PEBBLES, atlas::GARNISH_SHEET, 113, 87, 14, 7);
    r(atlas::G_MUSH_BABY, atlas::GARNISH_SHEET, 49, 103, 13, 8);
    r(atlas::G_MUSH_BABY2, atlas::GARNISH_SHEET, 66, 97, 12, 8);
    r(atlas::G_PEBBLES_STONE, atlas::GARNISH_SHEET, 128, 96, 16, 16);
    r(atlas::G_PEBBLES_BURNT, atlas::GARNISH_SHEET, 304, 96, 16, 16);
    r(atlas::G_SPARKLE, atlas::GARNISH_SHEET, 192, 112, 16, 16);
    r(atlas::G_DROPLET, atlas::GARNISH_SHEET, 0, 112, 16, 16);
    r(atlas::G_PLANKS, atlas::GARNISH_SHEET, 16, 128, 16, 16);
    r(atlas::G_LEAF_SPRAY, atlas::GARNISH_SHEET, 176, 128, 12, 13);
    r(atlas::G_REED, atlas::GARNISH_SHEET, 192, 128, 16, 16);
    r(atlas::G_DRIFTWOOD, atlas::GARNISH_SHEET, 144, 144, 32, 16);
    r(atlas::G_MOSS, atlas::GARNISH_SHEET, 0, 144, 32, 16);
    r(atlas::WATER, "models/Tileset/Water_tile.png", 0, 0, 16, 16);

    r(atlas::PLOT_TILLED, "models/Tileset/Tilled_Soil_and_wet_soil.png", 16, 16, 16, 16);
    r(atlas::PLOT_WET, "models/Tileset/Tilled_Soil_and_wet_soil.png", 16, 80, 16, 16);
    r(atlas::CROP_STAGE_1, "models/Crops/Summer/Wheat.png", 0, 0, 16, 16);
    r(atlas::CROP_STAGE_2, "models/Crops/Summer/Wheat.png", 32, 0, 16, 16);
    r(atlas::CROP_STAGE_MATURE, "models/Crops/Summer/Wheat.png", 80, 0, 16, 16);

    r(atlas::DECO_WHEAT, "models/Crops/Summer/Wheat.png", 0, 0, 16, 16);
    r(atlas::DECO_WHEAT2, "models/Crops/Summer/Wheat.png", 48, 0, 16, 16);    r(atlas::DECO_CARROT, "models/Crops/Spring/Carrot.png", 64, 0, 16, 16);
    r(atlas::DECO_BROCCOLI, "models/Crops/Spring/Broccoli.png", 64, 0, 16, 16);
    r(atlas::DECO_POTATO, "models/Crops/Spring/Potato.png", 64, 0, 16, 16);
    r(atlas::DECO_ONION, "models/Crops/Spring/Onion.png", 112, 0, 16, 16);
    r(atlas::DECO_STRAWBERRY, "models/Crops/Spring/Strawberry.png", 64, 0, 16, 16);
    r(atlas::DECO_BLUEBERRY, "models/Crops/Spring/Blueberry.png", 82, 16, 16, 16);
    r(atlas::DECO_PUMPKIN, "models/Crops/Fall/Pumpkin.png", 0, 0, 16, 16);
    r(atlas::DECO_CORN, "models/Crops/Fall/Corn.png", 80, 0, 16, 32);
    r(atlas::DECO_EGGPLANT, "models/Crops/Fall/Eggplant.png", 0, 0, 16, 16);
    r(atlas::DECO_ROCK2, "models/Objects/Props/Summer/Stones_Summer.png", 36, 19, 12, 11);
    r(atlas::TREE_CHERRY, "models/Crops/Fruits_Tree/Spring/Cherry_Tree.png", 128, 0, 112, 48);
    r(atlas::TREE_ORANGE, "models/Crops/Fruits_Tree/Summer/Orange_Tree.png", 128, 0, 112, 48);
    r(atlas::TREE_APPLE, "models/Crops/Fruits_Tree/Fall/Apple_Tree.png", 144, 0, 112, 48);
    r(atlas::DECO_TREE2, "models/Objects/Tree/Common/Shadow/Mahogany_Tree.png", 123, 60, 38, 34);
    r(atlas::DECO_STONE, "models/Objects/Props/Spring/Ground_stones.png", 0, 0, 16, 16);

    r(atlas::CRIT_CHICKEN, "models/Animals/Farm/Chicken/Chicken_White.png", 1, 0, 32, 48);
    r(atlas::CRIT_SHEEP, "models/Animals/Farm/Sheep/Sheep_Male.png", 2, 15, 32, 62);
    r(atlas::CRIT_COW, "models/Animals/Farm/Cow/Common_Cow/Female_Cow_Brown.png", 0, 13, 32, 62);
    r(atlas::CRIT_FOX, "models/Animals/Forest/Fox/Red_Fox.png", 6, 17, 32, 62);
    r(atlas::CRIT_DEER, "models/Animals/Forest/Deer/Female/Idle.png", 5, 11, 32, 52);
    r(atlas::CRIT_RABBIT, "models/Animals/Forest/Rabbit/Rabbit_Brown.png", 1, 3, 30, 28);
    r(atlas::CRIT_BUTTERFLY, "models/Animals/Forest/Bugs/Butterfly/Common_Butterfly.png", 4, 4, 16, 12);
    r(atlas::CRIT_PENGUIN, "models/Animals/Forest/Penguin/Penguin.png", 1, 3, 16, 16);
    r(atlas::CRIT_CAPYBARA, "models/Animals/Forest/Capybara/Brown_Capybara.png", 6, 13, 32, 62);
    r(atlas::CRIT_DUCK, "models/Animals/Farm/Ducks/Duck_White.png", 0, 0, 16, 22);
    r(atlas::CRIT_PIG, "models/Animals/Farm/Pig/Pig_Pink.png", 0, 0, 16, 22);
    r(atlas::CRIT_GOAT, "models/Animals/Farm/Goat/Goat_Male_Brown.png", 0, 0, 16, 22);
    r(atlas::CRIT_OSTRICH, "models/Animals/Farm/Ostrich/Ostrich_Brown.png", 0, 0, 16, 16);
    r(atlas::CRIT_BEE, "models/Animals/Forest/Bugs/Bee/Bees.png", 0, 0, 16, 16);
    r(atlas::CRIT_CROW, "models/Animals/Forest/Crow/Crow.png", 0, 0, 32, 32);
    r(atlas::CRIT_FROG, "models/Animals/Forest/Frog/Frogs-Sheet.png", 0, 0, 16, 16);
    r(atlas::CRIT_TURTLE, "models/Animals/Forest/Turttle/Green/Idle.png", 0, 0, 32, 32);
    r(atlas::CRIT_MONARCH, "models/Animals/Forest/Bugs/Butterfly/Monarch_Butterfly.png", 0, 0, 16, 16);
    r(atlas::PROP_HAY_BALES, "models/Objects/Exterior/Hay_Bales.png", 0, 0, 16, 16);
    r(atlas::PROP_SCARECROW, "models/Objects/Exterior/Scarescrow.png", 0, 0, 16, 16);
    r(atlas::PROP_BIRDHOUSE, "models/Objects/Exterior/Birdhouse.png", 0, 0, 32, 32);
    r(atlas::PROP_WELL, "models/Objects/Exterior/Well.png", 0, 0, 16, 16);
    r(atlas::PROP_FEED_TROUGH, "models/Objects/Exterior/Feed_Trough.png", 0, 0, 16, 16);
    r(atlas::PROP_FENCE_WOOD, "models/Objects/Exterior/Fence_and_Bridge/Fence_Wood.png", 0, 0, 16, 16);
    r(atlas::PROP_FENCE_WHITE, "models/Objects/Exterior/Fence_and_Bridge/White_Fence.png", 0, 0, 16, 16);
    r(atlas::PROP_FENCE_STONE, "models/Objects/Exterior/Fence_and_Bridge/Fence_Stone.png", 0, 0, 16, 16);
    r(atlas::PROP_PATH_TILE, "models/Tileset/Path_tiles.png", 0, 0, 16, 16);
    r(atlas::FX_CLOUDS, "models/Objects/Props/clouds.png", 0, 0, 16, 16);
    r(atlas::FX_LEAVES_FALL, "models/Objects/Tree/Common/Effects/FX_Effects_Orange_Leafs_Fall_2.png", 0, 0, 16, 16);
    r(atlas::FX_SNOW, "models/Objects/Tree/Common/Effects/FX_Effects_Snow_Leafs_Winter_2.png", 0, 0, 16, 16);
    r(atlas::FX_BONFIRE, "models/Objects/Exterior/Mine_and_Dungeon/bonfire.png", 0, 0, 16, 16);
    r(atlas::PROP_WATER_EDGE, "models/Objects/Props/Water_props.png", 0, 0, 16, 16);
    for i in 0..6 {
        r(
            match i {
                0 => atlas::FX_LEAVES_FALL_0,
                1 => atlas::FX_LEAVES_FALL_1,
                2 => atlas::FX_LEAVES_FALL_2,
                3 => atlas::FX_LEAVES_FALL_3,
                4 => atlas::FX_LEAVES_FALL_4,
                _ => atlas::FX_LEAVES_FALL_5,
            },
            "models/Objects/Tree/Common/Effects/FX_Effects_Orange_Leafs_Fall_2.png",
            i * 16, 0, 16, 16,
        );
    }
    for i in 0..6 {
        r(
            match i {
                0 => atlas::FX_SNOW_0,
                1 => atlas::FX_SNOW_1,
                2 => atlas::FX_SNOW_2,
                3 => atlas::FX_SNOW_3,
                4 => atlas::FX_SNOW_4,
                _ => atlas::FX_SNOW_5,
            },
            "models/Objects/Tree/Common/Effects/FX_Effects_Snow_Leafs_Winter_2.png",
            i * 16, 0, 16, 16,
        );
    }
    for i in 0..6 {
        r(
            match i {
                0 => atlas::FX_BONFIRE_0,
                1 => atlas::FX_BONFIRE_1,
                2 => atlas::FX_BONFIRE_2,
                3 => atlas::FX_BONFIRE_3,
                4 => atlas::FX_BONFIRE_4,
                _ => atlas::FX_BONFIRE_5,
            },
            "models/Objects/Exterior/Mine_and_Dungeon/bonfire.png",
            i * 16, 0, 16, 16,
        );
    }
    for i in 0..9 {
        r(
            match i {
                0 => atlas::FX_CLOUDS_0,
                1 => atlas::FX_CLOUDS_1,
                2 => atlas::FX_CLOUDS_2,
                3 => atlas::FX_CLOUDS_3,
                4 => atlas::FX_CLOUDS_4,
                5 => atlas::FX_CLOUDS_5,
                6 => atlas::FX_CLOUDS_6,
                7 => atlas::FX_CLOUDS_7,
                _ => atlas::FX_CLOUDS_8,
            },
            "models/Objects/Props/clouds.png",
            i * 16, 0, 16, 16,
        );
    }
    for i in 0..4 {
        r(
            match i {
                0 => atlas::PROP_WATER_EDGE_0,
                1 => atlas::PROP_WATER_EDGE_1,
                2 => atlas::PROP_WATER_EDGE_2,
                _ => atlas::PROP_WATER_EDGE_3,
            },
            "models/Objects/Props/Water_props.png",
            i * 16, 0, 16, 16,
        );
    }
    for i in 0..7 {
        r(
            match i {
                0 => atlas::CRIT_BUTTERFLY_0,
                1 => atlas::CRIT_BUTTERFLY_1,
                2 => atlas::CRIT_BUTTERFLY_2,
                3 => atlas::CRIT_BUTTERFLY_3,
                4 => atlas::CRIT_BUTTERFLY_4,
                5 => atlas::CRIT_BUTTERFLY_5,
                _ => atlas::CRIT_BUTTERFLY_6,
            },
            "models/Animals/Forest/Bugs/Butterfly/Common_Butterfly.png",
            i * 16, 0, 16, 12,
        );
    }
    for i in 0..7 {
        r(
            match i {
                0 => atlas::CRIT_MONARCH_0,
                1 => atlas::CRIT_MONARCH_1,
                2 => atlas::CRIT_MONARCH_2,
                3 => atlas::CRIT_MONARCH_3,
                4 => atlas::CRIT_MONARCH_4,
                5 => atlas::CRIT_MONARCH_5,
                _ => atlas::CRIT_MONARCH_6,
            },
            "models/Animals/Forest/Bugs/Butterfly/Monarch_Butterfly.png",
            i * 16, 0, 16, 16,
        );
    }
    for i in 0..4 {
        r(
            match i {
                0 => atlas::CRIT_BEE_0,
                1 => atlas::CRIT_BEE_1,
                2 => atlas::CRIT_BEE_2,
                _ => atlas::CRIT_BEE_3,
            },
            "models/Animals/Forest/Bugs/Bee/Bees.png",
            i * 16, 0, 16, 16,
        );
    }
}

pub fn init_prop_textures(
    commands: Commands,
    atlas: Res<crate::slice::SlicedAtlas>,
    mut props: ResMut<PropTextures>,
) {
    if props.ready {
        return;
    }
    let Some(grass) = atlas.items.get(atlas::GRASS).cloned() else { return };
    let Some(grass_mature) = atlas.items.get(atlas::GRASS_MATURE).cloned() else { return };
    let Some(tree) = atlas.items.get(atlas::TREE).cloned() else { return };
    let Some(sapling) = atlas.items.get(atlas::SAPLING).cloned() else { return };
    let Some(rock) = atlas.items.get(atlas::ROCK).cloned() else { return };
    let Some(log) = atlas.items.get(atlas::LOG).cloned() else { return };
    let Some(bench) = atlas.items.get(atlas::BENCH).cloned() else { return };
    let Some(icon_seed) = atlas.items.get(atlas::ICON_SEED).cloned() else { return };
    let Some(icon_wood) = atlas.items.get(atlas::ICON_WOOD).cloned() else { return };
    let Some(icon_stone) = atlas.items.get(atlas::ICON_STONE).cloned() else { return };
    let Some(icon_grass) = atlas.items.get(atlas::ICON_GRASS).cloned() else { return };
    let Some(icon_log) = atlas.items.get(atlas::ICON_LOG).cloned() else { return };
    let Some(icon_pickaxe) = atlas.items.get(atlas::ICON_PICKAXE).cloned() else { return };
    let Some(icon_axe) = atlas.items.get(atlas::ICON_AXE).cloned() else { return };
    let Some(icon_shovel) = atlas.items.get(atlas::ICON_SHOVEL).cloned() else { return };
    let Some(icon_hoe) = atlas.items.get(atlas::ICON_HOE).cloned() else { return };
    let Some(icon_watering_can) = atlas.items.get(atlas::ICON_WATERING_CAN).cloned() else { return };
    let Some(icon_car) = atlas.items.get(atlas::ICON_CAR).cloned() else { return };
    let Some(icon_horse) = atlas.items.get(atlas::ICON_HORSE).cloned() else { return };
    let Some(icon_arrow_item) = atlas.items.get(atlas::ICON_ARROW_ITEM).cloned() else { return };
    let mut weapon_icons = std::collections::HashMap::new();
    let mut armor_icons = std::collections::HashMap::new();
    {
        use idlecore_core::player_combat::{ARMOR_PIECES, WEA_KINDS, WEA_MATERIALS};
        for (mi, (mat, _)) in WEA_MATERIALS.iter().enumerate() {
            for (ki, kind) in WEA_KINDS.iter().enumerate() {
                let key = format!("wae_{mi}_{ki}");
                let Some(handle) = atlas.items.get(&key).cloned() else { return };
                weapon_icons.insert(format!("{mat} {}", kind.name), handle);
            }
            for (pi, (piece, _)) in ARMOR_PIECES.iter().enumerate() {
                let key = format!("wae_armor_{mi}_{pi}");
                let Some(handle) = atlas.items.get(&key).cloned() else { return };
                armor_icons.insert(format!("{mat} {piece}"), handle);
            }
        }
    }
    let Some(plot_tilled) = atlas.items.get(atlas::PLOT_TILLED).cloned() else { return };
    let Some(plot_wet) = atlas.items.get(atlas::PLOT_WET).cloned() else { return };
    let Some(crop_stage_1) = atlas.items.get(atlas::CROP_STAGE_1).cloned() else { return };
    let Some(crop_stage_2) = atlas.items.get(atlas::CROP_STAGE_2).cloned() else { return };
    let Some(crop_stage_mature) = atlas.items.get(atlas::CROP_STAGE_MATURE).cloned() else { return };

    props.grass = grass;
    props.grass_aspect = grass_aspect();
    props.grass_mature = grass_mature;
    props.grass_mature_aspect = grass_mature_aspect();
    props.tree = tree;
    props.tree_aspect = tree_aspect();
    props.sapling = sapling;
    props.sapling_aspect = sapling_aspect();
    props.rock = rock;
    props.rock_aspect = rock_aspect();
    props.log = log;
    props.log_aspect = log_aspect();
    props.bench = bench;
    props.bench_aspect = bench_aspect();
    props.icon_seed = icon_seed;
    props.icon_wood = icon_wood;
    props.icon_stone = icon_stone;
    props.icon_grass = icon_grass;
    props.icon_log = icon_log;
    props.icon_pickaxe = icon_pickaxe;
    props.icon_axe = icon_axe;
    props.icon_shovel = icon_shovel;
    props.icon_hoe = icon_hoe;
    props.icon_watering_can = icon_watering_can;
    props.icon_car = icon_car;
    props.icon_horse = icon_horse;
    props.icon_arrow_item = icon_arrow_item;
    props.weapon_icons = weapon_icons;
    props.armor_icons = armor_icons;
    props.plot_tilled = plot_tilled;
    props.plot_wet = plot_wet;
    props.crop_stages = [crop_stage_1, crop_stage_2, crop_stage_mature];
    props.ready = true;

    info!("Prop/icon textures built from cropped EmanuelleDev art");
    let _ = commands;
}
