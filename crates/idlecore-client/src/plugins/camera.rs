use bevy::prelude::*;
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use crate::player::PlayerTransform;
use crate::minimap::MinimapState;
use crate::plugins::player::PhysicsBody;


const BASE_PIXELS_PER_UNIT: f32 = 132.0 / (1.7320508075688772 * 10.0);

const MAX_ZOOM: f32 = 2000.0;

pub fn globe_fit_zoom(width: f32, height: f32) -> f32 {
    use idlecore_core::earth::{EARTH_HALF_H_UNITS, EARTH_HALF_W_UNITS};
    let fit_w = width as f64 / (2.0 * EARTH_HALF_W_UNITS);
    let fit_h = height as f64 / (2.0 * EARTH_HALF_H_UNITS);
    (fit_w.min(fit_h) * 0.92) as f32
}

#[cfg(test)]
fn globe_cover_zoom(width: f32, height: f32) -> f32 {
    use idlecore_core::earth::{EARTH_HALF_H_UNITS, EARTH_HALF_W_UNITS};
    let fit_w = width as f64 / (2.0 * EARTH_HALF_W_UNITS);
    let fit_h = height as f64 / (2.0 * EARTH_HALF_H_UNITS);
    fit_w.max(fit_h) as f32
}

fn clamp_to_map(center: (f64, f64), width: f32, height: f32, zoom: f32) -> (f64, f64) {
    use idlecore_core::earth::{EARTH_HALF_H_UNITS, EARTH_HALF_W_UNITS};
    if idlecore_core::depths::inside(center.0, center.1) {
        return center;
    }
    let z = zoom.max(1e-9) as f64;
    let half_w = (width as f64 * 0.5 / z).min(EARTH_HALF_W_UNITS);
    let half_h = (height as f64 * 0.5 / z).min(EARTH_HALF_H_UNITS);
    (
        center.0.clamp(-EARTH_HALF_W_UNITS + half_w, EARTH_HALF_W_UNITS - half_w),
        center.1.clamp(-EARTH_HALF_H_UNITS + half_h, EARTH_HALF_H_UNITS - half_h),
    )
}

fn clamp_local(p: Vec2, window: Option<&Window>, zoom: f32) -> Vec2 {
    let Some(w) = window else { return p };
    let here = idlecore_core::grid::local_to_global(p.x, p.y);
    let inside = clamp_to_map(here, w.width(), w.height(), zoom);
    if inside == here {
        return p;
    }
    let (lx, ly) = idlecore_core::grid::global_to_local(inside.0, inside.1);
    Vec2::new(lx, ly)
}

#[derive(Component)]
pub struct WheelBlocker;

#[derive(Component)]
pub struct MainCam;

#[derive(Resource, Debug, Clone, Copy)]
pub struct ViewExtent {
    pub half_diagonal: f32,
}

#[derive(Resource, Debug, Clone, Copy)]
pub struct CameraShake {
    pub trauma: f32,
}

impl Default for CameraShake {
    fn default() -> Self {
        Self { trauma: 0.0 }
    }
}

impl CameraShake {
    pub fn shake(&mut self, amount: f32) {
        if !crate::settings::live().shake {
            return;
        }
        self.trauma = (self.trauma + amount).min(1.0);
    }
}

impl Default for ViewExtent {
    fn default() -> Self {
        Self { half_diagonal: 60.0 }
    }
}

#[derive(Resource)]
pub struct CameraZoom {
    pub scale: f32,
}

#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct ZoomGlide(pub Option<f32>);

const GLIDE_RATE: f32 = 6.0;
const GLIDE_MIN: f32 = 2.5;

pub fn return_to_hero(zoom: &CameraZoom, pan: &mut MapPan, glide: &mut ZoomGlide, to: f32) {
    if glide.0.is_some() {
        return;
    }
    pan.anchor_zoom = zoom.scale;
    glide.0 = Some(to);
}

fn glide_step(zoom: f32, to: f32, dt: f32) -> Option<f32> {
    let left = (to / zoom.max(1e-9)).ln();
    let step = (left.abs() * GLIDE_RATE).max(GLIDE_MIN) * dt.min(0.05);
    (step < left.abs()).then(|| zoom * (step * left.signum()).exp())
}

