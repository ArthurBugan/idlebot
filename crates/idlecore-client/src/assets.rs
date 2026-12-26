use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::plugins::player::PhysicsBody;

pub fn pixel_image(width: u32, height: u32, data: Vec<u8>) -> Image {
    Image::new(Extent3d { width, height, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default())
}

pub fn radial_image(n: u32, rgb: u8, alpha: impl Fn(f32) -> f32) -> Image {
    let c = n as f32 / 2.0;
    let mut px = vec![rgb; (n * n * 4) as usize];
    for y in 0..n {
        for x in 0..n {
            let r = (x as f32 + 0.5 - c).hypot(y as f32 + 0.5 - c) / c;
            px[((y * n + x) * 4 + 3) as usize] = (alpha(r).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    pixel_image(n, n, px)
}

pub fn load_all_assets(mut commands: Commands) {
    commands.init_resource::<CosmeticLayers>();
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CosmeticMode {
    #[default]
    None,
    Hat,
    Aura,
    Both,
}

pub fn next_cosmetic_mode(mode: CosmeticMode) -> CosmeticMode {
    match mode {
        CosmeticMode::None => CosmeticMode::Hat,
        CosmeticMode::Hat => CosmeticMode::Aura,
        CosmeticMode::Aura => CosmeticMode::Both,
        CosmeticMode::Both => CosmeticMode::None,
    }
}

#[derive(Resource, Default)]
pub struct CosmeticLayers {
    pub mode: CosmeticMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CosmeticAssetType {
    Hat,
    Aura,
}

#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct CosmeticLayerKind(pub CosmeticAssetType);

pub fn spawn_cosmetic_layers(
    mut commands: Commands,
    bodies: Query<Entity, With<PhysicsBody>>,
    already_spawned: Query<(), With<CosmeticLayerKind>>,
) {
    if !already_spawned.is_empty() {
        return;
    }
    let Ok(player_root) = bodies.single() else { return };
    commands.spawn((
        Name::new("cosmetic-hat"),
        CosmeticLayerKind(CosmeticAssetType::Hat),
        Sprite {
            color: Color::srgb(1.0, 0.55, 0.1),
            custom_size: Some(Vec2::splat(0.9)),
            ..default()
        },
        Transform::from_xyz(0.0, 3.1, -0.5),
        Visibility::Hidden,
        ChildOf(player_root),
    ));
    commands.spawn((
        Name::new("cosmetic-aura"),
        CosmeticLayerKind(CosmeticAssetType::Aura),
        Sprite {
            color: Color::srgba(0.2, 1.0, 0.5, 0.35),
            custom_size: Some(Vec2::splat(7.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -1.0)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
        Visibility::Hidden,
        ChildOf(player_root),
    ));
}

pub fn sync_cosmetic_layers(
    state: Option<Res<CosmeticLayers>>,
    mut layers: Query<(&CosmeticLayerKind, &mut Visibility)>,
) {
    for (kind, mut vis) in &mut layers {
        let mode = state.as_ref().map(|s| s.mode).unwrap_or_default();
        let on = match (mode, kind.0) {
            (CosmeticMode::None, _) => false,
            (CosmeticMode::Hat, CosmeticAssetType::Hat) => true,
            (CosmeticMode::Aura, CosmeticAssetType::Aura) => true,
            (CosmeticMode::Both, _) => true,
            _ => false,
        };
        *vis = if on { Visibility::Visible } else { Visibility::Hidden };
    }
}

pub fn toggle_cosmetic_layers(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<CosmeticLayers>,
) {
    if keys.just_pressed(KeyCode::F7) {
        state.mode = next_cosmetic_mode(state.mode);
    }
}

#[cfg(test)]
mod cosmetic_tests {
    use super::*;

    #[test]
    fn mode_cycles_through_all_states() {
        let mut mode = CosmeticMode::None;
        let seen = vec![CosmeticMode::Hat, CosmeticMode::Aura, CosmeticMode::Both, CosmeticMode::None];
        for expected in seen {
            mode = next_cosmetic_mode(mode);
            assert_eq!(mode, expected);
        }
    }

    #[test]
    fn sync_shows_only_selected_layers() {
        let mut app = App::new();
        app.insert_resource(CosmeticLayers::default());
        let root = app.world_mut().spawn_empty().id();
        let mut commands = app.world_mut().commands();
        let mut spawn = |kind: CosmeticAssetType, y: f32| {
            commands.spawn((
                CosmeticLayerKind(kind),
                Sprite::default(),
                Transform::from_xyz(0.0, y, 0.0),
                Visibility::Hidden,
                ChildOf(root),
            ));
        };
        spawn(CosmeticAssetType::Hat, 1.5);
        spawn(CosmeticAssetType::Aura, 1.0);
        app.add_systems(Update, sync_cosmetic_layers);
        app.update();
        {
            let mut layers = app.world_mut().query::<(&CosmeticLayerKind, &Visibility)>();
            for (kind, vis) in layers.iter(app.world()) {
                assert_eq!(*vis, Visibility::Hidden, "{kind:?} should be hidden");
            }
        }
        app.world_mut()
            .resource_mut::<CosmeticLayers>()
            .mode = CosmeticMode::Hat;
        app.update();
        {
            let mut layers = app.world_mut().query::<(&CosmeticLayerKind, &Visibility)>();
            for (kind, vis) in layers.iter(app.world()) {
                let expect = matches!(kind.0, CosmeticAssetType::Hat);
                assert_eq!(*vis == Visibility::Visible, expect, "{kind:?} mismatch");
            }
        }
    }

    #[test]
    fn sync_no_ops_without_state() {
        let mut app = App::new();
        app.world_mut().spawn((CosmeticLayerKind(CosmeticAssetType::Hat), Visibility::Hidden));
        app.add_systems(Update, sync_cosmetic_layers);
        app.update();
    }
}
