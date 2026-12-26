use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};
use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent};
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

pub struct DevShotPlugin;

impl Plugin for DevShotPlugin {
    fn build(&self, app: &mut App) {
        let Ok(path) = std::env::var("IDLEBOT_SHOT") else { return };
        let delay = std::env::var("IDLEBOT_SHOT_DELAY").ok().and_then(|v| v.parse().ok()).unwrap_or(20.0);
        let keys: Vec<KeyCode> = std::env::var("IDLEBOT_SHOT_KEYS")
            .unwrap_or_default()
            .split(',')
            .filter_map(|k| match k.trim() {
                "Tab" => Some(KeyCode::Tab),
                "G" => Some(KeyCode::KeyG),
                "B" => Some(KeyCode::KeyB),
                "M" => Some(KeyCode::KeyM),
                "K" => Some(KeyCode::KeyK),
                "J" => Some(KeyCode::KeyJ),
                "C" => Some(KeyCode::KeyC),
                "Esc" => Some(KeyCode::Escape),
                "E" => Some(KeyCode::KeyE),
                "D" => Some(KeyCode::KeyD),
                "7" => Some(KeyCode::Digit7),
                "P" => Some(KeyCode::KeyP),
                "Q" => Some(KeyCode::KeyQ),
                "Space" => Some(KeyCode::Space),
                "T" => Some(KeyCode::KeyT),
                "H" => Some(KeyCode::KeyH),
                "R" => Some(KeyCode::KeyR),
                "F9" => Some(KeyCode::F9),
                "X" => Some(KeyCode::KeyX),
                "U" => Some(KeyCode::KeyU),
                "W" => Some(KeyCode::KeyW),
                "S" => Some(KeyCode::KeyS),
                "O" => Some(KeyCode::KeyO),
                "Comma" => Some(KeyCode::Comma),
                "N" => Some(KeyCode::KeyN),
                "L" => Some(KeyCode::KeyL),
                "Enter" => Some(KeyCode::Enter),
                "Minus" => Some(KeyCode::Minus),
                "V" => Some(KeyCode::KeyV),
                "Y" => Some(KeyCode::KeyY),
                "Text" => Some(KeyCode::F24),
                _ => None,
            })
            .collect();
        app.insert_resource(DevShot { path, delay, taken: None, keys, pressed: None })
            .add_systems(PreUpdate, tap_screen.before(bevy::input::InputSystems))
            .add_systems(PreUpdate, press_keys.before(bevy::input::InputSystems))
            .add_systems(PreUpdate, play_pad.before(bevy::input::InputSystems))
            .add_systems(PreUpdate, (hold_cursor, drag_mouse).after(bevy::input::InputSystems).before(bevy::ui::UiSystems::Focus))
            .init_resource::<Canvas>()
            .add_systems(Update, paint_offscreen)
            .add_systems(Update, show_stars.run_if(|| std::env::var("IDLEBOT_SHOT_STARS").is_ok()))
            .add_systems(Update, far_zoom.run_if(|| std::env::var("IDLEBOT_SHOT_ZOOM").is_ok()))
            .add_systems(Update, (take_shot.run_if(|| std::env::var("IDLEBOT_SHOT_TOUR").is_err()), tour));
    }
}

#[derive(Resource)]
struct DevShot {
    path: String,
    delay: f32,
    taken: Option<f32>,
    keys: Vec<KeyCode>,
    pressed: Option<usize>,
}

#[derive(Resource, Default)]
struct Canvas(Option<Handle<Image>>);

impl Canvas {
    fn capture(&self) -> Screenshot {
        self.0.clone().map_or_else(Screenshot::primary_window, Screenshot::image)
    }
}

fn paint_offscreen(mut commands: Commands, time: Res<Time>, mut canvas: ResMut<Canvas>, mut images: ResMut<Assets<Image>>, windows: Query<&Window>, mut cameras: Query<(Entity, &mut bevy::camera::RenderTarget), With<crate::plugins::camera::MainCam>>) {
    let from = std::env::var("IDLEBOT_SHOT_OFFSCREEN").ok().and_then(|v| v.parse::<f32>().ok());
    if from.is_none_or(|t| time.elapsed_secs() < t) {
        return;
    }
    let Ok(window) = windows.single() else { return };
    let image = canvas.0.get_or_insert_with(|| {
        images.add(Image::new_target_texture(window.physical_width(), window.physical_height(), bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, None))
    });
    for (camera, mut target) in &mut cameras {
        if !matches!(*target, bevy::camera::RenderTarget::Image(_)) {
            *target = bevy::camera::RenderTarget::Image(bevy::camera::ImageRenderTarget { handle: image.clone(), scale_factor: window.scale_factor() });
            commands.entity(camera).insert(IsDefaultUiCamera);
        }
    }
}

fn points(text: &str) -> Option<(Vec2, Vec2)> {
    let point = |t: &str| t.split_once(':').and_then(|(x, y)| Some(Vec2::new(x.parse().ok()?, y.parse().ok()?)));
    let (a, b) = text.split_once('>')?;
    Some((point(a)?, point(b)?))
}

