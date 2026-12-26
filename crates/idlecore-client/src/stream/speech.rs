use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::text::{TextBounds, TextLayoutInfo};
use idlecore_core::live as lv;
use spacetimedb_sdk::Table;
use std::collections::HashMap;

use crate::net::gen::live_speech_table::LiveSpeechTableAccess;
use crate::net::plugin::RemotePlayerMarker;
use crate::ui::panel;

pub const SPEECH_CAP: usize = 12;
pub const FADE_IN_MS: u64 = 180;
pub const FADE_OUT_MS: u64 = 700;
const INK: f32 = 0.034;
const BUBBLE_WIDTH: f32 = 440.0;
const OVER_ALL: f32 = 40.0;
const PLATE: Color = Color::srgba(0.08, 0.055, 0.045, 0.88);
const READ_SECS: f64 = 0.25;

#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub say_id: u64,
    pub address: String,
    pub text: String,
    pub at_ms: u64,
}

pub fn fresh(at_ms: u64, now_ms: u64) -> bool {
    now_ms.saturating_sub(at_ms) < lv::SPEECH_SHOWN_MS
}

pub fn shown(rows: &[Said], now_ms: u64, cap: usize, present: impl Fn(&str) -> bool) -> Vec<Said> {
    let mut newest: HashMap<&str, &Said> = HashMap::new();
    for r in rows.iter().filter(|r| fresh(r.at_ms, now_ms) && present(&r.address)) {
        let keep = newest.get(r.address.as_str()).is_none_or(|old| (r.at_ms, r.say_id) > (old.at_ms, old.say_id));
        if keep {
            newest.insert(r.address.as_str(), r);
        }
    }
    let mut out: Vec<Said> = newest.into_values().cloned().collect();
    out.sort_by_key(|r| std::cmp::Reverse((r.at_ms, r.say_id)));
    out.truncate(cap);
    out
}

pub fn fade(at_ms: u64, now_ms: u64) -> f32 {
    let age = now_ms.saturating_sub(at_ms);
    if age >= lv::SPEECH_SHOWN_MS {
        return 0.0;
    }
    let left = lv::SPEECH_SHOWN_MS - age;
    let a = (age as f32 / FADE_IN_MS as f32).min(left as f32 / FADE_OUT_MS as f32).clamp(0.0, 1.0);
    a * a * (3.0 - 2.0 * a)
}

pub fn bubble_scale(zoom: f32) -> f32 {
    crate::net::plugin::live_name_scale(zoom) / INK
}

pub fn bubble_lift(zoom: f32) -> f32 {
    crate::player::PLAYER_SIZE * 0.78 + 30.0 * crate::net::plugin::live_name_scale(zoom) + 0.3
}

#[derive(Component)]
struct SpeechBubble {
    say_id: u64,
    at_ms: u64,
}

#[derive(Component)]
struct SpeechText;

#[derive(Resource, Default)]
struct Speech {
    rows: Vec<Said>,
}

pub fn register(app: &mut App) {
    app.init_resource::<Speech>().add_systems(Update, (read_speech, place_bubbles, shape_bubbles).chain());
}

fn read_speech(time: Res<Time>, net: Res<crate::net::plugin::Net>, mut speech: ResMut<Speech>, mut next: Local<f64>) {
    let now = time.elapsed_secs_f64();
    if now < *next {
        return;
    }
    *next = now + READ_SECS;
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    let now_ms = crate::time_ext::now_unix_ms();
    let rows: Vec<Said> = conn.db.live_speech().iter().filter(|r| fresh(r.at_ms, now_ms)).map(|r| Said { say_id: r.say_id, address: r.address, text: lv::bubble_text(&super::local_items(&r.text)), at_ms: r.at_ms }).collect();
    if speech.rows != rows {
        speech.rows = rows;
    }
}

