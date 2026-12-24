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
    pub rate: f32,
}

pub(super) fn layer(cue: Cue, volume: f32) -> Layer {
    Layer { cue, volume, chance: 1.0, rate: 1.0 }
}

pub fn event_layers(kind: &str, detail: &str, mine: bool, gain: f32, cry: Option<Cry>, felled: bool) -> Vec<Layer> {
    let struck = cry.map_or(Cue::Hit, |c| c.voice.impact());
    let voiced = |pick: fn(Voice) -> Cue, volume: f32, chance: f32| cry.map(|c| Layer { cue: pick(c.voice), volume, chance, rate: c.rate });
    match CombatEventKind::parse(kind) {
        Some(CombatEventKind::PlayerHit) if mine => {
            let crit = detail_is_crit(detail);
            let impact = if crit { layer(Cue::Crit, 0.75) } else { layer(struck, 0.6) };
            let pain = voiced(Voice::pain, 0.3, if crit { 1.0 } else { 0.5 }).filter(|_| !felled);
            std::iter::once(impact).chain(pain).collect()
        }
        Some(CombatEventKind::PlayerHit) => vec![layer(struck, 0.28 * gain)],
        Some(CombatEventKind::PlayerHurt) if mine => vec![layer(Cue::Hurt, 0.65), Layer { chance: 0.7, ..layer(Cue::Grunt, 0.4) }],
        Some(CombatEventKind::PlayerHurt) => vec![layer(Cue::Hurt, 0.25 * gain)],
        Some(CombatEventKind::PlayerDodge) if mine => vec![layer(Cue::Dodge, 0.45)],
        Some(CombatEventKind::MobWind) => voiced(Voice::wind, if mine { 0.27 } else { 0.14 * gain }, 1.0).into_iter().collect(),
        Some(CombatEventKind::MobFell) => voiced(Voice::death, 0.42 * gain, 1.0).into_iter().collect(),
        Some(CombatEventKind::Splash) if detail == "roar" => vec![layer(Cue::BossRoar, 0.5 * gain)],
        _ => Vec::new(),
    }
}
