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

    pub fn volume(self, gain: f32) -> Decibels {
        if gain <= 0.001 {
            return Decibels::SILENCE;
        }
        Decibels(linear_to_db(MUSIC_VOLUME * gain).0 + self.gain_db())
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
    settings: Res<crate::settings::Settings>,
    assets: Res<AssetServer>,
    music: Res<AudioChannel<MusicChannel>>,
    mut state: ResMut<MusicState>,
) {
    if settings.is_changed() {
        if let Some(track) = state.playing {
            music.set_volume(track.volume(settings.music_gain())).linear_fade_in(Duration::from_millis(120));
        }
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
    music.play(handle).looped().with_volume(wanted.volume(settings.music_gain())).linear_fade_in(fade);
    state.playing = Some(wanted);
}
