use bevy::prelude::*;
use bevy::ui::FocusPolicy;

use super::keys::{self, PhysicalKeys, Refusal, ACTIONS, OPTIONS_KEY};
use super::{Settings, SCALES, VOLUME_MAX};
use crate::audio::{emit, Cue};
use crate::plugins::camera::{CameraZoom, WheelBlocker};
use crate::ui::panel::{self, CommandPanel};
use crate::ui::theme::{self, ButtonKind, ThemedButton};

const CARD_W: f32 = 600.0;
const SEGMENT_OFF: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    General,
    Keys,
    Pad,
    Account,
    Server,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Capture {
    #[default]
    Idle,
    Waiting(usize),
    Refused(usize),
    Clash { action: usize, key: KeyCode, other: usize },
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SettingsMenu {
    pub open: bool,
    page: Page,
    capture: Capture,
    swallow: bool,
    leaving: bool,
    left: bool,
    typing: bool,
    erase: bool,
}

impl SettingsMenu {
    pub fn toggle(&mut self) {
        let page = if self.page == Page::Account { Page::General } else { self.page };
        *self = SettingsMenu { open: !self.open, page, swallow: true, ..default() };
    }

    pub fn turn_page(&mut self) {
        self.capture = Capture::Idle;
        self.page = match self.page {
            Page::General => Page::Keys,
            Page::Keys => Page::Pad,
            _ => Page::General,
        };
    }

    pub(super) fn take_swallow(&mut self) -> bool {
        if self.swallow {
            self.swallow = false;
            return true;
        }
        self.open
    }

    fn capture_key(&mut self, key: KeyCode, settings: &mut Settings) {
        let (Capture::Waiting(action) | Capture::Refused(action)) = self.capture else { return };
        self.capture = if key == KeyCode::Escape {
            Capture::Idle
        } else {
            match settings.keys.assign(action, key) {
                Ok(()) => Capture::Idle,
                Err(Refusal::Reserved) => Capture::Refused(action),
                Err(Refusal::Taken(other)) => Capture::Clash { action, key, other },
            }
        };
    }

    fn notice(&self) -> String {
        match self.capture {
            Capture::Idle => "Clique numa ação e aperte a nova tecla.".to_string(),
            Capture::Waiting(a) => format!("{}: aperte uma tecla. Esc cancela.", ACTIONS[a].label),
            Capture::Refused(a) => format!("{}: essa tecla não pode ser usada. Tente outra ou aperte Esc.", ACTIONS[a].label),
            Capture::Clash { action, key, other } => {
                format!("{} já é de \"{}\". Trocar com \"{}\"?", keys::key_name(key), ACTIONS[other].label, ACTIONS[action].label)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EscapeStep {
    CloseMenu,
    CancelCapture,
    CloseMap,
    LeaveToOthers,
    OpenMenu,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct EscapeView {
    pub menu: bool,
    pub capturing: bool,
    pub other_panel: bool,
    pub map: bool,
}

pub fn escape_step(v: EscapeView) -> EscapeStep {
    match v {
        EscapeView { menu: true, capturing: true, .. } => EscapeStep::CancelCapture,
        EscapeView { menu: true, .. } => EscapeStep::CloseMenu,
        EscapeView { other_panel: true, .. } => EscapeStep::LeaveToOthers,
        EscapeView { map: true, .. } => EscapeStep::CloseMap,
        _ => EscapeStep::OpenMenu,
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct OpenThings<'w> {
    panel: ResMut<'w, CommandPanel>,
    house: Res<'w, crate::housing::HouseBuild>,
    welcome: Res<'w, crate::welcome::Welcome>,
    zoom: Res<'w, CameraZoom>,
    pan: ResMut<'w, crate::plugins::camera::MapPan>,
    glide: ResMut<'w, crate::plugins::camera::ZoomGlide>,
}

impl OpenThings<'_> {
    fn other_panel(&self) -> bool {
        self.panel.open || self.house.active || self.welcome.is_open()
    }

    fn map(&self) -> bool {
        self.zoom.scale < crate::world_map::SHOW_BELOW_ZOOM
    }

    fn close_map(&mut self) {
        crate::plugins::camera::return_to_hero(&self.zoom, &mut self.pan, &mut self.glide, CameraZoom::default().scale);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn menu_keys(
    real: Res<PhysicalKeys>,
    net: Res<crate::net::plugin::Net>,
    name_edit: Option<Res<crate::social::TextEntry>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut touch: ResMut<crate::touch::TouchControls>,
    mut menu: ResMut<SettingsMenu>,
    mut settings: ResMut<Settings>,
    mut things: OpenThings,
    pad: Res<crate::pad::Pad>,
) {
    let tapped = std::mem::take(&mut touch.menu) || pad.menu;
    if net.address.is_none() {
        if menu.open {
            menu.toggle();
        }
        return;
    }
    if name_edit.is_some_and(|e| e.editing()) {
        return;
    }
    let real = &real.0;
    let escape = real.just_pressed(KeyCode::Escape) || pad.back;
    let capturing = menu.capture != Capture::Idle;
    if menu.open && !escape && matches!(menu.capture, Capture::Waiting(_) | Capture::Refused(_)) {
        if let Some(key) = real.get_just_pressed().next().copied() {
            menu.capture_key(key, &mut settings);
            emit(if menu.capture == Capture::Idle { Cue::UiConfirm } else { Cue::UiError }, 0.3);
        }
    } else if escape {
        let view = EscapeView { menu: menu.open, capturing, other_panel: things.other_panel(), map: things.map() };
        match escape_step(view) {
            EscapeStep::CloseMenu | EscapeStep::OpenMenu => flip(&mut menu, &mut things),
            EscapeStep::CancelCapture => menu.capture = Capture::Idle,
            EscapeStep::CloseMap => {
                things.close_map();
                menu.swallow = true;
            }
            EscapeStep::LeaveToOthers => {}
        }
    } else if menu.open && real.just_pressed(KeyCode::Tab) {
        menu.turn_page();
    } else if tapped || real.just_pressed(settings.keys.physical(OPTIONS_KEY)) {
        flip(&mut menu, &mut things);
    }
    if menu.open {
        mouse.reset(MouseButton::Right);
        touch.move_vec = Vec2::ZERO;
    }
}

fn flip(menu: &mut SettingsMenu, things: &mut OpenThings) {
    menu.toggle();
    if menu.open && things.panel.open {
        things.panel.close();
    }
    emit(if menu.open { Cue::UiOpen } else { Cue::UiClose }, 0.4);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Volume {
    Music,
    Effects,
}

impl Volume {
    fn level(self, s: &Settings) -> u8 {
        match self {
            Volume::Music => s.music,
            Volume::Effects => s.effects,
        }
    }

    fn set(self, s: &mut Settings, level: u8) {
        let level = level.min(VOLUME_MAX);
        match self {
            Volume::Music => s.music = level,
            Volume::Effects => s.effects = level,
        }
        s.mute = false;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Flag {
    Mute,
    Shake,
    CalmFx,
    Meters,
    SoftDark,
    HoldAttack,
}

impl Flag {
    fn slot(self, s: &mut Settings) -> &mut bool {
        match self {
            Flag::Mute => &mut s.mute,
            Flag::Shake => &mut s.shake,
            Flag::CalmFx => &mut s.calm_fx,
            Flag::Meters => &mut s.meters,
            Flag::SoftDark => &mut s.soft_dark,
            Flag::HoldAttack => &mut s.hold_attack,
        }
    }

    fn get(self, s: &Settings) -> bool {
        *self.slot(&mut s.clone())
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Click {
    Close,
    Page(Page),
    Level(Volume, u8),
    Nudge(Volume, bool),
    Flip(Flag),
    Scale(usize),
    Rebind(usize),
    Swap,
    Cancel,
    ResetGeneral,
    ResetKeys,
    Leave,
    TypeName,
    Erase,
}

fn press(click: Click, menu: &mut SettingsMenu, s: &mut Settings) {
    let capture = std::mem::take(&mut menu.capture);
    let leaving = std::mem::take(&mut menu.leaving);
    match click {
        Click::Close => {
            menu.toggle();
        }
        Click::Page(p) => menu.page = p,
        Click::Level(v, n) => v.set(s, n),
        Click::Nudge(v, up) => {
            let now = v.level(s);
            v.set(s, if up { now + 1 } else { now.saturating_sub(1) });
        }
        Click::Flip(f) => {
            let slot = f.slot(s);
            *slot = !*slot;
        }
        Click::Scale(i) => s.scale = i,
        Click::Rebind(a) => {
            if capture != Capture::Waiting(a) {
                menu.capture = Capture::Waiting(a);
            }
        }
        Click::Swap => {
            if let Capture::Clash { action, key, .. } = capture {
                s.keys.swap(action, key);
            }
        }
        Click::Cancel => {}
        Click::ResetGeneral => *s = Settings { keys: s.keys, ..Settings::DEFAULT },
        Click::Leave => (menu.leaving, menu.left) = (!leaving, leaving),
        Click::TypeName => menu.typing = true,
        Click::Erase => menu.erase = true,
        Click::ResetKeys => s.keys = keys::KeyMap::DEFAULT,
    }
}

fn clicks(q: Query<(&Interaction, &Click), Changed<Interaction>>, mut menu: ResMut<SettingsMenu>, mut settings: ResMut<Settings>, mut net: ResMut<crate::net::plugin::Net>, mut farewell: ResMut<super::Farewell>, mut entry: ResMut<crate::social::TextEntry>) {
    if !menu.open {
        return;
    }
    let before = menu.page;
    for (i, click) in &q {
        if *i == Interaction::Pressed {
            press(*click, &mut menu, &mut settings);
        }
    }
    if menu.page != before {
        *farewell = super::Farewell::default();
        entry.close();
    }
    if std::mem::take(&mut menu.typing) {
        entry.open(crate::social::Field::Erase);
    }
    if std::mem::take(&mut menu.erase) {
        entry.close();
        farewell.send(&mut net);
    }
    if menu.left {
        menu.toggle();
        net.sign_out();
    }
}

#[derive(Component)]
pub struct MenuRoot;

#[derive(Component)]
struct Body(Page);

#[derive(Component)]
struct VolumeText(Volume);

#[derive(Component)]
struct FlagText(Flag);

#[derive(Component)]
struct KeyText(usize);

#[derive(Component)]
struct Notice;

#[derive(Component)]
struct LeaveText;

fn leave_text(sure: bool) -> &'static str {
    if sure { "Sair mesmo?" } else { "Sair da conta" }
}

#[derive(Component)]
struct ClashOnly;

#[derive(Component)]
struct CaptureOnly;

pub fn register(app: &mut App) {
    app.init_resource::<SettingsMenu>().add_systems(Startup, spawn_menu).add_systems(Update, (clicks, sync_menu, super::farewell::sync, super::jobs::sync).chain()).init_resource::<super::Farewell>();
}

fn button(p: &mut ChildSpawnerCommands, label: &str, kind: ButtonKind, click: Click) {
    p.spawn((Interaction::default(), click, theme::button_node(), theme::button_paint(kind, true), children![theme::button_label(label, kind, true)]));
}

fn row(p: &mut ChildSpawnerCommands, title: &str, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    p.spawn((
        Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: Val::Px(theme::SPACE_4),
            min_height: Val::Px(34.0),
            flex_shrink: 0.0,
            padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_1 + 1.0)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
            ..default()
        },
        theme::card_paint(),
    ))
    .with_children(|r| {
        r.spawn(theme::text(title, theme::FONT_BODY, theme::TEXT_TITLE));
        r.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_2 + 1.0), flex_shrink: 0.0, ..default() }).with_children(fill);
    });
}

fn volume_row(p: &mut ChildSpawnerCommands, title: &str, v: Volume) {
    row(p, title, |r| {
        button(r, "-", ButtonKind::Secondary, Click::Nudge(v, false));
        r.spawn(Node { align_items: AlignItems::Center, ..default() }).with_children(|bar| {
            for i in 1..=VOLUME_MAX {
                bar.spawn((Interaction::default(), Click::Level(v, i), Node { padding: UiRect::axes(Val::Px(1.0), Val::Px(5.0)), ..default() })).with_child((
                    Segment(v, i),
                    Node { width: Val::Px(14.0), height: Val::Px(12.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() },
                    BackgroundColor(SEGMENT_OFF),
                    Pickable::IGNORE,
                ));
            }
        });
        button(r, "+", ButtonKind::Secondary, Click::Nudge(v, true));
        r.spawn((Node { width: Val::Px(40.0), justify_content: JustifyContent::End, ..default() }, children![(VolumeText(v), theme::text("", theme::FONT_BODY, theme::TEXT_GOLD))]));
    });
}

#[derive(Component)]
struct Segment(Volume, u8);

fn flag_row(p: &mut ChildSpawnerCommands, title: &str, f: Flag) {
    row(p, title, |r| {
        r.spawn((
            Interaction::default(),
            Click::Flip(f),
            Node { min_width: Val::Px(96.0), ..theme::button_node() },
            theme::button_paint(ButtonKind::Secondary, true),
            children![(FlagText(f), theme::button_label("", ButtonKind::Secondary, true))],
        ));
    });
}

fn body_node(page: Page) -> impl Bundle {
    (
        Body(page),
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(theme::SPACE_2 + 1.0),
            overflow: Overflow::scroll_y(),
            flex_shrink: 1.0,
            min_height: Val::Px(0.0),
            display: Display::None,
            ..default()
        },
        panel::scroll_area(),
    )
}

fn footer_node() -> Node {
    Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), flex_shrink: 0.0, ..default() }
}

fn spawn_menu(mut commands: Commands) {
    commands
        .spawn((
            Name::new("settings-menu"),
            MenuRoot,
            Interaction::default(),
            FocusPolicy::Block,
            WheelBlocker,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
            GlobalZIndex(38),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(CARD_W),
                    max_width: Val::Percent(96.0),
                    max_height: Val::Percent(94.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(theme::SPACE_3),
                    padding: UiRect::all(Val::Px(theme::SPACE_5)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(panel::FRAME_RADIUS)),
                    ..default()
                },
                theme::surface(),
            ))
            .with_children(card);
        });
}

fn card(card: &mut ChildSpawnerCommands) {
    card.spawn(theme::inner_rim(3.0, panel::FRAME_RADIUS - 3.0));
    card.spawn(footer_node()).with_children(|h| {
        h.spawn(theme::text("Opções", theme::FONT_TITLE, theme::TEXT_TITLE));
        h.spawn(Node { flex_grow: 1.0, ..default() });
        button(h, "Geral", ButtonKind::Secondary, Click::Page(Page::General));
        button(h, "Teclas", ButtonKind::Secondary, Click::Page(Page::Keys));
        button(h, "Controle", ButtonKind::Secondary, Click::Page(Page::Pad));
        h.spawn((super::jobs::AdminOnly, Interaction::default(), Click::Page(Page::Server), Node { display: Display::None, ..theme::button_node() }, theme::button_paint(ButtonKind::Secondary, true), children![theme::button_label("Servidor", ButtonKind::Secondary, true)]));
        button(h, "X", ButtonKind::Danger, Click::Close);
    });
    card.spawn(body_node(Page::General)).with_children(|b| {
        volume_row(b, "Música", Volume::Music);
        volume_row(b, "Efeitos", Volume::Effects);
        flag_row(b, "Silenciar tudo", Flag::Mute);
        row(b, "Tamanho da interface", |r| {
            for (i, s) in SCALES.iter().enumerate() {
                button(r, &format!("{s}%"), ButtonKind::Secondary, Click::Scale(i));
            }
        });
        flag_row(b, "Segurar para atacar", Flag::HoldAttack);
        flag_row(b, "Tremor da tela", Flag::Shake);
        flag_row(b, "Menos partículas e efeitos", Flag::CalmFx);
        flag_row(b, "Noite e cavernas mais claras", Flag::SoftDark);
        flag_row(b, "Mostrar FPS e ping", Flag::Meters);
        b.spawn(footer_node()).with_children(|f| {
            button(f, "Restaurar padrão", ButtonKind::Secondary, Click::ResetGeneral);
            f.spawn((Interaction::default(), Click::Leave, theme::button_node(), theme::button_paint(ButtonKind::Danger, true), children![(LeaveText, theme::button_label(leave_text(false), ButtonKind::Danger, true))]));
            button(f, "Apagar conta", ButtonKind::Danger, Click::Page(Page::Account));
        });
    });
    card.spawn(body_node(Page::Account)).with_children(|b| {
        b.spawn(theme::section_header_in(Node { flex_shrink: 0.0, ..theme::section_header_node() }, "Apagar conta"));
        for line in super::farewell::WARNING {
            b.spawn((theme::text(line, theme::FONT_BODY, theme::TEXT_BODY), Node { flex_shrink: 0.0, ..default() }));
        }
        row(b, "Seu personagem", |r| {
            r.spawn((super::farewell::MyName, theme::text("", theme::FONT_BODY, theme::TEXT_GOLD)));
        });
        row(b, "Digite o nome dele", |r| {
            r.spawn((
                Interaction::default(),
                Click::TypeName,
                Node { min_width: Val::Px(200.0), ..theme::button_node() },
                theme::button_paint(ButtonKind::Secondary, true),
                children![(super::farewell::TypedName, theme::button_label("", ButtonKind::Secondary, true))],
            ));
        });
        b.spawn(footer_node()).with_children(|f| {
            button(f, "Voltar", ButtonKind::Secondary, Click::Page(Page::General));
            f.spawn((super::farewell::EraseButton, Interaction::default(), Click::Erase, theme::button_node(), theme::button_paint(ButtonKind::Danger, false), children![theme::button_label("Apagar para sempre", ButtonKind::Danger, false)]));
        });
    });
    card.spawn(body_node(Page::Server)).with_children(|b| {
        b.spawn(theme::section_header_in(Node { flex_shrink: 0.0, ..theme::section_header_node() }, "Trabalhos automáticos"));
        for job in &idlecore_core::jobs::JOBS {
            row(b, job.label, |r| {
                r.spawn((super::jobs::JobText(job), theme::text("", theme::FONT_BODY, theme::TEXT_GOLD)));
            });
        }
    });
    card.spawn(body_node(Page::Keys)).with_children(|b| {
        let mut group = "";
        for (i, a) in ACTIONS.iter().enumerate() {
            if a.group != group {
                group = a.group;
                b.spawn(theme::section_header_in(Node { flex_shrink: 0.0, ..theme::section_header_node() }, group));
            }
            row(b, a.label, |r| {
                r.spawn((
                    Interaction::default(),
                    Click::Rebind(i),
                    Node { min_width: Val::Px(110.0), ..theme::button_node() },
                    theme::button_paint(ButtonKind::Secondary, true),
                    children![(KeyText(i), theme::button_label("", ButtonKind::Secondary, true))],
                ));
            });
        }
    });
    card.spawn(body_node(Page::Pad)).with_children(|b| {
        for (group, rows) in crate::pad::HELP.iter().copied() {
            b.spawn(theme::section_header_in(Node { flex_shrink: 0.0, ..theme::section_header_node() }, group));
            for (what, how) in rows.iter().copied() {
                row(b, what, |r| {
                    r.spawn((crate::pad::PadText(how), theme::text("", theme::FONT_BODY, theme::TEXT_GOLD)));
                });
            }
        }
    });
    card.spawn((Body(Page::Keys), Node { min_height: Val::Px(30.0), ..footer_node() })).with_children(|f| {
        f.spawn((Node { flex_grow: 1.0, flex_shrink: 1.0, flex_basis: Val::Px(0.0), ..default() }, children![(Notice, theme::text("", theme::FONT_LABEL, theme::TEXT_GOLD))]));
        for (label, kind, click) in [("Trocar", ButtonKind::Primary, Click::Swap), ("Cancelar", ButtonKind::Secondary, Click::Cancel)] {
            let mut e = f.spawn((Interaction::default(), click, theme::button_node(), theme::button_paint(kind, true), children![theme::button_label(label, kind, true)]));
            if click == Click::Swap {
                e.insert(ClashOnly);
            } else {
                e.insert(CaptureOnly);
            }
        }
        button(f, "Restaurar padrão", ButtonKind::Secondary, Click::ResetKeys);
    });
}

fn show(node: &mut Mut<Node>, on: bool) {
    let want = if on { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
}

fn look(click: Click, menu: &SettingsMenu, s: &Settings) -> Option<ButtonKind> {
    let on = match click {
        Click::Page(p) => menu.page == p,
        Click::Flip(f) => f.get(s),
        Click::Scale(i) => s.scale == i,
        Click::Rebind(a) => match menu.capture {
            Capture::Waiting(w) | Capture::Refused(w) if w == a => return Some(ButtonKind::Arcane),
            Capture::Clash { action, other, .. } if a == action || a == other => return Some(ButtonKind::Danger),
            _ => s.keys.bound(a) != ACTIONS[a].key,
        },
        _ => return None,
    };
    Some(if on { ButtonKind::Primary } else { ButtonKind::Secondary })
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn sync_menu(
    menu: Res<SettingsMenu>,
    settings: Res<Settings>,
    mut nodes: ParamSet<(
        Query<&mut Node, With<MenuRoot>>,
        Query<(&Body, &mut Node)>,
        Query<&mut Node, With<ClashOnly>>,
        Query<&mut Node, With<CaptureOnly>>,
    )>,
    mut buttons: Query<(&Click, &mut ThemedButton)>,
    mut segments: Query<(&Segment, &mut BackgroundColor)>,
    mut texts: ParamSet<(
        Query<(&VolumeText, &mut Text)>,
        Query<(&FlagText, &mut Text)>,
        Query<(&KeyText, &mut Text)>,
        Query<&mut Text, With<Notice>>,
        Query<&mut Text, With<LeaveText>>,
    )>,
) {
    if !menu.is_changed() && !settings.is_changed() {
        return;
    }
    nodes.p0().iter_mut().for_each(|mut n| show(&mut n, menu.open));
    if !menu.open {
        return;
    }
    nodes.p1().iter_mut().for_each(|(b, mut n)| show(&mut n, b.0 == menu.page));
    nodes.p2().iter_mut().for_each(|mut n| show(&mut n, matches!(menu.capture, Capture::Clash { .. })));
    nodes.p3().iter_mut().for_each(|mut n| show(&mut n, menu.capture != Capture::Idle));
    for (click, mut b) in &mut buttons {
        if let Some(kind) = look(*click, &menu, &settings) {
            b.set_if_neq(ThemedButton { kind, enabled: true });
        }
    }
    for (seg, mut bg) in &mut segments {
        let on = seg.1 <= seg.0.level(&settings);
        let lit = if settings.mute { theme::TEXT_MUTED } else { theme::GOLD_BRIGHT };
        bg.set_if_neq(BackgroundColor(if on { lit } else { SEGMENT_OFF }));
    }
    for (v, mut t) in &mut texts.p0() {
        t.set_if_neq(Text(format!("{}%", u32::from(v.0.level(&settings)) * 100 / u32::from(VOLUME_MAX))));
    }
    for (f, mut t) in &mut texts.p1() {
        t.set_if_neq(Text(if f.0.get(&settings) { "Ligado" } else { "Desligado" }.to_string()));
    }
    for (k, mut t) in &mut texts.p2() {
        let waiting = matches!(menu.capture, Capture::Waiting(a) | Capture::Refused(a) if a == k.0);
        t.set_if_neq(Text(if waiting { "..." } else { keys::key_name(settings.keys.bound(k.0)) }.to_string()));
    }
    for mut t in &mut texts.p3() {
        t.set_if_neq(Text(menu.notice()));
    }
    for mut t in &mut texts.p4() {
        t.set_if_neq(Text(leave_text(menu.leaving).to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(id: &str) -> usize {
        ACTIONS.iter().position(|a| a.id == id).unwrap()
    }

    #[test]
    fn escape_closes_the_nearest_thing_before_opening_the_menu() {
        let v = EscapeView::default();
        assert_eq!(escape_step(v), EscapeStep::OpenMenu);
        assert_eq!(escape_step(EscapeView { map: true, ..v }), EscapeStep::CloseMap);
        assert_eq!(escape_step(EscapeView { other_panel: true, map: true, ..v }), EscapeStep::LeaveToOthers);
        assert_eq!(escape_step(EscapeView { menu: true, map: true, ..v }), EscapeStep::CloseMenu);
        assert_eq!(escape_step(EscapeView { menu: true, capturing: true, ..v }), EscapeStep::CancelCapture);
    }

    #[test]
    fn closing_still_hides_that_key_press_from_the_game() {
        let mut m = SettingsMenu::default();
        assert!(!m.take_swallow());
        m.toggle();
        assert!(m.take_swallow() && m.take_swallow());
        m.toggle();
        assert!(m.take_swallow() && !m.take_swallow());
    }

    #[test]
    fn leaving_the_account_asks_twice() {
        let (mut m, mut s) = (SettingsMenu { open: true, ..default() }, Settings::DEFAULT);
        press(Click::Leave, &mut m, &mut s);
        assert!(m.leaving && !m.left);
        press(Click::Flip(Flag::Mute), &mut m, &mut s);
        assert!(!m.leaving);
        press(Click::Leave, &mut m, &mut s);
        press(Click::Leave, &mut m, &mut s);
        assert!(m.left);
    }

    #[test]
    fn turning_pages_visits_all_and_drops_a_pending_key() {
        let mut m = SettingsMenu { open: true, capture: Capture::Waiting(0), ..default() };
        let seen: Vec<Page> = (0..3).map(|_| { m.turn_page(); m.page }).collect();
        assert_eq!((seen, m.capture), (vec![Page::Keys, Page::Pad, Page::General], Capture::Idle));
    }

    #[test]
    fn a_taken_key_asks_before_swapping() {
        let (mut m, mut s) = (SettingsMenu { open: true, ..default() }, Settings::DEFAULT);
        press(Click::Rebind(at("interact")), &mut m, &mut s);
        m.capture_key(KeyCode::KeyG, &mut s);
        assert_eq!(m.capture, Capture::Clash { action: at("interact"), key: KeyCode::KeyG, other: at("recipes") });
        assert_eq!(s, Settings::DEFAULT);
        assert!(m.notice().contains("Receitas"));
        press(Click::Swap, &mut m, &mut s);
        assert_eq!((s.keys.bound(at("interact")), s.keys.bound(at("recipes"))), (KeyCode::KeyG, KeyCode::KeyT));
        press(Click::ResetKeys, &mut m, &mut s);
        assert_eq!(s, Settings::DEFAULT);
    }

    #[test]
    fn capture_can_be_cancelled_and_refuses_reserved_keys() {
        let (mut m, mut s) = (SettingsMenu { open: true, ..default() }, Settings::DEFAULT);
        press(Click::Rebind(0), &mut m, &mut s);
        m.capture_key(KeyCode::F9, &mut s);
        assert_eq!(m.capture, Capture::Refused(0));
        m.capture_key(KeyCode::Escape, &mut s);
        assert_eq!(m.capture, Capture::Idle);
        press(Click::Rebind(0), &mut m, &mut s);
        press(Click::Cancel, &mut m, &mut s);
        assert_eq!((m.capture, s), (Capture::Idle, Settings::DEFAULT));
        press(Click::Rebind(0), &mut m, &mut s);
        press(Click::Rebind(0), &mut m, &mut s);
        assert_eq!(m.capture, Capture::Idle);
    }

    #[test]
    fn volume_buttons_stay_in_range_and_unmute() {
        let (mut m, mut s) = (SettingsMenu::default(), Settings { mute: true, ..Settings::DEFAULT });
        press(Click::Nudge(Volume::Music, true), &mut m, &mut s);
        assert_eq!((s.music, s.mute), (VOLUME_MAX, false));
        press(Click::Level(Volume::Effects, 1), &mut m, &mut s);
        press(Click::Nudge(Volume::Effects, false), &mut m, &mut s);
        press(Click::Nudge(Volume::Effects, false), &mut m, &mut s);
        assert_eq!(s.effects, 0);
    }

    #[test]
    fn general_reset_keeps_the_keys() {
        let (mut m, mut s) = (SettingsMenu::default(), Settings { shake: false, scale: 4, ..Settings::DEFAULT });
        s.keys.swap(0, KeyCode::ArrowUp);
        press(Click::ResetGeneral, &mut m, &mut s);
        assert_eq!(s, Settings { keys: s.keys, ..Settings::DEFAULT });
        assert_eq!(s.keys.bound(0), KeyCode::ArrowUp);
    }
}
