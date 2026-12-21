use bevy::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crate::time_ext::now_unix_secs;
use spacetimedb_sdk::Table;
use std::collections::HashMap;
use idlecore_core::grid::world_pos_to_tile;
use idlecore_core::slots::{slot_center, slot_tile, world_pos_to_slot, SLOT_SIZE};
use idlecore_core::terrain::TerrainType;
use idlecore_core::world_detail::{city_cell, floor_detail, CityCellKind};
use idlecore_core::world_gen::{WaterClass, WorldGenConfig, hex_to_chunk_coord};
use crate::player::PlayerTransform;
use crate::plugins::world::StreamingWorldResource;

pub fn floor_depth(y: f32) -> f32 {
    -y * 0.25
}

pub const FLOOR_TILE_Z: f32 = -40_000.0;

pub fn floor_tile_z(image: &Handle<Image>) -> f32 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    image.id().hash(&mut h);
    FLOOR_TILE_Z + (h.finish() % 4096) as f32 * 0.05
}

pub fn prop_depth(y: f32) -> f32 {
    130_000.0 - y
}

#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct ActionTarget {
    pub x: i32,
    pub y: i32,
    pub slot_x: i32,
    pub slot_y: i32,
}

#[derive(Component)]
pub(crate) struct ActionBoxMarker;

