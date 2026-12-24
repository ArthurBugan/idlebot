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
    pub icon_horse: Handle<Image>,
    pub icon_arrow_item: Handle<Image>,
    pub weapon_icons: std::collections::HashMap<String, Handle<Image>>,
    pub armor_icons: std::collections::HashMap<String, Handle<Image>>,
    pub plot_tilled: Handle<Image>,
    pub plot_wet: Handle<Image>,
    pub crop_stages: [Handle<Image>; 3],
}

fn aspect(key: &str) -> f32 {
    let s = crate::art::size(key);
    s.x / s.y
}

pub fn enqueue_model_slices(
    mut requests: ResMut<crate::slice::SliceRequests>,
    asset_server: Res<AssetServer>,
) {
    use crate::art::{ITEMS, ITEMS_PNG, WORLD, WORLD_PNG};
    use crate::slice::{request, CropRect};
    let mut cut = |key: &str, path: &'static str, [x, y, w, h]: crate::art::Cell| {
        request(&mut requests, &asset_server, key, path, CropRect::new(x, y, w, h));
    };
    for (key, cell) in ITEMS {
        cut(key, ITEMS_PNG, cell);
    }
    for (key, cell) in WORLD {
        cut(key, WORLD_PNG, cell);
    }
    for good in idlecore_core::shop::DECOR {
        if let Some((path, cell)) = crate::art::find(&format!("{}/0", good.item)) {
            cut(good.item, path, cell);
        }
    }
}

pub fn init_prop_textures(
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
    props.grass_aspect = aspect(atlas::GRASS);
    props.grass_mature = grass_mature;
    props.grass_mature_aspect = aspect(atlas::GRASS_MATURE);
    props.tree = tree;
    props.tree_aspect = aspect(atlas::TREE);
    props.sapling = sapling;
    props.sapling_aspect = aspect(atlas::SAPLING);
    props.rock = rock;
    props.rock_aspect = aspect(atlas::ROCK);
    props.log = log;
    props.log_aspect = aspect(atlas::LOG);
    props.bench = bench;
    props.bench_aspect = aspect(atlas::BENCH);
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
    props.icon_horse = icon_horse;
    props.icon_arrow_item = icon_arrow_item;
    props.weapon_icons = weapon_icons;
    props.armor_icons = armor_icons;
    props.plot_tilled = plot_tilled;
    props.plot_wet = plot_wet;
    props.crop_stages = [crop_stage_1, crop_stage_2, crop_stage_mature];
    props.ready = true;

}
