use super::*;

#[derive(Resource, Default)]
pub struct Sfx {
    pub(super) cues: HashMap<Cue, Vec<Handle<AudioSource>>>,
    pub(super) last: HashMap<Cue, usize>,
    pub(super) rng: Noise,
    pub(super) scheduled: Vec<Shot>,
    pub(super) last_swing: f32,
    pub(super) clock: f32,
    pub(super) mix: Voices,
}

#[derive(Default)]
pub struct Voices {
    live: Vec<(Cue, f32, f32)>,
}

impl Voices {
    pub fn load(&self, clock: f32) -> f32 {
        self.live.iter().map(|(_, at, v)| v * (1.0 - (clock - at) / VOICE_SECS).clamp(0.0, 1.0)).sum()
    }

    pub fn admit(&mut self, cue: Cue, volume: f32, clock: f32) -> Option<f32> {
        self.live.retain(|(_, at, _)| clock - at < VOICE_SECS);
        if self.live.iter().any(|(c, at, _)| *c == cue && clock - at < cue.gap()) {
            return None;
        }
        let given = volume.min(MIX_BUDGET - self.load(clock));
        if given < volume * MIN_SHARE {
            return None;
        }
        self.live.push((cue, clock, given));
        Some(given)
    }
}

#[derive(Resource, Default)]
pub(super) struct MusicState {
    pub(super) playing: Option<Track>,
    pub(super) candidate: Option<Track>,
    pub(super) settle: f32,
    pub(super) poll: f32,
    pub(super) tracks: HashMap<Track, Handle<AudioSource>>,
}

#[derive(Resource, Default)]
pub(super) struct AudioWatch {
    pub(super) items: u64,
    pub(super) gear: usize,
    pub(super) primed: bool,
    pub(super) walk_frame: usize,
    pub(super) run_frame: usize,
    pub(super) last_event: Option<u64>,
    pub(super) cries: HashMap<u64, Cry>,
    pub(super) level: u32,
    pub(super) gold: Option<u64>,
    pub(super) inv_quiet: f32,
    pub(super) expect: HashMap<&'static str, VecDeque<Cue>>,
    pub(super) objects: Vec<(u64, Cue, f32)>,
    pub(super) felled: Option<HashSet<u64>>,
    pub(super) chop_recent: f32,
    pub(super) world_poll: f32,
    pub(super) surface: Option<Surface>,
    pub(super) surface_poll: f32,
    pub(super) attack: Option<AttackAnim>,
    pub(super) attack_time: f32,
    pub(super) pose: Option<AttackAnim>,
    pub(super) bosses: Option<HashSet<u64>>,
    pub(super) hud_poll: f32,
    pub(super) invite: Option<String>,
    pub(super) exhausted: bool,
}

pub(super) struct Noise(pub(super) u32);

impl Default for Noise {
    fn default() -> Self {
        Noise(0x2545_F491)
    }
}

impl Noise {
    pub(super) fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    pub(super) fn pick(&mut self, n: usize, avoid: Option<usize>) -> usize {
        if n <= 1 {
            return 0;
        }
        let i = (((self.next() + 1.0) * 0.5 * n as f32) as usize).min(n - 1);
        match avoid {
            Some(a) if a == i => (i + 1) % n,
            _ => i,
        }
    }

    pub(super) fn roll(&mut self, chance: f32) -> bool {
        chance >= 1.0 || (self.next() + 1.0) * 0.5 <= chance
    }
}

pub fn linear_to_db(volume: f32) -> Decibels {
    if volume <= 0.001 {
        Decibels::SILENCE
    } else {
        Decibels(20.0 * volume.log10())
    }
}

pub fn pitch_variation(roll: f32, spread: f32) -> f64 {
    1.0 + (roll.clamp(-1.0, 1.0) * spread) as f64
}

pub fn is_footfall(frame: usize, frames: usize) -> bool {
    frame == 1 || frame == 1 + frames / 2
}

pub fn anim_started(prev: Option<AttackAnim>, prev_time: f32, next: Option<AttackAnim>, next_time: f32) -> Option<AttackAnim> {
    let a = next?;
    (prev != Some(a) || next_time < prev_time).then_some(a)
}

pub(super) fn silence_sfx(settings: Res<crate::settings::Settings>, channel: Res<AudioChannel<SfxChannel>>) {
    if settings.is_changed() && settings.effects_gain() <= 0.0 {
        channel.stop();
    }
}

pub(super) fn load_sounds(mut sfx: ResMut<Sfx>, assets: Res<AssetServer>) {
    for cue in ALL_CUES {
        let handles = cue.paths().into_iter().map(|p| assets.load(p)).collect();
        sfx.cues.insert(*cue, handles);
    }
}

impl Sfx {
    pub(super) fn play(&mut self, channel: &AudioChannel<SfxChannel>, cue: Cue, volume: f32) {
        self.play_at(channel, cue, volume, 1.0);
    }

    pub(super) fn play_at(&mut self, channel: &AudioChannel<SfxChannel>, cue: Cue, volume: f32, rate: f32) {
        if cue.is_swing() {
            if self.clock - self.last_swing < SWING_GAP_SECS {
                return;
            }
            self.last_swing = self.clock;
        }
        let gain = crate::settings::live().effects_gain();
        if volume * gain <= 0.001 {
            return;
        }
        let Some(volume) = self.mix.admit(cue, volume, self.clock).map(|v| v * gain) else { return };
        let Some(variants) = self.cues.get(&cue) else { return };
        let i = self.rng.pick(variants.len(), self.last.get(&cue).copied());
        let Some(h) = variants.get(i).cloned() else { return };
        self.last.insert(cue, i);
        channel
            .play(h)
            .with_volume(linear_to_db(volume))
            .with_playback_rate(pitch_variation(self.rng.next(), cue.spread()) * rate as f64);
    }

    pub(super) fn shoot(&mut self, channel: &AudioChannel<SfxChannel>, shot: Shot) {
        if shot.delay > 0.0 {
            self.scheduled.push(shot);
        } else {
            self.play(channel, shot.cue, shot.volume);
        }
    }
}
