use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::RwLock;

use bevy::prelude::*;

mod farewell;
mod jobs;
mod keys;
mod menu;
mod store;

pub use keys::{from_name as key_named, HintText, KeyHint};
pub use keys::PhysicalKeys;
pub use farewell::Farewell;
pub use menu::{MenuRoot, SettingsMenu};

pub const VOLUME_MAX: u8 = 10;
pub const SCALES: [u16; 5] = [80, 90, 100, 110, 125];
const ROOMY: Vec2 = Vec2::new(1024.0, 576.0);
const SOFTEN: f32 = 0.45;
const CALM_SHARE: f32 = 0.3;

#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub music: u8,
    pub effects: u8,
    pub mute: bool,
    pub scale: usize,
    pub shake: bool,
    pub calm_fx: bool,
    pub meters: bool,
    pub soft_dark: bool,
    pub hold_attack: bool,
    pub keys: keys::KeyMap,
}

impl Settings {
    pub const DEFAULT: Settings = Settings {
        music: VOLUME_MAX,
        effects: VOLUME_MAX,
        mute: false,
        scale: 2,
        shake: true,
        calm_fx: false,
        meters: true,
        soft_dark: false,
        hold_attack: false,
        keys: keys::KeyMap::DEFAULT,
    };

    fn gain(&self, level: u8) -> f32 {
        if self.mute { 0.0 } else { f32::from(level) / f32::from(VOLUME_MAX) }
    }

    pub fn music_gain(&self) -> f32 {
        self.gain(self.music)
    }

    pub fn effects_gain(&self) -> f32 {
        self.gain(self.effects)
    }
}

static LIVE: RwLock<Settings> = RwLock::new(Settings::DEFAULT);
static UI_SCALE: AtomicU32 = AtomicU32::new(0x3F80_0000);

pub fn live() -> Settings {
    LIVE.read().map(|s| *s).unwrap_or(Settings::DEFAULT)
}

pub fn hint(text: &str) -> String {
    crate::pad::hint(text).or_else(|| crate::touch::hint(text)).unwrap_or_else(|| live().keys.hint(text))
}

pub fn ui_scale() -> f32 {
    f32::from_bits(UI_SCALE.load(Ordering::Relaxed))
}

pub fn soften(ambient: [f32; 3], on: bool) -> [f32; 3] {
    if on { ambient.map(|c| c + (1.0 - c).max(0.0) * SOFTEN) } else { ambient }
}

pub fn thin(n: u32, calm: bool, roll: impl FnOnce() -> f32) -> u32 {
    if !calm || n == 0 {
        return n;
    }
    let kept = n as f32 * CALM_SHARE;
    kept as u32 + u32::from(roll() < kept.fract())
}

pub fn fitted_scale(step: usize, window: Vec2) -> f32 {
    let fit = (window / ROOMY).min_element();
    (f32::from(SCALES[step.min(SCALES.len() - 1)]) / 100.0).min(fit.max(1.0))
}

#[derive(SystemSet, Clone, Debug, Hash, PartialEq, Eq)]
pub struct KeysReady;

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        let saved = store::load().map_or(Settings::DEFAULT, |t| store::decode(&t));
        if let Ok(mut l) = LIVE.write() {
            *l = saved;
        }
        app.insert_resource(saved)
            .init_resource::<keys::PhysicalKeys>()
            .add_systems(PreUpdate, publish.before(keys::read_physical))
            .add_systems(
                PreUpdate,
                (keys::read_physical, menu::menu_keys, translate_keys).chain().in_set(KeysReady).after(bevy::input::InputSystems).after(crate::pad::PadSet),
            )
            .add_systems(Update, (keys::refresh_hints, apply_scale, show_meters));
        menu::register(app);
    }
}

fn publish(settings: Res<Settings>, mut saved: Local<Option<String>>) {
    if !settings.is_changed() {
        return;
    }
    if let Ok(mut l) = LIVE.write() {
        *l = *settings;
    }
    let text = store::encode(&settings);
    if saved.as_ref().is_some_and(|s| *s != text) {
        store::save(&text);
    }
    *saved = Some(text);
}

