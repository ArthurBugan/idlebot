use std::collections::HashSet;

use bevy::input::keyboard::{KeyboardFocusLost, KeyboardInput};
use bevy::input::ButtonState;
use bevy::prelude::*;

pub struct ActionDef {
    pub id: &'static str,
    pub key: KeyCode,
    pub label: &'static str,
    pub group: &'static str,
}

const fn act(id: &'static str, key: KeyCode, label: &'static str, group: &'static str) -> ActionDef {
    ActionDef { id, key, label, group }
}

const MOVE: &str = "Movimento";
const FIGHT: &str = "Combate e ação";
const PANELS: &str = "Janelas";
const BAR: &str = "Barra rápida";
const REST: &str = "Outros";

pub const OPTIONS_KEY: KeyCode = KeyCode::KeyO;

pub const ACTIONS: &[ActionDef] = &[
    act("up", KeyCode::KeyW, "Andar para cima", MOVE),
    act("down", KeyCode::KeyS, "Andar para baixo", MOVE),
    act("left", KeyCode::KeyA, "Andar para a esquerda", MOVE),
    act("right", KeyCode::KeyD, "Andar para a direita", MOVE),
    act("run", KeyCode::ShiftLeft, "Correr", MOVE),
    act("dodge", KeyCode::Space, "Esquivar", MOVE),
    act("interact", KeyCode::KeyT, "Interagir", FIGHT),
    act("attack", KeyCode::KeyF, "Atacar", FIGHT),
    act("skill_q", KeyCode::KeyQ, "Habilidade 1 / aba anterior ao construir", FIGHT),
    act("skill_e", KeyCode::KeyE, "Habilidade 2 / próxima aba ao construir", FIGHT),
    act("skill_r", KeyCode::KeyR, "Habilidade especial", FIGHT),
    act("weapon_cycle", KeyCode::KeyC, "Trocar de arma", FIGHT),
    act("inventory", KeyCode::Tab, "Mochila", PANELS),
    act("recipes", KeyCode::KeyG, "Receitas", PANELS),
    act("build", KeyCode::KeyB, "Construir", PANELS),
    act("market", KeyCode::KeyK, "Mercado", PANELS),
    act("professions", KeyCode::KeyJ, "Ofícios", PANELS),
    act("skills", KeyCode::KeyH, "Habilidades", PANELS),
    act("map", KeyCode::KeyM, "Mapa", PANELS),
    act("journal", KeyCode::KeyN, "Diário de missões", PANELS),
    act("collection", KeyCode::KeyL, "Coleção", PANELS),
    act("stars", KeyCode::KeyU, "Talentos e constelação", PANELS),
    act("world", KeyCode::KeyX, "Mundo: corrupção, profundezas e vila", PANELS),
    act("social", KeyCode::KeyV, "Amigos", PANELS),
    act("options", OPTIONS_KEY, "Opções", PANELS),
    act("bar_1", KeyCode::Digit1, "Espaço 1", BAR),
    act("bar_2", KeyCode::Digit2, "Espaço 2", BAR),
    act("bar_3", KeyCode::Digit3, "Espaço 3", BAR),
    act("bar_4", KeyCode::Digit4, "Espaço 4", BAR),
    act("bar_5", KeyCode::Digit5, "Espaço 5", BAR),
    act("bar_6", KeyCode::Digit6, "Espaço 6", BAR),
    act("bar_7", KeyCode::Digit7, "Espaço 7", BAR),
    act("bar_8", KeyCode::Digit8, "Espaço 8", BAR),
    act("bar_9", KeyCode::Digit9, "Espaço 9", BAR),
    act("chat", KeyCode::Enter, "Conversar", REST),
    act("party_invite", KeyCode::KeyP, "Convidar · com Shift, sair", REST),
    act("party_accept", KeyCode::KeyY, "Aceitar · com Shift, recusar", REST),
    act("zoom_in", KeyCode::Equal, "Aproximar", REST),
    act("zoom_out", KeyCode::Minus, "Afastar", REST),
    act("look_prev", KeyCode::BracketLeft, "Aparência anterior", REST),
    act("look_next", KeyCode::BracketRight, "Próxima aparência", REST),
    act("debug", KeyCode::KeyZ, "Painel técnico", REST),
];

