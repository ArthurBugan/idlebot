use super::*;

pub(super) enum Note {
    Play(Shot),
    Sent(&'static str),
    Done(&'static str, bool),
    Expect(&'static str, Cue),
    WatchObject(u64, Cue),
}

pub(super) static NOTES: Mutex<Vec<Note>> = Mutex::new(Vec::new());

pub(super) fn note(n: Note) {
    if let Ok(mut q) = NOTES.lock() {
        if q.len() < 256 {
            q.push(n);
        }
    }
}

pub fn emit(cue: Cue, volume: f32) {
    note(Note::Play(now(cue, volume)));
}

pub fn action_sent(label: &'static str) {
    note(Note::Sent(label));
}

pub fn action_done(label: &'static str, ok: bool) {
    note(Note::Done(label, ok));
}

pub fn expect_ok(label: &'static str, cue: Cue) {
    note(Note::Expect(label, cue));
}

pub fn watch_object(object_id: u64, cue: Cue) {
    note(Note::WatchObject(object_id, cue));
}

pub const HEAR_RADIUS: i32 = 10;
pub const MAX_EVENT_SOUNDS_PER_FRAME: usize = 4;

pub fn distance_gain(d: i32) -> Option<f32> {
    (d <= HEAR_RADIUS).then(|| 1.0 - d.max(0) as f32 / (HEAR_RADIUS + 1) as f32)
}

#[derive(Debug, PartialEq)]
pub struct Layer {
    pub cue: Cue,
    pub volume: f32,
    pub chance: f32,
}

pub(super) fn layer(cue: Cue, volume: f32) -> Layer {
    Layer { cue, volume, chance: 1.0 }
}

pub fn event_layers(kind: &str, detail: &str, mine: bool, gain: f32) -> Vec<Layer> {
    match CombatEventKind::parse(kind) {
        Some(CombatEventKind::PlayerHit) if mine => {
            let impact = if detail_is_crit(detail) { layer(Cue::Crit, 0.8) } else { layer(Cue::Hit, 0.65) };
            vec![impact, Layer { cue: Cue::MobPain, volume: 0.4, chance: 0.6 }]
        }
        Some(CombatEventKind::PlayerHit) => vec![layer(Cue::Hit, 0.3 * gain)],
        Some(CombatEventKind::PlayerHurt) if mine => vec![layer(Cue::Hurt, 0.65), Layer { cue: Cue::Grunt, volume: 0.45, chance: 0.7 }],
        Some(CombatEventKind::PlayerHurt) => vec![layer(Cue::Hurt, 0.25 * gain)],
        Some(CombatEventKind::PlayerDodge) if mine => vec![layer(Cue::Dodge, 0.45)],
        Some(CombatEventKind::MobWind) if mine => vec![layer(Cue::MobWind, 0.45)],
        Some(CombatEventKind::MobWind) => vec![layer(Cue::MobWind, 0.2 * gain)],
        Some(CombatEventKind::MobFell) => vec![layer(Cue::MobDeath, 0.55 * gain)],
        _ => Vec::new(),
    }
}
