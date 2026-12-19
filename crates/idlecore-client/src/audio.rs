use std::collections::HashMap;
use std::sync::Arc;

use bevy::audio::{AudioSource, PlaybackSettings, Volume};
use bevy::prelude::*;

use crate::inventory::Inventory;
use crate::skins::PlayerSkins;

pub const RATE: u32 = 22_050;

pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sfx>()
            .init_resource::<AudioWatch>()
            .add_systems(Startup, build_sounds)
            .add_systems(Update, (play_game_sfx, toggle_music));
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Cue {
    Swing,
    Hit,
    Hurt,
    Pickup,
    Craft,
}

#[derive(Resource, Default)]
pub struct Sfx {
    cues: HashMap<Cue, Handle<AudioSource>>,
    music: Option<Handle<AudioSource>>,
}

#[derive(Resource, Default)]
struct AudioWatch {
    attacking: bool,
    hurt: f32,
    hitstop: f32,
    items: u64,
    gear: usize,
    primed: bool,
    muted: bool,
}

#[derive(Component)]
struct Music;

pub fn wav_bytes(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes());
    }
    out
}

struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

fn render(secs: f32, mut f: impl FnMut(f32, f32) -> f32) -> Vec<f32> {
    let n = (secs * RATE as f32) as usize;
    (0..n).map(|i| f(i as f32 / RATE as f32, i as f32 / n as f32)).collect()
}

fn tone(t: f32, hz: f32) -> f32 {
    (t * hz * std::f32::consts::TAU).sin()
}

pub fn synth(cue: Cue) -> Vec<f32> {
    let mut noise = Noise(0x9E37_79B9 ^ cue as u32);
    match cue {
        Cue::Swing => {
            let mut lp = 0.0;
            render(0.16, |_, k| {
                lp += (noise.next() - lp) * (0.08 + 0.3 * k);
                lp * (1.0 - k).powi(2) * 1.6
            })
        }
        Cue::Hit => render(0.12, |t, k| {
            let body = tone(t, 140.0 - 70.0 * k) * 0.8;
            (body + noise.next() * 0.35 * (1.0 - k)) * (1.0 - k).powi(3)
        }),
        Cue::Hurt => render(0.25, |t, k| {
            let s = tone(t, 220.0 - 110.0 * k);
            (s.signum() * 0.25 + s * 0.35) * (1.0 - k).powi(2)
        }),
        Cue::Pickup => render(0.14, |t, k| {
            let hz = if k < 0.45 { 880.0 } else { 1320.0 };
            tone(t, hz) * 0.4 * (1.0 - k)
        }),
        Cue::Craft => render(0.42, |t, k| {
            let hz = [523.25, 659.25, 783.99][((k * 3.0) as usize).min(2)];
            let local = (k * 3.0).fract();
            tone(t, hz) * 0.35 * (1.0 - local * 0.7) * (1.0 - k * 0.4)
        }),
    }
}

pub fn synth_music() -> Vec<f32> {
    const BPM: f32 = 84.0;
    const SCALE: [f32; 5] = [220.0, 261.63, 293.66, 329.63, 392.0];
    const MELODY: [usize; 16] = [0, 2, 4, 2, 3, 1, 2, 0, 4, 3, 2, 4, 1, 2, 3, 0];
    const BASS: [f32; 4] = [110.0, 87.31, 98.0, 82.41];
    let beat = 60.0 / BPM;
    let secs = beat * MELODY.len() as f32 * 2.0;
    render(secs, |t, _| {
        let step = (t / beat) as usize;
        let within = (t / beat).fract();
        let note = SCALE[MELODY[step % MELODY.len()]] * if step >= MELODY.len() { 2.0 } else { 1.0 };
        let pluck = tone(t, note) * (-within * 4.0).exp() * 0.16;
        let bar = (step / 4) % BASS.len();
        let bass = tone(t, BASS[bar]) * 0.10 * (0.6 + 0.4 * (1.0 - (t / (beat * 4.0)).fract()));
        let pad = (tone(t, BASS[bar] * 2.0) + tone(t, BASS[bar] * 3.0) * 0.5) * 0.025;
        pluck + bass + pad
    })
}