fn glide_zoom(time: Res<Time>, mut zoom: ResMut<CameraZoom>, mut glide: ResMut<ZoomGlide>, mut last: Local<Option<f32>>) {
    let Some(to) = glide.0 else {
        *last = None;
        return;
    };
    if last.is_some_and(|z| z != zoom.scale) {
        glide.0 = None;
        *last = None;
        return;
    }
    let next = glide_step(zoom.scale, to, time.delta_secs());
    zoom.scale = next.unwrap_or(to);
    *last = next;
    if next.is_none() {
        glide.0 = None;
    }
}

impl Default for CameraZoom {
    fn default() -> Self {
        Self { scale: BASE_PIXELS_PER_UNIT * 3.0 }
    }
}

fn visible_half_diagonal(width: f32, height: f32, px_per_unit: f32) -> f32 {
    let half_w = width * 0.5 / px_per_unit;
    let half_h = height * 0.5 / px_per_unit;
    (half_w * half_w + half_h * half_h).sqrt()
}

fn track_view_extent(
    windows: Query<&Window>,
    zoom: Res<CameraZoom>,
    director: Option<Res<crate::stream::Director>>,
    mut extent: ResMut<ViewExtent>,
) {
    let Ok(window) = windows.single() else { return };
    let seen = visible_half_diagonal(window.width(), window.height(), zoom.scale.max(1e-4));
    let reach = director.map_or(0.0, |d| d.reach);
    let want = seen.max(reach);
    if extent.half_diagonal != want {
        extent.half_diagonal = want;
    }
}

#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct MapPan {
    pub center: Option<(f64, f64)>,
    pub anchor_zoom: f32,
    pub gliding: bool,
}

fn return_blend(zoom: f32, anchor: f32) -> f32 {
    let ground = crate::world_map::SHOW_BELOW_ZOOM;
    if anchor <= 0.0 || zoom <= anchor {
        return 0.0;
    }
    if anchor >= ground * 0.98 {
        return 1.0;
    }
    let t = ((zoom / anchor).ln() / (ground / anchor).ln()).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn map_pan_allowed(zoom: f32) -> bool {
    zoom < crate::world_map::SHOW_BELOW_ZOOM
}

fn pan_step(center: (f64, f64), cursor_delta: Vec2, zoom: f32) -> (f64, f64) {
    use idlecore_core::earth::{EARTH_HALF_H_UNITS, EARTH_HALF_W_UNITS};
    let z = zoom.max(1e-9) as f64;
    (
        (center.0 - cursor_delta.x as f64 / z).clamp(-EARTH_HALF_W_UNITS, EARTH_HALF_W_UNITS),
        (center.1 + cursor_delta.y as f64 / z).clamp(-EARTH_HALF_H_UNITS, EARTH_HALF_H_UNITS),
    )
}

pub fn push_map(pan: &mut MapPan, camera: Vec2, drag: Vec2, zoom: f32) {
    if !map_pan_allowed(zoom) {
        return;
    }
    let from = pan.center.unwrap_or_else(|| idlecore_core::grid::local_to_global(camera.x, camera.y));
    *pan = MapPan { center: Some(pan_step(from, drag, zoom)), anchor_zoom: zoom, gliding: false };
}

fn handle_map_pan(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    minimap_state: Res<MinimapState>,
    zoom: Res<CameraZoom>,
    camera: Query<&Transform, With<MainCam>>,
    mut pan: ResMut<MapPan>,
    mut last_cursor: Local<Option<Vec2>>,
) {
    if !map_pan_allowed(zoom.scale) {
        if pan.center.take().is_some() {
            pan.gliding = true;
            info!("map pan released: zoom {:.3} px/unit is ground level", zoom.scale);
        }
        *last_cursor = None;
        return;
    }
    let cursor = windows.single().ok().and_then(|w| w.cursor_position());
    if mouse.just_pressed(MouseButton::Right) {
        *last_cursor = if cursor_over_minimap(&windows, &minimap_state) { None } else { cursor };
        if last_cursor.is_some() && pan.center.is_none() {
            if let Ok(cam) = camera.single() {
                pan.center =
                    Some(idlecore_core::grid::local_to_global(cam.translation.x, cam.translation.y));
                pan.anchor_zoom = zoom.scale;
                pan.gliding = false;
                info!("map pan started at zoom {:.4} px/unit", zoom.scale);
            }
        }
        return;
    }
    if !mouse.pressed(MouseButton::Right) {
        *last_cursor = None;
        return;
    }
    let (Some(prev), Some(now), Some(center)) = (*last_cursor, cursor, pan.center) else { return };
    let delta = now - prev;
    if delta != Vec2::ZERO {
        let from = camera
            .single()
            .map(|c| idlecore_core::grid::local_to_global(c.translation.x, c.translation.y))
            .unwrap_or(center);
        pan.center = Some(pan_step(from, delta, zoom.scale));
        pan.anchor_zoom = zoom.scale;
    }
    *last_cursor = Some(now);
}

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        let [r, g, b] = idlecore_core::earth::Biome::Water.map_color();
        app.insert_resource(ClearColor(Color::srgb_u8(r, g, b)))
            .init_resource::<ViewExtent>()
            .init_resource::<CameraShake>()
            .init_resource::<MapPan>()
            .init_resource::<ZoomGlide>()
            .add_systems(
                Update,
                (handle_zoom, glide_zoom.after(handle_zoom).before(handle_map_pan), handle_map_pan, follow_camera.after(handle_map_pan), track_view_extent),
            );
    }
}

