use bevy::input::keyboard::KeyboardInput;
use bevy::input::ButtonState as KeyState;
use bevy::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use super::setup::*;
use crate::net::plugin::{Net, NetStatus};
use crate::ui::theme;

static READY: AtomicBool = AtomicBool::new(false);

pub fn ready() -> bool {
    !super::on() || READY.load(Ordering::Relaxed)
}

const FIELDS: [(&str, &str); 5] = [
    ("Canal do TikTok (live vertical)", "@seu_canal ou o link da live"),
    ("Canal da Twitch (live horizontal)", "nome do canal ou twitch.tv/..."),
    ("Canal do YouTube (live horizontal)", "@seu_canal ou o link da live"),
    ("Canal do Kick (live horizontal)", "nome do canal ou kick.com/..."),
    ("Servidor SpacetimeDB", DEFAULT_SERVER),
];

static WIDE: AtomicBool = AtomicBool::new(false);

pub fn wide() -> bool {
    WIDE.load(Ordering::Relaxed)
}

#[derive(Resource)]
pub struct AdminPage {
    pub setup: LiveSetup,
    pub focus: usize,
    pub sent: bool,
    pub error: Option<String>,
}

#[derive(Resource, Default)]
pub struct Bridge {
    pub args: Option<Vec<String>>,
    pub started: bool,
    pub lines: Arc<Mutex<Vec<String>>>,
    #[cfg(not(target_arch = "wasm32"))]
    child: Option<(std::process::Child, Option<std::process::ChildStdin>)>,
}

impl Bridge {
    pub fn last(&self) -> Option<String> {
        self.lines.lock().ok()?.last().cloned()
    }
}

#[derive(Component)]
struct AdminRoot;

#[derive(Component)]
struct FieldBox(usize);

#[derive(Component)]
struct FieldText(usize);

#[derive(Component)]
struct FakeToggle;

#[derive(Component)]
struct FakeMark;

#[derive(Component)]
struct EnterButton;

#[derive(Component)]
struct AdminStatus;

fn field(setup: &mut LiveSetup, i: usize) -> &mut String {
    match i {
        0 => &mut setup.channel,
        1 => &mut setup.twitch,
        2 => &mut setup.youtube,
        3 => &mut setup.kick,
        _ => &mut setup.server,
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn setup_path() -> std::path::PathBuf {
    crate::paths::home().join(".idlebot_live_setup.json")
}

fn load_setup() -> LiveSetup {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(s) = std::fs::read_to_string(setup_path()).ok().and_then(|t| serde_json::from_str(&t).ok()) {
        return s;
    }
    LiveSetup::default()
}

fn save_setup(_s: &LiveSetup) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(text) = serde_json::to_string_pretty(_s) {
        let _ = std::fs::write(setup_path(), text);
    }
}

pub fn first_empty(s: &LiveSetup) -> usize {
    let any = s.fake || !s.channel.is_empty() || !s.twitch.is_empty() || !s.youtube.is_empty() || !s.kick.is_empty();
    if !any {
        0
    } else if s.server.is_empty() {
        4
    } else {
        0
    }
}

pub fn register(app: &mut App) {
    let mut setup = load_setup();
    if let Ok(s) = std::env::var("IDLEBOT_SERVER") {
        setup.server = s;
    }
    if std::env::var("IDLEBOT_LIVE_WIDE").is_ok_and(|v| !v.is_empty() && v != "0") {
        setup.wide = true;
    }
    WIDE.store(setup.is_wide(), Ordering::Relaxed);
    let auto = std::env::var("IDLEBOT_AUTOLOGIN").ok();
    if auto.is_some() {
        setup.fake = setup.fake || setup.channel.is_empty() && setup.twitch.is_empty() && setup.youtube.is_empty() && setup.kick.is_empty();
    }
    let focus = first_empty(&setup);
    app.insert_resource(AdminPage { setup, focus, sent: false, error: None })
        .init_resource::<Bridge>()
        .add_systems(Startup, spawn_page)
        .add_systems(Update, (type_keys, click_page, show_page, start_bridge));
    if auto.is_some() {
        app.add_systems(PostStartup, |mut net: ResMut<Net>, mut page: ResMut<AdminPage>, mut bridge: ResMut<Bridge>| submit(&mut net, &mut page, &mut bridge));
    }
}

fn submit(net: &mut Net, page: &mut AdminPage, bridge: &mut Bridge) {
    let s = page.setup.cleaned();
    page.setup = s.clone();
    if let Some(p) = s.problem() {
        page.error = Some(p.to_string());
        page.focus = first_empty(&s);
        return;
    }
    page.error = None;
    save_setup(&s);
    WIDE.store(s.is_wide(), Ordering::Relaxed);
    crate::net::plugin::choose_server(s.server.clone());
    READY.store(true, Ordering::Relaxed);
    page.sent = true;
    bridge.args = Some(s.bridge_args(crate::net::plugin::MODULE_NAME));
    net.request_login(s.camera().to_string());
    if matches!(net.status, NetStatus::Disconnected | NetStatus::Error(_)) {
        net.status = NetStatus::Disconnected;
        net.connect();
    }
}

fn paste() -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        arboard::Clipboard::new().ok()?.get_text().ok()
    }
    #[cfg(target_arch = "wasm32")]
    None
}

