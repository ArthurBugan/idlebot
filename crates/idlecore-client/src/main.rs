#![allow(clippy::type_complexity)]

use bevy::prelude::*;
use bevy::diagnostic::{
    EntityCountDiagnosticsPlugin, FrameTimeDiagnosticsPlugin, LogDiagnosticsPlugin,
};
use bevy::window::{Window, WindowPlugin};
use crate::player::{Player, PlayerTransform, PLAYER_SIZE};
use plugins::camera::CameraZoom;

mod player;

mod inventory;
mod onboarding;
mod zone_hud;
mod ground_art;
mod nature_art;
mod food_art;
mod village;
#[cfg(not(target_arch = "wasm32"))]
mod devshot;
mod audio;
mod minimap;
mod time_ext;
mod ui;
mod plugins;
mod armor_look;
mod skins;
mod net;
mod fps_counter;
mod touch;
mod world_floor;
mod slice;
mod assets;
mod floating_origin;
mod world_map;

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .init();
    }

    let mut app = App::new();
    app.add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(bevy::asset::AssetPlugin {
                    file_path: if cfg!(target_arch = "wasm32") {
                        ".".to_string()
                    } else {
                        format!("{}/assets", env!("CARGO_MANIFEST_DIR"))
                    },
                    meta_check: if cfg!(target_arch = "wasm32") {
                        bevy::asset::AssetMetaCheck::Never
                    } else {
                        bevy::asset::AssetMetaCheck::default()
                    },
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        fit_canvas_to_parent: true,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins((
            FrameTimeDiagnosticsPlugin::default(),
            EntityCountDiagnosticsPlugin::default(),
            LogDiagnosticsPlugin {
                wait_duration: std::time::Duration::from_secs(5),
                ..default()
            },
        ))
        .insert_resource(CameraZoom::default())
        .insert_resource(plugins::world::StreamingWorldResource::default())
        .insert_resource(minimap::MinimapState::default())
        .insert_resource(minimap::MinimapWaypoints::default())
        .insert_resource(minimap::MinimapMarkers::default())
        .insert_resource(minimap::HexEntityMap::default())
        .insert_resource(minimap::ExploredHexes::default())
        .insert_resource(minimap::WaypointEntityMap::default())
        .insert_resource(minimap::CapitalMarkerEntityMap::default())
        .insert_resource(minimap::ChunkLoadState::default())
        .insert_resource(minimap::MergedMapImage::default())
        .insert_resource(world_floor::FloorTiles::default())
        .insert_resource(world_floor::WaterTextures::default())
        .insert_resource(world_floor::SolidFloorTextures::default())
        .insert_resource(world_floor::RaidPathSlots::default())
        .insert_resource(world_floor::CityTextures::default())
        .insert_resource(world_floor::PropTextures::default())
        .insert_resource(world_floor::GroundDecoState::default())
        .init_resource::<slice::SliceRequests>()
        .init_resource::<slice::SlicedAtlas>()
        .add_plugins(floating_origin::FloatingOriginPlugin)
        .add_plugins(world_map::WorldMapPlugin)
        .add_plugins(plugins::player::PlayerPlugin)
        .add_plugins(plugins::camera::CameraPlugin)
        .add_plugins(plugins::world::WorldPlugin)
        .add_plugins(skins::SkinsPlugin)
        .add_systems(Startup, world_floor::enqueue_model_slices)
        .add_systems(Update, slice::pump_slices)
        .add_plugins(fps_counter::FpsCounterPlugin)
        .add_plugins(net::plugin::NetPlugin)
        .add_plugins(net::hud::NetHudPlugin)
        .add_plugins(net::market::MarketPlugin)
        .add_plugins(net::forge::ForgePlugin)
        .add_plugins(net::telegraph::TelegraphPlugin)
        .add_plugins(net::loot::LootPlugin)
        .add_plugins(ui::panel::PanelPlugin)
        .add_plugins(inventory::InventoryPlugin)
        .add_plugins(onboarding::OnboardingPlugin)
        .add_plugins(zone_hud::ZoneHudPlugin)
        .add_plugins(audio::GameAudioPlugin)
        .add_plugins(touch::TouchPlugin)
        .insert_resource(PlayerTransform::default())
        .insert_resource(world_floor::FloorPlantState::default())
        .insert_resource(world_floor::PlotFloorState::default())
        .insert_resource(world_floor::WorldObjectState::default())
        .init_resource::<world_floor::ActionTarget>()
        .add_systems(Startup, (
            setup,
            assets::load_all_assets,
            minimap::spawn_minimap_ui,
            world_floor::spawn_action_box,
            world_floor::init_city_textures,
        ))
        .add_systems(Update, (
            minimap::handle_input,
            minimap::sync_player_state
                .after(minimap::handle_input),
            minimap::load_nearby_chunks
                .after(minimap::sync_player_state),
            minimap::render_visible_tiles
                .after(minimap::load_nearby_chunks),
            minimap::render_waypoints
                .after(minimap::render_visible_tiles)
                .after(minimap::handle_input),
            minimap::render_capital_markers
                .after(minimap::render_visible_tiles)
                .after(minimap::handle_input),
            minimap::render_nav_markers
                .after(minimap::render_visible_tiles),
            minimap::render_remote_players
                .after(minimap::render_nav_markers)
                .after(minimap::sync_player_state),
            minimap::render_selection_marker
                .after(minimap::render_remote_players),
            minimap::resize_minimap_container
                .after(minimap::handle_input),
            minimap::update_player_marker
                .after(minimap::sync_player_state),
            minimap::restore_explored_on_login,
            minimap::autosave_explored,
            minimap::save_explored_on_exit,
            world_floor::update_plant_visuals,
            world_floor::update_plot_visuals,
            (world_floor::update_world_object_visuals, world_floor::shake_hit_objects),
            world_floor::update_ground_deco,
            (world_floor::animate_ground_deco, world_floor::animate_water, world_floor::sync_scenery_stumps),
            world_floor::update_action_box,
        ))
        .add_systems(Update, (
            world_floor::init_prop_textures,
            world_floor::init_water_textures,
            world_floor::init_solid_floor_textures,
            world_floor::update_world_floor
                .after(minimap::sync_player_state)
                .after(minimap::load_nearby_chunks)
                .after(world_floor::init_water_textures)
                .after(world_floor::init_solid_floor_textures),
        ).chain().after(slice::pump_slices))
        .add_systems(Update, (
            assets::spawn_cosmetic_layers,
            assets::sync_cosmetic_layers,
            assets::toggle_cosmetic_layers,
            assets::update_trail_vfx,
            assets::expire_trail_particles,
        ))
        .add_systems(Update, (
            assets::update_burst_vfx,
            assets::apply_burst_expansion,
            assets::expire_burst_particles,
        ));
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins(devshot::DevShotPlugin);
    app.run();
}

fn setup(mut commands: Commands) {
    let (sq, sr) = idlecore_core::earth::spawn_tile();
    idlecore_core::grid::set_render_origin(sq, sr);
    let (wx, wy) = idlecore_core::grid::WorldGrid::tile_center(
        sq,
        sr,
        idlecore_core::world_gen::WorldGenConfig::TILE_SIZE,
    );

    commands.spawn((
        Name::new("camera2d"),
        Camera2d,
        Transform::from_xyz(wx, wy, 1000.0),
        Projection::Orthographic(OrthographicProjection {
            scale: 1.0 / CameraZoom::default().scale,
            near: -350_000.0,
            far: 350_000.0,
            ..OrthographicProjection::default_2d()
        }),
    ));

    commands.spawn((
        Name::new("Player"),
        Player,
        plugins::player::PhysicsBody,
        Sprite {
            custom_size: Some(Vec2::splat(PLAYER_SIZE)),
            ..default()
        },
        crate::skins::PLAYER_FOOT_ANCHOR,
        Transform::from_xyz(wx, wy, crate::world_floor::prop_depth(wy) + 0.5),
        GlobalTransform::default(),
        player::ClientPlayer {
            position: Vec3::new(wx, wy, 0.0),
            velocity: Vec2::ZERO,
            current_hex: None,
            gold: 0,
            usdt: 0,
            xp: 0,
            level: 1,
            eco_points: 0,
            owned_vehicle: None,
            avatar: "alienA".to_string(),
            position_restored: false,
            last_action_seen: 0,
            action_cd_until_utc: 0,
            hp: 0,
            weapon: 0,
            weapons_owned: 0,
            attack_cd_until_utc: 0,
            dash_cd_until_utc: 0,
            dash_until_utc: 0,
            hostile_until_utc: 0,
            death_until_utc: 0,
            grace_until_utc: 0,
            move_lock_until_ms: 0,
            dodge_until_ms: 0,
            attack_cd_until_ms: 0,
            dash_burst_secs: 0.0,
            dash_dir: Vec2::ZERO,
            combo_step: 0,
            combo_until_ms: 0,
            special_cd_until_ms: 0,
            dodge_cd_until_ms: 0,
            gear_dmg: 0,
            gear_def: 0,
            gear_hp: 0,
            gear_crit: 0,
        },
    ));
}