fn translate_keys(
    real: Res<keys::PhysicalKeys>,
    settings: Res<Settings>,
    net: Res<crate::net::plugin::Net>,
    name_edit: Option<Res<crate::social::TextEntry>>,
    (pad, touch): (Res<crate::pad::Pad>, Res<crate::touch::TouchControls>),
    mut menu: ResMut<SettingsMenu>,
    mut flow: Local<keys::KeyFlow>,
    mut out: ResMut<ButtonInput<KeyCode>>,
) {
    let typing = net.address.is_none() || name_edit.is_some_and(|e| e.editing());
    let blocked = menu.bypass_change_detection().take_swallow() || typing;
    let extra = pad.keys.union(&touch.keys).copied().collect();
    flow.step(&real.0, &settings.keys, &extra, blocked, &mut out);
}

fn apply_scale(settings: Res<Settings>, windows: Query<&Window>, mut scale: ResMut<UiScale>) {
    let Ok(w) = windows.single() else { return };
    let size = Vec2::new(w.width(), w.height());
    let want = if crate::touch::is_touch_device() { crate::touch::mobile_scale(size) * (f32::from(SCALES[settings.scale.min(SCALES.len() - 1)]) / 100.0).clamp(0.8, 1.1) } else { fitted_scale(settings.scale, size) };
    if scale.0 != want {
        scale.0 = want;
        UI_SCALE.store(want.to_bits(), Ordering::Relaxed);
    }
}

#[allow(clippy::type_complexity)]
fn show_meters(
    settings: Res<Settings>,
    texts: Query<&ChildOf, Or<(With<crate::fps_counter::FpsText>, With<crate::ping::PingText>)>>,
    mut nodes: Query<&mut Node>,
) {
    let want = if settings.meters { Display::Flex } else { Display::None };
    for parent in &texts {
        if let Ok(mut n) = nodes.get_mut(parent.parent()) {
            if n.display != want {
                n.display = want;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mute_wins_over_both_volumes() {
        let s = Settings { music: 5, effects: 10, ..Settings::DEFAULT };
        assert_eq!((s.music_gain(), s.effects_gain()), (0.5, 1.0));
        let m = Settings { mute: true, ..s };
        assert_eq!((m.music_gain(), m.effects_gain()), (0.0, 0.0));
    }

    #[test]
    fn soft_dark_lifts_night_and_leaves_day_alone() {
        let night = [0.2, 0.25, 0.4];
        assert_eq!(soften(night, false), night);
        let up = soften(night, true);
        assert!(up.iter().zip(night).all(|(a, b)| *a > b && *a < 1.0));
        assert_eq!(soften([1.0; 3], true), [1.0; 3]);
        assert_eq!(soften([1.1, 1.0, 1.0], true)[0], 1.1);
    }

    #[test]
    fn calm_effects_keep_a_share_and_never_add() {
        assert_eq!(thin(10, false, || 0.0), 10);
        assert_eq!(thin(10, true, || 0.99), 3);
        assert_eq!(thin(1, true, || 0.1), 1);
        assert_eq!(thin(1, true, || 0.9), 0);
        assert_eq!(thin(0, true, || 0.0), 0);
    }

    #[test]
    fn every_scale_step_holds_at_720p_and_big_ones_shrink_on_small_screens() {
        for (i, s) in SCALES.iter().enumerate() {
            assert_eq!(fitted_scale(i, Vec2::new(1280.0, 720.0)), f32::from(*s) / 100.0);
        }
        assert_eq!(fitted_scale(4, Vec2::new(800.0, 400.0)), 1.0);
        assert_eq!(fitted_scale(0, Vec2::new(800.0, 400.0)), 0.8);
        assert_eq!(SCALES[Settings::DEFAULT.scale], 100);
    }
}
