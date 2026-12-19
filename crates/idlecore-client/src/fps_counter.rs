use bevy::prelude::*;

#[derive(Component)]
pub struct FpsText;

#[derive(Resource, Default)]
pub struct FpsCounter {
    pub fps: u32,
    pub accumulator: f32,
    pub frames: u32,
}

pub fn update_fps_counter(
    time: Res<Time>,
    mut counter: ResMut<FpsCounter>,
    mut text_query: Query<&mut Text, With<FpsText>>,
) {
    counter.accumulator += time.delta_secs();
    counter.frames += 1;

    if counter.accumulator >= 0.5 {
        let fps = ((counter.frames as f32) / counter.accumulator).floor() as u32;
        counter.fps = fps;
        counter.accumulator = 0.0;
        counter.frames = 0;

        if let Some(mut text) = text_query.iter_mut().next() {
            **text = format!("FPS: {}", fps);
        }
        if fps > 0 && fps < 45 {
            info!("FPS: {}", fps);
        }
    }
}

pub struct FpsCounterPlugin;

impl Plugin for FpsCounterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FpsCounter>();
        app.add_systems(Update, update_fps_counter);
    }
}