fn slot_outline_image(width: u32, height: u32, srgb: [f32; 3], thickness_px: f32) -> Image {
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    let [r, g, b] = srgb.map(|c| (c * 255.0).round() as u8);
    for y in 0..height {
        for x in 0..width {
            let dx = (x as f32 + 0.5).min(width as f32 - x as f32 - 0.5);
            let dy = (y as f32 + 0.5).min(height as f32 - y as f32 - 0.5);
            let edge = dx.min(dy);
            let alpha = (thickness_px - edge + 0.5).clamp(0.0, 1.0);
            let i = ((y * width + x) * 4) as usize;
            pixels[i] = r;
            pixels[i + 1] = g;
            pixels[i + 2] = b;
            pixels[i + 3] = (alpha * 255.0).round() as u8;
        }
    }
    Image::new(
        Extent3d { width, height, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

pub fn spawn_action_box(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let w = (SLOT_SIZE * 12.0).round() as u32;
    let handle = images.add(slot_outline_image(w, w, [1.0, 0.95, 0.5], 2.0));
    commands.spawn((
        Name::new("action-box"),
        ActionBoxMarker,
        Sprite {
            image: handle,
            custom_size: Some(Vec2::splat(SLOT_SIZE * 0.62)),
            ..default()
        },
        Transform::from_xyz(f32::MAX, f32::MAX, 0.0),
        Visibility::Hidden,
    ));
}

#[allow(clippy::type_complexity)]
pub fn update_action_box(
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    widgets: Query<&Interaction>,
    minimap_state: Res<crate::minimap::MinimapState>,
    player_transform: Res<PlayerTransform>,
    mut target: ResMut<ActionTarget>,
    mut box_q: Query<
        (&mut Transform, &mut Sprite, &mut Visibility),
        (With<ActionBoxMarker>, Without<Camera2d>),
    >,
) {
    let Ok((mut transform, mut sprite, mut visibility)) = box_q.single_mut() else { return };

    let mut next = world_pos_to_slot(
        player_transform.translation.x,
        player_transform.translation.y,
    );

    if let Ok(window) = windows.single() {
        if let Some(cursor) = window.cursor_position() {
            let over_widget =
                widgets.iter().any(|i| matches!(i, Interaction::Hovered | Interaction::Pressed));
            let over_minimap = crate::minimap::cursor_over_rect(window, cursor, &minimap_state);
            if !over_widget && !over_minimap {
                if let Ok((camera, cam_transform)) = cameras.single() {
                    if let Ok(world) = camera.viewport_to_world_2d(cam_transform, cursor) {
                        next = world_pos_to_slot(world.x, world.y);
                    }
                }
            }
        }
    }
    let (sx, sy) = next;
    let (q, r) = slot_tile(sx, sy);
    target.slot_x = sx;
    target.slot_y = sy;
    target.x = q;
    target.y = r;

    let (cx, cy) = slot_center(sx, sy);
    let new_translation = Vec3::new(cx, cy, crate::world_floor::prop_depth(cy) + 0.4);
    if transform.translation != new_translation {
        transform.translation = new_translation;
    }
    if *visibility != Visibility::Visible {
        visibility.set_if_neq(Visibility::Visible);
    }

    let player_hex = world_pos_to_tile(
        player_transform.translation.x,
        player_transform.translation.y,
        WorldGenConfig::TILE_SIZE,
    );
    let in_range = idlecore_core::grid::WorldGrid::distance(q, r, player_hex.0, player_hex.1) <= 1;
    let tint = if in_range { Color::srgba(0.6, 1.0, 0.5, 0.95) } else { Color::srgba(0.9, 0.9, 0.9, 0.35) };
    if sprite.color != tint {
        sprite.color = tint;
    }
}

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

fn grass_aspect() -> f32 { 1.0 }
fn grass_mature_aspect() -> f32 { 1.0 }
fn tree_aspect() -> f32 { 38.0 / 34.0 }
fn sapling_aspect() -> f32 { 1.0 }
fn rock_aspect() -> f32 { 1.0 }
fn log_aspect() -> f32 { 2.0 }
fn bench_aspect() -> f32 { 1.0 }

pub mod atlas {
    pub const GRASS: &str = "grass";
    pub const GRASS_MATURE: &str = "grass_mature";
    pub const TREE: &str = "tree";
    pub const SAPLING: &str = "sapling";
    pub const ROCK: &str = "rock";
    pub const LOG: &str = "log";
    pub const BENCH: &str = "bench";
    pub const ICON_SEED: &str = "icon_seed";
    pub const ICON_WOOD: &str = "icon_wood";
    pub const ICON_STONE: &str = "icon_stone";
    pub const ICON_GRASS: &str = "icon_grass";
    pub const ICON_LOG: &str = "icon_log";
    pub const ICON_PICKAXE: &str = "icon_pickaxe";
    pub const ICON_AXE: &str = "icon_axe";
    pub const ICON_SHOVEL: &str = "icon_shovel";
    pub const ICON_HOE: &str = "icon_hoe";
    pub const ICON_WATERING_CAN: &str = "icon_watering_can";
    pub const ICON_CAR: &str = "icon_car";
    pub const ICON_HORSE: &str = "icon_horse";
    pub const ICON_STICK: &str = "icon_stick";
    pub const ICON_PEBBLE: &str = "icon_pebble";
    pub const ICON_ROPE: &str = "icon_rope";
    pub const ICON_LEATHER: &str = "icon_leather";
    pub const ICON_FEATHER: &str = "icon_feather";
    pub const ICON_SPORE: &str = "icon_spore";
    pub const ICON_COAL: &str = "icon_coal";
    pub const ICON_COPPER_ORE: &str = "icon_copper_ore";
    pub const ICON_IRON_ORE: &str = "icon_iron_ore";
    pub const ICON_COPPER_INGOT: &str = "icon_copper_ingot";
    pub const ICON_IRON_INGOT: &str = "icon_iron_ingot";
    pub const ICON_GOLD_ORE: &str = "icon_gold_ore";
    pub const ICON_GOLD_INGOT: &str = "icon_gold_ingot";
    pub const ICON_BANDAGE: &str = "icon_bandage";
    pub const ICON_POTION: &str = "icon_potion";
    pub const FURNACE: &str = "station_furnace";
    pub const ANVIL: &str = "station_anvil";
    pub const TD_SLIME: &str = "td_slime";
    pub const TD_SLIME_W0: &str = "td_slime_w0";
    pub const TD_SLIME_W1: &str = "td_slime_w1";
    pub const TD_SLIME_BLUE: &str = "td_slime_blue";
    pub const TD_SLIME_BLUE_W0: &str = "td_slime_blue_w0";
    pub const TD_SLIME_BLUE_W1: &str = "td_slime_blue_w1";
    pub const TD_SLIME_PINK: &str = "td_slime_pink";
    pub const TD_SLIME_PINK_W0: &str = "td_slime_pink_w0";
    pub const TD_SLIME_PINK_W1: &str = "td_slime_pink_w1";
    pub const TD_SLIME_PUPPLE: &str = "td_slime_pupple";
    pub const TD_SLIME_PUPPLE_W0: &str = "td_slime_pupple_w0";
    pub const TD_SLIME_PUPPLE_W1: &str = "td_slime_pupple_w1";
    pub const TD_SLIME_BLACK: &str = "td_slime_black";
    pub const TD_SLIME_BLACK_W0: &str = "td_slime_black_w0";
    pub const TD_SLIME_BLACK_W1: &str = "td_slime_black_w1";
    pub const TD_BIG_SLIME: &str = "td_big_slime";
    pub const TD_BIG_SLIME_W0: &str = "td_big_slime_w0";
    pub const TD_BIG_SLIME_W1: &str = "td_big_slime_w1";
    pub const TD_GOBLIN_SPEAR: &str = "td_goblin_spear";
    pub const TD_GOBLIN_SPEAR_W0: &str = "td_goblin_spear_w0";
    pub const TD_GOBLIN_SPEAR_W1: &str = "td_goblin_spear_w1";
    pub const TD_GOBLIN_ARCHER: &str = "td_goblin_archer";
    pub const TD_GOBLIN_ARCHER_W0: &str = "td_goblin_archer_w0";
    pub const TD_GOBLIN_ARCHER_W1: &str = "td_goblin_archer_w1";
    pub const TD_GOBLIN_BOMB: &str = "td_goblin_bomb";
    pub const TD_GOBLIN_BOMB_W0: &str = "td_goblin_bomb_w0";
    pub const TD_GOBLIN_BOMB_W1: &str = "td_goblin_bomb_w1";
    pub const TD_MYCONID: &str = "td_myconid";
    pub const TD_MYCONID_W0: &str = "td_myconid_w0";
    pub const TD_MYCONID_W1: &str = "td_myconid_w1";
    pub const TD_MYCONID_BLUE: &str = "td_myconid_blue";
    pub const TD_MYCONID_BLUE_W0: &str = "td_myconid_blue_w0";
    pub const TD_MYCONID_BLUE_W1: &str = "td_myconid_blue_w1";
    pub const TD_MYCONID_PINK: &str = "td_myconid_pink";
    pub const TD_MYCONID_PINK_W0: &str = "td_myconid_pink_w0";
    pub const TD_MYCONID_PINK_W1: &str = "td_myconid_pink_w1";
    pub const TD_MYCONID_PURPLE: &str = "td_myconid_purple";
    pub const TD_MYCONID_PURPLE_W0: &str = "td_myconid_purple_w0";
    pub const TD_MYCONID_PURPLE_W1: &str = "td_myconid_purple_w1";
    pub const TD_MYCONID_RED: &str = "td_myconid_red";
    pub const TD_MYCONID_RED_W0: &str = "td_myconid_red_w0";
    pub const TD_MYCONID_RED_W1: &str = "td_myconid_red_w1";
    pub const TD_BLUE_SPROUT: &str = "td_blue_sprout";
    pub const TD_BLUE_SPROUT_W0: &str = "td_blue_sprout_w0";
    pub const TD_BLUE_SPROUT_W1: &str = "td_blue_sprout_w1";
    pub const TD_PINK_SPROUT: &str = "td_pink_sprout";
    pub const TD_PINK_SPROUT_W0: &str = "td_pink_sprout_w0";
    pub const TD_PINK_SPROUT_W1: &str = "td_pink_sprout_w1";
    pub const TD_PURPLE_SPROUT: &str = "td_purple_sprout";
    pub const TD_PURPLE_SPROUT_W0: &str = "td_purple_sprout_w0";
    pub const TD_PURPLE_SPROUT_W1: &str = "td_purple_sprout_w1";
    pub const TD_SPIKE: &str = "td_spike";
    pub const TD_SPIKE_W0: &str = "td_spike_w0";
    pub const TD_SPIKE_W1: &str = "td_spike_w1";
    pub const TD_VENOM_BLOOM: &str = "td_venom_bloom";
    pub const TD_CAPITAL: &str = "td_capital";
    pub const TD_BARRICADE: &str = "td_barricade";
    pub const TD_ARROW_TOWER: &str = "td_arrow_tower";
    pub const TD_BALLISTA: &str = "td_ballista";
    pub const TD_WOOD_WALL: &str = "td_wood_wall";
    pub const TD_IRON_WALL: &str = "td_iron_wall";
    pub const TD_LANTERN: &str = "td_lantern";
    pub const TD_COCONUT: &str = "td_coconut";
    pub const TD_SNOWMAN: &str = "td_snowman";
    pub const TD_TRAP: &str = "td_trap";
    pub const TD_WEB: &str = "td_web";
    pub const TD_FIRE: &str = "td_fire";
    pub const ICON_CAPITAL_CORE: &str = "icon_capital_core";
    pub const ICON_METAL_PART: &str = "icon_metal_part";
    pub const ICON_BONE: &str = "icon_bone";
    pub const ICON_SLIME_GEL: &str = "icon_slime_gel";
    pub const ICON_BONE_BARRICADE: &str = "icon_bone_barricade";
    pub const ICON_ARROW_TOWER: &str = "icon_arrow_tower";
    pub const ICON_BALLISTA: &str = "icon_ballista";
    pub const ICON_ARROW_ITEM: &str = "icon_arrow_item";
    pub const ICON_WOOD_WALL: &str = "icon_wood_wall";
    pub const ICON_IRON_WALL: &str = "icon_iron_wall";
    pub const ICON_LANTERN: &str = "icon_lantern";
    pub const ICON_COCONUT: &str = "icon_coconut";
    pub const ICON_SNOWMAN: &str = "icon_snowman";
    pub const ICON_SPIKE_TRAP: &str = "icon_spike_trap";
    pub const ICON_WEB_TRAP: &str = "icon_web_trap";
    pub const ICON_FIRE_TRAP: &str = "icon_fire_trap";
    pub const FLOOR_GRASS: &str = "floor_grass";
    pub const FLOOR_SAND: &str = "floor_sand";
    pub const FLOOR_SNOW: &str = "floor_snow";
    pub const FLOOR_STONE: &str = "floor_stone";
    pub const FLOOR_GRASS_SUMMER2: &str = "floor_grass_summer2";
    pub const FLOOR_GRASS_SPRING: &str = "floor_grass_spring";
    pub const FLOOR_GRASS_SPRING2: &str = "floor_grass_spring2";
    pub const FLOOR_GRASS_FALL: &str = "floor_grass_fall";
    pub const FLOOR_GRASS_FALL2: &str = "floor_grass_fall2";
    pub const FLOOR_SNOW2: &str = "floor_snow2";
    pub const FLOOR_DIRT: &str = "floor_dirt";
    pub const WATER: &str = "water";
    pub const GARNISH_SHEET: &str = "models/Tileset/ALL_props_seasons.png";
    pub const G_TUFT: &str = "g_tuft";
    pub const G_FLOWERS_PINK: &str = "g_flowers_pink";
    pub const G_FLOWERS_PURPLE: &str = "g_flowers_purple";
    pub const G_FLOWER_WHITE: &str = "g_flower_white";
    pub const G_BLUE_BUSH: &str = "g_blue_bush";
    pub const G_BUSH: &str = "g_bush";
    pub const G_MUSH_TAN: &str = "g_mush_tan";
    pub const G_MUSH_TAN2: &str = "g_mush_tan2";
    pub const G_MUSH_BLUE: &str = "g_mush_blue";
    pub const G_PEBBLES: &str = "g_pebbles";
    pub const G_MUSH_BABY: &str = "g_mush_baby";
    pub const G_MUSH_BABY2: &str = "g_mush_baby2";
    pub const G_PEBBLES_STONE: &str = "g_pebbles_stone";
    pub const G_PEBBLES_BURNT: &str = "g_pebbles_burnt";
    pub const G_SPARKLE: &str = "g_sparkle";
    pub const G_DROPLET: &str = "g_droplet";
    pub const G_PLANKS: &str = "g_planks";
    pub const G_LEAF_SPRAY: &str = "g_leaf_spray";
    pub const G_REED: &str = "g_reed";
    pub const G_DRIFTWOOD: &str = "g_driftwood";
    pub const G_MOSS: &str = "g_moss";
    pub const PLOT_TILLED: &str = "plot_tilled";
    pub const PLOT_WET: &str = "plot_wet";
    pub const CROP_STAGE_1: &str = "crop_stage_1";
    pub const CROP_STAGE_2: &str = "crop_stage_2";
    pub const CROP_STAGE_MATURE: &str = "crop_stage_mature";
    pub const DECO_WHEAT: &str = "deco_wheat";
    pub const DECO_WHEAT2: &str = "deco_wheat2";
    pub const DECO_CARROT: &str = "deco_carrot";
    pub const DECO_BROCCOLI: &str = "deco_broccoli";
    pub const DECO_POTATO: &str = "deco_potato";
    pub const DECO_ONION: &str = "deco_onion";
    pub const DECO_STRAWBERRY: &str = "deco_strawberry";
    pub const DECO_BLUEBERRY: &str = "deco_blueberry";
    pub const DECO_ROCK2: &str = "deco_rock2";
    pub const DECO_TREE2: &str = "deco_tree2";
    pub const DECO_STONE: &str = "deco_stone";
    pub const CRIT_CHICKEN: &str = "crit_chicken";
    pub const CRIT_SHEEP: &str = "crit_sheep";
    pub const CRIT_COW: &str = "crit_cow";
    pub const CRIT_FOX: &str = "crit_fox";
    pub const CRIT_DEER: &str = "crit_deer";
    pub const CRIT_RABBIT: &str = "crit_rabbit";
    pub const CRIT_BUTTERFLY: &str = "crit_butterfly";
    pub const CRIT_PENGUIN: &str = "crit_penguin";
    pub const CRIT_CAPYBARA: &str = "crit_capybara";
    pub const CRIT_DUCK: &str = "crit_duck";
    pub const CRIT_PIG: &str = "crit_pig";
    pub const CRIT_GOAT: &str = "crit_goat";
    pub const CRIT_OSTRICH: &str = "crit_ostrich";
    pub const CRIT_BEE: &str = "crit_bee";
    pub const CRIT_CROW: &str = "crit_crow";
    pub const CRIT_FROG: &str = "crit_frog";
    pub const CRIT_TURTLE: &str = "crit_turtle";
    pub const CRIT_MONARCH: &str = "crit_monarch";
    pub const DECO_PUMPKIN: &str = "deco_pumpkin";
    pub const DECO_CORN: &str = "deco_corn";
    pub const DECO_EGGPLANT: &str = "deco_eggplant";
    pub const TREE_CHERRY: &str = "tree_cherry";
    pub const TREE_ORANGE: &str = "tree_orange";
    pub const TREE_APPLE: &str = "tree_apple";
    pub const PROP_HAY_BALES: &str = "prop_hay_bales";
    pub const PROP_SCARECROW: &str = "prop_scarecrow";
    pub const PROP_BIRDHOUSE: &str = "prop_birdhouse";
    pub const PROP_WELL: &str = "prop_well";
    pub const PROP_FEED_TROUGH: &str = "prop_feed_trough";
    pub const PROP_FENCE_WOOD: &str = "prop_fence_wood";
    pub const PROP_FENCE_WHITE: &str = "prop_fence_white";
    pub const PROP_FENCE_STONE: &str = "prop_fence_stone";
    pub const PROP_PATH_TILE: &str = "prop_path_tile";
    pub const FX_CLOUDS: &str = "fx_clouds";
    pub const FX_LEAVES_FALL: &str = "fx_leaves_fall";
    pub const FX_SNOW: &str = "fx_snow";
    pub const FX_BONFIRE: &str = "fx_bonfire";
    pub const PROP_WATER_EDGE: &str = "prop_water_edge";
    pub const FX_LEAVES_FALL_0: &str = "fx_leaves_fall_0";
    pub const FX_LEAVES_FALL_1: &str = "fx_leaves_fall_1";
    pub const FX_LEAVES_FALL_2: &str = "fx_leaves_fall_2";
    pub const FX_LEAVES_FALL_3: &str = "fx_leaves_fall_3";
    pub const FX_LEAVES_FALL_4: &str = "fx_leaves_fall_4";
    pub const FX_LEAVES_FALL_5: &str = "fx_leaves_fall_5";
    pub const FX_SNOW_0: &str = "fx_snow_0";
    pub const FX_SNOW_1: &str = "fx_snow_1";
    pub const FX_SNOW_2: &str = "fx_snow_2";
    pub const FX_SNOW_3: &str = "fx_snow_3";
    pub const FX_SNOW_4: &str = "fx_snow_4";
    pub const FX_SNOW_5: &str = "fx_snow_5";
    pub const FX_BONFIRE_0: &str = "fx_bonfire_0";
    pub const FX_BONFIRE_1: &str = "fx_bonfire_1";
    pub const FX_BONFIRE_2: &str = "fx_bonfire_2";
    pub const FX_BONFIRE_3: &str = "fx_bonfire_3";
    pub const FX_BONFIRE_4: &str = "fx_bonfire_4";
    pub const FX_BONFIRE_5: &str = "fx_bonfire_5";
    pub const FX_CLOUDS_0: &str = "fx_clouds_0";
    pub const FX_CLOUDS_1: &str = "fx_clouds_1";
    pub const FX_CLOUDS_2: &str = "fx_clouds_2";
    pub const FX_CLOUDS_3: &str = "fx_clouds_3";
    pub const FX_CLOUDS_4: &str = "fx_clouds_4";
    pub const FX_CLOUDS_5: &str = "fx_clouds_5";
    pub const FX_CLOUDS_6: &str = "fx_clouds_6";
    pub const FX_CLOUDS_7: &str = "fx_clouds_7";
    pub const FX_CLOUDS_8: &str = "fx_clouds_8";
    pub const PROP_WATER_EDGE_0: &str = "prop_water_edge_0";
    pub const PROP_WATER_EDGE_1: &str = "prop_water_edge_1";
    pub const PROP_WATER_EDGE_2: &str = "prop_water_edge_2";
    pub const PROP_WATER_EDGE_3: &str = "prop_water_edge_3";
    pub const CRIT_BUTTERFLY_0: &str = "crit_butterfly_0";
    pub const CRIT_BUTTERFLY_1: &str = "crit_butterfly_1";
    pub const CRIT_BUTTERFLY_2: &str = "crit_butterfly_2";
    pub const CRIT_BUTTERFLY_3: &str = "crit_butterfly_3";
    pub const CRIT_BUTTERFLY_4: &str = "crit_butterfly_4";
    pub const CRIT_BUTTERFLY_5: &str = "crit_butterfly_5";
    pub const CRIT_BUTTERFLY_6: &str = "crit_butterfly_6";
    pub const CRIT_MONARCH_0: &str = "crit_monarch_0";
    pub const CRIT_MONARCH_1: &str = "crit_monarch_1";
    pub const CRIT_MONARCH_2: &str = "crit_monarch_2";
    pub const CRIT_MONARCH_3: &str = "crit_monarch_3";
    pub const CRIT_MONARCH_4: &str = "crit_monarch_4";
    pub const CRIT_MONARCH_5: &str = "crit_monarch_5";
    pub const CRIT_MONARCH_6: &str = "crit_monarch_6";
    pub const CRIT_BEE_0: &str = "crit_bee_0";
    pub const CRIT_BEE_1: &str = "crit_bee_1";
    pub const CRIT_BEE_2: &str = "crit_bee_2";
    pub const CRIT_BEE_3: &str = "crit_bee_3";
}

fn leak_path(path: String) -> &'static str {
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

#[derive(Component)]
pub struct SceneryTrunk(pub i32, pub i32, pub &'static str);

#[derive(Component)]
pub struct TreeShake(pub f32);

#[derive(Component)]
pub struct TreeHitAnim(pub f32);

#[derive(Component)]
pub struct FallingTree {
    t: f32,
    dir: f32,
}

#[derive(Component)]
pub struct LogPop(f32);

const HIT_FRAME_SECS: [f32; 4] = [0.0, 0.07, 0.11, 0.11];

pub fn sync_scenery_stumps(
    mut commands: Commands,
    time: Res<Time>,
    net: Res<crate::net::plugin::Net>,
    sliced: Res<crate::slice::SlicedAtlas>,
    player: Res<PlayerTransform>,
    mut seen: Local<HashMap<u64, u8>>,
    mut every: Local<f32>,
    mut trees: Query<(Entity, &SceneryTrunk, &mut Visibility, &mut Transform, &mut Sprite, Option<&mut TreeShake>, Option<&mut TreeHitAnim>)>,
    mut falling: Query<(Entity, &mut FallingTree, &mut Transform, &mut Sprite), Without<SceneryTrunk>>,
    mut logs: Query<(Entity, &mut LogPop, &mut Transform, &mut Sprite), (Without<SceneryTrunk>, Without<FallingTree>)>,
) {
    use crate::nature_art::{hit_key, stump_key};
    let dt = time.delta_secs();
    let image = |key: &str| sliced.items.get(key).cloned();
    for (e, trunk, _, mut tf, mut sprite, shake, hit) in trees.iter_mut() {
        if let Some(mut sh) = shake {
            sh.0 -= dt;
            if sh.0 <= 0.0 {
                tf.rotation = Quat::IDENTITY;
                commands.entity(e).remove::<TreeShake>();
            } else {
                tf.rotation = Quat::from_rotation_z((sh.0 * 40.0).sin() * 0.06 * sh.0 / 0.35);
            }
        }
        if let Some(mut h) = hit {
            h.0 += dt;
            let mut acc = 0.0;
            let mut frame = None;
            for (i, d) in HIT_FRAME_SECS.iter().enumerate().skip(1) {
                acc += d;
                if h.0 < acc {
                    frame = Some(i as u32);
                    break;
                }
            }
            let key = match frame {
                Some(f) => hit_key(trunk.2, f),
                None => {
                    commands.entity(e).remove::<TreeHitAnim>();
                    trunk.2.to_string()
                }
            };
            if let Some(img) = image(&key) {
                sprite.image = img;
            }
        }
    }
    for (e, mut f, mut tf, mut sprite) in falling.iter_mut() {
        f.t += dt;
        let k = (f.t / 0.7).min(1.0);
        tf.rotation = Quat::from_rotation_z(f.dir * k * k * std::f32::consts::FRAC_PI_2);
        let fade = ((f.t - 0.7) / 0.35).clamp(0.0, 1.0);
        sprite.color = Color::srgba(1.0, 1.0, 1.0, 1.0 - fade);
        if f.t > 1.05 {
            commands.entity(e).despawn();
        }
    }
    for (e, mut l, mut tf, mut sprite) in logs.iter_mut() {
        l.0 += dt;
        let k = (l.0 / 0.25).min(1.0);
        tf.scale = Vec3::splat(0.4 + 0.6 * k);
        let fade = ((l.0 - 1.6) / 0.5).clamp(0.0, 1.0);
        sprite.color = Color::srgba(1.0, 1.0, 1.0, 1.0 - fade);
        if l.0 > 2.1 {
            commands.entity(e).despawn();
        }
    }
    *every -= dt;
    if *every > 0.0 {
        return;
    }
    *every = 0.1;
    let now = crate::time_ext::now_unix_secs();
    let rows: HashMap<u64, (u8, u64)> = {
        use crate::net::gen::SceneryStumpTableAccess;
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        conn.db.scenery_stump().iter().map(|r| (r.key, (r.hits, r.regrow_at))).collect()
    };
    let me = player.translation.truncate();
    for (e, trunk, mut vis, tf, mut sprite, _, _) in trees.iter_mut() {
        let key = idlecore_core::scenery::stump_key(trunk.0, trunk.1);
        let (hits, regrow) = rows.get(&key).copied().unwrap_or((0, 0));
        let felled = regrow > now;
        if *vis != Visibility::Visible {
            vis.set_if_neq(Visibility::Visible);
        }
        let prev = seen.insert(key, if felled { u8::MAX } else { hits });
        let was_felled = prev == Some(u8::MAX);
        if felled && !was_felled {
            if let Some(stump) = image(&stump_key(trunk.2)) {
                if prev.is_some() {
                    let dir = if tf.translation.x >= me.x { -1.0 } else { 1.0 };
                    commands.spawn((
                        Name::new("falling-tree"),
                        FallingTree { t: 0.0, dir },
                        Sprite { image: image(trunk.2).unwrap_or_else(|| sprite.image.clone()), custom_size: sprite.custom_size, flip_x: sprite.flip_x, ..default() },
                        bevy::sprite::Anchor::BOTTOM_CENTER,
                        Transform::from_translation(tf.translation + Vec3::Z * 0.01),
                    ));
                    if let Some(log) = image(crate::nature_art::LOGS_KEY) {
                        let side = -dir * crate::nature_art::TEXEL * 14.0;
                        commands.spawn((
                            Name::new("log-pop"),
                            LogPop(0.0),
                            Sprite { image: log, custom_size: Some(Vec2::new(32.0, 16.0) * crate::nature_art::TEXEL * 0.7), ..default() },
                            bevy::sprite::Anchor::BOTTOM_CENTER,
                            Transform::from_translation(tf.translation + Vec3::new(side, 0.0, 0.02)),
                        ));
                    }
                }
                sprite.image = stump;
                commands.entity(e).remove::<TreeHitAnim>().remove::<TreeShake>();
            }
        } else if !felled && was_felled {
            if let Some(img) = image(trunk.2) {
                sprite.image = img;
            }
        } else if !felled && prev.is_some_and(|b| hits > b) {
            commands.entity(e).insert((TreeShake(0.35), TreeHitAnim(0.0)));
        }
    }
}

pub const TRUNK_RADIUS: Vec2 = Vec2::new(0.95, 0.55);

pub fn trunk_base(t: &Transform) -> Vec2 {
    Vec2::new(t.translation.x, t.translation.y + crate::nature_art::TEXEL * 2.5)
}

pub fn hits_trunk(trunks: &[Vec2], p: Vec2) -> bool {
    trunks.iter().any(|c| {
        let d = (p - *c) / TRUNK_RADIUS;
        d.length_squared() < 1.0
    })
}

pub const DECO_MIN_ZOOM: f32 = 12.0;
const DECO_SPAWNS_PER_PASS: usize = 400;

struct DecoArt {
    key: &'static str,
    height: f32,
    aspect: f32,
    tint: [f32; 3],
    anim: Option<(&'static str, usize)>,
}

const fn art(key: &'static str, height: f32, w: f32, h: f32, tint: [f32; 3]) -> DecoArt {
    DecoArt { key, height, aspect: w / h, tint, anim: None }
}

const WHITE: [f32; 3] = [1.0, 1.0, 1.0];

fn deco_art(kind: &str) -> Option<DecoArt> {
    Some(match kind {
        "flowers_pink" => art(atlas::G_FLOWERS_PINK, 0.9, 13.0, 15.0, WHITE),
        "flowers_purple" => art(atlas::G_FLOWERS_PURPLE, 0.85, 16.0, 15.0, WHITE),
        "flower_white" => art(atlas::G_FLOWER_WHITE, 0.5, 9.0, 4.0, WHITE),
        "flower_white_dry" => art(atlas::G_FLOWER_WHITE, 0.5, 9.0, 4.0, [1.15, 1.05, 0.8]),
        "blue_bush" => art(atlas::G_BLUE_BUSH, 0.9, 13.0, 12.0, [1.0, 1.05, 1.1]),
        "bush" => art(atlas::G_BUSH, 0.8, 13.0, 9.0, WHITE),
        "bush_dry" => art(atlas::G_BUSH, 0.75, 13.0, 9.0, [1.15, 1.05, 0.75]),
        "bush_forest" => art(atlas::G_BUSH, 0.85, 13.0, 9.0, [0.85, 1.0, 0.92]),
        "bush_jungle" => art(atlas::G_BUSH, 0.9, 13.0, 9.0, [0.8, 1.15, 0.9]),
        "mush_tan" => art(atlas::G_MUSH_TAN, 0.8, 16.0, 15.0, [1.05, 1.0, 0.95]),
        "mush_tan_forest" => art(atlas::G_MUSH_TAN, 0.8, 16.0, 15.0, [0.92, 0.95, 1.0]),
        "mush_tan2_forest" => art(atlas::G_MUSH_TAN2, 0.75, 16.0, 15.0, [0.9, 0.95, 1.0]),
        "mush_tan2_jungle" => art(atlas::G_MUSH_TAN2, 0.8, 16.0, 15.0, [0.85, 1.05, 0.95]),
        "mush_blue" => art(atlas::G_MUSH_BLUE, 0.8, 15.0, 13.0, [1.0, 1.05, 1.1]),
        "mush_baby" => art(atlas::G_MUSH_BABY, 0.55, 13.0, 8.0, WHITE),
        "mush_baby2" => art(atlas::G_MUSH_BABY2, 0.75, 12.0, 8.0, [0.95, 1.05, 1.15]),
        "tuft" => art(atlas::G_TUFT, 0.55, 5.0, 7.0, WHITE),
        "tuft_dry" => art(atlas::G_TUFT, 0.6, 5.0, 7.0, [1.2, 1.05, 0.72]),
        "pebbles" => art(atlas::G_PEBBLES, 0.5, 14.0, 7.0, WHITE),
        "pebbles_forest" => art(atlas::G_PEBBLES, 0.45, 14.0, 7.0, [0.8, 0.85, 0.9]),
        "pebbles_desert" => art(atlas::G_PEBBLES, 0.55, 14.0, 7.0, [1.05, 1.0, 0.95]),
        "pebbles_frost" => art(atlas::G_PEBBLES, 0.5, 13.0, 8.0, [1.05, 1.2, 1.3]),
        "pebbles_toxic" => art(atlas::G_PEBBLES, 0.6, 13.0, 8.0, [0.72, 0.95, 0.78]),
        "pebbles_stone" => art(atlas::G_PEBBLES_STONE, 1.2, 16.0, 16.0, [1.0, 1.0, 1.05]),
        "pebbles_stone_desert" => art(atlas::G_PEBBLES_STONE, 1.1, 16.0, 16.0, [1.1, 1.0, 0.9]),
        "pebbles_burnt" => art(atlas::G_PEBBLES_BURNT, 0.9, 16.0, 16.0, [0.75, 1.0, 0.8]),
        "leaf_spray_forest" => art(atlas::G_LEAF_SPRAY, 0.9, 12.0, 13.0, [0.9, 1.0, 0.95]),
        "leaf_spray_jungle" => art(atlas::G_LEAF_SPRAY, 0.95, 12.0, 13.0, [0.85, 1.1, 0.9]),
        "driftwood" => art(atlas::G_DRIFTWOOD, 0.8, 32.0, 16.0, [1.1, 1.05, 0.95]),
        "sparkle_frost" => art(atlas::G_SPARKLE, 0.5, 16.0, 16.0, [1.0, 1.0, 1.15]),
        "sparkle_taiga" => art(atlas::G_SPARKLE, 0.55, 16.0, 16.0, [0.95, 1.0, 1.1]),
        "droplet_toxic" => art(atlas::G_DROPLET, 0.6, 16.0, 16.0, [0.6, 1.1, 0.7]),
        "butterfly" => DecoArt { anim: Some(("crit_butterfly_", 7)), ..art(atlas::CRIT_BUTTERFLY, 0.6, 1.0, 1.0, WHITE) },
        "monarch" => DecoArt { anim: Some(("crit_monarch_", 7)), ..art(atlas::CRIT_MONARCH, 0.6, 1.0, 1.0, WHITE) },
        "bee" => DecoArt { anim: Some(("crit_bee_", 4)), ..art(atlas::CRIT_BEE, 0.5, 1.0, 1.0, WHITE) },
        "crow" => art(atlas::CRIT_CROW, 0.8, 1.0, 1.0, WHITE),
        "rabbit" => art(atlas::CRIT_RABBIT, 0.9, 1.0, 1.0, WHITE),
        "fox" => art(atlas::CRIT_FOX, 1.1, 1.0, 1.0, WHITE),
        "frog" => art(atlas::CRIT_FROG, 0.7, 1.0, 1.0, WHITE),
        "turtle" => art(atlas::CRIT_TURTLE, 0.6, 1.0, 1.0, WHITE),
        "penguin" => art(atlas::CRIT_PENGUIN, 1.0, 1.0, 1.0, WHITE),
        "goat" => art(atlas::CRIT_GOAT, 1.0, 1.0, 1.0, WHITE),
        _ => return None,
    })
}

#[derive(Component)]
pub struct DecoAnim {
    frames: Vec<Handle<Image>>,
    index: usize,
    timer: Timer,
}

#[derive(Resource, Default)]
pub struct GroundDecoState {
    pub visuals: HashMap<u64, (Entity, (i32, i32))>,
}

pub fn update_ground_deco(
    mut commands: Commands,
    net: Res<crate::net::plugin::Net>,
    player_transform: Res<PlayerTransform>,
    extent: Res<crate::plugins::camera::ViewExtent>,
    zoom: Res<crate::plugins::camera::CameraZoom>,
    atlas: Res<crate::slice::SlicedAtlas>,
    time: Res<Time>,
    mut next_scan: Local<f64>,
    mut last: Local<(f32, f32, f32)>,
    mut state: ResMut<GroundDecoState>,
    mut moved_q: Query<&mut Transform>,
) {
    if zoom.scale < DECO_MIN_ZOOM {
        if !state.visuals.is_empty() {
            info!("GROUND-DECO culled at zoom {:.1}", zoom.scale);
        }
        for (_, (e, _)) in state.visuals.drain() {
            commands.entity(e).try_despawn();
        }
        return;
    }
    let px = player_transform.translation.x;
    let py = player_transform.translation.y;
    let radius = (extent.half_diagonal * 1.15).clamp(30.0, 110.0);
    let now = time.elapsed_secs_f64();
    let moved = ((px - last.0).powi(2) + (py - last.1).powi(2)).sqrt();
    let interval = if moved > 2.0 || (radius - last.2).abs() > 1.0 { 0.12 } else { 1.0 };
    if now < *next_scan {
        return;
    }
    *next_scan = now + interval;
    *last = (px, py, radius);

    let conn_guard = net.conn.lock().unwrap();
    let Some(conn) = conn_guard.as_ref() else { return };
    use crate::net::gen::GroundDecoTableAccess;

    let mut seen: std::collections::HashSet<u64> = std::collections::HashSet::new();
    let mut pending: Vec<(f32, u64, f32, f32, String)> = Vec::new();
    for row in conn.db.ground_deco().iter() {
        let coord = idlecore_core::grid::TileCoord::from_id(row.hex_id);
        let (hx, hy) = row_world_center(coord.x, coord.y);
        let (wx, wy) = (hx + row.offset_x, hy + row.offset_y);
        let d2 = (wx - px).powi(2) + (wy - py).powi(2);
        if d2 > radius * radius {
            continue;
        }
        seen.insert(row.deco_id);
        let key = ((wx * 16.0) as i32, (wy * 16.0) as i32);
        match state.visuals.get_mut(&row.deco_id) {
            Some((_, k)) if *k == key => {}
            Some((e, k)) => {
                if let Ok(mut t) = moved_q.get_mut(*e) {
                    t.translation = Vec3::new(wx, wy, prop_depth(wy));
                }
                *k = key;
            }
            None => pending.push((d2, row.deco_id, wx, wy, row.kind.clone())),
        }
    }
    drop(conn_guard);

    if pending.len() > DECO_SPAWNS_PER_PASS {
        pending.sort_by(|a, b| a.0.total_cmp(&b.0));
        pending.truncate(DECO_SPAWNS_PER_PASS);
    }
    for (_, id, wx, wy, kind) in pending {
        let Some(a) = deco_art(&kind) else { continue };
        let Some(image) = atlas.items.get(a.key).cloned() else {
            *next_scan = now + 0.12;
            continue;
        };
        let (size, tint) = (Vec2::new(a.height * a.aspect, a.height), Color::srgb(a.tint[0], a.tint[1], a.tint[2]));
        let mut e = commands.spawn((
            Name::new("ground-deco"),
            Sprite {
                image,
                custom_size: Some(size),
                color: tint,
                flip_x: id % 2 == 0,
                ..default()
            },
            bevy::sprite::Anchor::BOTTOM_CENTER,
            Transform::from_xyz(wx, wy, prop_depth(wy)),
        ));
        if let Some((prefix, n)) = a.anim {
            let frames: Vec<Handle<Image>> = (0..n)
                .filter_map(|i| atlas.items.get(&format!("{prefix}{i}")).cloned())
                .collect();
            if frames.len() == n {
                e.insert(DecoAnim {
                    index: (id as usize) % n,
                    frames,
                    timer: Timer::from_seconds(0.14, TimerMode::Repeating),
                });
            }
        }
        state.visuals.insert(id, (e.id(), ((wx * 16.0) as i32, (wy * 16.0) as i32)));
    }

    debug!(
        "GROUND-DECO zoom {:.1} radius {:.0} near {} drawn {} at ({px:.0},{py:.0})",
        zoom.scale, radius, seen.len(), state.visuals.len()
    );
    let stale: Vec<u64> = state.visuals.keys().filter(|id| !seen.contains(id)).copied().collect();
    for id in stale {
        if let Some((e, _)) = state.visuals.remove(&id) {
            commands.entity(e).try_despawn();
        }
    }
}

pub fn animate_ground_deco(time: Res<Time>, mut q: Query<(&mut Sprite, &mut DecoAnim)>) {
    for (mut sprite, mut anim) in &mut q {
        anim.timer.tick(time.delta());
        if anim.timer.just_finished() {
            anim.index = (anim.index + 1) % anim.frames.len();
            sprite.image = anim.frames[anim.index].clone();
        }
    }
}

fn slot_hash(sx: i32, sy: i32, salt: u32) -> u32 {
    let mut x = (sx as u32).wrapping_mul(0x9E37_79B9)
        ^ (sy as u32).wrapping_mul(0x85EB_CA6B)
        ^ salt.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 13;
    x = x.wrapping_mul(0x27D4_EB2F);
    x ^= x >> 16;
    x
}

#[derive(Resource, Default)]
pub struct SolidFloorTextures {
    pub by_terrain: HashMap<TerrainType, Vec<(Handle<Image>, [f32; 3])>>,
    pub path_variants: Vec<(Handle<Image>, [f32; 3])>,
}

#[derive(Resource, Default)]
pub struct RaidPathSlots {
    pub lane: std::collections::HashSet<(i32, i32)>,
    pub pad: std::collections::HashSet<(i32, i32)>,
    pub dirty: bool,
}

pub fn init_solid_floor_textures(
    mut solid: ResMut<SolidFloorTextures>,
    mut images: ResMut<Assets<Image>>,
    mut done: Local<bool>,
) {
    if *done || !solid.by_terrain.is_empty() {
        return;
    }
    let mut make = |pal: crate::ground_art::GroundPalette, salt: u32| -> Vec<(Handle<Image>, [f32; 3])> {
        (0..crate::ground_art::GROUND_VARIANTS as u32)
            .map(|v| (images.add(crate::ground_art::ground_image(pal, salt * 31 + v + 1)), [1.0, 1.0, 1.0]))
            .collect()
    };
    solid.path_variants = make(crate::ground_art::path_palette(), 97);
    for (i, terrain) in terrains_iter().enumerate() {
        if terrain == TerrainType::City {
            continue;
        }
        let variants = make(crate::ground_art::palette(terrain), i as u32 + 1);
        solid.by_terrain.insert(terrain, variants);
    }
    *done = true;
}

pub fn soften_tint(t: [f32; 3], amount: f32) -> [f32; 3] {
    [1.0 + (t[0] - 1.0) * amount, 1.0 + (t[1] - 1.0) * amount, 1.0 + (t[2] - 1.0) * amount]
}

fn terrains_iter() -> impl Iterator<Item = TerrainType> {
    [
        TerrainType::Grass,
        TerrainType::Forest,
        TerrainType::Desert,
        TerrainType::Polluted,
        TerrainType::Tundra,
        TerrainType::Taiga,
        TerrainType::Grassland,
        TerrainType::TropicalRainforest,
        TerrainType::Mountain,
        TerrainType::City,
    ]
    .into_iter()
}

#[cfg(test)]
fn cell_variant(q: i32, r: i32, n: usize) -> usize {
    let mut x = (q as u32).wrapping_mul(0x9E37_79B9) ^ (r as u32).wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 16;
    (x % n as u32) as usize
}

#[derive(Resource, Default)]
pub struct WorldObjectState {
    pub visuals: HashMap<u64, Entity>,
    pub rendered: HashMap<u64, (String, bool, i32, i32, u8)>,
}

fn kind_height(kind: &str, mature: bool) -> f32 {
    match kind {
        "Grass" if mature => 1.8,
        "Grass" => 0.9,
        "Rock" => 2.2,
        "Tree" if mature => 4.2,
        "Tree" => 2.4,
        "Log" => 1.3,
        "CraftBench" => 2.6,
        "Campfire" => 3.8,
        _ => 2.0,
    }
}

pub const HIT_SHAKE_SECS: f32 = 0.28;

#[derive(Component)]
pub struct HitShake {
    pub base_x: f32,
    pub left: f32,
}

pub fn damage_wear(kind: &str, hits: u8) -> f32 {
    let max = match kind {
        "Rock" => idlecore_core::crafting::ROCK_HAND_HITS,
        "Tree" => idlecore_core::crafting::TREE_SHAKES,
        _ => return 0.0,
    };
    (hits as f32 / max.max(1) as f32).clamp(0.0, 1.0)
}

pub fn shake_hit_objects(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Transform, &mut HitShake)>) {
    for (e, mut tf, mut shake) in &mut q {
        shake.left -= time.delta_secs();
        if shake.left <= 0.0 {
            tf.translation.x = shake.base_x;
            commands.entity(e).remove::<HitShake>();
            continue;
        }
        let k = shake.left / HIT_SHAKE_SECS;
        tf.translation.x = shake.base_x + (shake.left * 70.0).sin() * 0.18 * k;
    }
}

pub fn update_world_object_visuals(
    mut commands: Commands,
    sliced: Res<crate::slice::SlicedAtlas>,
    net: Res<crate::net::plugin::Net>,
    player_transform: Res<PlayerTransform>,
    extent: Res<crate::plugins::camera::ViewExtent>,
    props: Res<PropTextures>,
    time: Res<Time>,
    mut next_scan: Local<f64>,
    mut last_px: Local<f32>,
    mut last_py: Local<f32>,
    mut state: ResMut<WorldObjectState>,
) {
    if !props.ready {
        return;
    }
    let px = player_transform.translation.x;
    let py = player_transform.translation.y;
    let moved = ((px - *last_px).powi(2) + (py - *last_py).powi(2)).sqrt();
    let interval = if moved > 2.0 { 0.15 } else { 1.0 };
    if time.elapsed_secs_f64() < *next_scan {
        return;
    }
    *next_scan = time.elapsed_secs_f64() + interval;
    *last_px = px;
    *last_py = py;
    let conn_guard = net.conn.lock().unwrap();
    let Some(conn) = conn_guard.as_ref() else { return };
    let max_dist = (RENDER_RADIUS_HEXES + 2.0 * WorldGenConfig::TILE_SIZE)
        .max((extent.half_diagonal * 1.1).min(230.0));

    let now = now_unix_secs();

    let mut seen: std::collections::HashSet<u64> = std::collections::HashSet::new();
    let mut pending: Vec<(f32, u64)> = Vec::new();
    for row in crate::net::gen::WorldObjectTableAccess::world_object(&conn.db).iter() {
        let coord = idlecore_core::grid::TileCoord::from_id(row.hex_id);
        let (hx, hy) = row_world_center(coord.x, coord.y);
        let wx = hx + row.offset_x;
        let wy = hy + row.offset_y;
        if (wx - px).powi(2) + (wy - py).powi(2) > max_dist * max_dist {
            continue;
        }
        seen.insert(row.object_id);

        let mature = row.mature_at == 0 || now >= row.mature_at;
        let key = (
            row.kind.clone(),
            mature,
            (wx * 16.0) as i32,
            (wy * 16.0) as i32,
            row.hits,
        );
        if state.rendered.get(&row.object_id) == Some(&key) {
            continue;
        }
        let dx = wx - px;
        let dy = wy - py;
        pending.push((dx * dx + dy * dy, row.object_id));
    }

    if pending.len() > SPRITE_SPAWNS_PER_PASS {
        pending.sort_by(|a, b| a.0.total_cmp(&b.0));
        pending.truncate(SPRITE_SPAWNS_PER_PASS);
    }

    for (_, object_id) in pending {
        let Some(row) = crate::net::gen::WorldObjectTableAccess::world_object(&conn.db)
            .object_id()
            .find(&object_id)
        else {
            continue;
        };
        let coord = idlecore_core::grid::TileCoord::from_id(row.hex_id);
        let (hx, hy) = row_world_center(coord.x, coord.y);
        let wx = hx + row.offset_x;
        let wy = hy + row.offset_y;
        let mature = row.mature_at == 0 || now >= row.mature_at;
        let flip = row.object_id % 2 == 0;
        let (handle, height, aspect, tint) = match row.kind.as_str() {
            "Grass" => {
                if mature {
                    (
                        &props.grass_mature,
                        kind_height("Grass", true),
                        props.grass_mature_aspect,
                        Color::srgb(0.42, 0.72, 0.38),
                    )
                } else {
                    (
                        &props.sapling,
                        kind_height("Grass", false),
                        props.sapling_aspect,
                        Color::srgb(0.65, 0.85, 0.5),
                    )
                }
            }
            "Rock" => (&props.rock, kind_height("Rock", true), props.rock_aspect, Color::WHITE),
            "Log" => (&props.log, kind_height("Log", true), props.log_aspect, Color::WHITE),
            "CraftBench" => (&props.bench, kind_height("CraftBench", true), props.bench_aspect, Color::WHITE),
            "CookingPot" => {
                let Some(h) = sliced.items.get(&crate::food_art::pot_key(1)) else { continue };
                (h, kind_height("CraftBench", true), 1.0, Color::WHITE)
            }
            "Campfire" => {
                let Some(h) = sliced.items.get(&crate::food_art::campfire_key(0)) else { continue };
                (h, kind_height("Campfire", true), 0.5, Color::WHITE)
            }
            "Furnace" | "Anvil" => {
                let key = if row.kind == "Furnace" { atlas::FURNACE } else { atlas::ANVIL };
                let Some(h) = sliced.items.get(key) else { continue };
                (h, kind_height("CraftBench", true), 1.0, Color::WHITE)
            }
            "Tree" => {
                if mature {
                    (&props.tree, kind_height("Tree", true), props.tree_aspect, Color::WHITE)
                } else {
                    (
                        &props.sapling,
                        kind_height("Tree", false),
                        props.sapling_aspect,
                        Color::srgb(0.65, 0.85, 0.5),
                    )
                }
            }
            other => {
                warn!("unknown world object kind '{other}'");
                continue;
            }
        };
        let base_size = Vec2::new(height * aspect, height);
        let wear = damage_wear(&row.kind, row.hits);
        let tint = tint.mix(&Color::srgb(0.45, 0.38, 0.32), wear * 0.6);
        let size = base_size * (1.0 - wear * 0.12);
        let was_hit = state.rendered.get(&row.object_id).is_some_and(|k| k.4 < row.hits);
        let key = (
            row.kind.clone(),
            mature,
            (wx * 16.0) as i32,
            (wy * 16.0) as i32,
            row.hits,
        );

        if let Some(entity) = state.visuals.get(&row.object_id).copied() {
            commands.entity(entity).despawn();
        }
        let sprite = commands.spawn((
            Name::new(format!("obj-{}-{}", row.kind, row.object_id)),
            Sprite {
                image: handle.clone(),
                custom_size: Some(size),
                color: tint,
                flip_x: flip,
                ..default()
            },
            Transform::from_xyz(
                wx,
                wy - idlecore_core::slots::SLOT_SIZE * 0.25 + size.y * 0.5,
                prop_depth(wy) + 0.55,
            ),
            Visibility::Visible,
        ));
        let sprite_id = sprite.id();
        match row.kind.as_str() {
            "Campfire" => {
                commands.entity(sprite_id).insert(crate::lighting::GameLight::fire());
            }
            "Furnace" => {
                commands.entity(sprite_id).insert((crate::lighting::GameLight::forge(), crate::shadows::CastsSunShadow));
            }
            "Tree" | "Rock" | "CraftBench" | "Log" | "Anvil" | "CookingPot" => {
                commands.entity(sprite_id).insert(crate::shadows::CastsSunShadow);
            }
            _ => {}
        }
        if was_hit {
            commands.entity(sprite_id).insert(HitShake { base_x: wx, left: HIT_SHAKE_SECS });
        }
        if row.kind == "CookingPot" || row.kind == "Campfire" {
            let frames: Vec<Handle<Image>> = if row.kind == "Campfire" {
                (0..crate::food_art::CAMPFIRE_FRAMES).filter_map(|f| sliced.items.get(&crate::food_art::campfire_key(f)).cloned()).collect()
            } else {
                (1..crate::food_art::POT_FRAMES).filter_map(|f| sliced.items.get(&crate::food_art::pot_key(f)).cloned()).collect()
            };
            if !frames.is_empty() {
                commands.entity(sprite_id).insert(DecoAnim {
                    frames,
                    index: (row.object_id % 4) as usize,
                    timer: Timer::from_seconds(0.15, TimerMode::Repeating),
                });
            }
        }
        state.visuals.insert(row.object_id, sprite_id);
        state.rendered.insert(row.object_id, key);
    }

    let stale: Vec<u64> = state
        .visuals
        .keys()
        .filter(|id| !seen.contains(id))
        .copied()
        .collect();
    for object_id in stale {
        if let Some(entity) = state.visuals.remove(&object_id) {
            commands.entity(entity).despawn();
        }
        state.rendered.remove(&object_id);
    }
}

#[derive(Resource, Default)]
pub struct WaterTextures {
    pub by_class: HashMap<WaterClass, [f32; 3]>,
    pub white: Option<Handle<Image>>,
}

fn water_color(class: WaterClass) -> [f32; 3] {
    match class {
        WaterClass::Ocean => [0.09, 0.22, 0.42],
        WaterClass::Sea => [0.14, 0.32, 0.55],
        WaterClass::Lake => [0.18, 0.42, 0.63],
        WaterClass::River => [0.16, 0.38, 0.61],
        WaterClass::Wetland => [0.2, 0.44, 0.58],
        WaterClass::Coast => [0.22, 0.5, 0.75],
        WaterClass::None => [0.15, 0.36, 0.58],
    }
}

pub fn init_water_textures(
    mut water: ResMut<WaterTextures>,
    mut images: ResMut<Assets<Image>>,
) {
    if water.white.is_some() {
        return;
    }
    let tile = images.add(crate::ground_art::water_image());
    for class in [
        WaterClass::Ocean,
        WaterClass::Sea,
        WaterClass::Coast,
        WaterClass::Lake,
        WaterClass::River,
        WaterClass::Wetland,
    ] {
        water.by_class.insert(class, water_color(class));
    }
    water.white = Some(tile);
}

pub fn animate_water(
    time: Res<Time>,
    water: Res<WaterTextures>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<u32>,
) {
    let Some(handle) = water.white.as_ref() else { return };
    let frame = (time.elapsed_secs() / 0.3) as u32 % crate::ground_art::WATER_FRAMES;
    if frame == *last {
        return;
    }
    *last = frame;
    if let Some(mut image) = images.get_mut(handle) {
        image.data = Some(crate::ground_art::water_pixels(frame));
    }
}

#[derive(Resource, Default)]
pub struct CityTextures {
    pub pavement: Handle<Image>,
    pub sidewalk: Handle<Image>,
    pub buildings: Vec<Handle<Image>>,
}

fn make_solid_image(
    images: &mut Assets<Image>,
    size: u32,
    color: [u8; 3],
) -> Handle<Image> {
    let mut pixels = vec![0u8; (size * size * 4) as usize];
    for i in 0..(size * size) as usize {
        pixels[i * 4..i * 4 + 3].copy_from_slice(&color);
        pixels[i * 4 + 3] = 255;
    }
    images.add(Image::new(
        Extent3d { width: size, height: size, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ))
}

fn city_kind_at(x: i32, y: i32) -> CityCellKind {
    let (lx, ly) = slot_center(x, y);
    let (gx, gy) = idlecore_core::grid::local_to_global(lx, ly);
    city_cell(gx, gy).kind
}

fn city_block_at(x: i32, y: i32) -> (i64, i64) {
    let (lx, ly) = slot_center(x, y);
    let (gx, gy) = idlecore_core::grid::local_to_global(lx, ly);
    idlecore_core::world_detail::city_block_id(gx, gy)
}

fn city_lot(sx: i32, sy: i32, lots: &mut HashMap<(i64, i64), crate::village::Lot>) -> (CityCellKind, crate::village::Lot) {
    let here = city_kind_at(sx, sy);
    if here == CityCellKind::Road {
        return (here, crate::village::Lot::Empty);
    }
    if lots.len() > 4096 {
        lots.clear();
    }
    let lot = *lots
        .entry(city_block_at(sx, sy))
        .or_insert_with(|| crate::village::lot_at((sx, sy), city_kind_at, city_block_at));
    (here, lot)
}

pub fn init_city_textures(mut images: ResMut<Assets<Image>>, mut city: ResMut<CityTextures>) {
    if !city.buildings.is_empty() {
        return;
    }
    city.pavement = make_solid_image(&mut images, 16, [170, 140, 102]);
    city.sidewalk = make_solid_image(&mut images, 16, [158, 150, 136]);
    city.buildings = vec![city.pavement.clone()];
}

#[derive(Resource, Default)]
pub struct FloorTiles {
    pub live: HashMap<(i32, i32), Entity>,
    pub standing: HashMap<(i32, i32), Entity>,
    pub last_player_slot: Option<(i32, i32)>,
    pub last_spawn_r: Option<f32>,
    pub last_chunk_sig: usize,
}

pub fn realign_floor_after_shift(
    mut shifted: MessageReader<crate::floating_origin::OriginShifted>,
    tiles: Res<FloorTiles>,
    mut transforms: Query<&mut Transform>,
) {
    if shifted.read().count() == 0 {
        return;
    }
    for (&(sx, sy), &entity) in &tiles.live {
        if let Ok(mut t) = transforms.get_mut(entity) {
            let (cx, cy) = slot_center(sx, sy);
            t.translation = Vec3::new(cx, cy, t.translation.z);
        }
    }
}

pub const FLOOR_SPAWN_RADIUS_SLOTS: i32 = 16;

pub const FLOOR_MAX_RADIUS_UNITS: f32 = 260.0;

pub const FLOOR_HIDE_BELOW_ZOOM: f32 = 2.5;

const FLOOR_SPAWNS_PER_PASS: usize = if cfg!(target_arch = "wasm32") { 160 } else { 512 };

const RENDER_RADIUS_HEXES: f32 = 12.0 * WorldGenConfig::TILE_SIZE;

const SPRITE_SPAWNS_PER_PASS: usize = 32;

pub fn update_world_floor(
    mut commands: Commands,
    streaming_world: Res<StreamingWorldResource>,
    player_transform: Res<PlayerTransform>,
    extent: Res<crate::plugins::camera::ViewExtent>,
    zoom: Res<crate::plugins::camera::CameraZoom>,
    mut tiles: ResMut<FloorTiles>,
    mut paths: ResMut<RaidPathSlots>,
    water: Res<WaterTextures>,
    solid: Res<SolidFloorTextures>,
    city: Option<Res<CityTextures>>,
    sliced: Res<crate::slice::SlicedAtlas>,
    mut lots: Local<HashMap<(i64, i64), crate::village::Lot>>,
) {
    if solid.by_terrain.is_empty() {
        return;
    }
    if paths.dirty {
        paths.dirty = false;
        tiles.last_player_slot = None;
        let repaint: Vec<(i32, i32)> = tiles
            .live
            .keys()
            .filter(|s| paths.lane.contains(s) || paths.pad.contains(s))
            .copied()
            .collect();
        for (sx, sy) in repaint {
            if let Some(entity) = tiles.live.remove(&(sx, sy)) {
                commands.entity(entity).despawn();
                if let Some(be) = tiles.standing.remove(&(sx, sy)) {
                    commands.entity(be).despawn();
                }
            }
        }
    }
    let px = player_transform.translation.x;
    let py = player_transform.translation.y;
    let player_slot = world_pos_to_slot(px, py);

    let (psx, psy) = player_slot;
    let min_r = FLOOR_SPAWN_RADIUS_SLOTS as f32 * SLOT_SIZE;
    let spawn_r = if zoom.scale < FLOOR_HIDE_BELOW_ZOOM {
        0.0
    } else {
        min_r.max((extent.half_diagonal * 1.15).min(FLOOR_MAX_RADIUS_UNITS))
    };
    let spawn_slots = (spawn_r / SLOT_SIZE).ceil() as i32;
    let spawn_r2 = spawn_r * spawn_r;

    let chunk_count = streaming_world.chunks.chunks.keys().fold(0usize, |acc, &(q, r)| {
        acc ^ ((q as usize).wrapping_mul(0x9E37_79B9) ^ (r as usize).wrapping_mul(0x85EB_CA6B)).rotate_left(7)
    });
    if tiles.last_player_slot == Some(player_slot)
        && tiles.last_spawn_r == Some(spawn_r)
        && tiles.last_chunk_sig == chunk_count
    {
        return;
    }

    let (hq, hr) = world_pos_to_tile(px, py, WorldGenConfig::TILE_SIZE);
    let (ccq, ccr) = hex_to_chunk_coord(hq, hr, WorldGenConfig::CHUNK_SIZE);
    let mut terrain_of: HashMap<u64, (TerrainType, WaterClass)> = HashMap::new();
    for cq in (ccq - 2)..=(ccq + 2) {
        for cr in (ccr - 2)..=(ccr + 2) {
            let Some(chunk) = streaming_world.chunks.chunks.get(&(cq, cr)) else { continue };
            for cell in &chunk.cells {
                let id = idlecore_core::grid::TileCoord::new(cell.x, cell.y).to_id();
                terrain_of.insert(id, (cell.terrain, cell.water));
            }
        }
    }

    let mut shallow: std::collections::HashSet<u64> = std::collections::HashSet::new();
    for (&id, &(t, _)) in &terrain_of {
        if t == TerrainType::Water {
            continue;
        }
        let tile = idlecore_core::grid::TileCoord::from_id(id);
        for (nx, ny) in tile.neighbors() {
            shallow.insert(idlecore_core::grid::TileCoord::new(nx, ny).to_id());
        }
    }

    let mut wanted: Vec<(f32, i32, i32, TerrainType, WaterClass)> = Vec::new();
    for sx in (psx - spawn_slots)..=(psx + spawn_slots) {
        for sy in (psy - spawn_slots)..=(psy + spawn_slots) {
            let (cx, cy) = slot_center(sx, sy);
            let dx = cx - px;
            let dy = cy - py;
            let d2 = dx * dx + dy * dy;
            if d2 > spawn_r2 {
                continue;
            }
            let (hq, hr) = slot_tile(sx, sy);
            let Some(&(terrain, wat)) =
                terrain_of.get(&idlecore_core::grid::TileCoord::new(hq, hr).to_id())
            else {
                continue;
            };
            wanted.push((d2, sx, sy, terrain, wat));
        }
    }
    wanted.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut spawned = 0usize;
    let mut complete = true;
    for (_, sx, sy, terrain, wat) in &wanted {
        if tiles.live.contains_key(&(*sx, *sy)) {
            continue;
        }
        if spawned >= FLOOR_SPAWNS_PER_PASS {
            complete = false;
            break;
        }
        let (cx, cy) = slot_center(*sx, *sy);
        let (image, tint) = if *terrain == TerrainType::Water {
            let Some(white) = water.white.clone() else { continue };
            let base = water
                .by_class
                .get(&wat)
                .or_else(|| water.by_class.values().next())
                .copied()
                .unwrap_or([0.15, 0.36, 0.58]);
            let tile = slot_tile(*sx, *sy);
            let tint = if shallow.contains(&idlecore_core::grid::TileCoord::new(tile.0, tile.1).to_id()) {
                [base[0] * 1.5, base[1] * 1.35, base[2] * 1.2]
            } else {
                let h = slot_hash(*sx, *sy, 0x5E17_A17D);
                match h % 3 {
                    0 => [base[0] * 0.92, base[1] * 0.95, base[2] * 0.98],
                    1 => base,
                    _ => [base[0] * 1.06, base[1] * 1.05, base[2] * 1.04],
                }
            };
            (white, tint)
        } else if *terrain == TerrainType::City {
            let (here, lot) = city_lot(*sx, *sy, &mut lots);
            match (here, lot) {
                (CityCellKind::Road, _) => {
                    let Some(c) = city.as_ref() else { continue };
                    let v = (slot_hash(*sx, *sy, 5) % 3) as f32;
                    (c.pavement.clone(), [0.95 + 0.03 * v, 0.95 + 0.03 * v, 0.95 + 0.02 * v])
                }
                (_, crate::village::Lot::Plaza(..)) => {
                    let Some(c) = city.as_ref() else { continue };
                    (c.sidewalk.clone(), [1.0, 1.0, 1.0])
                }
                _ => {
                    let Some(variants) = solid.by_terrain.get(&TerrainType::Grass) else { continue };
                    let (h, t) = &variants[(slot_hash(*sx, *sy, 3) as usize) % variants.len().max(1)];
                    (h.clone(), *t)
                }
            }
        } else {
            let on_path = paths.lane.contains(&(*sx, *sy))
                || paths.pad.contains(&(*sx, *sy));
            let Some(variants) = solid.by_terrain.get(&terrain) else { continue };
            let variants: &[(
                Handle<Image>,
                [f32; 3],
            )] = if on_path && !solid.path_variants.is_empty() {
                &solid.path_variants
            } else {
                variants
            };
            if variants.is_empty() {
                continue;
            }
            let d = { let (gx, gy) = idlecore_core::grid::local_to_global(cx, cy); floor_detail(gx, gy, *terrain, variants.len()) };
            let pick = slot_hash(*sx, *sy, 0x6A09_E667) as usize % variants.len();
            let (handle, base_tint) = variants[pick].clone();
            let dark = if paths.pad.contains(&(*sx, *sy)) { 0.62 } else { 1.0 };
            let soft = soften_tint(d.tint, 0.35);
            let tint = [
                base_tint[0] * soft[0] * dark,
                base_tint[1] * soft[1] * dark,
                base_tint[2] * soft[2] * dark,
            ];
            (handle, tint)
        };
        let z = floor_tile_z(&image);
        let entity = commands
            .spawn((
                Name::new(format!("tile({sx},{sy})")),
                Sprite {
                    image,
                    custom_size: Some(Vec2::splat(SLOT_SIZE * 1.02)),
                    color: Color::srgb(tint[0], tint[1], tint[2]),
                    flip_x: false,
                    ..default()
                },
                Transform::from_xyz(cx, cy, z),
            ))
            .id();
        tiles.live.insert((*sx, *sy), entity);
        spawned += 1;

        let on_path = paths.lane.contains(&(*sx, *sy)) || paths.pad.contains(&(*sx, *sy));
        if !on_path && !tiles.standing.contains_key(&(*sx, *sy)) {
            if let Some(tree) = crate::nature_art::scenery_tree(*sx, *sy, *terrain) {
                if let Some(image) = sliced.items.get(crate::nature_art::tree_key(tree.style, tree.salt)).cloned() {
                    let size = crate::nature_art::TREE_SIZE;
                    let (tx, ty) = (cx + tree.offset.x, cy + tree.offset.y);
                    let t = commands
                        .spawn((
                            Name::new("scenery-tree"),
                            SceneryTrunk(*sx, *sy, crate::nature_art::tree_key(tree.style, tree.salt)),
                            crate::shadows::CastsSunShadow,
                            Sprite {
                                image,
                                custom_size: Some(size),
                                flip_x: tree.salt & 1 == 1,
                                ..default()
                            },
                            bevy::sprite::Anchor::BOTTOM_CENTER,
                            Transform::from_xyz(tx, ty - crate::nature_art::TEXEL * 2.5, prop_depth(ty)),
                            Visibility::Visible,
                        ))
                        .id();
                    tiles.standing.insert((*sx, *sy), t);
                }
            }
        }

        if *terrain == TerrainType::City && !tiles.standing.contains_key(&(*sx, *sy)) {
            let (_, lot) = city_lot(*sx, *sy, &mut lots);
            if let Some(piece) = crate::village::piece_at(*sx, *sy, lot, city_kind_at) {
                use crate::village::{Piece, FOUNTAIN, HOUSES, STALL};
                let (frames, rect, bob): (Vec<&'static str>, (u32, u32, u32, u32), bool) = match piece {
                    Piece::House(v) => (vec![HOUSES[v].key], HOUSES[v].rect, false),
                    Piece::Fountain => (FOUNTAIN.iter().map(|f| f.key).collect(), FOUNTAIN[0].rect, true),
                    Piece::Stall => (STALL.iter().map(|f| f.key).collect(), STALL[0].rect, true),
                    Piece::Prop(k) => (vec![k], crate::village::prop(k).rect, false),
                };
                let handles: Vec<Handle<Image>> = frames.iter().filter_map(|k| sliced.items.get(*k).cloned()).collect();
                if handles.len() == frames.len() {
                    let size = Vec2::new(rect.2 as f32, rect.3 as f32) * crate::nature_art::TEXEL;
                    let mut e = commands.spawn((
                        Name::new("village-piece"),
                        crate::shadows::CastsSunShadow,
                        Sprite {
                            image: handles[0].clone(),
                            custom_size: Some(size),
                            flip_x: matches!(piece, Piece::Prop(_)) && (*sx ^ *sy) & 1 == 1,
                            ..default()
                        },
                        bevy::sprite::Anchor::BOTTOM_CENTER,
                        Transform::from_xyz(cx, cy - SLOT_SIZE * 0.45, prop_depth(cy - SLOT_SIZE * 0.45)),
                        Visibility::Visible,
                    ));
                    match piece {
                        Piece::Prop("vil_lamp") => {
                            e.insert(crate::lighting::GameLight::lamp(size.y));
                        }
                        Piece::House(_) if (*sx ^ *sy).rem_euclid(3) != 0 => {
                            e.insert(crate::lighting::GameLight::window(size.y));
                        }
                        _ => {}
                    }
                    if bob && handles.len() > 1 {
                        e.insert(DecoAnim {
                            frames: handles,
                            index: 0,
                            timer: Timer::from_seconds(0.16, TimerMode::Repeating),
                        });
                    }
                    let id = e.id();
                    tiles.standing.insert((*sx, *sy), id);
                }
            }
        }
    }

    let despawn_r2 = (spawn_r + 2.0 * SLOT_SIZE).powi(2);
    let px2 = px;
    let py2 = py;
    let mut removed_slots: Vec<(i32, i32)> = Vec::new();
    tiles.live.retain(|(sx, sy), entity| {
        let (cx, cy) = slot_center(*sx, *sy);
        let dx = cx - px2;
        let dy = cy - py2;
        if dx * dx + dy * dy > despawn_r2 {
            commands.entity(*entity).despawn();
            removed_slots.push((*sx, *sy));
            return false;
        }
        true
    });
    for (sx, sy) in removed_slots {
        if let Some(be) = tiles.standing.remove(&(sx, sy)) {
            commands.entity(be).despawn();
        }
    }

    if complete {
        tiles.last_player_slot = Some(player_slot);
        tiles.last_spawn_r = Some(spawn_r);
        tiles.last_chunk_sig = chunk_count;
    }
}

#[derive(Resource, Default)]
pub struct FloorPlantState {
    pub visuals: HashMap<u64, Entity>,
    pub stage: HashMap<u64, (bool, bool, i8)>,
    pub raw: HashMap<u64, String>,
    pub parsed: HashMap<u64, ParsedPlant>,
}

#[derive(Clone)]
pub struct ParsedPlant {
    kind_name: String,
    mature_at: u64,
}

#[derive(Component)]
pub struct HexPlantVisual;

#[derive(Resource, Default)]
pub struct PlotFloorState {
    pub visuals: HashMap<(i32, i32), Entity>,
    pub crops: HashMap<(i32, i32), Entity>,
    pub stage: HashMap<(i32, i32), PlotVis>,
    pub hex_raw: HashMap<u64, u64>,
    pub parsed: HashMap<u64, std::collections::HashMap<String, ClientPlot>>,
}

#[derive(Component)]
pub struct PlotVisual;

pub type PlotVis = (bool, i8, Option<(usize, u32)>);

#[derive(serde::Deserialize, Clone)]
pub(crate) struct ClientPlot {
    #[serde(default)]
    tilled: bool,
    kind: Option<String>,
    watered_at: Option<u64>,
    #[serde(default)]
    growth_time: u64,
}

pub fn update_plot_visuals(
    mut commands: Commands,
    net: Res<crate::net::plugin::Net>,
    player_transform: Res<crate::player::PlayerTransform>,
    time: Res<Time>,
    props: Option<Res<PropTextures>>,
    sliced: Res<crate::slice::SlicedAtlas>,
    mut state: ResMut<PlotFloorState>,
    mut next_scan: Local<f64>,
    mut last_px: Local<f32>,
    mut last_py: Local<f32>,
) {
    let Some(props) = props.as_ref() else { return };
    if !props.ready {
        return;
    }
    let px = player_transform.translation.x;
    let py = player_transform.translation.y;
    let moved = ((px - *last_px).powi(2) + (py - *last_py).powi(2)).sqrt();
    let interval = if moved > 2.0 { 0.15 } else { 1.0 };
    if time.elapsed_secs_f64() < *next_scan {
        return;
    }
    *next_scan = time.elapsed_secs_f64() + interval;
    *last_px = px;
    *last_py = py;

    let now = now_unix_secs();
    let conn_guard = net.conn.lock().unwrap();
    let Some(conn) = conn_guard.as_ref() else { return };
    let (hq, hr) = world_pos_to_tile(px, py, WorldGenConfig::TILE_SIZE);
    const MAX_DIST: f32 = 8.0;

    let mut seen: std::collections::HashSet<(i32, i32)> = std::collections::HashSet::new();

    for row in crate::net::gen::HexTileTableAccess::hex_tile(&conn.db).iter() {
        let dq = (row.hex_q - hq).abs() as f32;
        let dr = (row.hex_r - hr).abs() as f32;
        let ds = ((row.hex_q + row.hex_r) - (hq + hr)).abs() as f32;
        if dq.max(dr).max(ds) > MAX_DIST {
            continue;
        }
        let plots_json = row.plots.as_deref();
        let empty = plots_json.map_or(true, str::is_empty);
        if empty {
            state.hex_raw.remove(&row.hex_id);
            state.parsed.remove(&row.hex_id);
            continue;
        }
        let raw_hash = fnv_hash(plots_json.unwrap_or(""));
        if state.hex_raw.get(&row.hex_id) != Some(&raw_hash) {
            match serde_json::from_str::<std::collections::HashMap<String, ClientPlot>>(plots_json.unwrap_or("")) {
                Ok(map) => {
                    state.hex_raw.insert(row.hex_id, raw_hash);
                    state.parsed.insert(row.hex_id, map);
                }
                Err(_) => {
                    state.hex_raw.remove(&row.hex_id);
                    state.parsed.remove(&row.hex_id);
                    continue;
                }
            }
        }
        let mut desired: Vec<(i32, i32, PlotVis)> = Vec::new();
        if let Some(map) = state.parsed.get(&row.hex_id) {
            for (key, plot) in map {
                if let Some((sx, sy)) = parse_slot_key(key) {
                    if let Some(vis) = plot_stage(plot, now) {
                        desired.push((sx, sy, vis));
                    }
                }
            }
        }

        for (sx, sy, vis) in desired {
            seen.insert((sx, sy));
            if state.stage.get(&(sx, sy)) == Some(&vis) {
                continue;
            }
            let (cx, cy) = slot_center(sx, sy);
            if let Some(root) = state.visuals.remove(&(sx, sy)) {
                commands.entity(root).despawn();
            }
            if let Some(crop) = state.crops.remove(&(sx, sy)) {
                commands.entity(crop).despawn();
            }
            if let Some((entity, crop)) = spawn_slot_plot(&mut commands, props, &sliced, &vis, cx, cy) {
                state.visuals.insert((sx, sy), entity);
                if let Some(c) = crop {
                    state.crops.insert((sx, sy), c);
                }
                state.stage.insert((sx, sy), vis);
            }
        }
    }

    let stale: Vec<(i32, i32)> = state
        .visuals
        .keys()
        .chain(state.stage.keys())
        .filter(|k| !seen.contains(k))
        .copied()
        .collect();
    for k in stale {
        if let Some(e) = state.visuals.remove(&k) {
            commands.entity(e).despawn();
        }
        if let Some(e) = state.crops.remove(&k) {
            commands.entity(e).despawn();
        }
        state.stage.remove(&k);
    }
}

fn plot_stage(plot: &ClientPlot, now: u64) -> Option<PlotVis> {
    if !plot.tilled {
        return None;
    }
    let wet = plot.watered_at.is_some();
    let mut stage: i8 = -1;
    let mut progress = 0.0;
    if let Some(wa) = plot.watered_at {
        if plot.kind.is_some() {
            let growth = plot.growth_time.max(1) as f64;
            progress = now.saturating_sub(wa) as f64 / growth;
            stage = if progress >= 1.0 {
                2
            } else if progress >= 0.5 {
                1
            } else {
                0
            };
        }
    }
    let crop = plot.kind.as_deref().and_then(|k| {
        let i = idlecore_core::farming::CROPS.iter().position(|c| c.name == k)?;
        Some((i, idlecore_core::farming::stage_of(&idlecore_core::farming::CROPS[i], progress)))
    });
    Some((wet, stage, crop))
}

fn parse_slot_key(key: &str) -> Option<(i32, i32)> {
    let (a, b) = key.split_once(':')?;
    let sx = a.parse::<i32>().ok()?;
    let sy = b.parse::<i32>().ok()?;
    Some((sx, sy))
}

fn fnv_hash(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn spawn_slot_plot(
    commands: &mut Commands,
    props: &PropTextures,
    sliced: &crate::slice::SlicedAtlas,
    vis: &PlotVis,
    cx: f32,
    cy: f32,
) -> Option<(Entity, Option<Entity>)> {
    let (wet, stage, crop) = *vis;
    let dirt = if wet {
        props.plot_wet.clone()
    } else {
        props.plot_tilled.clone()
    };
    let crop_art: Option<(Handle<Image>, f32)> = match crop {
        Some((i, frame)) => {
            let c = &idlecore_core::farming::CROPS[i];
            let h = sliced.items.get(&crate::food_art::crop_frame_key(c, frame))?.clone();
            Some((h, c.frame_h as f32 / 16.0))
        }
        None if stage >= 0 => Some((props.crop_stages[stage as usize].clone(), 1.0)),
        None => None,
    };

    let root = commands
        .spawn((
            Name::new(format!("plot-{cx:.0}-{cy:.0}")),
            PlotVisual,
            Sprite {
                image: dirt,
                custom_size: Some(Vec2::splat(SLOT_SIZE)),
                ..default()
            },
            Transform::from_xyz(cx, cy, floor_depth(cy)),
            Visibility::Visible,
        ))
        .id();

    let crop_entity = crop_art.map(|(image, tall)| {
        let w = SLOT_SIZE * 0.9;
        let base = cy - SLOT_SIZE * 0.4;
        commands
            .spawn((
                Name::new("plot-crop"),
                Sprite {
                    image,
                    custom_size: Some(Vec2::new(w, w * tall)),
                    ..default()
                },
                bevy::sprite::Anchor::BOTTOM_CENTER,
                Transform::from_xyz(cx, base, prop_depth(base) + 0.05),
                Visibility::Visible,
            ))
            .id()
    });
    Some((root, crop_entity))
}

pub fn plant_type_color(plant_type: &str, mature: bool) -> Option<Color> {
    let (young, mature_c) = match plant_type {
        "Wheat" => ((0.35, 0.85, 0.4), (0.85, 0.9, 0.45)),
        "Corn" => ((0.3, 0.8, 0.25), (0.9, 0.85, 0.35)),
        "Sunflower" => ((0.55, 0.85, 0.25), (1.0, 0.85, 0.2)),
        "Tree" => ((0.15, 0.6, 0.2), (0.1, 0.5, 0.18)),
        "RareHerb" => ((0.45, 0.3, 0.9), (0.65, 0.5, 1.0)),
        _ => return None,
    };
    let (r, g, b) = if mature { mature_c } else { young };
    Some(Color::srgb(r, g, b))
}

fn eco_band(rating: i32) -> i8 {
    if rating >= 80 {
        1
    } else if rating < 25 {
        -1
    } else {
        0
    }
}

fn plant_sprite(kind_name: &str, mature: bool) -> Sprite {
    let color = plant_type_color(kind_name, mature).unwrap_or(Color::srgb(0.4, 0.85, 0.3));
    let tall = matches!(kind_name, "Tree" | "Corn" | "RareHerb");
    Sprite {
        color,
        custom_size: Some(Vec2::splat(if tall { 2.8 } else { 2.0 })),
        ..default()
    }
}

pub fn update_plant_visuals(
    mut commands: Commands,
    net: Res<crate::net::plugin::Net>,
    player_transform: Res<crate::player::PlayerTransform>,
    _streaming_world: Res<StreamingWorldResource>,
    time: Res<Time>,
    mut next_scan: Local<f64>,
    mut last_px: Local<f32>,
    mut last_py: Local<f32>,
    mut state: ResMut<FloorPlantState>,
) {
    let px = player_transform.translation.x;
    let py = player_transform.translation.y;
    let moved = ((px - *last_px).powi(2) + (py - *last_py).powi(2)).sqrt();
    let interval = if moved > 2.0 { 0.15 } else { 1.0 };
    if time.elapsed_secs_f64() < *next_scan {
        return;
    }
    *next_scan = time.elapsed_secs_f64() + interval;
    *last_px = px;
    *last_py = py;
    let conn_guard = net.conn.lock().unwrap();
    let Some(conn) = conn_guard.as_ref() else { return };

    let (hq, hr) = world_pos_to_tile(px, py, WorldGenConfig::TILE_SIZE);
    let max_dist = 8.0f32;

    let mut seen: std::collections::HashSet<u64> = std::collections::HashSet::new();
    let mut plant_pending: Vec<(f32, u64)> = Vec::new();
    let now = now_unix_secs();
    for row in crate::net::gen::HexTileTableAccess::hex_tile(&conn.db).iter() {
        let dq = (row.hex_q - hq).abs() as f32;
        let dr = (row.hex_r - hr).abs() as f32;
        let ds = ((row.hex_q + row.hex_r) - (hq + hr)).abs() as f32;
        if dq.max(dr).max(ds) > max_dist {
            continue;
        }
        seen.insert(row.hex_id);

        let is_polluted = row.is_polluted;

        let raw_changed = state.raw.get(&row.hex_id).map(String::as_str) != row.plant.as_deref();
        if raw_changed {
            let parsed = row.plant.as_deref().and_then(|json| {
                serde_json::from_str::<serde_json::Value>(json).ok().map(|v| {
                    let planted_at = v.get("planted_at").and_then(|x| x.as_u64()).unwrap_or(0);
                    let growth = v.get("growth_time").and_then(|x| x.as_u64()).unwrap_or(3600);
                    let kind_name = v.get("plant_type").and_then(|x| x.as_str()).unwrap_or("").to_string();
                    ParsedPlant { kind_name, mature_at: planted_at + growth }
                })
            });
            match parsed {
                Some(p) => {
                    state.raw.insert(row.hex_id, row.plant.clone().unwrap_or_default());
                    state.parsed.insert(row.hex_id, p);
                }
                None => {
                    state.raw.remove(&row.hex_id);
                    state.parsed.remove(&row.hex_id);
                }
            }
        }
        let mature = state
            .parsed
            .get(&row.hex_id)
            .map(|p| now >= p.mature_at)
            .unwrap_or(false);

        let cached = state.stage.get(&row.hex_id).cloned();
        let band = eco_band(row.eco_rating);
        if cached == Some((is_polluted, mature, band)) {
            continue;
        }

        plant_pending.push((0.0f32, row.hex_id));
    }

    if plant_pending.len() > SPRITE_SPAWNS_PER_PASS {
        plant_pending.truncate(SPRITE_SPAWNS_PER_PASS);
    }
    for (_, hex_id) in plant_pending {
        let Some(row) = crate::net::gen::HexTileTableAccess::hex_tile(&conn.db)
            .hex_id()
            .find(&hex_id)
        else {
            continue;
        };
        let is_polluted = row.is_polluted;

        let kind: Option<Sprite> = state
            .parsed
            .get(&hex_id)
            .map(|p| plant_sprite(&p.kind_name, now >= p.mature_at))
            .or_else(|| is_polluted.then(|| Sprite {
                color: Color::srgb(0.18, 0.2, 0.16),
                custom_size: Some(Vec2::splat(2.4)),
                ..default()
            }));
        let mature = state
            .parsed
            .get(&hex_id)
            .map(|p| now >= p.mature_at)
            .unwrap_or(false);
        let band = eco_band(row.eco_rating);

        let (wx, wy) = row_world_center(row.hex_q, row.hex_r);
        let existing = state.visuals.get(&row.hex_id).copied();
        match kind {
            Some(mut sprite) => {
                if let Some(entity) = existing {
                    commands.entity(entity).despawn();
                }
                if band != 0 {
                    sprite.color = match band {
                        1 => Color::srgba(0.2, 0.9, 0.35, 0.4),
                        _ => Color::srgba(0.55, 0.35, 0.15, 0.35),
                    };
                    sprite.custom_size = Some(Vec2::splat(2.2));
                }
                let root = commands.spawn((
                    Name::new(format!("hex-visual-{}", row.hex_id)),
                    HexPlantVisual,
                    Sprite {
                        color: sprite.color,
                        custom_size: sprite.custom_size,
                        ..default()
                    },
                    Transform::from_xyz(wx, wy, prop_depth(wy) + 1.0)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
                    Visibility::Visible,
                ));
                state.visuals.insert(row.hex_id, root.id());
                state.stage.insert(row.hex_id, (is_polluted, mature, band));
            }
            None => {
                if let Some(entity) = existing {
                    commands.entity(entity).despawn();
                    state.visuals.remove(&row.hex_id);
                    state.stage.remove(&row.hex_id);
                }
            }
        }
    }

    let stale: Vec<u64> = state
        .visuals
        .keys()
        .filter(|k| !seen.contains(k))
        .copied()
        .collect();
    let stale_parsed: Vec<u64> = state
        .parsed
        .keys()
        .filter(|k| !seen.contains(k))
        .copied()
        .collect();
    for hex_id in stale {
        if let Some(entity) = state.visuals.remove(&hex_id) {
            commands.entity(entity).despawn();
        }
        state.stage.remove(&hex_id);
        state.raw.remove(&hex_id);
        state.parsed.remove(&hex_id);
    }
    for hex_id in stale_parsed {
        state.raw.remove(&hex_id);
        state.parsed.remove(&hex_id);
    }
}

fn row_world_center(q: i32, r: i32) -> (f32, f32) {
    idlecore_core::grid::WorldGrid::tile_center(q, r, WorldGenConfig::TILE_SIZE)
}

#[cfg(test)]
mod tests_floor_variants {
    use super::*;

    #[test]
    fn cell_variant_is_deterministic_and_in_range() {
        for q in -50..50 {
            for r in -50..50 {
                let v = cell_variant(q, r, 3);
                assert!(v < 3);
                assert_eq!(v, cell_variant(q, r, 3));
            }
        }
        assert_ne!(cell_variant(0, 0, 3), cell_variant(1, 0, 3));
    }
}

#[cfg(test)]
mod tests_plants {
    use super::*;
    use crate::plugins::player::aura_config;

    const PLANT_TYPES: [&str; 5] = ["Wheat", "Corn", "Sunflower", "Tree", "RareHerb"];

    #[test]
    fn every_plant_type_has_young_and_mature_color() {
        for plant_type in PLANT_TYPES {
            let young = plant_type_color(plant_type, false).expect("young color");
            let mature = plant_type_color(plant_type, true).expect("mature color");
            assert_ne!(young, mature, "{plant_type} mature should differ from young");
        }
    }

    #[test]
    fn plant_type_colors_are_distinct() {
        let mut colors: Vec<(u16, u16, u16, u16)> = PLANT_TYPES
            .iter()
            .map(|t| {
                let c = plant_type_color(t, true).unwrap().to_srgba().to_f32_array();
                (
                    (c[0] * 255.0) as u16,
                    (c[1] * 255.0) as u16,
                    (c[2] * 255.0) as u16,
                    (c[3] * 255.0) as u16,
                )
            })
            .collect();
        colors.sort();
        colors.dedup();
        assert_eq!(
            colors.len(),
            PLANT_TYPES.len(),
            "mature colors must differ per type"
        );
    }

    #[test]
    fn unknown_plant_type_falls_back() {
        assert!(plant_type_color("Mushroom", false).is_none());
        assert!(!PLANT_TYPES.iter().any(|t| *t == "Mushroom"));
    }

    #[test]
    fn eco_aura_gates_by_rank() {
        assert!(aura_config(0).is_none());
        assert!(aura_config(99).is_none());
        let e = aura_config(100).unwrap();
        assert_eq!(e.1, 0.25);
        let w = aura_config(500).unwrap();
        assert_eq!(w.1, 0.3);
        let l = aura_config(1000).unwrap();
        assert_eq!(l.1, 0.35);
        assert_eq!(aura_config(9999).unwrap().1, 0.35);
    }

    #[test]
    fn water_colors_are_distinct() {
        let classes = [
            WaterClass::Ocean,
            WaterClass::Sea,
            WaterClass::Coast,
            WaterClass::Lake,
            WaterClass::River,
            WaterClass::Wetland,
            WaterClass::None,
        ];
        let colors: Vec<[f32; 3]> = classes.into_iter().map(water_color).collect();
        for i in 0..colors.len() {
            for j in (i + 1)..colors.len() {
                assert_ne!(colors[i], colors[j], "water classes must be distinct");
            }
            let c = colors[i];
            assert!(c[2] > c[0] && c[2] > c[1], "water must be blue-ish: {c:?}");
        }
    }

    #[test]
    fn slot_outline_alpha_is_a_hollow_square_ring() {
        let img = slot_outline_image(18, 20, [1.0, 1.0, 0.0], 2.0);
        let data = img.data.expect("has pixels");
        let w = 18u32;
        let alpha = |x: u32, y: u32| data[((y * w + x) * 4 + 3) as usize];
        assert_eq!(alpha(9, 10), 0);
        assert!(alpha(0, 10) > 200 || alpha(1, 10) > 200);
        assert!(alpha(9, 0) > 200);
        assert!(alpha(0, 0) > 200);
    }
}

#[cfg(test)]
mod wear_tests {
    use super::*;

    #[test]
    fn wear_grows_with_hits_and_ignores_other_kinds() {
        assert_eq!(damage_wear("Rock", 0), 0.0);
        assert!(damage_wear("Rock", 1) > 0.0 && damage_wear("Rock", 1) < damage_wear("Rock", 2));
        assert_eq!(damage_wear("Tree", 200), 1.0);
        assert_eq!(damage_wear("Grass", 3), 0.0);
    }
}

#[cfg(test)]
mod model_path_case_tests {
    #[test]
    fn every_literal_model_path_exists_with_exact_case() {
        let src = include_str!("world_floor.rs");
        let mut bad = Vec::new();
        for chunk in src.split("\"models/").skip(1) {
            let Some(end) = chunk.find('"') else { continue };
            let rel = &chunk[..end];
            if rel.contains('{') || !rel.ends_with(".png") {
                continue;
            }
            let full = format!("models/{rel}");
            if !crate::skins::exists_exact_case(&full) {
                bad.push(full);
            }
        }
        use idlecore_core::player_combat::{ARMOR_PIECES, WEA_KINDS, WEA_MATERIALS};
        for (_, dir) in WEA_MATERIALS {
            let dir = dir.to_string();
            for k in WEA_KINDS.iter().map(|k| k.name).chain(ARMOR_PIECES.iter().map(|p| p.0)) {
                let full = format!("models/Icons/RPG_icons/Weapons_and_Armor/{dir}/{k}.png");
                if !crate::skins::exists_exact_case(&full) {
                    bad.push(full);
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