pub const COUNT: usize = ACTIONS.len();

const DEFAULT_BOUND: [KeyCode; COUNT] = {
    let mut out = [KeyCode::Escape; COUNT];
    let mut i = 0;
    while i < COUNT {
        out[i] = ACTIONS[i].key;
        i += 1;
    }
    out
};

const KEYS: &[(KeyCode, &str, &str)] = &[
    (KeyCode::KeyA, "KeyA", "A"),
    (KeyCode::KeyB, "KeyB", "B"),
    (KeyCode::KeyC, "KeyC", "C"),
    (KeyCode::KeyD, "KeyD", "D"),
    (KeyCode::KeyE, "KeyE", "E"),
    (KeyCode::KeyF, "KeyF", "F"),
    (KeyCode::KeyG, "KeyG", "G"),
    (KeyCode::KeyH, "KeyH", "H"),
    (KeyCode::KeyI, "KeyI", "I"),
    (KeyCode::KeyJ, "KeyJ", "J"),
    (KeyCode::KeyK, "KeyK", "K"),
    (KeyCode::KeyL, "KeyL", "L"),
    (KeyCode::KeyM, "KeyM", "M"),
    (KeyCode::KeyN, "KeyN", "N"),
    (KeyCode::KeyO, "KeyO", "O"),
    (KeyCode::KeyP, "KeyP", "P"),
    (KeyCode::KeyQ, "KeyQ", "Q"),
    (KeyCode::KeyR, "KeyR", "R"),
    (KeyCode::KeyS, "KeyS", "S"),
    (KeyCode::KeyT, "KeyT", "T"),
    (KeyCode::KeyU, "KeyU", "U"),
    (KeyCode::KeyV, "KeyV", "V"),
    (KeyCode::KeyW, "KeyW", "W"),
    (KeyCode::KeyX, "KeyX", "X"),
    (KeyCode::KeyY, "KeyY", "Y"),
    (KeyCode::KeyZ, "KeyZ", "Z"),
    (KeyCode::Digit0, "Digit0", "0"),
    (KeyCode::Digit1, "Digit1", "1"),
    (KeyCode::Digit2, "Digit2", "2"),
    (KeyCode::Digit3, "Digit3", "3"),
    (KeyCode::Digit4, "Digit4", "4"),
    (KeyCode::Digit5, "Digit5", "5"),
    (KeyCode::Digit6, "Digit6", "6"),
    (KeyCode::Digit7, "Digit7", "7"),
    (KeyCode::Digit8, "Digit8", "8"),
    (KeyCode::Digit9, "Digit9", "9"),
    (KeyCode::Space, "Space", "Espaço"),
    (KeyCode::Enter, "Enter", "Enter"),
    (KeyCode::Tab, "Tab", "Tab"),
    (KeyCode::ShiftLeft, "ShiftLeft", "Shift"),
    (KeyCode::ShiftRight, "ShiftRight", "Shift dir."),
    (KeyCode::ControlLeft, "ControlLeft", "Ctrl"),
    (KeyCode::ControlRight, "ControlRight", "Ctrl dir."),
    (KeyCode::CapsLock, "CapsLock", "Caps"),
    (KeyCode::Backspace, "Backspace", "Backspace"),
    (KeyCode::Backquote, "Backquote", "`"),
    (KeyCode::Minus, "Minus", "-"),
    (KeyCode::Equal, "Equal", "="),
    (KeyCode::BracketLeft, "BracketLeft", "["),
    (KeyCode::BracketRight, "BracketRight", "]"),
    (KeyCode::Backslash, "Backslash", "\\"),
    (KeyCode::Semicolon, "Semicolon", ";"),
    (KeyCode::Quote, "Quote", "'"),
    (KeyCode::Comma, "Comma", ","),
    (KeyCode::Period, "Period", "."),
    (KeyCode::Slash, "Slash", "/"),
    (KeyCode::IntlBackslash, "IntlBackslash", "Extra 1"),
    (KeyCode::IntlRo, "IntlRo", "Extra 2"),
    (KeyCode::ArrowUp, "ArrowUp", "Seta cima"),
    (KeyCode::ArrowDown, "ArrowDown", "Seta baixo"),
    (KeyCode::ArrowLeft, "ArrowLeft", "Seta esq."),
    (KeyCode::ArrowRight, "ArrowRight", "Seta dir."),
    (KeyCode::Insert, "Insert", "Insert"),
    (KeyCode::Delete, "Delete", "Delete"),
    (KeyCode::Home, "Home", "Home"),
    (KeyCode::End, "End", "End"),
    (KeyCode::PageUp, "PageUp", "Page Up"),
    (KeyCode::PageDown, "PageDown", "Page Down"),
    (KeyCode::Numpad0, "Numpad0", "Num 0"),
    (KeyCode::Numpad1, "Numpad1", "Num 1"),
    (KeyCode::Numpad2, "Numpad2", "Num 2"),
    (KeyCode::Numpad3, "Numpad3", "Num 3"),
    (KeyCode::Numpad4, "Numpad4", "Num 4"),
    (KeyCode::Numpad5, "Numpad5", "Num 5"),
    (KeyCode::Numpad6, "Numpad6", "Num 6"),
    (KeyCode::Numpad7, "Numpad7", "Num 7"),
    (KeyCode::Numpad8, "Numpad8", "Num 8"),
    (KeyCode::Numpad9, "Numpad9", "Num 9"),
    (KeyCode::NumpadAdd, "NumpadAdd", "Num +"),
    (KeyCode::NumpadSubtract, "NumpadSubtract", "Num -"),
    (KeyCode::NumpadMultiply, "NumpadMultiply", "Num *"),
    (KeyCode::NumpadDivide, "NumpadDivide", "Num /"),
    (KeyCode::NumpadDecimal, "NumpadDecimal", "Num ."),
];

