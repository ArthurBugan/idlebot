use bevy::prelude::*;
use bevy::time::Time;
use idlecore_core::assets::CosmeticAssetType;

use crate::plugins::player::PhysicsBody;

pub fn load_all_assets(mut commands: Commands) {
    commands.init_resource::<BurstFx>();
    commands.init_resource::<CosmeticLayers>();
}

fn vfx_depth(y: f32, offset: f32) -> f32 {
    crate::world_floor::prop_depth(y) + offset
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
    use bevy::app::App;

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

#[derive(Component)]
pub struct ExpandingParticle {
    pub t: f32,
    pub life: f32,
    pub dir: Vec3,
}

pub fn burst_step(t: f32, life: f32) -> f32 {
    (t / life).clamp(0.0, 1.0)
}

pub fn burst_scale(progress: f32) -> f32 {
    1.0 + 2.0 * progress
}

#[derive(Resource, Default)]
pub struct BurstFx {
    pub pending: Vec<Vec3>,
}

impl BurstFx {
    pub fn request(&mut self, at: Vec3) {
        self.pending.push(at);
    }
}

const BURST_PARTICLES: usize = 8;
const BURST_LIFE: f32 = 0.6;
const BURST_SPREAD: f32 = 1.2;

pub fn update_burst_vfx(
    mut burst: ResMut<BurstFx>,
    time: Res<Time>,
    mut commands: Commands,
) {
    for at in burst.pending.drain(..) {
        for k in 0..BURST_PARTICLES {
            let angle = k as f32 * std::f32::consts::TAU / BURST_PARTICLES as f32;
            let dir = Vec3::new(angle.cos(), angle.sin(), 0.0);
            commands.spawn((
                Name::new("burst-particle"),
                Sprite {
                    color: Color::srgb(1.0, 0.8, 0.2),
                    custom_size: Some(Vec2::splat(0.9)),
                    ..default()
                },
                Transform::from_xyz(at.x, at.y, vfx_depth(at.y, 20.0))
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
                ExpandingParticle { t: 0.0, life: BURST_LIFE, dir },
            ));
        }
    }
    let _ = time;
}

pub fn expire_burst_particles(
    mut commands: Commands,
    mut particles: Query<(Entity, &mut ExpandingParticle)>,
    time: Res<Time>,
) {
    let dt = time.delta_secs();
    for (entity, mut p) in &mut particles {
        p.t += dt;
        if p.t >= p.life {
            commands.entity(entity).despawn();
        }
    }
}

pub fn apply_burst_expansion(
    mut particles: Query<(&ExpandingParticle, &mut Transform)>,
) {
    for (p, mut t) in &mut particles {
        let progress = burst_step(p.t, p.life);
        let scale = burst_scale(progress);
        t.translation.x += p.dir.x * BURST_SPREAD * progress;
        t.translation.y += p.dir.y * BURST_SPREAD * progress;
        t.scale = Vec3::splat(scale);
    }
}

#[cfg(test)]
mod burst_tests {
    use super::*;
    use bevy::app::App;
    use bevy::time::TimePlugin;

    #[test]
    fn burst_math_is_monotonic() {
        for i in 0..10u32 {
            let t = i as f32;
            let p = i as f32 / 10.0;
            assert!((burst_step(t, 10.0) - p).abs() < 1e-6);
            assert!(burst_scale(0.0) >= 1.0);
        }
        assert!((burst_scale(1.0) - 3.0).abs() < 1e-6);
    }

    #[test]
    fn requests_accumulate_until_drained() {
        let mut fx = BurstFx::default();
        assert!(fx.pending.is_empty());
        fx.request(Vec3::new(1.0, 2.0, 3.0));
        fx.request(Vec3::new(4.0, 5.0, 6.0));
        assert_eq!(fx.pending.len(), 2);
    }

    #[test]
    fn update_spawns_ring_and_consumes_requests() {
        let mut app = App::new();
        app.add_plugins(TimePlugin);
        app.init_resource::<BurstFx>();
        app.world_mut().resource_mut::<BurstFx>().request(Vec3::ZERO);
        app.add_systems(Update, update_burst_vfx);
        app.update();
        assert!(app.world_mut().resource::<BurstFx>().pending.is_empty());
        let count = app.world_mut().query::<&ExpandingParticle>().iter(app.world()).count();
        assert_eq!(count, BURST_PARTICLES);
    }

    #[test]
    fn expire_removes_old_particles() {
        let mut app = App::new();
        app.add_plugins(TimePlugin);
        app.insert_resource(Assets::<Mesh>::default());
        app.insert_resource(Assets::<StandardMaterial>::default());
        app.world_mut().spawn((
            ExpandingParticle { t: 5.0, life: 1.0, dir: Vec3::Y },
            Transform::default(),
        ));
        app.add_systems(Update, expire_burst_particles);
        app.update();
        let count = app.world_mut().query::<&ExpandingParticle>().iter(app.world()).count();
        assert_eq!(count, 0);
    }
}
