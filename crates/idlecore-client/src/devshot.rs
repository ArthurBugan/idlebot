use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

pub struct DevShotPlugin;

impl Plugin for DevShotPlugin {
    fn build(&self, app: &mut App) {
        let Ok(path) = std::env::var("IDLEBOT_SHOT") else { return };
        let delay = std::env::var("IDLEBOT_SHOT_DELAY").ok().and_then(|v| v.parse().ok()).unwrap_or(20.0);
        app.insert_resource(DevShot { path, delay, taken: None }).add_systems(Update, take_shot);
    }
}

#[derive(Resource)]
struct DevShot {
    path: String,
    delay: f32,
    taken: Option<f32>,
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