#[allow(clippy::type_complexity)]
fn place_bubbles(
    mut commands: Commands,
    speech: Res<Speech>,
    zoom: Res<crate::plugins::camera::CameraZoom>,
    bodies: Query<(Entity, &RemotePlayerMarker, Option<&Children>)>,
    mut bubbles: Query<(Entity, &mut SpeechBubble, &mut Sprite, &mut Transform, &Children)>,
    mut texts: Query<(&mut Text2d, &mut TextColor), With<SpeechText>>,
) {
    let now_ms = crate::time_ext::now_unix_ms();
    let here: HashMap<&str, Entity> = bodies.iter().map(|(e, m, _)| (m.0.as_str(), e)).collect();
    let want: HashMap<String, Said> = shown(&speech.rows, now_ms, SPEECH_CAP, |a| here.contains_key(a)).into_iter().map(|s| (s.address.clone(), s)).collect();
    let scale = Vec3::splat(bubble_scale(zoom.scale));
    let lift = bubble_lift(zoom.scale);
    for (body, marker, kids) in &bodies {
        let said = want.get(&marker.0);
        let mut has = false;
        for kid in kids.into_iter().flatten() {
            let Ok((e, mut b, mut plate, mut t, inner)) = bubbles.get_mut(*kid) else { continue };
            let Some(s) = said.filter(|_| !has) else {
                commands.entity(e).despawn();
                continue;
            };
            has = true;
            let renew = b.say_id != s.say_id;
            if renew {
                b.say_id = s.say_id;
                b.at_ms = s.at_ms;
            }
            let alpha = fade(b.at_ms, now_ms);
            plate.color = PLATE.with_alpha(PLATE.alpha() * alpha);
            let at = Vec3::new(0.0, lift, OVER_ALL);
            if t.translation != at {
                t.translation = at;
            }
            if t.scale != scale {
                t.scale = scale;
            }
            for c in inner.iter() {
                if let Ok((mut text, mut ink)) = texts.get_mut(c) {
                    if renew && text.0 != s.text {
                        text.0.clone_from(&s.text);
                    }
                    ink.0 = panel::HEAD_TEXT.with_alpha(alpha);
                }
            }
        }
        let Some(s) = said.filter(|_| !has) else { continue };
        let alpha = fade(s.at_ms, now_ms);
        let bubble = commands
            .spawn((
                Name::new("live-speech"),
                SpeechBubble { say_id: s.say_id, at_ms: s.at_ms },
                Sprite { color: PLATE.with_alpha(PLATE.alpha() * alpha), custom_size: Some(Vec2::ZERO), ..default() },
                Anchor::BOTTOM_CENTER,
                Transform::from_xyz(0.0, lift, OVER_ALL).with_scale(scale),
            ))
            .with_child((
                SpeechText,
                Text2d::new(s.text.clone()),
                TextFont { font: panel::ui_font().into(), font_size: 28.0.into(), ..default() },
                TextColor(panel::HEAD_TEXT.with_alpha(alpha)),
                TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
                TextBounds::new_horizontal(BUBBLE_WIDTH),
                Anchor::BOTTOM_CENTER,
                Transform::from_xyz(0.0, 0.3, 0.1).with_scale(Vec3::splat(INK)),
            ))
            .id();
        commands.entity(body).add_child(bubble);
    }
}

fn shape_bubbles(texts: Query<(&TextLayoutInfo, &ChildOf), With<SpeechText>>, mut plates: Query<&mut Sprite, With<SpeechBubble>>) {
    for (info, parent) in &texts {
        let want = Some(info.size * INK + Vec2::new(0.9, 0.6));
        if let Ok(mut s) = plates.get_mut(parent.parent()) {
            if info.size.x > 0.0 && s.custom_size != want {
                s.custom_size = want;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(id: u64, who: &str, at: u64) -> Said {
        Said { say_id: id, address: who.into(), text: format!("fala {id}"), at_ms: at }
    }

    #[test]
    fn only_fresh_lines_show_and_the_newest_per_character_wins() {
        let now = 100_000;
        let rows = vec![said(1, "a", now - 1000), said(2, "a", now - 200), said(3, "b", now - lv::SPEECH_SHOWN_MS - 1), said(4, "c", now - 3000)];
        let out = shown(&rows, now, SPEECH_CAP, |_| true);
        assert_eq!(out.iter().map(|s| s.say_id).collect::<Vec<_>>(), vec![2, 4]);
    }

    #[test]
    fn characters_off_screen_are_skipped_and_the_screen_has_a_cap() {
        let now = 50_000;
        let rows: Vec<Said> = (0..30).map(|i| said(i, &format!("p{i}"), now - i * 10)).collect();
        let out = shown(&rows, now, SPEECH_CAP, |a| a != "p0");
        assert_eq!(out.len(), SPEECH_CAP);
        assert_eq!(out[0].address, "p1");
        assert!(out.iter().all(|s| s.address != "p0"));
    }

    #[test]
    fn a_line_from_a_clock_slightly_ahead_still_shows() {
        assert!(fresh(10_500, 10_000));
        assert_eq!(fade(10_500, 10_000), 0.0);
        assert!(fade(10_000, 10_000 + FADE_IN_MS) > 0.99);
    }

    #[test]
    fn bubbles_fade_in_hold_and_fade_out() {
        let at = 1_000;
        assert!(fade(at, at + 30) < 0.2);
        assert!(fade(at, at + 2000) > 0.99);
        assert!(fade(at, at + lv::SPEECH_SHOWN_MS - 100) < 0.2);
        assert_eq!(fade(at, at + lv::SPEECH_SHOWN_MS), 0.0);
        let mut last = 1.0;
        for t in (lv::SPEECH_SHOWN_MS - FADE_OUT_MS..lv::SPEECH_SHOWN_MS).step_by(50) {
            let a = fade(at, at + t);
            assert!(a <= last + 1e-6);
            last = a;
        }
    }

    #[test]
    fn bubbles_shrink_with_the_names_when_the_camera_pulls_back() {
        assert!(bubble_scale(10.0) > bubble_scale(30.0));
        assert!(bubble_lift(10.0) > crate::player::PLAYER_SIZE * 0.78);
    }
}