fn drag_mouse(time: Res<Time>, shot: Res<DevShot>, mut windows: Query<(Entity, &mut Window)>, mut out: MessageWriter<bevy::input::mouse::MouseButtonInput>, mut step: Local<u8>) {
    let Some((a, b)) = std::env::var("IDLEBOT_SHOT_DRAG").ok().as_deref().and_then(points) else { return };
    let Ok((id, mut window)) = windows.single_mut() else { return };
    let hold = std::env::var("IDLEBOT_SHOT_DROP").is_err();
    let t = time.elapsed_secs() - (shot.delay - 2.0);
    let share = ((t - 0.2) / 0.5).clamp(0.0, 1.0);
    window.bypass_change_detection().set_cursor_position(Some(a.lerp(b, share)));
    let mut send = |state| {
        out.write(bevy::input::mouse::MouseButtonInput { button: MouseButton::Left, state, window: id });
    };
    if *step == 0 && t > 0.0 {
        *step = 1;
        send(ButtonState::Pressed);
    } else if *step == 1 && t > 0.9 && !hold {
        *step = 2;
        send(ButtonState::Released);
    }
}

fn hold_cursor(mut windows: Query<&mut Window>) {
    let Ok(text) = std::env::var("IDLEBOT_SHOT_HOVER") else { return };
    let (Some((x, y)), Ok(mut window)) = (text.split_once(':'), windows.single_mut()) else { return };
    let (Ok(x), Ok(y)) = (x.parse(), y.parse()) else { return };
    window.bypass_change_detection().set_cursor_position(Some(Vec2::new(x, y)));
}

fn press_keys(time: Res<Time>, mut shot: ResMut<DevShot>, mut input: MessageWriter<KeyboardInput>, window: Query<Entity, With<Window>>) {
    let lead = std::env::var("IDLEBOT_SHOT_LEAD").ok().and_then(|v| v.parse().ok()).unwrap_or(3.0);
    let start = shot.delay - lead;
    let t = time.elapsed_secs();
    if t < start {
        return;
    }
    let Ok(window) = window.single() else { return };
    let mut send = |key_code, state| {
        input.write(KeyboardInput { key_code, logical_key: Key::Unidentified(NativeKey::Unidentified), state, text: (key_code == KeyCode::F24).then(|| std::env::var("IDLEBOT_SHOT_TEXT").unwrap_or_default().into()), repeat: false, window });
    };
    let idx = ((t - start) / 0.5) as usize;
    if let Some(prev) = shot.pressed {
        if let Some(k) = shot.keys.get(prev).copied() {
            send(k, ButtonState::Released);
        }
        if prev >= idx {
            return;
        }
    }
    if let Some(k) = shot.keys.get(idx).copied() {
        send(k, ButtonState::Pressed);
        shot.pressed = Some(idx);
    }
}

fn pad_button(name: &str) -> Option<GamepadButton> {
    use GamepadButton as B;
    Some(match name {
        "A" => B::South,
        "B" => B::East,
        "X" => B::West,
        "Y" => B::North,
        "LB" => B::LeftTrigger,
        "RB" => B::RightTrigger,
        "LT" => B::LeftTrigger2,
        "RT" => B::RightTrigger2,
        "L3" => B::LeftThumb,
        "R3" => B::RightThumb,
        "Select" => B::Select,
        "Start" => B::Start,
        "Up" => B::DPadUp,
        "Down" => B::DPadDown,
        "Left" => B::DPadLeft,
        "Right" => B::DPadRight,
        _ => return None,
    })
}

fn play_pad(time: Res<Time>, shot: Res<DevShot>, mut commands: Commands, mut out: MessageWriter<RawGamepadEvent>, mut plug: MessageWriter<GamepadConnectionEvent>, mut me: Local<Option<Entity>>, mut script: Local<Option<Vec<(f32, String)>>>) {
    let script = script.get_or_insert_with(|| {
        let text = std::env::var("IDLEBOT_SHOT_PAD").unwrap_or_default();
        let steps: Vec<String> = text.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        let start = shot.delay - 0.4 * steps.len() as f32 - 0.4;
        let mut all = Vec::new();
        for (i, s) in steps.into_iter().enumerate() {
            let at = start + 0.4 * i as f32;
            if pad_button(&s).is_some() {
                all.push((at, format!("+{s}")));
                all.push((at + 0.15, format!("-{s}")));
            } else {
                all.push((at, s));
            }
        }
        all
    });
    if script.is_empty() {
        return;
    }
    let pad = *me.get_or_insert_with(|| {
        let pad = commands.spawn_empty().id();
        let vendor_id = std::env::var("IDLEBOT_SHOT_PAD_VENDOR").ok().and_then(|v| v.parse().ok());
        plug.write(GamepadConnectionEvent::new(pad, GamepadConnection::Connected { name: "devshot".into(), vendor_id, product_id: None }));
        pad
    });
    while script.first().is_some_and(|s| s.0 <= time.elapsed_secs()) {
        let step = script.remove(0).1;
        let parts: Vec<&str> = step.split(':').collect();
        if let [stick, x, y] = parts[..] {
            let (ax, ay) = if stick == "LS" { (GamepadAxis::LeftStickX, GamepadAxis::LeftStickY) } else { (GamepadAxis::RightStickX, GamepadAxis::RightStickY) };
            for (axis, v) in [(ax, x), (ay, y)] {
                out.write(RawGamepadAxisChangedEvent::new(pad, axis, v.parse().unwrap_or(0.0)).into());
            }
        } else if let Some(b) = step.get(1..).and_then(pad_button) {
            out.write(RawGamepadButtonChangedEvent::new(pad, b, if step.starts_with('+') { 1.0 } else { 0.0 }).into());
        }
    }
}