fn type_keys(mut keys: MessageReader<KeyboardInput>, held: Res<ButtonInput<KeyCode>>, mut net: ResMut<Net>, mut page: ResMut<AdminPage>, mut bridge: ResMut<Bridge>) {
    if net.address.is_some() {
        keys.clear();
        return;
    }
    let command = held.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::SuperLeft, KeyCode::SuperRight]);
    let back = held.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    for e in keys.read() {
        if e.state != KeyState::Pressed {
            continue;
        }
        let i = page.focus;
        match e.key_code {
            KeyCode::Enter | KeyCode::NumpadEnter => submit(&mut net, &mut page, &mut bridge),
            KeyCode::Tab => page.focus = if back { (i + FIELDS.len() - 1) % FIELDS.len() } else { (i + 1) % FIELDS.len() },
            KeyCode::ArrowDown => page.focus = (i + 1).min(FIELDS.len() - 1),
            KeyCode::ArrowUp => page.focus = i.saturating_sub(1),
            KeyCode::Backspace if command => field(&mut page.setup, i).clear(),
            KeyCode::Backspace => {
                field(&mut page.setup, i).pop();
            }
            KeyCode::KeyV if command => {
                if let Some(t) = paste() {
                    field(&mut page.setup, i).push_str(t.trim());
                }
            }
            _ if command => {}
            _ => {
                if let Some(t) = &e.text {
                    let f = field(&mut page.setup, i);
                    t.chars().filter(|c| !c.is_control()).for_each(|c| f.push(c));
                }
            }
        }
    }
}

#[allow(clippy::type_complexity)]
fn click_page(
    fields: Query<(&Interaction, &FieldBox), Changed<Interaction>>,
    toggle: Query<&Interaction, (Changed<Interaction>, With<FakeToggle>)>,
    enter: Query<&Interaction, (Changed<Interaction>, With<EnterButton>)>,
    mut net: ResMut<Net>,
    mut page: ResMut<AdminPage>,
    mut bridge: ResMut<Bridge>,
) {
    for (i, f) in &fields {
        if *i == Interaction::Pressed {
            page.focus = f.0;
        }
    }
    if toggle.iter().any(|i| *i == Interaction::Pressed) {
        page.setup.fake = !page.setup.fake;
    }
    if enter.iter().any(|i| *i == Interaction::Pressed) {
        submit(&mut net, &mut page, &mut bridge);
    }
}