pub fn key_id(k: KeyCode) -> Option<&'static str> {
    KEYS.iter().find(|e| e.0 == k).map(|e| e.1)
}

pub fn key_from_id(id: &str) -> Option<KeyCode> {
    KEYS.iter().find(|e| e.1 == id).map(|e| e.0)
}

pub fn key_name(k: KeyCode) -> &'static str {
    match k {
        KeyCode::Escape => "Esc",
        _ => KEYS.iter().find(|e| e.0 == k).map_or("?", |e| e.2),
    }
}

pub fn bindable(k: KeyCode) -> bool {
    let browser_shortcut = cfg!(target_arch = "wasm32") && matches!(k, KeyCode::ControlLeft | KeyCode::ControlRight);
    key_id(k).is_some() && !browser_shortcut
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Reserved,
    Taken(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyMap {
    bound: [KeyCode; COUNT],
}

impl KeyMap {
    pub const DEFAULT: KeyMap = KeyMap { bound: DEFAULT_BOUND };

    pub fn bound(&self, action: usize) -> KeyCode {
        self.bound[action]
    }

    pub fn owner(&self, physical: KeyCode) -> Option<usize> {
        self.bound.iter().position(|k| *k == physical)
    }

    pub fn canonical(&self, physical: KeyCode) -> Option<KeyCode> {
        match self.owner(physical) {
            Some(a) => Some(ACTIONS[a].key),
            None => (!DEFAULT_BOUND.contains(&physical)).then_some(physical),
        }
    }

    pub fn physical(&self, canonical: KeyCode) -> KeyCode {
        if let Some(a) = DEFAULT_BOUND.iter().position(|k| *k == canonical) {
            return self.bound[a];
        }
        if canonical == KeyCode::KeyI && self.owner(KeyCode::KeyI).is_some() {
            return self.physical(KeyCode::Tab);
        }
        canonical
    }

    pub fn assign(&mut self, action: usize, key: KeyCode) -> Result<(), Refusal> {
        if !bindable(key) {
            return Err(Refusal::Reserved);
        }
        match self.owner(key) {
            Some(o) if o != action => Err(Refusal::Taken(o)),
            _ => {
                self.bound[action] = key;
                Ok(())
            }
        }
    }

    pub fn swap(&mut self, action: usize, key: KeyCode) {
        if !bindable(key) {
            return;
        }
        if let Some(o) = self.owner(key) {
            self.bound[o] = self.bound[action];
        }
        self.bound[action] = key;
    }

    pub fn changes(&self) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
        (0..COUNT).filter(|&a| self.bound[a] != DEFAULT_BOUND[a]).filter_map(|a| Some((ACTIONS[a].id, key_id(self.bound[a])?)))
    }

    pub fn from_changes<'a>(changes: impl Iterator<Item = (&'a str, &'a str)>) -> KeyMap {
        let mut chosen: [Option<KeyCode>; COUNT] = [None; COUNT];
        for (id, key) in changes {
            let (Some(a), Some(k)) = (ACTIONS.iter().position(|d| d.id == id), key_from_id(key)) else { continue };
            if !bindable(k) {
                continue;
            }
            if chosen.contains(&Some(k)) {
                return KeyMap::DEFAULT;
            }
            chosen[a] = Some(k);
        }
        let mut map = KeyMap { bound: std::array::from_fn(|a| chosen[a].unwrap_or(DEFAULT_BOUND[a])) };
        for a in 0..COUNT {
            if chosen[a].is_none() && chosen.contains(&Some(DEFAULT_BOUND[a])) {
                if let Some(free) = DEFAULT_BOUND.iter().find(|k| !map.bound.contains(k)) {
                    map.bound[a] = *free;
                }
            }
        }
        map
    }

    pub fn hint(&self, text: &str) -> String {
        if *self == KeyMap::DEFAULT {
            return text.to_string();
        }
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(open) = rest.find('[') {
            let Some(close) = rest[open..].find(']').map(|c| open + c) else { break };
            out.push_str(&rest[..=open]);
            let token = &rest[open + 1..close];
            out.push_str(from_name(token).map_or(token, |k| key_name(self.physical(k))));
            out.push(']');
            rest = &rest[close + 1..];
        }
        out.push_str(rest);
        out
    }
}

