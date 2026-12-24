use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::*;

pub const BEAT_SECS: f32 = 10.0;
pub const SILENCE_SECS: f32 = 15.0;
const MAX_STEP: f32 = 0.25;

pub fn retry_delay(tries: u32) -> f32 {
    2f32.powi(tries.min(5) as i32).min(30.0)
}

#[derive(Default)]
pub struct Line {
    tries: u32,
    retry_in: Option<f32>,
    beat_in: f32,
    silent_for: Option<f32>,
    heard: Arc<AtomicBool>,
}

#[derive(Debug, PartialEq)]
pub enum LineStep {
    Rest,
    Connect,
    Beat,
    Lost,
}

impl Line {
    pub fn up(&mut self) {
        *self = Line { beat_in: BEAT_SECS, ..Default::default() };
    }

    pub fn step(&mut self, status: &NetStatus, dt: f32) -> LineStep {
        let dt = dt.min(MAX_STEP);
        match status {
            NetStatus::Connecting => LineStep::Rest,
            NetStatus::Connected => {
                if self.heard.swap(false, Ordering::Relaxed) {
                    self.silent_for = None;
                }
                if let Some(s) = self.silent_for.as_mut() {
                    *s += dt;
                    if *s >= SILENCE_SECS {
                        self.silent_for = None;
                        return LineStep::Lost;
                    }
                }
                self.beat_in -= dt;
                if self.beat_in > 0.0 {
                    return LineStep::Rest;
                }
                self.beat_in = BEAT_SECS;
                self.silent_for.get_or_insert(0.0);
                LineStep::Beat
            }
            _ => {
                let left = self.retry_in.get_or_insert_with(|| retry_delay(self.tries));
                *left -= dt;
                if *left > 0.0 {
                    return LineStep::Rest;
                }
                self.retry_in = None;
                self.tries += 1;
                LineStep::Connect
            }
        }
    }

    fn ear(&self) -> Arc<AtomicBool> {
        self.heard.clone()
    }
}

impl Net {
    pub fn cut_off(&self) -> bool {
        self.address.is_some() && !matches!(self.status, NetStatus::Connected)
    }

    pub(super) fn hang_up(&mut self) {
        self.epoch.fetch_add(1, Ordering::Relaxed);
        if let Some(conn) = self.conn.lock().unwrap().take() {
            let _ = conn.disconnect();
        }
    }
}

pub(super) fn keep_the_line(time: Res<Time<Real>>, mut net: ResMut<Net>) {
    if net.outdated {
        return;
    }
    let status = net.status.clone();
    match net.line.step(&status, time.delta_secs()) {
        LineStep::Rest => {}
        LineStep::Connect => {
            net.status = NetStatus::Disconnected;
            net.connect();
        }
        LineStep::Beat => {
            let ear = net.line.ear();
            if let Some(conn) = net.conn.lock().unwrap().as_ref() {
                let _ = conn.reducers().heartbeat_then(move |_ctx, _res| ear.store(true, Ordering::Relaxed));
            }
        }
        LineStep::Lost => {
            net.hang_up();
            net.status = NetStatus::Disconnected;
            net.log_line("O servidor parou de responder");
        }
    }
}

#[derive(Component)]
pub(super) struct LineBanner;

pub(super) fn spawn_banner(mut commands: Commands) {
    use crate::ui::theme;
    commands
        .spawn((
            Name::new("line-banner"),
            LineBanner,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(200.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
            GlobalZIndex(9_500),
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_3)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                    ..default()
                },
                theme::vgrad(Color::srgba(0.16, 0.10, 0.07, 0.96), Color::srgba(0.08, 0.05, 0.04, 0.96)),
                BorderColor::all(theme::GOLD.with_alpha(0.7)),
                theme::drop_shadow(),
                Pickable::IGNORE,
            ))
            .with_child((
                Text::new("Conexão perdida. Reconectando..."),
                TextFont { font: FontSource::Handle(crate::ui::panel::ui_font()), font_size: theme::FONT_HEADING.into(), ..default() },
                TextColor(theme::TEXT_TITLE),
                theme::shadow(),
            ));
        });
}

pub(super) fn show_banner(net: Res<Net>, mut banner: Query<&mut Node, With<LineBanner>>) {
    let want = if net.cut_off() { Display::Flex } else { Display::None };
    for mut node in &mut banner {
        if node.display != want {
            node.display = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(line: &mut Line, status: &NetStatus, secs: f32) -> Vec<LineStep> {
        (0..(secs / 0.25).round() as u32).map(|_| line.step(status, 0.25)).filter(|s| *s != LineStep::Rest).collect()
    }

    #[test]
    fn waits_grow_up_to_half_a_minute() {
        assert_eq!([0, 1, 2, 3, 4, 5, 40].map(retry_delay), [1.0, 2.0, 4.0, 8.0, 16.0, 30.0, 30.0]);
    }

    #[test]
    fn a_lost_line_is_dialed_again_and_again() {
        let mut l = Line::default();
        assert_eq!(run(&mut l, &NetStatus::Disconnected, 1.0), vec![LineStep::Connect]);
        assert!(run(&mut l, &NetStatus::Connecting, 60.0).is_empty());
        assert!(run(&mut l, &NetStatus::Error("x".into()), 1.75).is_empty());
        assert_eq!(run(&mut l, &NetStatus::Error("x".into()), 0.25), vec![LineStep::Connect]);
        l.up();
        assert_eq!(run(&mut l, &NetStatus::Disconnected, 1.0), vec![LineStep::Connect]);
    }

    #[test]
    fn a_silent_server_counts_as_lost_but_a_slow_frame_does_not() {
        let mut l = Line::default();
        l.up();
        assert_eq!(run(&mut l, &NetStatus::Connected, BEAT_SECS), vec![LineStep::Beat]);
        assert_eq!(l.step(&NetStatus::Connected, 500.0), LineStep::Rest);
        l.ear().store(true, Ordering::Relaxed);
        assert_eq!(run(&mut l, &NetStatus::Connected, BEAT_SECS), vec![LineStep::Beat]);
        assert!(run(&mut l, &NetStatus::Connected, SILENCE_SECS + 1.0).contains(&LineStep::Lost));
    }

    #[test]
    fn only_someone_already_playing_sees_the_warning() {
        let mut n = Net::default();
        assert!(!n.cut_off());
        n.address = Some("ana".into());
        assert!(n.cut_off());
        n.status = NetStatus::Connected;
        assert!(!n.cut_off());
    }
}
