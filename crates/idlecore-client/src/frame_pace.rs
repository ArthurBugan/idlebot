use bevy::prelude::*;
use bevy::window::{Monitor, WindowOccluded};
use std::time::{Duration, Instant};

const FALLBACK_HZ: f32 = 60.0;
const LIVE_HZ: f32 = 60.0;
const HIDDEN_FPS: f32 = 30.0;
const HEADROOM: f32 = 1.05;

pub struct FramePacePlugin;

impl Plugin for FramePacePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<WindowOccluded>().add_systems(Last, pace);
    }
}

pub fn top_fps(fastest_monitor: Option<f32>, live: bool, hidden: bool) -> f32 {
    if live {
        LIVE_HZ * HEADROOM
    } else if hidden {
        HIDDEN_FPS
    } else {
        fastest_monitor.filter(|hz| *hz >= 30.0).unwrap_or(FALLBACK_HZ) * HEADROOM
    }
}

pub fn next_frame(due: Instant, now: Instant, step: Duration) -> (Duration, Instant) {
    let wait = due.saturating_duration_since(now).min(step);
    let start = if now > due { now } else { due };
    (wait, start + step)
}

fn pace(mut due: Local<Option<Instant>>, mut hidden: Local<bool>, mut covered: MessageReader<WindowOccluded>, monitors: Query<&Monitor>) {
    if let Some(last) = covered.read().last() {
        *hidden = last.occluded;
    }
    let fastest = monitors.iter().filter_map(|m| m.refresh_rate_millihertz).max().map(|m| m as f32 / 1000.0);
    let shot = std::env::var_os("IDLEBOT_SHOT").is_some();
    let step = Duration::from_secs_f32(1.0 / top_fps(fastest, crate::stream::on(), *hidden && !shot));
    let now = Instant::now();
    let (wait, next) = next_frame(due.unwrap_or(now), now, step);
    std::thread::sleep(wait);
    *due = Some(next);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cap_never_sits_below_the_monitor() {
        assert!(top_fps(Some(60.0), false, false) > 60.0);
        assert!(top_fps(Some(144.0), false, false) > 144.0);
        assert!(top_fps(None, false, false) > 60.0);
        assert!(top_fps(Some(0.0), false, false) > 60.0);
    }

    #[test]
    fn a_covered_window_rests_but_a_live_keeps_its_pace() {
        assert_eq!(top_fps(Some(120.0), false, true), HIDDEN_FPS);
        assert!(top_fps(Some(120.0), true, true) > 60.0);
        assert!(top_fps(Some(120.0), true, false) < 70.0);
    }

    #[test]
    fn an_early_frame_waits_and_a_late_one_does_not_rush_to_catch_up() {
        let (t, step) = (Instant::now(), Duration::from_millis(16));
        assert_eq!(next_frame(t + Duration::from_millis(6), t, step), (Duration::from_millis(6), t + Duration::from_millis(22)));
        assert_eq!(next_frame(t, t + Duration::from_millis(90), step), (Duration::ZERO, t + Duration::from_millis(106)));
        assert!(next_frame(t + Duration::from_secs(9), t, step).0 <= step);
    }
}
