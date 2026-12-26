use super::*;

pub const RAIN: &str = "audio/ambience/rain.ogg";
pub const WATERFALL: &str = "audio/ambience/waterfall.ogg";
const RAIN_GAIN: f32 = 0.2;
const LIVE_RAIN_SHARE: f32 = 0.5;
const FALL_GAIN: f32 = 0.8;
const STEP: f32 = 0.02;

#[derive(Resource)]
pub struct RainChannel;

#[derive(Resource)]
pub struct FallChannel;

#[derive(Default)]
pub struct Loop {
    sound: Option<Handle<AudioSource>>,
    level: f32,
}

#[derive(Debug, PartialEq)]
pub enum Turn {
    Keep,
    Start,
    Change,
    Stop,
}

pub fn turn(now: f32, want: f32) -> Turn {
    match (now > 0.0, want > STEP) {
        (false, true) => Turn::Start,
        (true, false) => Turn::Stop,
        (true, true) if (now - want).abs() > STEP => Turn::Change,
        _ => Turn::Keep,
    }
}

impl Loop {
    fn drive<T: Resource>(&mut self, channel: &AudioChannel<T>, assets: &AssetServer, path: &'static str, want: f32) {
        let ease = Duration::from_millis(400);
        match turn(self.level, want) {
            Turn::Keep => return,
            Turn::Start => {
                let sound = self.sound.get_or_insert_with(|| assets.load(path)).clone();
                channel.set_volume(linear_to_db(want));
                channel.play(sound).looped().linear_fade_in(ease);
            }
            Turn::Change => {
                channel.set_volume(linear_to_db(want)).linear_fade_in(ease);
            }
            Turn::Stop => {
                channel.stop().linear_fade_out(ease);
                self.level = 0.0;
                return;
            }
        }
        self.level = want;
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn play_ambience(
    time: Res<Time>,
    settings: Res<crate::settings::Settings>,
    assets: Res<AssetServer>,
    weather: Res<crate::sky::Weather>,
    rivers: Res<crate::world_floor::Rivers>,
    rain: Res<AudioChannel<RainChannel>>,
    fall: Res<AudioChannel<FallChannel>>,
    mut state: Local<(f32, Loop, Loop)>,
) {
    state.0 -= time.delta_secs();
    if state.0 > 0.0 {
        return;
    }
    state.0 = 0.25;
    let gain = settings.effects_gain();
    let (_, r, f) = &mut *state;
    let calm = if crate::stream::on() { LIVE_RAIN_SHARE } else { 1.0 };
    r.drive(&rain, &assets, RAIN, weather.rain_volume() * RAIN_GAIN * calm * gain);
    f.drive(&fall, &assets, WATERFALL, rivers.roar * FALL_GAIN * gain);
}

#[cfg(test)]
mod ambience_tests {
    use super::*;

    #[test]
    fn loops_start_change_and_stop_with_the_world() {
        assert_eq!(turn(0.0, 0.0), Turn::Keep);
        assert_eq!(turn(0.0, 0.4), Turn::Start);
        assert_eq!(turn(0.4, 0.405), Turn::Keep);
        assert_eq!(turn(0.4, 0.8), Turn::Change);
        assert_eq!(turn(0.4, 0.0), Turn::Stop);
    }

    #[test]
    fn loop_files_exist_and_stay_small() {
        for p in [RAIN, WATERFALL] {
            let len = std::fs::metadata(format!("{}/assets/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap().len();
            assert!((10_000..100_000).contains(&len), "{p} {len}");
        }
    }
}