pub fn from_name(name: &str) -> Option<KeyCode> {
    KEYS.iter().find(|e| e.2 == name).map(|e| e.0)
}

#[derive(Resource, Default)]
pub struct PhysicalKeys(pub ButtonInput<KeyCode>);

#[derive(Default)]
pub struct KeyFlow {
    sent: HashSet<KeyCode>,
    stale: HashSet<KeyCode>,
    stale_pad: HashSet<KeyCode>,
}

impl KeyFlow {
    pub fn step(&mut self, real: &ButtonInput<KeyCode>, map: &KeyMap, pad: &HashSet<KeyCode>, blocked: bool, out: &mut ButtonInput<KeyCode>) {
        let mut want = HashSet::new();
        let mut struck = Vec::new();
        if blocked {
            self.stale = real.get_pressed().copied().collect();
            self.stale_pad = pad.clone();
        } else {
            self.stale.retain(|k| real.pressed(*k) && !real.just_released(*k));
            want.extend(real.get_pressed().filter(|k| !self.stale.contains(k)).filter_map(|k| map.canonical(*k)));
            self.stale_pad.retain(|k| pad.contains(k));
            want.extend(pad.difference(&self.stale_pad));
            struck.extend(real.get_just_pressed().filter(|k| real.just_released(**k)).filter_map(|k| map.canonical(*k)));
        }
        out.reset_all();
        for k in &self.sent {
            out.press(*k);
        }
        out.clear();
        for k in self.sent.difference(&want) {
            out.release(*k);
        }
        for k in struck {
            out.release(k);
            out.press(k);
            if !want.contains(&k) {
                out.release(k);
            }
        }
        for k in &want {
            out.press(*k);
        }
        self.sent = want;
    }
}

