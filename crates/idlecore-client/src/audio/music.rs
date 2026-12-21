use super::*;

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

pub(super) fn zone_music(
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

pub(super) fn toggle_music(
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
