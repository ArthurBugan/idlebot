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

pub const CAMERA_HEAR_RADIUS: i32 = 3;

static EAR: std::sync::RwLock<Option<(i32, i32)>> = std::sync::RwLock::new(None);

pub fn set_ear(tile: Option<(i32, i32)>) {
    if let Ok(mut e) = EAR.write() {
        *e = tile;
    }
}

pub fn ear() -> Option<(i32, i32)> {
    EAR.read().ok().and_then(|e| *e)
}

pub fn listener(own: (i32, i32), ear: Option<(i32, i32)>) -> ((i32, i32), i32) {
    match ear {
        Some(at) => (at, CAMERA_HEAR_RADIUS),
        None => (own, HEAR_RADIUS),
    }
}

pub fn distance_gain(d: i32) -> Option<f32> {
    gain_within(d, HEAR_RADIUS)
}

pub fn gain_within(d: i32, radius: i32) -> Option<f32> {
    (d <= radius).then(|| 1.0 - d.max(0) as f32 / (radius + 1) as f32)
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stinger {
    Gift,
    Moment,
    DuelStart,
    DuelEnd,
    Rally,
}

pub fn stinger_shots(s: Stinger) -> Vec<Shot> {
    match s {
        Stinger::Gift => vec![now(Cue::UpgradeOk, 0.32), later(Cue::Coins, 0.18, 0.12)],
        Stinger::Moment => vec![now(Cue::UiConfirm, 0.26)],
        Stinger::DuelStart => vec![now(Cue::SwingBlade, 0.3), later(Cue::SwingHeavy, 0.24, 0.16)],
        Stinger::DuelEnd => vec![now(Cue::FishJingle, 0.3)],
        Stinger::Rally => vec![now(Cue::BossRoar, 0.3), later(Cue::PartyInvite, 0.26, 0.35)],
    }
}

pub fn stinger_of(kind: u8) -> Option<Stinger> {
    use idlecore_core::live as lv;
    match kind {
        lv::EVENT_DUEL => Some(Stinger::DuelStart),
        lv::EVENT_DUEL_WON => Some(Stinger::DuelEnd),
        lv::EVENT_RALLY => Some(Stinger::Rally),
        _ => None,
    }
}

pub fn stinger(s: Stinger) {
    if !crate::stream::on() {
        return;
    }
    for shot in stinger_shots(s) {
        note(Note::Play(shot));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use idlecore_core::live as lv;

    const STINGER_MAX_VOLUME: f32 = 0.4;

    #[test]
    fn live_events_map_to_their_stingers() {
        assert_eq!(stinger_of(lv::EVENT_DUEL), Some(Stinger::DuelStart));
        assert_eq!(stinger_of(lv::EVENT_DUEL_WON), Some(Stinger::DuelEnd));
        assert_eq!(stinger_of(lv::EVENT_RALLY), Some(Stinger::Rally));
        assert_eq!(stinger_of(lv::EVENT_JOIN), None);
        assert_eq!(stinger_of(lv::CHEER_LIKE), None);
    }

    #[test]
    fn stingers_are_short_and_quiet_and_distinct() {
        let all = [Stinger::Gift, Stinger::Moment, Stinger::DuelStart, Stinger::DuelEnd, Stinger::Rally];
        for s in all {
            let shots = stinger_shots(s);
            assert!(!shots.is_empty() && shots.len() <= 2);
            assert!(shots.iter().all(|x| x.volume > 0.0 && x.volume <= STINGER_MAX_VOLUME && x.delay < 0.5));
        }
        let firsts: std::collections::HashSet<Cue> = all.iter().map(|s| stinger_shots(*s)[0].cue).collect();
        assert_eq!(firsts.len(), all.len());
    }
}
