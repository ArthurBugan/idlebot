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
            .add_systems(Update, take_shot);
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

fn take_shot(mut commands: Commands, time: Res<Time>, mut shot: ResMut<DevShot>, mut exit: MessageWriter<AppExit>) {
    let t = time.elapsed_secs();
    match shot.taken {
        None if t >= shot.delay => {
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(shot.path.clone()));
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
