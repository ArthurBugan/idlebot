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
                "Minus" => Some(KeyCode::Minus),
                _ => None,
            })
            .collect();
        app.insert_resource(DevShot { path, delay, taken: None, keys, pressed: None })
            .add_systems(PreUpdate, press_keys.after(bevy::input::InputSystems))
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

fn press_keys(time: Res<Time>, mut shot: ResMut<DevShot>, mut input: ResMut<ButtonInput<KeyCode>>) {
    let start = shot.delay - 3.0;
    let t = time.elapsed_secs();
    if t < start {
        return;
    }
    let idx = ((t - start) / 0.5) as usize;
    if let Some(prev) = shot.pressed {
        if let Some(k) = shot.keys.get(prev).copied() {
            input.release(k);
        }
        if prev >= idx {
            return;
        }
    }
    if let Some(k) = shot.keys.get(idx).copied() {
        input.press(k);
        shot.pressed = Some(idx);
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

