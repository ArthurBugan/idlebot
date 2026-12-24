use bevy::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    World,
    Build,
    Map,
    Ui,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Screens {
    pub logged_out: bool,
    pub typing: bool,
    pub menu: bool,
    pub panel: bool,
    pub map: bool,
    pub house: bool,
    pub welcome: bool,
}

pub fn mode(s: Screens) -> Mode {
    match s {
        Screens { logged_out: true, .. } | Screens { typing: true, .. } | Screens { menu: true, .. } | Screens { panel: true, .. } | Screens { welcome: true, .. } => Mode::Ui,
        Screens { map: true, .. } => Mode::Map,
        Screens { house: true, .. } => Mode::Build,
        _ => Mode::World,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Keys(&'static [KeyCode]),
    Click,
    AltClick,
    Tabs(i32),
    Hotbar(i32),
    Piece(i32),
    Back,
    Menu,
}

pub fn act(mode: Mode, button: GamepadButton, chord: bool) -> Option<Act> {
    use Act::*;
    use GamepadButton as B;
    use KeyCode as K;
    if button == B::Start && !(chord && mode == Mode::World) {
        return Some(Menu);
    }
    Some(match mode {
        Mode::World => match (button, chord) {
            (B::South, _) => Keys(&[K::KeyT]),
            (B::East, _) => Keys(&[K::Space]),
            (B::West | B::RightTrigger2, _) => Click,
            (B::North, _) => Keys(&[K::KeyR]),
            (B::LeftTrigger, _) => Keys(&[K::KeyQ]),
            (B::RightTrigger, _) => Keys(&[K::KeyE]),
            (B::LeftThumb, _) => Keys(&[K::KeyC]),
            (B::RightThumb, false) => Keys(&[K::KeyM]),
            (B::RightThumb, true) => Keys(&[K::Enter]),
            (B::Select, false) => Keys(&[K::Tab]),
            (B::Select, true) => Keys(&[K::ShiftLeft, K::KeyP]),
            (B::Start, _) => Keys(&[K::ShiftLeft, K::KeyY]),
            (B::DPadUp, false) => Keys(&[K::KeyN]),
            (B::DPadUp, true) => Keys(&[K::KeyP]),
            (B::DPadDown, false) => Keys(&[K::KeyB]),
            (B::DPadDown, true) => Keys(&[K::KeyY]),
            (B::DPadLeft, false) => Hotbar(-1),
            (B::DPadLeft, true) => Keys(&[K::Minus]),
            (B::DPadRight, false) => Hotbar(1),
            (B::DPadRight, true) => Keys(&[K::Equal]),
            _ => return None,
        },
        Mode::Build => match button {
            B::South => Click,
            B::West => AltClick,
            B::North => Keys(&[K::KeyR]),
            B::East => Back,
            B::LeftTrigger | B::DPadLeft => Keys(&[K::KeyQ]),
            B::RightTrigger | B::DPadRight => Keys(&[K::KeyE]),
            B::DPadUp => Piece(-1),
            B::DPadDown => Piece(1),
            B::LeftTrigger2 => Keys(&[K::Minus]),
            B::RightTrigger2 => Keys(&[K::Equal]),
            B::Select => Keys(&[K::Tab]),
            _ => return None,
        },
        Mode::Map => match button {
            B::South => Click,
            B::West => Keys(&[K::Enter]),
            B::East | B::RightThumb => Back,
            B::LeftTrigger2 | B::LeftTrigger => Keys(&[K::Minus]),
            B::RightTrigger2 | B::RightTrigger => Keys(&[K::Equal]),
            _ => return None,
        },
        Mode::Ui => match button {
            B::South => Click,
            B::West => AltClick,
            B::North => Keys(&[K::KeyT]),
            B::East | B::Select => Back,
            B::LeftTrigger => Tabs(-1),
            B::RightTrigger => Tabs(1),
            B::LeftTrigger2 => Keys(&[K::ShiftLeft]),
            _ => return None,
        },
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Brand {
    #[default]
    Xbox,
    PlayStation,
    Nintendo,
}

impl Brand {
    pub fn of(vendor: Option<u16>, name: &str) -> Brand {
        let name = name.to_lowercase();
        let named = |list: &[&str]| list.iter().any(|n| name.contains(n));
        match vendor {
            Some(0x054c) => Brand::PlayStation,
            Some(0x057e) => Brand::Nintendo,
            _ if named(&["dualsense", "dualshock", "playstation", "054c"]) => Brand::PlayStation,
            _ if named(&["nintendo", "joy-con", "pro controller", "057e"]) => Brand::Nintendo,
            _ => Brand::Xbox,
        }
    }

    pub fn from_index(i: u8) -> Brand {
        [Brand::Xbox, Brand::PlayStation, Brand::Nintendo][usize::from(i).min(2)]
    }
}

const NAMES: [(&str, [&str; 3]); 12] = [
    ("{A}", ["A", "×", "B"]),
    ("{B}", ["B", "○", "A"]),
    ("{X}", ["X", "□", "Y"]),
    ("{Y}", ["Y", "△", "X"]),
    ("{LB}", ["LB", "L1", "L"]),
    ("{RB}", ["RB", "R1", "R"]),
    ("{LT}", ["LT", "L2", "ZL"]),
    ("{RT}", ["RT", "R2", "ZR"]),
    ("{L3}", ["L3", "L3", "L3"]),
    ("{R3}", ["R3", "R3", "R3"]),
    ("{Select}", ["Exibir", "Create", "-"]),
    ("{Start}", ["Menu", "Options", "+"]),
];

pub fn fill(template: &str, brand: Brand) -> String {
    NAMES.iter().fold(template.to_string(), |t, (token, names)| t.replace(token, names[brand as usize]))
}

pub fn key_label(key: KeyCode, in_ui: bool) -> Option<&'static str> {
    Some(match key {
        KeyCode::KeyT if in_ui => "{Y}",
        KeyCode::KeyT => "{A}",
        KeyCode::Space => "{B}",
        KeyCode::KeyF => "{X}",
        KeyCode::KeyQ => "{LB}",
        KeyCode::KeyE => "{RB}",
        KeyCode::KeyR => "{Y}",
        KeyCode::KeyC => "{L3}",
        KeyCode::KeyM => "{R3}",
        KeyCode::KeyN => "↑",
        KeyCode::KeyB => "↓",
        KeyCode::KeyP => "{LT}+↑",
        KeyCode::KeyY => "{LT}+↓",
        KeyCode::Minus => "{LT}+←",
        KeyCode::Equal => "{LT}+→",
        KeyCode::Escape => "{B}",
        KeyCode::Tab | KeyCode::KeyI | KeyCode::KeyG | KeyCode::KeyH | KeyCode::KeyJ | KeyCode::KeyK | KeyCode::KeyL => "{Select}",
        KeyCode::KeyO => "{Start}",
        _ => return None,
    })
}

pub fn on_chip_only(key: KeyCode) -> bool {
    badge_label(key).is_none() && key_label(key, false).is_some()
}

pub fn badge_label(key: KeyCode) -> Option<&'static str> {
    match key {
        KeyCode::KeyG | KeyCode::KeyH | KeyCode::KeyJ | KeyCode::KeyK | KeyCode::KeyL | KeyCode::KeyN | KeyCode::KeyB => None,
        _ => key_label(key, false),
    }
}

const PHRASES: [(&str, &str); 10] = [
    ("[Shift]+[P]", "[{LT}+{Select}]"),
    ("[Shift + direito]", "[{LT}+{X}]"),
    ("[Botão direito]", "[{X}]"),
    ("Dois cliques trocam · Botão direito equipa · [T] usa · Alt+clique trava", "[{A}] pega e solta · [{X}] equipa · [T] usa · botão Travar protege"),
    (crate::housing::BUILD_HINT, "Analógico direito mira. [{A}] coloca, [{X}] remove e devolve o material. [↑] e [↓] trocam a peça, [{Y}] troca a cor."),
    (crate::housing::LAND_HINT, "Analógico direito mira. [{A}] escolhe, [{Y}] compra os escolhidos, [{X}] vende um terreno vazio. [{LB}] e [{RB}] trocam a aba."),
    ("Clique marca um lugar · botão direito arrasta · roda aproxima", "[{A}] marca · [{X}] viaja · analógico direito arrasta · [{LT}] e [{RT}] mudam o zoom"),
    ("Clique na Bancada", "Escolha a Bancada"),
    ("Fechar [B]", "Fechar [{B}]"),
    ("[Enter]", "[{X}]"),
];

pub fn rewrite(text: &str, brand: Brand, in_ui: bool, key_named: impl Fn(&str) -> Option<KeyCode>) -> String {
    let text = PHRASES.iter().fold(text.to_string(), |t, (from, to)| t.replace(from, to));
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find(']').map(|c| open + c) else { break };
        out.push_str(&rest[..=open]);
        let token = &rest[open + 1..close];
        out.push_str(key_named(token).and_then(|k| key_label(k, in_ui)).unwrap_or(token));
        out.push(']');
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    fill(&out, brand)
}

pub const HELP: &[(&str, &[(&str, &str)])] = &[
    ("Explorando", &[
        ("Andar", "Analógico esquerdo"),
        ("Mirar", "Analógico direito"),
        ("Correr", "Segurar {LT}"),
        ("Atacar e usar o item na mão", "{X} ou {RT}"),
        ("Interagir", "{A}"),
        ("Esquivar", "{B}"),
        ("Habilidades 1 e 2", "{LB} e {RB}"),
        ("Habilidade especial", "{Y}"),
        ("Trocar de arma", "Apertar o analógico esquerdo"),
        ("Barra rápida", "Esquerda e direita"),
        ("Mapa", "Apertar o analógico direito"),
        ("Diário de missões", "Cima"),
        ("Construir casa", "Baixo"),
        ("Mochila e outras janelas", "{Select}"),
        ("Opções", "{Start}"),
        ("Aproximar e afastar", "{LT} + direita ou esquerda"),
        ("Conversar", "{LT} + apertar o analógico direito"),
        ("Grupo: convidar e aceitar", "{LT} + cima ou baixo"),
        ("Grupo: sair e recusar", "{LT} + {Select} ou {Start}"),
    ]),
    ("Nas janelas", &[
        ("Escolher", "Direcional ou analógico esquerdo"),
        ("Confirmar, pegar e soltar", "{A}"),
        ("Equipar ou tirar", "{X}"),
        ("Desmontar equipamento", "{LT} + {X}"),
        ("Usar o item pego", "{Y}"),
        ("Trocar de aba", "{LB} e {RB}"),
        ("Rolar a lista", "Analógico direito"),
        ("Voltar", "{B}"),
    ]),
    ("Construindo", &[
        ("Mirar", "Analógico direito"),
        ("Colocar e remover", "{A} e {X}"),
        ("Trocar de aba", "{LB} e {RB}"),
        ("Trocar de peça", "Cima e baixo"),
        ("Comprar terrenos escolhidos", "{Y}"),
    ]),
];

pub fn legend(mode: Mode, menu: bool, panel: bool, logged_out: bool) -> &'static str {
    match mode {
        _ if menu => "",
        _ if logged_out => "[{A}] confirmar",
        Mode::Ui if panel => "[{A}] escolher   [{X}] equipar   [{Y}] usar   [{LB}] [{RB}] abas   [{B}] voltar",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::key_named;

    const ALL: [GamepadButton; 16] = [
        GamepadButton::South,
        GamepadButton::East,
        GamepadButton::West,
        GamepadButton::North,
        GamepadButton::LeftTrigger,
        GamepadButton::RightTrigger,
        GamepadButton::LeftTrigger2,
        GamepadButton::RightTrigger2,
        GamepadButton::LeftThumb,
        GamepadButton::RightThumb,
        GamepadButton::Select,
        GamepadButton::Start,
        GamepadButton::DPadUp,
        GamepadButton::DPadDown,
        GamepadButton::DPadLeft,
        GamepadButton::DPadRight,
    ];

    #[test]
    fn the_top_button_changes_the_colour_while_building() {
        assert!(matches!(act(Mode::Build, GamepadButton::North, false), Some(Act::Keys(k)) if k == [KeyCode::KeyR]));
    }

    #[test]
    fn the_topmost_screen_decides_the_mode() {
        let s = Screens::default();
        assert_eq!(mode(s), Mode::World);
        assert_eq!(mode(Screens { house: true, ..s }), Mode::Build);
        assert_eq!(mode(Screens { map: true, house: true, ..s }), Mode::Map);
        assert_eq!(mode(Screens { menu: true, map: true, ..s }), Mode::Ui);
        assert_eq!(mode(Screens { logged_out: true, ..s }), Mode::Ui);
        assert_eq!(mode(Screens { welcome: true, ..s }), Mode::Ui);
        assert_eq!(mode(Screens { typing: true, house: true, ..s }), Mode::Ui);
    }

    #[test]
    fn every_screen_can_be_left_and_every_world_action_has_one_button() {
        for m in [Mode::Build, Mode::Map, Mode::Ui] {
            assert_eq!(act(m, GamepadButton::East, false), Some(Act::Back));
        }
        for m in [Mode::World, Mode::Build, Mode::Map, Mode::Ui] {
            assert_eq!(act(m, GamepadButton::Start, false), Some(Act::Menu));
        }
        let keys: Vec<_> = ALL.iter().flat_map(|b| [act(Mode::World, *b, false), act(Mode::World, *b, true)].into_iter().flatten().map(move |a| (*b, a))).collect();
        for (b, a) in &keys {
            assert!(*a == Act::Click || keys.iter().all(|(o, x)| x != a || o == b), "{a:?}");
        }
        for k in [KeyCode::KeyT, KeyCode::Space, KeyCode::KeyQ, KeyCode::KeyE, KeyCode::KeyR, KeyCode::Tab, KeyCode::KeyM, KeyCode::KeyN, KeyCode::KeyB] {
            assert!(keys.iter().any(|(_, a)| matches!(a, Act::Keys(l) if *l == [k])), "{k:?}");
        }
    }

    #[test]
    fn brands_are_recognised_by_vendor_or_name() {
        assert_eq!(Brand::of(Some(0x054c), "Wireless Controller"), Brand::PlayStation);
        assert_eq!(Brand::of(None, "DualSense Wireless Controller (Vendor: 054c)"), Brand::PlayStation);
        assert_eq!(Brand::of(Some(0x057e), ""), Brand::Nintendo);
        assert_eq!(Brand::of(Some(0x045e), "Xbox Wireless Controller"), Brand::Xbox);
        assert_eq!(Brand::of(None, "algo"), Brand::Xbox);
        for b in [Brand::Xbox, Brand::PlayStation, Brand::Nintendo] {
            assert_eq!(Brand::from_index(b as u8), b);
        }
    }

    #[test]
    fn hints_name_the_button_of_the_controller_in_hand() {
        let say = |t: &str, b, ui| rewrite(t, b, ui, key_named);
        assert_eq!(say("aperte [T] perto dele", Brand::Xbox, false), "aperte [A] perto dele");
        assert_eq!(say("aperte [T] perto dele", Brand::PlayStation, false), "aperte [×] perto dele");
        assert_eq!(say("[T] usa", Brand::Xbox, true), "[Y] usa");
        assert_eq!(say("[P] convidar · [Shift]+[P] sair", Brand::Xbox, false), "[LT+↑] convidar · [LT+Exibir] sair");
        assert_eq!(say("Fechar [B]", Brand::Xbox, false), "Fechar [B]");
        assert_eq!(say("Fechar [B]", Brand::Nintendo, false), "Fechar [A]");
        assert_eq!(say("sem [colchete", Brand::Xbox, false), "sem [colchete");
        assert_eq!(say("[Lendário] item", Brand::Xbox, false), "[Lendário] item");
    }

    #[test]
    fn only_window_tabs_lose_their_badge() {
        assert!(on_chip_only(KeyCode::KeyG) && on_chip_only(KeyCode::KeyN));
        assert!(!on_chip_only(KeyCode::Digit1) && badge_label(KeyCode::Digit1).is_none());
        assert_eq!(badge_label(KeyCode::KeyQ), Some("{LB}"));
    }

    #[test]
    fn no_text_keeps_an_unknown_button_token() {
        let texts = HELP.iter().flat_map(|(_, rows)| rows.iter().map(|r| r.1)).chain([Mode::Ui, Mode::Map].into_iter().map(|m| legend(m, false, true, false)));
        for t in texts.chain(PHRASES.iter().map(|p| p.1)) {
            for b in [Brand::Xbox, Brand::PlayStation, Brand::Nintendo] {
                assert!(!fill(t, b).contains(['{', '}']), "{t}");
            }
        }
    }
}