pub fn page_status(page: &AdminPage, net: &Net) -> (String, bool) {
    if let Some(e) = &page.error {
        return (e.clone(), true);
    }
    if !page.sent {
        return ("Tab troca de campo · Ctrl+V cola · Enter entra".to_string(), false);
    }
    match &net.status {
        NetStatus::Error(e) => (format!("Não conectou a {}: {e}", page.setup.server), true),
        NetStatus::Connected => match &net.notice {
            Some(n) => (n.clone(), true),
            None => ("Abrindo o mundo da live...".to_string(), false),
        },
        _ => (format!("Conectando a {}...", page.setup.server), false),
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show_page(
    time: Res<Time<Real>>,
    net: Res<Net>,
    page: Res<AdminPage>,
    mut root: Query<&mut Visibility, With<AdminRoot>>,
    mut texts: Query<(&FieldText, &mut Text, &mut TextColor), Without<AdminStatus>>,
    mut boxes: Query<(&FieldBox, &mut BorderColor)>,
    mut mark: Query<&mut Visibility, (With<FakeMark>, Without<AdminRoot>)>,
    mut status: Query<(&mut Text, &mut TextColor), (With<AdminStatus>, Without<FieldText>)>,
) {
    let Ok(mut vis) = root.single_mut() else { return };
    let inside = net.address.is_some();
    vis.set_if_neq(if inside { Visibility::Hidden } else { Visibility::Visible });
    if inside {
        return;
    }
    let blink = time.elapsed_secs() % 1.0 < 0.55;
    let mut s = page.setup.clone();
    for (t, mut text, mut color) in &mut texts {
        let value = field(&mut s, t.0).clone();
        let caret = if page.focus == t.0 && blink && !page.sent { "|" } else { "" };
        let shown = if value.is_empty() && page.focus != t.0 { FIELDS[t.0].1.to_string() } else { format!("{value}{caret}") };
        text.set_if_neq(Text::new(shown));
        color.set_if_neq(TextColor(if value.is_empty() { theme::TEXT_MUTED } else { theme::TEXT_TITLE }));
    }
    for (b, mut border) in &mut boxes {
        let want = BorderColor::all(if b.0 == page.focus { theme::GOLD_BRIGHT } else { theme::GOLD.with_alpha(0.35) });
        border.set_if_neq(want);
    }
    if let Ok(mut v) = mark.single_mut() {
        v.set_if_neq(if page.setup.fake { Visibility::Inherited } else { Visibility::Hidden });
    }
    if let Ok((mut t, mut c)) = status.single_mut() {
        let (line, bad) = page_status(&page, &net);
        t.set_if_neq(Text::new(line));
        c.set_if_neq(TextColor(if bad { theme::BAD } else { theme::TEXT_MUTED }));
    }
}

fn spawn_page(mut commands: Commands) {
    let well = |i: usize| {
        (
            FieldBox(i),
            Interaction::default(),
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_3 + 2.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                ..default()
            },
            theme::vgrad(theme::WELL_TOP, theme::WELL_BOTTOM),
            BorderColor::all(theme::GOLD.with_alpha(0.35)),
        )
    };
    commands
        .spawn((
            AdminRoot,
            Name::new("live-admin"),
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            theme::vgrad(Color::srgb(0.07, 0.05, 0.04), Color::srgb(0.02, 0.015, 0.01)),
            GlobalZIndex(900),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(520.0),
                    max_width: Val::Percent(92.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(theme::SPACE_4),
                    padding: UiRect::all(Val::Px(28.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_LG)),
                    ..default()
                },
                theme::surface(),
            ))
            .with_children(|card| {
                card.spawn(Node { column_gap: Val::Px(theme::SPACE_4), align_items: AlignItems::Center, ..default() }).with_children(|top| {
                    top.spawn((
                        Node { padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_2)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_LG)), ..default() },
                        BackgroundColor(super::LIVE_RED),
                        children![theme::text("● AO VIVO", theme::FONT_TITLE, theme::TEXT_ON_ACCENT)],
                    ));
                    top.spawn(theme::text("Live do IdleBot", theme::FONT_DISPLAY, theme::TEXT_GOLD));
                });
                card.spawn(theme::text("A live roda sozinha: quem comentar vira um personagem e a câmera mostra todos. Com TikTok a janela fica em pé; só Twitch, YouTube e Kick, deitada (1920×1080).", theme::FONT_HEADING, theme::TEXT_BODY));
                for (i, (label, _)) in FIELDS.iter().enumerate() {
                    card.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2), ..default() }).with_children(|col| {
                        col.spawn(theme::text(*label, theme::FONT_LABEL, theme::TEXT_MUTED));
                        col.spawn(well(i)).with_child((FieldText(i), theme::text("", theme::FONT_TITLE, theme::TEXT_TITLE)));
                    });
                }
                card.spawn((FakeToggle, Interaction::default(), Node { padding: UiRect::vertical(Val::Px(theme::SPACE_2)), column_gap: Val::Px(theme::SPACE_4), align_items: AlignItems::Center, ..default() }))
                    .with_children(|row| {
                        row.spawn((
                            Node { width: Val::Px(20.0), height: Val::Px(20.0), border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                            theme::vgrad(theme::WELL_TOP, theme::WELL_BOTTOM),
                            BorderColor::all(theme::GOLD.with_alpha(0.7)),
                        ))
                        .with_child((FakeMark, Node { width: Val::Px(11.0), height: Val::Px(11.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() }, BackgroundColor(theme::GOOD), Visibility::Hidden));
                        row.spawn(theme::text("Testar sem live (espectadores simulados)", theme::FONT_HEADING, theme::TEXT_BODY));
                    });
                card.spawn((EnterButton, Node { min_height: Val::Px(44.0), ..theme::button_node() }, theme::button_paint(theme::ButtonKind::Primary, true)))
                    .with_children(|b| {
                        b.spawn(theme::button_label("Entrar na live", theme::ButtonKind::Primary, true)).insert(theme::font(theme::FONT_TITLE));
                    });
                card.spawn((AdminStatus, theme::text("", theme::FONT_BODY, theme::TEXT_MUTED)));
            });
        });
}

