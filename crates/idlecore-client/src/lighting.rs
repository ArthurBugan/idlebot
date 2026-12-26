use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, CompareFunction, RenderPipelineDescriptor,
    ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, Material2dPlugin};
use idlecore_core::daylight::{self as dl, LightProbe};

pub const MAX_LIGHTS: usize = 48;
const OVERLAY_Z: f32 = 300_000.0;
const PEAK: f32 = 1.55;
const MAP_AMBIENT: f32 = 0.55;
const MIN_LIGHT_PX: f32 = 10.0;
const DEBUG_TIMES: [Option<f32>; 6] = [None, Some(0.255), Some(0.5), Some(0.765), Some(0.81), Some(0.0)];

pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        bevy::asset::embedded_asset!(app, "lighting.wgsl");
        app.add_plugins((Material2dPlugin::<LightMapMaterial>::default(), Material2dPlugin::<HazeMaterial>::default()))
            .insert_resource(DayClock::from_env())
            .add_systems(Startup, spawn_overlay)
            .add_systems(Update, (tick_clock, light_player, light_mobs))
            .add_systems(PostUpdate, write_light_map.after(TransformSystems::Propagate));
    }
}

#[derive(Resource, Debug, Clone, Copy)]
pub struct DayClock {
    pub phase: f32,
    pub forced: Option<f32>,
    pub ambient: [f32; 3],
    pub darkness: f32,
    pub haze: [f32; 4],
    debug_index: usize,
}