pub fn read_physical(mut real: ResMut<PhysicalKeys>, mut events: MessageReader<KeyboardInput>, mut lost: MessageReader<KeyboardFocusLost>) {
    let keys = &mut real.0;
    keys.clear();
    for e in events.read() {
        match e.state {
            ButtonState::Pressed => keys.press(e.key_code),
            ButtonState::Released => keys.release(e.key_code),
        }
    }
    if lost.read().count() > 0 {
        keys.release_all();
    }
}

#[derive(Component, Clone, Copy)]
pub struct KeyHint(pub Option<KeyCode>);

impl KeyHint {
    pub fn named(name: &str) -> Self {
        KeyHint(from_name(name))
    }
}

fn is_digit(key: KeyCode) -> bool {
    key_name(key).parse::<u8>().is_ok()
}

#[derive(Component, Clone, Copy)]
pub struct HintText(pub &'static str);

#[allow(clippy::type_complexity)]
pub fn refresh_hints(
    settings: Res<super::Settings>,
    pad: Res<crate::pad::Pad>,
    mut badges: Query<(Ref<KeyHint>, &mut Text, &ChildOf), Without<HintText>>,
    mut lines: Query<(Ref<HintText>, &mut Text), Without<KeyHint>>,
    mut plates: Query<&mut Visibility>,
    mut last: Local<Option<crate::pad::Brand>>,
) {
    let brand = pad.active.then_some(pad.brand);
    let all = settings.is_changed() || *last != brand;
    *last = brand;
    for (h, mut t, plate) in &mut badges {
        let Some(k) = h.0.filter(|_| all || h.is_added()) else { continue };
        if crate::touch::is_touch_device() {
            if is_digit(k) {
                t.set_if_neq(Text::default());
            } else if let Ok(mut v) = plates.get_mut(plate.parent()) {
                v.set_if_neq(Visibility::Hidden);
            }
            continue;
        }
        let label = match brand {
            Some(_) if crate::pad::on_chip_only(k) => None,
            Some(b) => Some(crate::pad::badge_label(k).map_or_else(|| key_name(settings.keys.physical(k)).to_string(), |l| crate::pad::fill(l, b))),
            None => Some(key_name(settings.keys.physical(k)).to_string()),
        };
        if let Ok(mut v) = plates.get_mut(plate.parent()) {
            v.set_if_neq(if label.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        }
        if let Some(l) = label {
            t.set_if_neq(Text(l));
        }
    }
    for (h, mut t) in &mut lines {
        if all || h.is_added() {
            t.set_if_neq(Text(crate::pad::hint(h.0).or_else(|| crate::touch::hint(h.0)).unwrap_or_else(|| settings.keys.hint(h.0))));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(id: &str) -> usize {
        ACTIONS.iter().position(|a| a.id == id).unwrap()
    }

    struct Rig {
        real: ButtonInput<KeyCode>,
        flow: KeyFlow,
        map: KeyMap,
        pad: HashSet<KeyCode>,
        out: ButtonInput<KeyCode>,
    }

    impl Rig {
        fn new(map: KeyMap) -> Self {
            Rig { real: ButtonInput::default(), flow: KeyFlow::default(), map, pad: HashSet::new(), out: ButtonInput::default() }
        }

        fn frame(&mut self, down: &[KeyCode], up: &[KeyCode], blocked: bool) {
            self.real.clear();
            down.iter().for_each(|k| self.real.press(*k));
            up.iter().for_each(|k| self.real.release(*k));
            self.flow.step(&self.real, &self.map, &self.pad, blocked, &mut self.out);
        }
    }

    #[test]
    fn controller_keys_join_in_but_never_leak_out_of_a_blocked_screen() {
        let mut r = Rig::new(KeyMap::DEFAULT);
        r.pad = HashSet::from([KeyCode::Escape]);
        r.frame(&[KeyCode::KeyW], &[], false);
        assert!(r.out.just_pressed(KeyCode::Escape) && r.out.pressed(KeyCode::KeyW));
        r.frame(&[], &[], true);
        assert!(!r.out.pressed(KeyCode::Escape));
        r.frame(&[], &[], false);
        assert!(!r.out.pressed(KeyCode::Escape));
        r.pad.clear();
        r.frame(&[], &[], false);
        r.pad.insert(KeyCode::Escape);
        r.frame(&[], &[], false);
        assert!(r.out.just_pressed(KeyCode::Escape));
        r.map.swap(at("interact"), KeyCode::Comma);
        r.pad = HashSet::from([KeyCode::KeyT]);
        r.frame(&[], &[], false);
        assert!(r.out.just_pressed(KeyCode::KeyT));
    }

    #[test]
    fn every_action_and_key_is_listed_once_with_a_name() {
        for (i, a) in ACTIONS.iter().enumerate() {
            assert!(bindable(a.key), "{}", a.id);
            assert_eq!(ACTIONS.iter().filter(|b| b.id == a.id || b.key == a.key).count(), 1, "{}", a.id);
            assert_eq!(KeyMap::DEFAULT.owner(a.key), Some(i));
        }
        for k in KEYS {
            assert_eq!(KEYS.iter().filter(|o| o.0 == k.0 || o.1 == k.1 || o.2 == k.2).count(), 1, "{}", k.1);
        }
    }

    #[test]
    fn defaults_pass_every_key_through() {
        for k in [KeyCode::KeyT, KeyCode::KeyI, KeyCode::ArrowUp, KeyCode::Escape, KeyCode::F9] {
            assert_eq!(KeyMap::DEFAULT.canonical(k), Some(k));
        }
    }

    #[test]
    fn conflicts_and_reserved_keys_are_refused() {
        let mut m = KeyMap::DEFAULT;
        assert_eq!(m.assign(at("interact"), KeyCode::KeyG), Err(Refusal::Taken(at("recipes"))));
        assert_eq!(m.assign(at("interact"), KeyCode::Escape), Err(Refusal::Reserved));
        assert_eq!(m.assign(at("interact"), KeyCode::F9), Err(Refusal::Reserved));
        assert_eq!(m, KeyMap::DEFAULT);
        assert_eq!(m.assign(at("interact"), KeyCode::KeyT), Ok(()));
        assert_eq!(m.assign(at("interact"), KeyCode::Comma), Ok(()));
        assert_eq!(m.canonical(KeyCode::Comma), Some(KeyCode::KeyT));
        assert_eq!(m.canonical(KeyCode::KeyT), None);
        assert_eq!(m.assign(at("attack"), KeyCode::KeyT), Ok(()));
        assert_eq!(m.canonical(KeyCode::KeyT), Some(KeyCode::KeyF));
    }

    #[test]
    fn swapped_keys_trade_places_even_when_both_are_held() {
        let mut m = KeyMap::DEFAULT;
        m.swap(at("skill_q"), KeyCode::KeyE);
        let mut r = Rig::new(m);
        r.frame(&[KeyCode::KeyQ], &[], false);
        assert!(r.out.just_pressed(KeyCode::KeyE) && !r.out.pressed(KeyCode::KeyQ));
        r.frame(&[KeyCode::KeyE], &[], false);
        assert!(r.out.just_pressed(KeyCode::KeyQ) && r.out.pressed(KeyCode::KeyE) && !r.out.just_pressed(KeyCode::KeyE));
        r.frame(&[], &[KeyCode::KeyQ], false);
        assert!(r.out.just_released(KeyCode::KeyE) && r.out.pressed(KeyCode::KeyQ));
    }

    #[test]
    fn a_tap_inside_one_frame_is_not_lost() {
        let mut r = Rig::new(KeyMap::DEFAULT);
        r.frame(&[KeyCode::KeyG], &[KeyCode::KeyG], false);
        assert!(r.out.just_pressed(KeyCode::KeyG) && r.out.just_released(KeyCode::KeyG) && !r.out.pressed(KeyCode::KeyG));
        r.frame(&[], &[], false);
        assert!(!r.out.just_pressed(KeyCode::KeyG) && !r.out.just_released(KeyCode::KeyG));
    }

    #[test]
    fn keys_held_while_blocked_need_a_new_press() {
        let mut r = Rig::new(KeyMap::DEFAULT);
        r.frame(&[KeyCode::KeyW], &[], false);
        r.frame(&[], &[], true);
        assert!(r.out.just_released(KeyCode::KeyW) && !r.out.pressed(KeyCode::KeyW));
        r.map.swap(at("up"), KeyCode::KeyZ);
        r.frame(&[], &[], false);
        assert_eq!(r.out.get_pressed().count(), 0);
        r.frame(&[], &[KeyCode::KeyW], false);
        r.frame(&[KeyCode::KeyW], &[], false);
        assert!(r.out.just_pressed(KeyCode::KeyZ));
        r.frame(&[KeyCode::KeyZ], &[], false);
        assert!(r.out.just_pressed(KeyCode::KeyW));
    }

    #[test]
    fn losing_focus_releases_everything() {
        let mut app = App::new();
        app.add_message::<KeyboardInput>().add_message::<KeyboardFocusLost>().init_resource::<PhysicalKeys>().add_systems(Update, read_physical);
        app.world_mut().resource_mut::<PhysicalKeys>().0.press(KeyCode::KeyW);
        app.world_mut().write_message(KeyboardFocusLost);
        app.update();
        let keys = &app.world().resource::<PhysicalKeys>().0;
        assert!(!keys.pressed(KeyCode::KeyW) && keys.just_released(KeyCode::KeyW));
    }

    #[test]
    fn hints_show_the_real_key() {
        let mut m = KeyMap::DEFAULT;
        assert_eq!(m.hint("aperte [T]"), "aperte [T]");
        m.assign(at("interact"), KeyCode::Comma).unwrap();
        m.swap(at("recipes"), KeyCode::KeyB);
        assert_eq!(m.hint("[T] pega, [G] cria, [Esc] cancela, [Shift + direito] e [ solto"), "[,] pega, [B] cria, [Esc] cancela, [Shift + direito] e [ solto");
        assert_eq!(m.hint("inventário [I]"), "inventário [I]");
        m.assign(at("dodge"), KeyCode::KeyI).unwrap();
        assert_eq!(m.hint("inventário [I]"), "inventário [Tab]");
    }

    #[test]
    fn saved_changes_survive_and_new_defaults_step_aside() {
        let mut m = KeyMap::DEFAULT;
        m.swap(at("skill_q"), KeyCode::KeyE);
        m.assign(at("interact"), KeyCode::Comma).unwrap();
        assert_eq!(KeyMap::from_changes(m.changes()), m);
        let stolen = KeyMap::from_changes([("attack", "KeyN")].into_iter());
        assert_eq!(stolen.bound(at("attack")), KeyCode::KeyN);
        assert_eq!(stolen.bound(at("journal")), KeyCode::KeyF);
        assert_eq!(KeyMap::from_changes([("attack", "KeyN"), ("up", "KeyN")].into_iter()), KeyMap::DEFAULT);
        assert_eq!(KeyMap::from_changes([("nada", "KeyN"), ("up", "Escape")].into_iter()), KeyMap::DEFAULT);
    }
}