fn start_bridge(net: Res<Net>, mut bridge: ResMut<Bridge>) {
    if bridge.started || net.address.is_none() {
        return;
    }
    let Some(args) = bridge.args.clone() else { return };
    bridge.started = true;
    #[cfg(not(target_arch = "wasm32"))]
    launch(&mut bridge, args);
    #[cfg(target_arch = "wasm32")]
    let _ = args;
}

#[cfg(not(target_arch = "wasm32"))]
fn launch(bridge: &mut Bridge, args: Vec<String>) {
    use std::io::BufRead;
    use std::process::{Command, Stdio};
    let beside = crate::paths::exe_dir().map(|d| d.join(bridge_name(cfg!(windows))));
    let mut scripts = vec![std::path::PathBuf::from("live/bridge.ts")];
    scripts.push(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../live/bridge.ts"));
    let say = |lines: &Arc<Mutex<Vec<String>>>, s: String| {
        if let Ok(mut l) = lines.lock() {
            l.push(s);
            let extra = l.len().saturating_sub(20);
            l.drain(..extra);
        }
    };
    let mut cmd = match pick_bridge(beside, &scripts) {
        Some(BridgeRun::Program(p)) => Command::new(p),
        Some(BridgeRun::Script(s)) => {
            let mut c = Command::new("bun");
            c.arg(s);
            c
        }
        None => {
            say(&bridge.lines, format!("Não achei {} ao lado do jogo", bridge_name(cfg!(windows))));
            return;
        }
    };
    cmd.args(&args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    match cmd.spawn() {
        Ok(mut child) => {
            for out in [child.stdout.take().map(|o| Box::new(o) as Box<dyn std::io::Read + Send>), child.stderr.take().map(|o| Box::new(o) as Box<dyn std::io::Read + Send>)].into_iter().flatten() {
                let lines = bridge.lines.clone();
                std::thread::spawn(move || {
                    for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                        info!("BRIDGE {line}");
                        if let Some(s) = status_line(&line) {
                            say(&lines, s);
                        }
                    }
                });
            }
            say(&bridge.lines, "Ligando a leitura do chat...".to_string());
            let stdin = child.stdin.take();
            bridge.child = Some((child, stdin));
        }
        Err(e) => say(&bridge.lines, format!("A ponte do chat não abriu: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cursor_starts_on_the_first_missing_field() {
        let mut s = LiveSetup::default();
        assert_eq!(first_empty(&s), 0);
        s.channel = "a".into();
        assert_eq!(first_empty(&s), 0);
        s.server.clear();
        assert_eq!(first_empty(&s), 4);
        s.fake = true;
        s.channel.clear();
        assert_eq!(first_empty(&s), 4);
        s.fake = false;
        s.kick = "b".into();
        assert_eq!(first_empty(&s), 4);
    }

    #[test]
    fn each_field_edits_its_own_setting() {
        let mut s = LiveSetup::default();
        field(&mut s, 0).push('a');
        field(&mut s, 1).push('t');
        field(&mut s, 2).push('y');
        field(&mut s, 3).push('k');
        field(&mut s, 4).clear();
        assert_eq!((s.channel.as_str(), s.twitch.as_str(), s.youtube.as_str(), s.kick.as_str(), s.server.as_str()), ("a", "t", "y", "k", ""));
    }
}