impl DayClock {
    fn from_env() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let forced = std::env::var("IDLEBOT_TIME").ok().and_then(|v| v.parse::<f32>().ok()).map(dl::wrap);
        #[cfg(target_arch = "wasm32")]
        let forced = None;
        let phase = forced.unwrap_or_else(|| dl::day_phase(crate::time_ext::now_unix_ms()));
        Self { phase, forced, ambient: dl::ambient(phase), darkness: dl::darkness(phase), haze: dl::haze(phase), debug_index: 0 }
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct GameLight {
    pub color: [f32; 3],
    pub radius: f32,
    pub intensity: f32,
    pub offset: Vec2,
    pub flicker: bool,
    pub day: f32,
}

impl GameLight {
    pub fn fire() -> Self {
        Self { color: [1.0, 0.5, 0.2], radius: 15.0, intensity: 1.15, offset: Vec2::new(0.0, -0.6), flicker: true, day: 0.0 }
    }
    pub fn forge() -> Self {
        Self { color: [1.0, 0.45, 0.16], radius: 10.0, intensity: 0.95, offset: Vec2::ZERO, flicker: true, day: 0.0 }
    }
    pub fn lamp(height: f32) -> Self {
        Self { color: [1.0, 0.8, 0.48], radius: 13.0, intensity: 0.95, offset: Vec2::new(0.0, height * 0.55), flicker: false, day: 0.0 }
    }
    pub fn window(height: f32) -> Self {
        Self { color: [1.0, 0.68, 0.32], radius: 9.0, intensity: 0.7, offset: Vec2::new(0.0, height * 0.22), flicker: true, day: 0.0 }
    }
    pub fn player() -> Self {
        Self { color: [0.95, 0.88, 0.72], radius: 11.0, intensity: 0.5, offset: Vec2::new(0.0, 1.6), flicker: false, day: 0.0 }
    }
    pub fn aura() -> Self {
        Self { color: [0.72, 0.42, 1.0], radius: 6.0, intensity: 0.45, offset: Vec2::new(0.0, 1.5), flicker: false, day: 0.0 }
    }
    pub fn boss() -> Self {
        Self { color: [1.0, 0.32, 0.55], radius: 16.0, intensity: 0.8, offset: Vec2::new(0.0, 3.0), flicker: true, day: 0.15 }
    }
    pub fn danger(size: f32) -> Self {
        Self { color: [1.0, 0.25, 0.12], radius: (size * 1.1).clamp(4.0, 24.0), intensity: 0.6, offset: Vec2::ZERO, flicker: false, day: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, ShaderType)]
pub struct LightMapUniform {
    ambient: Vec4,
    view: Vec4,
    params: Vec4,
    haze: Vec4,
    lights: [Vec4; MAX_LIGHTS],
    colors: [Vec4; MAX_LIGHTS],
}

impl Default for LightMapUniform {
    fn default() -> Self {
        Self { ambient: Vec4::ONE, view: Vec4::ZERO, params: Vec4::ZERO, haze: Vec4::ZERO, lights: [Vec4::ZERO; MAX_LIGHTS], colors: [Vec4::ZERO; MAX_LIGHTS] }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
pub struct LightMapMaterial {
    #[uniform(0)]
    data: LightMapUniform,
}

impl Material2d for LightMapMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://idlecore_client/lighting.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://idlecore_client/lighting.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }

    fn specialize(
        _pipeline: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(fragment) = descriptor.fragment.as_mut() {
            fragment.entry_point = Some("fragment".into());
        }
        if let Some(target) = descriptor.fragment.as_mut().and_then(|f| f.targets.get_mut(0)).and_then(|t| t.as_mut()) {
            target.blend = Some(BlendState {
                color: BlendComponent { src_factor: BlendFactor::Dst, dst_factor: BlendFactor::Src, operation: BlendOperation::Add },
                alpha: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
            });
        }
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(false);
            depth.depth_compare = Some(CompareFunction::Always);
        }
        Ok(())
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
pub struct HazeMaterial {
    #[uniform(0)]
    data: LightMapUniform,
}

impl Material2d for HazeMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://idlecore_client/lighting.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://idlecore_client/lighting.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }

    fn specialize(
        _pipeline: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(fragment) = descriptor.fragment.as_mut() {
            fragment.entry_point = Some("haze".into());
            if let Some(Some(target)) = fragment.targets.get_mut(0) {
                target.blend = Some(BlendState::ALPHA_BLENDING);
            }
        }
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(false);
            depth.depth_compare = Some(CompareFunction::Always);
        }
        Ok(())
    }
}

#[derive(Component)]
struct LightOverlay;

#[derive(Component)]
struct HazeOverlay;

fn spawn_overlay(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<LightMapMaterial>>,
    mut hazes: ResMut<Assets<HazeMaterial>>,
) {
    let quad = meshes.add(Rectangle::new(2.0, 2.0));
    commands.spawn((
        Name::new("haze-overlay"),
        HazeOverlay,
        Mesh2d(quad.clone()),
        MeshMaterial2d(hazes.add(HazeMaterial::default())),
        Transform::from_xyz(0.0, 0.0, OVERLAY_Z - 1.0),
        NoFrustumCulling,
        Visibility::Hidden,
    ));
    commands.spawn((
        Name::new("light-overlay"),
        LightOverlay,
        Mesh2d(quad),
        MeshMaterial2d(materials.add(LightMapMaterial::default())),
        Transform::from_xyz(0.0, 0.0, OVERLAY_Z),
        NoFrustumCulling,
        Visibility::Hidden,
    ));
}

fn tick_clock(keys: Res<ButtonInput<KeyCode>>, sites: Res<crate::housing::sites::SiteLog>, themes: Res<crate::themes::Themes>, mut clock: ResMut<DayClock>) {
    if keys.just_pressed(KeyCode::F9) {
        clock.debug_index = (clock.debug_index + 1) % DEBUG_TIMES.len();
        clock.forced = DEBUG_TIMES[clock.debug_index];
        info!("time of day forced to {:?}", clock.forced);
    }
    let phase = clock.forced.unwrap_or_else(|| dl::day_phase(crate::time_ext::now_unix_ms()));
    clock.phase = phase;
    (clock.ambient, clock.darkness) = crate::housing::sites::dim_for_cave(dl::ambient(phase), dl::darkness(phase), sites.gloom);
    clock.ambient = crate::themes::corrupt_ambient(clock.ambient, themes.level);
    clock.ambient = crate::settings::soften(clock.ambient, crate::settings::live().soft_dark);
    clock.haze = dl::haze(phase);
}

fn light_player(mut commands: Commands, players: Query<Entity, (With<crate::player::Player>, Without<GameLight>)>) {
    for e in &players {
        commands.entity(e).insert(GameLight::player());
    }
}

fn light_mobs(
    mut commands: Commands,
    time: Res<Time>,
    net: Res<crate::net::plugin::Net>,
    mut next: Local<f32>,
    mobs: Query<(Entity, &crate::net::td::TdMobAnim, Has<GameLight>)>,
) {
    if time.elapsed_secs() < *next {
        return;
    }
    *next = time.elapsed_secs() + 1.0;
    let bosses: std::collections::HashSet<u64> = crate::boss_hud::bosses(&net).iter().map(|b| b.mob_id).collect();
    for (e, anim, lit) in &mobs {
        if lit {
            continue;
        }
        if bosses.contains(&anim.mob_id) {
            commands.entity(e).insert(GameLight::boss());
        } else if anim.elite {
            commands.entity(e).insert(GameLight::aura());
        }
    }
}

pub fn light_strength(light: &GameLight, darkness: f32, time: f32, seed: u32) -> f32 {
    let gate = darkness.max(light.day).clamp(0.0, 1.0);
    let wobble = if light.flicker { dl::flicker(time, seed) } else { 1.0 };
    light.intensity * gate * wobble
}

fn px_per_unit(zoom: f32) -> f32 {
    zoom.max(1e-4)
}

pub fn light_fade(zoom: f32) -> f32 {
    let lo = crate::world_map::SHOW_BELOW_ZOOM;
    idlecore_core::daylight::smooth((zoom - lo * 0.8) / (lo * 0.2))
}

pub fn ambient_fade(zoom: f32) -> f32 {
    let lo = crate::world_map::SHOW_BELOW_ZOOM;
    MAP_AMBIENT + (1.0 - MAP_AMBIENT) * idlecore_core::daylight::smooth((zoom - lo * 0.5) / (lo * 0.5))
}

pub fn overlay_needed(ambient: [f32; 3], lights: usize) -> bool {
    lights > 0 || ambient.iter().any(|c| (c - 1.0).abs() > 0.004)
}

fn write_light_map(
    clock: Res<DayClock>,
    zoom: Res<crate::plugins::camera::CameraZoom>,
    time: Res<Time>,
    windows: Query<&Window>,
    camera: Query<&GlobalTransform, With<crate::plugins::camera::MainCam>>,
    lights: Query<(Entity, &GameLight, &GlobalTransform, &InheritedVisibility)>,
    mut overlay: Query<(&MeshMaterial2d<LightMapMaterial>, &mut Visibility, &mut Transform), (With<LightOverlay>, Without<HazeOverlay>)>,
    mut haze_overlay: Query<(&MeshMaterial2d<HazeMaterial>, &mut Visibility, &mut Transform), (With<HazeOverlay>, Without<LightOverlay>)>,
    mut materials: ResMut<Assets<LightMapMaterial>>,
    mut hazes: ResMut<Assets<HazeMaterial>>,
    mut probes: Local<Vec<LightProbe>>,
    mut picked: Local<Vec<(Vec4, Vec4)>>,
) {
    let Ok((handle, mut vis, mut xf)) = overlay.single_mut() else { return };
    let Ok((haze_handle, mut haze_vis, mut haze_xf)) = haze_overlay.single_mut() else { return };
    let (Ok(window), Ok(cam)) = (windows.single(), camera.single()) else { return };
    let fade = light_fade(zoom.scale);
    let ground = fade > 0.0;
    let dim = ambient_fade(zoom.scale);
    let ambient = clock.ambient.map(|c| 1.0 + (c - 1.0) * dim);
    let min_radius = MIN_LIGHT_PX / px_per_unit(zoom.scale);
    let center = cam.translation().xy();
    let px = px_per_unit(zoom.scale);
    let half = Vec2::new(window.width() * 0.5 / px, window.height() * 0.5 / px);
    let t = time.elapsed_secs();

    probes.clear();
    picked.clear();
    let mut rows: Vec<(Vec2, &GameLight, u32)> = Vec::new();
    if ground && clock.darkness > 0.001 {
        for (e, light, gxf, inherited) in &lights {
            if !inherited.get() || light.radius < min_radius {
                continue;
            }
            let at = gxf.translation().xy() + light.offset;
            probes.push(LightProbe { x: at.x, y: at.y, radius: light.radius * 1.1 });
            rows.push((at, light, e.to_bits() as u32));
        }
    }
    for i in dl::cull_lights(&probes, (center.x, center.y), (half.x, half.y), MAX_LIGHTS) {
        let (at, light, seed) = rows[i];
        let s = light_strength(light, clock.darkness, t, seed) * fade;
        if s <= 0.002 {
            continue;
        }
        let r = if light.flicker { light.radius * (0.96 + 0.04 * dl::flicker(t * 0.7, seed ^ 0x5bd1)) } else { light.radius };
        picked.push((Vec4::new(at.x, at.y, r, s), Vec4::new(light.color[0], light.color[1], light.color[2], 1.0)));
    }

    let on = overlay_needed(ambient, picked.len());
    let haze = [clock.haze[0], clock.haze[1], clock.haze[2], clock.haze[3] * dim];
    let hazy = on && haze[3] > 0.004;
    set_visible(&mut vis, on);
    set_visible(&mut haze_vis, hazy);
    if !on {
        return;
    }
    let spot = Vec3::new(center.x, center.y, OVERLAY_Z);
    if xf.translation != spot {
        xf.translation = spot;
    }
    let haze_spot = spot - Vec3::Z;
    if haze_xf.translation != haze_spot {
        haze_xf.translation = haze_spot;
    }
    let mut data = LightMapUniform {
        ambient: Vec4::new(ambient[0], ambient[1], ambient[2], 1.0),
        view: Vec4::new(center.x, center.y, half.x, half.y),
        params: Vec4::new(picked.len() as f32, crate::nature_art::TEXEL, PEAK, 0.0),
        haze: Vec4::from_array(haze),
        ..default()
    };
    for (i, (l, c)) in picked.iter().enumerate() {
        data.lights[i] = *l;
        data.colors[i] = *c;
    }
    if materials.get(&handle.0).is_some_and(|m| m.data != data) {
        if let Some(mut mat) = materials.get_mut(&handle.0) {
            mat.data = data;
        }
    }
    if hazy && hazes.get(&haze_handle.0).is_some_and(|m| m.data != data) {
        if let Some(mut mat) = hazes.get_mut(&haze_handle.0) {
            mat.data = data;
        }
    }
}

fn set_visible(vis: &mut Mut<Visibility>, on: bool) {
    vis.set_if_neq(if on { Visibility::Visible } else { Visibility::Hidden });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lights_are_off_by_day_and_full_at_night() {
        let fire = GameLight::fire();
        assert_eq!(light_strength(&fire, 0.0, 3.0, 1), 0.0);
        let night = light_strength(&fire, 1.0, 3.0, 1);
        let lo = fire.intensity * (1.0 - dl::FLICKER_DEPTH) - 1e-4;
        let hi = fire.intensity * (1.0 + dl::FLICKER_DEPTH) + 1e-4;
        assert!(night >= lo && night <= hi);
        let lamp = GameLight::lamp(8.0);
        assert_eq!(light_strength(&lamp, 1.0, 9.0, 4), lamp.intensity);
        let magic = GameLight { day: 0.6, ..GameLight::danger(6.0) };
        assert!((light_strength(&magic, 0.0, 0.0, 0) - magic.intensity * 0.6).abs() < 1e-5);
    }

    #[test]
    fn overlay_skips_plain_daylight_only() {
        assert!(!overlay_needed([1.0, 1.0, 1.0], 0));
        assert!(overlay_needed([1.0, 1.0, 1.0], 2));
        assert!(overlay_needed(dl::ambient(0.0), 0));
    }

    #[test]
    fn night_holds_across_every_ground_zoom() {
        let lo = crate::world_map::SHOW_BELOW_ZOOM;
        let default = crate::plugins::camera::CameraZoom::default().scale;
        for z in [lo, lo * 1.2, lo * 1.6, default * 0.5, default, default * 4.0] {
            assert_eq!(light_fade(z), 1.0, "lights fade at zoom {z}");
            assert_eq!(ambient_fade(z), 1.0, "night fades at zoom {z}");
        }
    }

    #[test]
    fn world_map_keeps_a_softer_night_without_point_lights() {
        let lo = crate::world_map::SHOW_BELOW_ZOOM;
        assert_eq!(light_fade(lo * 0.5), 0.0);
        assert!((ambient_fade(lo * 0.1) - MAP_AMBIENT).abs() < 1e-6);
        let mid = ambient_fade(lo * 0.75);
        assert!(mid > MAP_AMBIENT && mid < 1.0);
        let mut last = 0.0;
        for i in 0..=40 {
            let a = ambient_fade(lo * i as f32 / 40.0);
            assert!(a >= last - 1e-6);
            last = a;
        }
    }

    #[test]
    fn the_uniform_fits_a_small_buffer() {
        assert!(std::mem::size_of::<LightMapUniform>() <= 2 * 1024);
    }
}