const FOLLOW_RATE: f32 = 10.0;
const SNAP_DISTANCE: f32 = 50.0;

fn follow_step(cam: Vec2, target: Vec2, dt: f32) -> Vec2 {
    let delta = target - cam;
    if delta.length() > SNAP_DISTANCE {
        return target;
    }
    let blend = 1.0 - (-FOLLOW_RATE * dt.min(1.0 / 20.0)).exp();
    cam + delta * blend
}

fn follow_camera(
    player_transform: Res<PlayerTransform>,
    zoom: Res<CameraZoom>,
    windows: Query<&Window>,
    mut pan: ResMut<MapPan>,
    mut shake: ResMut<CameraShake>,
    body: Query<&Transform, (With<PhysicsBody>, Without<MainCam>)>,
    mut camera: Query<(&mut Transform, &mut Projection), With<MainCam>>,
    time: Res<Time>,
    director: Option<Res<crate::stream::Director>>,
) {
    let Ok((mut camera_transform, mut projection)) = camera.single_mut() else {
        return;
    };
    let window = windows.single().ok();
    let raw = body
        .single()
        .ok()
        .map(|t| t.translation)
        .unwrap_or(player_transform.translation);
    let raw = director.and_then(|d| d.panes.map(|p| p[0]).or(d.look)).map_or(raw, |l| l.extend(raw.z));
    let target = clamp_local(raw.xy(), window, zoom.scale).extend(raw.z);

    if let Some((gx, gy)) = pan.center {
        let t = return_blend(zoom.scale, pan.anchor_zoom) as f64;
        let (px, py) = idlecore_core::grid::local_to_global(target.x, target.y);
        let goal = (gx + (px - gx) * t, gy + (py - gy) * t);
        let (lx, ly) = idlecore_core::grid::global_to_local(goal.0, goal.1);
        let Vec2 { x: lx, y: ly } = clamp_local(Vec2::new(lx, ly), window, zoom.scale);
        if t <= 0.0 {
            camera_transform.translation.x = lx;
            camera_transform.translation.y = ly;
        } else {
            let k = 1.0 - (-14.0 * time.delta_secs().min(0.05)).exp();
            let cur = camera_transform.translation.xy();
            let next = cur + (Vec2::new(lx, ly) - cur) * k;
            camera_transform.translation.x = next.x;
            camera_transform.translation.y = next.y;
        }
        if let Projection::Orthographic(ortho) = projection.as_mut() {
            ortho.scale = 1.0 / zoom.scale.max(1e-6);
        }
        return;
    }

    let next = if pan.gliding {
        let cur = camera_transform.translation.xy();
        let k = 1.0 - (-8.0 * time.delta_secs().min(0.05)).exp();
        let n = cur + (target.xy() - cur) * k;
        if (target.xy() - n).length() < 0.25 {
            pan.gliding = false;
        }
        n
    } else {
        follow_step(camera_transform.translation.xy(), target.xy(), time.delta_secs())
    };

    shake.trauma = (shake.trauma - SHAKE_DECAY * time.delta_secs()).max(0.0);
    let amp = shake.trauma * shake.trauma * SHAKE_REACH;
    let (jx, jy) = pseudo_noise(time.elapsed_secs() * 37.0);
    camera_transform.translation.x = next.x + jx * amp;
    camera_transform.translation.y = next.y + jy * amp;
    if let Projection::Orthographic(ortho) = projection.as_mut() {
        ortho.scale = 1.0 / zoom.scale.max(1e-6);
    }
}

