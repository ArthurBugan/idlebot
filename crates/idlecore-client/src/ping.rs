use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use spacetimedb_sdk::DbContext;

use crate::net::gen::ping_reducer::ping;
use crate::net::plugin::Net;
use crate::time_ext::Instant;

pub const PING_EVERY_SECS: f64 = 3.0;
pub const SMOOTHING: f32 = 0.35;
pub const GOOD_MS: u32 = 80;
pub const OK_MS: u32 = 160;

#[derive(Component)]
pub struct PingText;

#[derive(Resource, Default, Clone)]
pub struct PingState {
    pub shared: Arc<Mutex<Option<f32>>>,
    pub smoothed: Option<f32>,
    pub in_flight: bool,
}

pub fn smooth(prev: Option<f32>, sample: f32) -> f32 {
    match prev {
        Some(p) => p + (sample - p) * SMOOTHING,
        None => sample,
    }
}

pub fn ping_label(ms: Option<f32>) -> String {
    match ms {
        Some(v) => format!("Ping: {} ms", v.round().max(0.0) as u32),
        None => "Ping: --".to_string(),
    }
}

pub fn ping_color(ms: Option<f32>) -> Color {
    match ms.map(|v| v.round() as u32) {
        Some(v) if v <= GOOD_MS => Color::srgb(0.8, 1.0, 0.8),
        Some(v) if v <= OK_MS => Color::srgb(1.0, 0.9, 0.55),
        Some(_) => Color::srgb(1.0, 0.55, 0.5),
        None => Color::srgb(0.75, 0.75, 0.75),
    }
}

fn send_ping(time: Res<Time>, net: Res<Net>, mut state: ResMut<PingState>, mut last: Local<f64>) {
    let now = time.elapsed_secs_f64();
    if now - *last < PING_EVERY_SECS {
        return;
    }
    *last = now;
    if state.in_flight {
        return;
    }
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    let shared = state.shared.clone();
    let started = Instant::now();
    if conn
        .reducers()
        .ping_then(move |_ctx, _res| {
            *shared.lock().unwrap() = Some(Instant::now().saturating_duration_since(started).as_secs_f32() * 1000.0);
        })
        .is_ok()
    {
        state.in_flight = true;
    }
}

fn collect_ping(mut state: ResMut<PingState>) {
    let landed = state.bypass_change_detection().shared.lock().unwrap().take();
    if let Some(sample) = landed {
        state.smoothed = Some(smooth(state.smoothed, sample));
        state.in_flight = false;
    }
}

fn show_ping(state: Res<PingState>, mut text: Query<(&mut Text, &mut TextColor), With<PingText>>) {
    if !state.is_changed() {
        return;
    }
    for (mut t, mut c) in &mut text {
        let label = ping_label(state.smoothed);
        if **t != label {
            **t = label;
        }
        c.0 = ping_color(state.smoothed);
    }
}

pub struct PingPlugin;

impl Plugin for PingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PingState>().add_systems(Update, (collect_ping, send_ping, show_ping).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_sample_is_taken_as_is_then_smoothed() {
        assert_eq!(smooth(None, 120.0), 120.0);
        let s = smooth(Some(100.0), 200.0);
        assert!(s > 100.0 && s < 200.0);
    }

    #[test]
    fn label_shows_ms_or_placeholder() {
        assert_eq!(ping_label(None), "Ping: --");
        assert_eq!(ping_label(Some(42.4)), "Ping: 42 ms");
        assert_eq!(ping_label(Some(-3.0)), "Ping: 0 ms");
    }

    #[test]
    fn colour_reflects_quality() {
        assert_ne!(ping_color(Some(40.0)), ping_color(Some(120.0)));
        assert_ne!(ping_color(Some(120.0)), ping_color(Some(400.0)));
        assert_eq!(ping_color(Some(GOOD_MS as f32)), ping_color(Some(10.0)));
    }
}