const TOUR_STEP: f32 = 1.3;

fn tour(mut commands: Commands, time: Res<Time>, shot: Res<DevShot>, canvas: Res<Canvas>, mut panel: ResMut<crate::ui::panel::CommandPanel>, mut at: Local<usize>, mut taken: Local<bool>, mut exit: MessageWriter<AppExit>) {
    use crate::ui::panel::{Tab, TABS};
    let Ok(list) = std::env::var("IDLEBOT_SHOT_TOUR") else { return };
    let t = time.elapsed_secs() - shot.delay;
    if t < 0.0 {
        return;
    }
    let names: Vec<&str> = list.split(',').collect();
    let step = (t / TOUR_STEP) as usize;
    if step != *at {
        *at = step;
        *taken = false;
    }
    let Some(name) = names.get(step) else {
        if step > names.len() {
            exit.write(AppExit::Success);
        }
        return;
    };
    let tab = TABS.iter().map(|t| t.0).chain([Tab::Shop, Tab::Home]).find(|t| format!("{t:?}") == *name).unwrap_or_default();
    panel.open = true;
    panel.tab = tab;
    if !*taken && t - step as f32 * TOUR_STEP > TOUR_STEP * 0.75 {
        *taken = true;
        commands.spawn(canvas.capture()).observe(save_to_disk(shot.path.replace(".png", &format!("_{name}.png"))));
    }
}

fn show_stars(mut choice: ResMut<crate::themes::talents::Choice>) {
    choice.stars = true;
}

fn far_zoom(mut zoom: ResMut<crate::plugins::camera::CameraZoom>) {
    if let Some(z) = std::env::var("IDLEBOT_SHOT_ZOOM").ok().and_then(|v| v.parse().ok()) {
        zoom.scale = z;
    }
}

fn take_shot(mut commands: Commands, time: Res<Time>, mut shot: ResMut<DevShot>, canvas: Res<Canvas>, mut exit: MessageWriter<AppExit>) {
    let t = time.elapsed_secs();
    match shot.taken {
        None if t >= shot.delay => {
            commands.spawn(canvas.capture()).observe(save_to_disk(shot.path.clone()));
            shot.taken = Some(t);
        }
        Some(at) if t >= at + 2.0 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

pub fn window_size() -> Option<UVec2> {
    let text = std::env::var("IDLEBOT_SHOT_SIZE").ok()?;
    let (w, h) = text.split_once('x')?;
    Some(UVec2::new(w.parse().ok()?, h.parse().ok()?))
}

struct Tap {
    at: f32,
    id: u64,
    position: Vec2,
    phase: TouchPhase,
}

fn tap_script(list: &str) -> Vec<Tap> {
    let mut all = Vec::new();
    for (i, tap) in list.split(',').enumerate() {
        let n: Vec<f32> = tap.split(':').filter_map(|v| v.parse().ok()).collect();
        let [at, x, y, ref rest @ ..] = n[..] else { continue };
        let (hold, slide) = (rest.first().copied().unwrap_or(0.15), Vec2::new(rest.get(1).copied().unwrap_or(0.0), rest.get(2).copied().unwrap_or(0.0)));
        let (id, from) = (i as u64 + 1, Vec2::new(x, y));
        all.push(Tap { at, id, position: from, phase: TouchPhase::Started });
        if slide != Vec2::ZERO {
            all.extend((1..=4).map(|k| Tap { at: at + 0.04 * k as f32, id, position: from + slide * k as f32 / 4.0, phase: TouchPhase::Moved }));
        }
        all.push(Tap { at: at + hold.max(0.2), id, position: from + slide, phase: TouchPhase::Ended });
    }
    all.sort_by(|a, b| a.at.total_cmp(&b.at));
    all
}

fn tap_screen(time: Res<Time>, mut out: MessageWriter<TouchInput>, window: Query<Entity, With<Window>>, mut taps: Local<Option<Vec<Tap>>>) {
    let Ok(window) = window.single() else { return };
    let taps = taps.get_or_insert_with(|| tap_script(&std::env::var("IDLEBOT_SHOT_TAPS").unwrap_or_default()));
    while taps.first().is_some_and(|t| t.at <= time.elapsed_secs()) {
        let t = taps.remove(0);
        out.write(TouchInput { phase: t.phase, position: t.position, window, force: None, id: t.id });
    }
}
