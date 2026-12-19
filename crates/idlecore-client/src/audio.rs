use std::collections::HashMap;
use std::time::Duration;

use bevy::prelude::*;
use bevy_kira_audio::prelude::{AudioApp, AudioChannel, AudioControl, AudioPlugin, AudioSource, Decibels};
use idlecore_core::earth::Biome;

use crate::inventory::Inventory;
use crate::net::gen::player_table::PlayerTableAccess;
use crate::net::plugin::Net;
use crate::skins::PlayerSkins;

pub const MUSIC_VOLUME: f32 = 0.32;
pub const MUSIC_FADE_SECS: f32 = 2.5;
pub const ZONE_SETTLE_SECS: f32 = 4.0;

pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(AudioPlugin)
            .add_audio_channel::<SfxChannel>()
            .add_audio_channel::<MusicChannel>()
            .init_resource::<Sfx>()
            .init_resource::<AudioWatch>()
            .init_resource::<MusicState>()
            .add_systems(Startup, load_sounds)
            .add_systems(Update, (play_game_sfx, play_footsteps, zone_music, toggle_music));
    }
}

#[derive(Resource)]
pub struct SfxChannel;

#[derive(Resource)]
pub struct MusicChannel;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Cue {
    Swing,
    Hit,
    Hurt,
    Pickup,
    Craft,
    Step,
}

pub const ALL_CUES: [Cue; 6] = [Cue::Swing, Cue::Hit, Cue::Hurt, Cue::Pickup, Cue::Craft, Cue::Step];

impl Cue {
    pub fn stem(self) -> &'static str {
        match self {
            Cue::Swing => "swing",
            Cue::Hit => "hit",
            Cue::Hurt => "hurt",
            Cue::Pickup => "pickup",
            Cue::Craft => "craft",
            Cue::Step => "step",
        }
    }

    pub fn variants(self) -> usize {
        match self {
            Cue::Step => 5,
            _ => 3,
        }
    }

    pub fn paths(self) -> Vec<String> {
        (1..=self.variants()).map(|i| format!("audio/sfx/{}_{i}.wav", self.stem())).collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Track {
    Campos,
    Floresta,
    Neve,
    Ermos,
}

impl Track {
    pub fn path(self) -> &'static str {
        match self {
            Track::Campos => "audio/music/campos.ogg",
            Track::Floresta => "audio/music/floresta.ogg",
            Track::Neve => "audio/music/neve.ogg",
            Track::Ermos => "audio/music/ermos.ogg",
        }
    }

    pub fn gain_db(self) -> f32 {
        match self {
            Track::Campos => 0.0,
            Track::Floresta => -8.5,
            Track::Neve => 8.0,
            Track::Ermos => 1.5,
        }
    }

    pub fn for_biome(biome: Option<Biome>) -> Track {
        match biome {
            Some(Biome::Forest | Biome::Rainforest) => Track::Floresta,
            Some(Biome::Taiga | Biome::Tundra | Biome::PolarIce | Biome::Mountain) => Track::Neve,
            Some(Biome::Desert | Biome::City) => Track::Ermos,
            _ => Track::Campos,
        }
    }
}

#[derive(Resource, Default)]
pub struct Sfx {
    cues: HashMap<Cue, Vec<Handle<AudioSource>>>,
    last: HashMap<Cue, usize>,
}

#[derive(Resource, Default)]
struct MusicState {
    playing: Option<Track>,
    candidate: Option<Track>,
    settle: f32,
    poll: f32,
    tracks: HashMap<Track, Handle<AudioSource>>,
}

#[derive(Resource)]
struct AudioWatch {
    attacking: bool,
    hurt: f32,
    hitstop: f32,
    items: u64,
    gear: usize,
    primed: bool,
    muted: bool,
    walk_frame: usize,
    run_frame: usize,
    rng: Noise,
}

impl Default for AudioWatch {
    fn default() -> Self {
        Self {
            attacking: false,
            hurt: 0.0,
            hitstop: 0.0,
            items: 0,
            gear: 0,
            primed: false,
            muted: false,
            walk_frame: 0,
            run_frame: 0,
            rng: Noise(0x2545_F491),
        }
    }
}

struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn pick(&mut self, n: usize, avoid: Option<usize>) -> usize {
        if n <= 1 {
            return 0;
        }
        let i = (((self.next() + 1.0) * 0.5 * n as f32) as usize).min(n - 1);
        match avoid {
            Some(a) if a == i => (i + 1) % n,
            _ => i,
        }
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

fn load_sounds(mut sfx: ResMut<Sfx>, assets: Res<AssetServer>) {
    for cue in ALL_CUES {
        let handles = cue.paths().into_iter().map(|p| assets.load(p)).collect();
        sfx.cues.insert(cue, handles);
    }
}

fn play(channel: &AudioChannel<SfxChannel>, sfx: &mut Sfx, rng: &mut Noise, cue: Cue, volume: f32) {
    let Some(variants) = sfx.cues.get(&cue) else { return };
    let i = rng.pick(variants.len(), sfx.last.get(&cue).copied());
    let Some(h) = variants.get(i).cloned() else { return };
    sfx.last.insert(cue, i);
    let spread = if cue == Cue::Step { 0.1 } else { 0.06 };
    channel
        .play(h)
        .with_volume(linear_to_db(volume))
        .with_playback_rate(pitch_variation(rng.next(), spread));
}

fn play_game_sfx(
    channel: Res<AudioChannel<SfxChannel>>,
    mut sfx: ResMut<Sfx>,
    mut watch: ResMut<AudioWatch>,
    skins: Res<PlayerSkins>,
    fx: Res<crate::net::td::TdFx>,
    inv: Res<Inventory>,
) {
    let items: u64 = inv.counts.values().sum();
    let gear = inv.gear.len();
    let attacking = skins.attack.is_some();
    let w = &mut *watch;
    let rng = &mut w.rng;
    if w.primed {
        if attacking && !w.attacking {
            play(&channel, &mut sfx, rng, Cue::Swing, 0.55);
        }
        if fx.hurt_flash > w.hurt + 0.1 {
            play(&channel, &mut sfx, rng, Cue::Hurt, 0.7);
        } else if fx.hitstop_left > w.hitstop + 0.01 {
            play(&channel, &mut sfx, rng, Cue::Hit, 0.75);
        }
        if gear > w.gear {
            play(&channel, &mut sfx, rng, Cue::Craft, 0.6);
        } else if items > w.items {
            play(&channel, &mut sfx, rng, Cue::Pickup, 0.45);
        }
    }
    w.primed = w.primed || items > 0 || gear > 0;
    w.attacking = attacking;
    w.hurt = fx.hurt_flash;
    w.hitstop = fx.hitstop_left;
    w.items = items;
    w.gear = gear;
}

fn play_footsteps(
    channel: Res<AudioChannel<SfxChannel>>,
    mut sfx: ResMut<Sfx>,
    mut watch: ResMut<AudioWatch>,
    skins: Res<PlayerSkins>,
) {
    let w = &mut *watch;
    let walk = skins.walk_frame;
    let run = skins.run_frame;
    if !skins.mount && skins.attack.is_none() {
        if walk != w.walk_frame && is_footfall(walk, crate::skins::WALK_FRAMES) {
            play(&channel, &mut sfx, &mut w.rng, Cue::Step, 0.09);
        }
        if run != w.run_frame && is_footfall(run, crate::skins::RUN_FRAMES) {
            play(&channel, &mut sfx, &mut w.rng, Cue::Step, 0.13);
        }
    }
    w.walk_frame = walk;
    w.run_frame = run;
}

fn current_biome(net: &Net) -> Option<Option<Biome>> {
    let guard = net.conn.lock().ok()?;
    let (conn, addr) = (guard.as_ref()?, net.address.as_ref()?);
    let me = conn.db.player().address().find(addr)?;
    Some(idlecore_core::earth::biome_at_tile(me.hex_q, me.hex_r))
}

fn zone_music(
    time: Res<Time>,
    net: Res<Net>,
    watch: Res<AudioWatch>,
    assets: Res<AssetServer>,
    music: Res<AudioChannel<MusicChannel>>,
    mut state: ResMut<MusicState>,
) {
    if watch.muted {
        return;
    }
    let dt = time.delta_secs();
    state.poll -= dt;
    if state.poll <= 0.0 {
        state.poll = 1.0;
        let wanted = match current_biome(&net) {
            Some(b) => Some(Track::for_biome(b)),
            None if state.playing.is_none() => Some(Track::Campos),
            None => None,
        };
        if wanted.is_some() && wanted != state.candidate {
            state.candidate = wanted;
            state.settle = 0.0;
        }
    }
    if state.candidate != state.playing {
        state.settle += dt;
    }
    let Some(wanted) = state.candidate else { return };
    let first = state.playing.is_none();
    if state.playing == Some(wanted) || (!first && state.settle < ZONE_SETTLE_SECS) {
        return;
    }
    let fade = Duration::from_secs_f32(MUSIC_FADE_SECS);
    if !first {
        music.stop().linear_fade_out(fade);
    }
    let handle = state.tracks.entry(wanted).or_insert_with(|| assets.load(wanted.path())).clone();
    let volume = Decibels(linear_to_db(MUSIC_VOLUME).0 + wanted.gain_db());
    music.play(handle).looped().with_volume(volume).linear_fade_in(fade);
    state.playing = Some(wanted);
}

fn toggle_music(
    keys: Res<ButtonInput<KeyCode>>,
    mut watch: ResMut<AudioWatch>,
    mut state: ResMut<MusicState>,
    music: Res<AudioChannel<MusicChannel>>,
) {
    if !keys.just_pressed(KeyCode::KeyO) {
        return;
    }
    watch.muted = !watch.muted;
    if watch.muted {
        music.stop().linear_fade_out(Duration::from_millis(400));
        state.playing = None;
        state.candidate = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cue_variant_file_exists() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        for cue in ALL_CUES {
            for p in cue.paths() {
                assert!(root.join(&p).exists(), "missing {p}");
            }
        }
        for t in [Track::Campos, Track::Floresta, Track::Neve, Track::Ermos] {
            assert!(root.join(t.path()).exists(), "missing {}", t.path());
        }
    }

    #[test]
    fn biomes_map_to_fitting_tracks() {
        assert_eq!(Track::for_biome(Some(Biome::Forest)), Track::Floresta);
        assert_eq!(Track::for_biome(Some(Biome::PolarIce)), Track::Neve);
        assert_eq!(Track::for_biome(Some(Biome::Desert)), Track::Ermos);
        assert_eq!(Track::for_biome(Some(Biome::Grass)), Track::Campos);
        assert_eq!(Track::for_biome(None), Track::Campos);
    }

    #[test]
    fn variant_picker_never_repeats_last() {
        let mut rng = Noise(7);
        let mut last = None;
        for _ in 0..200 {
            let i = rng.pick(3, last);
            assert!(i < 3);
            assert_ne!(Some(i), last);
            last = Some(i);
        }
        assert_eq!(rng.pick(1, Some(0)), 0);
    }

    #[test]
    fn footfalls_land_twice_per_cycle() {
        let walk: Vec<_> = (0..6).filter(|f| is_footfall(*f, 6)).collect();
        let run: Vec<_> = (0..8).filter(|f| is_footfall(*f, 8)).collect();
        assert_eq!(walk, vec![1, 4]);
        assert_eq!(run, vec![1, 5]);
    }

    #[test]
    fn volume_and_pitch_mapping() {
        assert_eq!(linear_to_db(1.0), Decibels(0.0));
        assert!((linear_to_db(0.5).0 + 6.02).abs() < 0.05);
        assert_eq!(linear_to_db(0.0), Decibels::SILENCE);
        assert!(pitch_variation(-5.0, 0.06) > 0.939 && pitch_variation(5.0, 0.06) < 1.061);
    }
}