const SHAKE_DECAY: f32 = 1.6;
const SHAKE_REACH: f32 = 0.9;

fn pseudo_noise(t: f32) -> (f32, f32) {
    (
        (t * 23.7).sin() * (t * 61.0).cos(),
        (t * 17.3).sin() * (t * 61.0).sin(),
    )
}

fn cursor_over_minimap(
    windows: &Query<&Window>,
    minimap_state: &MinimapState,
) -> bool {
    crate::minimap::cursor_on_minimap(windows, minimap_state)
}

fn handle_zoom(
    keys: Res<ButtonInput<KeyCode>>,
    mut scroll: MessageReader<MouseWheel>,
    windows: Query<&Window>,
    minimap_state: Res<MinimapState>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut zoom: ResMut<CameraZoom>,
    mut touch: ResMut<crate::touch::TouchControls>,
    blockers: Query<(&Interaction, &InheritedVisibility), With<WheelBlocker>>,
) {
    if blockers.iter().any(|(i, v)| v.get() && *i != Interaction::None) {
        scroll.clear();
        return;
    }
    let min_zoom = windows
        .single()
        .map(|w| globe_fit_zoom(w.width(), w.height()))
        .unwrap_or(4e-5);
    const MIN_ZOOM_FLOOR: f32 = 1e-6;
    let min_zoom = min_zoom.max(MIN_ZOOM_FLOOR);
    let factor: f32 = if zoom.scale < crate::world_map::SHOW_BELOW_ZOOM { 1.8 } else { 1.3 };
    const PIXELS_PER_NOTCH: f32 = 100.0;

    let mut notch_dir = 0.0f32;
    let mut track_dir = 0.0f32;
    let dragging = mouse.pressed(MouseButton::Right);
    for event in scroll.read() {
        let over_mm = cursor_over_minimap(&windows, &minimap_state);
        if event.y == 0.0 || over_mm || dragging {
            continue;
        }
        match event.unit {
            MouseScrollUnit::Line => notch_dir += event.y,
            MouseScrollUnit::Pixel => track_dir += -event.y / PIXELS_PER_NOTCH,
        }
    }
    if notch_dir != 0.0 {
        let dir = notch_dir.clamp(-2.0, 2.0);
        zoom.scale = (zoom.scale * factor.powf(dir)).clamp(min_zoom, MAX_ZOOM);
    }
    if track_dir != 0.0 {
        let vel = track_dir.clamp(-1.0, 1.0);
        zoom.scale = (zoom.scale * factor.powf(vel)).clamp(min_zoom, MAX_ZOOM);
    }

    if keys.just_pressed(KeyCode::Equal) || keys.just_pressed(KeyCode::NumpadAdd) {
        zoom.scale = (zoom.scale * factor).clamp(min_zoom, MAX_ZOOM);
        info!("Camera zoom: {:.1} px/unit", zoom.scale);
    }
    if keys.just_pressed(KeyCode::Minus) || keys.just_pressed(KeyCode::NumpadSubtract) {
        zoom.scale = (zoom.scale / factor).clamp(min_zoom, MAX_ZOOM);
        info!("Camera zoom: {:.1} px/unit", zoom.scale);
    }
    if std::mem::take(&mut touch.zoom_in) {
        zoom.scale = (zoom.scale * factor).clamp(min_zoom, MAX_ZOOM);
        info!("Camera zoom: {:.1} px/unit", zoom.scale);
    }
    if std::mem::take(&mut touch.zoom_out) {
        zoom.scale = (zoom.scale / factor).clamp(min_zoom, MAX_ZOOM);
        info!("Camera zoom: {:.1} px/unit", zoom.scale);
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn going_back_to_the_hero_is_quick_and_never_overshoots() {
        let (mut z, to, mut t) = (globe_fit_zoom(1280.0, 720.0), 22.86, 0.0);
        while let Some(next) = glide_step(z, to, 1.0 / 60.0) {
            assert!(next > z && next < to);
            z = next;
            t += 1.0 / 60.0;
        }
        assert!((0.3..1.5).contains(&t), "{t}");
    }

    #[test]
    fn camera_never_shows_past_the_map_edge() {
        use idlecore_core::earth::{EARTH_HALF_H_UNITS, EARTH_HALF_W_UNITS};
        let (w, h) = (1600.0, 900.0);
        let z = globe_cover_zoom(w, h);
        let c = clamp_to_map((EARTH_HALF_W_UNITS, -EARTH_HALF_H_UNITS), w, h, z);
        let half_w = (w as f64 * 0.5 / z as f64).min(EARTH_HALF_W_UNITS);
        let half_h = (h as f64 * 0.5 / z as f64).min(EARTH_HALF_H_UNITS);
        let tol = EARTH_HALF_W_UNITS * 1e-6;
        assert!(c.0 + half_w <= EARTH_HALF_W_UNITS + tol);
        assert!(c.1 - half_h >= -EARTH_HALF_H_UNITS - tol);
        assert!(w as f64 * 0.5 / z as f64 <= EARTH_HALF_W_UNITS * 1.0001);
        assert!(h as f64 * 0.5 / z as f64 <= EARTH_HALF_H_UNITS * 1.0001);
        let inside = clamp_to_map((10.0, 20.0), w, h, 30.0);
        assert_eq!(inside, (10.0, 20.0));
    }

    #[test]
    fn camera_follows_the_player_into_the_depths() {
        let a = idlecore_core::depths::Arena::of_floor(3, 5);
        for p in [a.entry(0), a.stairs()] {
            assert_eq!(clamp_to_map(p, 1600.0, 900.0, 14.0), p);
        }
    }

    #[test]
    fn map_pan_follows_the_cursor_and_relocks_at_ground_zoom() {
        let c = pan_step((0.0, 0.0), Vec2::new(100.0, 50.0), 0.01);
        assert!((c.0 + 10_000.0).abs() < 0.01 && (c.1 - 5_000.0).abs() < 0.01);
        let far = pan_step((0.0, 0.0), Vec2::new(-1e9, 0.0), 1e-6);
        assert_eq!(far.0, idlecore_core::earth::EARTH_HALF_W_UNITS);
        assert!(map_pan_allowed(0.5));
        assert!(!map_pan_allowed(crate::world_map::SHOW_BELOW_ZOOM));
    }

    #[test]
    fn camera_snaps_over_long_distances() {
        let cam = Vec2::ZERO;
        let far = Vec2::new(10_000.0, 0.0);
        assert_eq!(follow_step(cam, far, 1.0 / 60.0), far);
        let g = crate::world_map::SHOW_BELOW_ZOOM;
        assert_eq!(return_blend(0.01, 0.01), 0.0);
        assert_eq!(return_blend(0.005, 0.01), 0.0);
        assert!((return_blend(g, 0.01) - 1.0).abs() < 1e-5);
        let a = return_blend(0.1, 0.01);
        let b = return_blend(1.0, 0.01);
        assert!(0.0 < a && a < b && b < 1.0);
    }

    #[test]
    fn camera_eases_and_converges_when_close() {
        let mut cam = Vec2::ZERO;
        let target = Vec2::new(10.0, 0.0);
        for _ in 0..120 {
            cam = follow_step(cam, target, 1.0 / 60.0);
        }
        assert!((cam - target).length() < 0.05, "did not converge: {cam}");
        assert!(cam.x <= target.x + 1e-4);
    }

    #[test]
    fn view_half_diagonal_is_the_pythagorean_viewport_arc() {
        let half = visible_half_diagonal(1600.0, 900.0, 6.0);
        assert!(
            (half - ((800.0_f32 / 6.0).powi(2) + (450.0_f32 / 6.0).powi(2)).sqrt()).abs() < 1e-4
        );
        assert!(visible_half_diagonal(1600.0, 900.0, 60.0) < half / 9.0);
    }
}