fn source(samples: &[f32]) -> AudioSource {
    AudioSource { bytes: Arc::from(wav_bytes(samples)) }
}

fn build_sounds(mut sfx: ResMut<Sfx>, mut sources: ResMut<Assets<AudioSource>>, mut commands: Commands) {
    for cue in [Cue::Swing, Cue::Hit, Cue::Hurt, Cue::Pickup, Cue::Craft] {
        sfx.cues.insert(cue, sources.add(source(&synth(cue))));
    }
    let music = sources.add(source(&synth_music()));
    sfx.music = Some(music.clone());
    commands.spawn((
        Name::new("music"),
        Music,
        AudioPlayer::new(music),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.35)),
    ));
}

fn play(commands: &mut Commands, sfx: &Sfx, cue: Cue, volume: f32) {
    if let Some(h) = sfx.cues.get(&cue) {
        commands.spawn((AudioPlayer::new(h.clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume))));
    }
}

fn play_game_sfx(
    mut commands: Commands,
    sfx: Res<Sfx>,
    mut watch: ResMut<AudioWatch>,
    skins: Res<PlayerSkins>,
    fx: Res<crate::net::td::TdFx>,
    inv: Res<Inventory>,
) {
    let items: u64 = inv.counts.values().sum();
    let gear = inv.gear.len();
    let attacking = skins.attack.is_some();
    if watch.primed && !watch.muted {
        if attacking && !watch.attacking {
            play(&mut commands, &sfx, Cue::Swing, 0.5);
        }
        if fx.hurt_flash > watch.hurt + 0.1 {
            play(&mut commands, &sfx, Cue::Hurt, 0.6);
        } else if fx.hitstop_left > watch.hitstop + 0.01 {
            play(&mut commands, &sfx, Cue::Hit, 0.7);
        }
        if gear > watch.gear {
            play(&mut commands, &sfx, Cue::Craft, 0.55);
        } else if items > watch.items {
            play(&mut commands, &sfx, Cue::Pickup, 0.45);
        }
    }
    watch.primed = watch.primed || items > 0 || gear > 0;
    watch.attacking = attacking;
    watch.hurt = fx.hurt_flash;
    watch.hitstop = fx.hitstop_left;
    watch.items = items;
    watch.gear = gear;
}

fn toggle_music(
    keys: Res<ButtonInput<KeyCode>>,
    mut watch: ResMut<AudioWatch>,
    mut sinks: Query<&mut AudioSink, With<Music>>,
) {
    if !keys.just_pressed(KeyCode::KeyO) {
        return;
    }
    watch.muted = !watch.muted;
    for mut sink in &mut sinks {
        if watch.muted {
            sink.mute();
        } else {
            sink.unmute();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_matches_payload() {
        let bytes = wav_bytes(&[0.0, 0.5, -0.5, 1.0]);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        assert_eq!(u32::from_le_bytes(bytes[40..44].try_into().unwrap()), 8);
        assert_eq!(bytes.len(), 44 + 8);
    }

    #[test]
    fn every_cue_is_short_audible_and_bounded() {
        for cue in [Cue::Swing, Cue::Hit, Cue::Hurt, Cue::Pickup, Cue::Craft] {
            let s = synth(cue);
            assert!(!s.is_empty() && s.len() < RATE as usize);
            let peak = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(peak > 0.05 && peak <= 1.2, "{cue:?} peak {peak}");
        }
    }

    #[test]
    fn music_loops_cleanly_and_stays_quiet() {
        let m = synth_music();
        assert!(m.len() > RATE as usize * 10);
        assert!(m.iter().all(|v| v.abs() < 0.6));
    }
}
