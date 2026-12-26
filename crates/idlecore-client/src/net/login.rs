use bevy::prelude::*;
use bevy::ui_widgets::Button;
use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use super::plugin::{LoginMode, Net, NetStatus, load_last_username};

#[derive(Component)]
pub struct LoginPageRoot;

#[derive(Component)]
pub struct LoginNameText;

#[derive(Component)]
pub struct LoginStatusText;

#[derive(Component)]
pub struct LoginButton;

#[derive(Component)]
pub struct LoginNameField;

#[derive(Component)]
pub struct LoginNamePart;

#[derive(Component)]
struct Scene;

#[derive(Component)]
struct Logo;

#[derive(Component)]
struct LoginCard;

const PLACEHOLDER: &str = "Digite seu nome";
const SCENE: Vec2 = Vec2::new(640.0, 360.0);
const SCENE_FRAMES: usize = 4;
const SCENE_FPS: f32 = 6.0;
const LOGO: Vec2 = Vec2::new(59.0, 15.0);
const SHORT: f32 = 520.0;

pub fn scene_frame(secs: f32) -> Rect {
    let n = (secs.max(0.0) * SCENE_FPS) as usize % SCENE_FRAMES;
    let top = Vec2::new(0.0, SCENE.y * n as f32);
    Rect::from_corners(top, top + SCENE)
}

pub fn scene_size(window: Vec2) -> Vec2 {
    let cover = (window.x / SCENE.x).max(window.y / SCENE.y);
    SCENE * ((cover * 2.0).ceil() / 2.0).max(1.0)
}

pub fn name_line(typed: &str, secs: f32) -> (String, bool) {
    let caret = if secs % 1.0 < 0.55 { "|" } else { "" };
    if typed.is_empty() { (PLACEHOLDER.to_string(), false) } else { (format!("{typed}{caret}"), true) }
}

fn scene_motion(
    time: Res<Time<Real>>,
    net: Res<Net>,
    windows: Query<&Window>,
    mut scene: Query<(&mut Node, &mut ImageNode), (With<Scene>, Without<Logo>, Without<LoginCard>)>,
    mut logo: Query<&mut Node, (With<Logo>, Without<LoginCard>)>,
    mut card: Query<&mut Node, With<LoginCard>>,
) {
    if net.address.is_some() {
        return;
    }
    let (Ok(w), Ok((mut node, mut image))) = (windows.single(), scene.single_mut()) else { return };
    let view = Vec2::new(w.width(), w.height()) / crate::settings::ui_scale();
    let size = scene_size(view);
    let place = (Val::Px(size.x), Val::Px(size.y), Val::Px((view.x - size.x) / 2.0), Val::Px((view.y - size.y) / 2.0));
    if (node.width, node.height, node.left, node.top) != place {
        (node.width, node.height, node.left, node.top) = place;
    }
    let rect = Some(scene_frame(time.elapsed_secs()));
    if image.rect != rect {
        image.rect = rect;
    }
    let short = view.y < SHORT;
    let logo_size = LOGO * if short { 4.0 } else { (view.x * 0.8 / LOGO.x).floor().clamp(4.0, 8.0) };
    if let Ok(mut n) = logo.single_mut() {
        let want = Node { width: Val::Px(logo_size.x), height: Val::Px(logo_size.y), margin: UiRect::bottom(Val::Px(if short { 10.0 } else { 34.0 })), flex_shrink: 0.0, ..default() };
        n.set_if_neq(want);
    }
    if let Ok(mut n) = card.single_mut() {
        let (width, pad, gap) = (Val::Px(380.0_f32.min(view.x - 24.0)), UiRect::axes(Val::Px(if short { 22.0 } else { 30.0 }), Val::Px(if short { 14.0 } else { 24.0 })), Val::Px(if short { 9.0 } else { 14.0 }));
        if (n.width, n.padding, n.row_gap) != (width, pad, gap) {
            (n.width, n.padding, n.row_gap) = (width, pad, gap);
        }
    }
}

#[derive(Resource, Default)]
pub struct LoginPage {
    pub buffer: String,
}

const MAX_NAME: usize = 20;

impl LoginPage {
    pub fn push(&mut self, c: char) {
        if (c.is_alphanumeric() || c == '_') && self.buffer.chars().count() < MAX_NAME {
            self.buffer.push(c);
        }
    }
}

pub fn button_text(mode: LoginMode) -> &'static str {
    match mode {
        LoginMode::Steam => "Entrar com a Steam",
        LoginMode::FirstName => "Começar a aventura",
        _ => "Entrar no mundo",
    }
}

pub fn wants_name(mode: LoginMode) -> bool {
    mode != LoginMode::Steam
}

pub fn status_text(mode: LoginMode, status: &NetStatus, pending: Option<&str>, notice: Option<&str>) -> String {
    match (status, mode) {
        (NetStatus::Error(e), _) => format!("Problema de conexão, tentando de novo ({e})"),
        (NetStatus::Connected, LoginMode::Wait) => "Conectado. Preparando o login...".to_string(),
        (NetStatus::Connected, _) => match (notice, pending, mode) {
            (Some(n), _, _) => n.to_string(),
            (_, Some(name), _) => format!("Entrando como {name}..."),
            (_, _, LoginMode::Steam) => "Sua conta Steam guarda o seu personagem".to_string(),
            _ if crate::touch::is_touch_device() => "Conectado. Escreva seu nome e toque em Entrar".to_string(),
            _ => "Conectado. Digite um nome e aperte Enter".to_string(),
        },
        _ => "Conectando ao servidor...".to_string(),
    }
}

fn submit(net: &mut Net, page: &mut LoginPage) {
    match net.login_mode() {
        LoginMode::Steam => net.begin_steam(),
        LoginMode::FirstName => net.send_ticket(&page.buffer.clone()),
        _ => net.request_login(std::mem::take(&mut page.buffer)),
    }
}

pub struct LoginPlugin;

impl Plugin for LoginPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoginPage>()
            .add_systems(Startup, (spawn_login_page, load_saved_username))
            .add_systems(Update, (
                login_page_input,
                login_page_button,
                login_page_sync,
                scene_motion,
            ));
        #[cfg(not(target_arch = "wasm32"))]
        app.add_systems(Startup, dev_autologin.after(load_saved_username));
        #[cfg(target_arch = "wasm32")]
        {
            app.init_resource::<wasm_login::LoginInputBridge>()
                .add_systems(Startup, wasm_login::spawn_html_input)
                .add_systems(Update, wasm_login::sync_html_input);
        }
    }
}

fn load_saved_username(mut page: ResMut<LoginPage>) {
    if let Some(username) = load_last_username() {
        page.buffer = username;
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn dev_autologin(mut net: ResMut<Net>) {
    if crate::stream::on() {
        return;
    }
    if let Ok(name) = std::env::var("IDLEBOT_AUTOLOGIN") {
        net.request_login(name);
    }
}

fn spawn_login_page(mut commands: Commands, asset_server: Res<AssetServer>) {
    use crate::ui::panel;
    use crate::ui::theme;
    let font: Handle<Font> = crate::ui::panel::ui_font();
    let tf = |size: f32| TextFont { font: FontSource::Handle(font.clone()), font_size: size.into(), ..default() };
    commands
        .spawn((
            Name::new("login-page"),
            LoginPageRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.07, 0.06, 0.12)),
            GlobalZIndex(40),
        ))
        .with_children(|parent| {
            parent.spawn((
                Scene,
                Node { position_type: PositionType::Absolute, ..default() },
                ImageNode { image: asset_server.load("models/cf/UI/Scene.png"), rect: Some(scene_frame(0.0)), ..default() },
                Pickable::IGNORE,
            ));
            parent.spawn((
                Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                theme::vgrad(Color::srgba(0.03, 0.02, 0.06, 0.0), Color::srgba(0.03, 0.02, 0.04, 0.45)),
                Pickable::IGNORE,
            ));
            parent.spawn((Logo, Node { flex_shrink: 0.0, ..default() }, ImageNode { image: asset_server.load("models/cf/UI/Logo.png"), ..default() }, Pickable::IGNORE));
            parent
                .spawn((
                    LoginCard,
                    Node {
                        width: Val::Px(380.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(theme::SPACE_4),
                        padding: UiRect::axes(Val::Px(30.0), Val::Px(24.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(panel::FRAME_RADIUS)),
                        ..default()
                    },
                    theme::surface(),
                ))
                .with_children(|card| {
                    card.spawn(theme::inner_rim(4.0, panel::FRAME_RADIUS - 4.0));
                    card.spawn((Text::new("A corrupção acordou. Descubra quem respondeu ao chamado."), tf(15.0), TextColor(panel::BODY_TEXT), theme::shadow(), TextLayout::new(Justify::Center, bevy::text::LineBreak::WordBoundary)));
                    card.spawn((
                        LoginNamePart,
                        Text::new("Nome do aventureiro"),
                        tf(theme::FONT_LABEL),
                        TextColor(panel::MUTED_TEXT),
                        Node { align_self: AlignSelf::Start, margin: UiRect::new(Val::ZERO, Val::ZERO, Val::Px(theme::SPACE_3), Val::Px(-6.0)), ..default() },
                    ));
                    card.spawn((
                        Button,
                        Interaction::default(),
                        LoginNameField,
                        LoginNamePart,
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(11.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(panel::ROW_RADIUS)),
                            ..default()
                        },
                        theme::vgrad(Color::srgba(0.0, 0.0, 0.0, 0.85), Color::srgba(0.07, 0.05, 0.04, 0.95)),
                        BorderColor::all(theme::GOLD.with_alpha(0.7)),
                        theme::glow(theme::GOLD.with_alpha(0.18), 0.0, 8.0),
                    ))
                    .with_child((Text::new(PLACEHOLDER), tf(18.0), TextColor(panel::HEAD_TEXT), LoginNameText));
                    card.spawn((
                        Interaction::default(),
                        LoginButton,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(46.0),
                            margin: UiRect::top(Val::Px(theme::SPACE_1)),
                            ..theme::button_node()
                        },
                        theme::button_paint(theme::ButtonKind::Primary, true),
                    ))
                    .with_child((theme::ThemedButtonLabel, Text::new("Entrar no mundo"), tf(17.0), TextColor(theme::TEXT_ON_ACCENT), theme::shadow()));
                    card.spawn((Text::new("conectando..."), tf(theme::FONT_LABEL), TextColor(panel::MUTED_TEXT), LoginStatusText));
                });
        });
}

fn login_page_input(
    mut keys: MessageReader<KeyboardInput>,
    mut net: ResMut<Net>,
    mut page: ResMut<LoginPage>,
) {
    if net.address.is_some() || crate::stream::on() {
        keys.clear();
        return;
    }
    for event in keys.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }
        match event.key_code {
            KeyCode::Enter | KeyCode::NumpadEnter => {
                submit(&mut net, &mut page);
            }
            KeyCode::Backspace => {
                page.buffer.pop();
            }
            KeyCode::Escape => page.buffer.clear(),
            _ => {
                if let Some(text) = &event.text {
                    text.chars().for_each(|c| page.push(c));
                }
            }
        }
    }
}

fn login_page_button(
    interactions: Query<(&Interaction, &LoginButton), Changed<Interaction>>,
    mut net: ResMut<Net>,
    mut page: ResMut<LoginPage>,
) {
    for (interaction, _) in &interactions {
        if *interaction == Interaction::Pressed {
            submit(&mut net, &mut page);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn login_page_sync(
    time: Res<Time<Real>>,
    mut name_color: Query<&mut TextColor, With<LoginNameText>>,
    net: Res<Net>,
    page: Res<LoginPage>,
    mut root_q: Query<&mut Visibility, With<LoginPageRoot>>,
    mut name_q: Query<&mut Text, (With<LoginNameText>, Without<LoginStatusText>)>,
    mut status_q: Query<&mut Text, (With<LoginStatusText>, Without<LoginNameText>)>,
    mut parts: Query<&mut Node, With<LoginNamePart>>,
    button: Query<&Children, With<LoginButton>>,
    mut labels: Query<&mut Text, (Without<LoginNameText>, Without<LoginStatusText>)>,
) {
    let Ok(mut vis) = root_q.single_mut() else { return };
    let logged_in = net.address.is_some() || crate::stream::on();
    vis.set_if_neq(if logged_in { Visibility::Hidden } else { Visibility::Visible });
    if logged_in {
        return;
    }
    let mode = net.login_mode();
    let show = if wants_name(mode) { Display::Flex } else { Display::None };
    for mut n in &mut parts {
        if n.display != show {
            n.display = show;
        }
    }
    for child in button.iter().flatten() {
        if let Ok(mut t) = labels.get_mut(*child) {
            t.set_if_neq(Text::new(button_text(mode)));
        }
    }
    if let Ok(mut t) = name_q.single_mut() {
        let (want, typed) = name_line(&page.buffer, time.elapsed_secs());
        t.set_if_neq(Text(want));
        if let Ok(mut c) = name_color.single_mut() {
            c.set_if_neq(TextColor(if typed { crate::ui::panel::HEAD_TEXT } else { crate::ui::theme::TEXT_MUTED }));
        }
    }
    let status = status_text(mode, &net.status, net.pending_name.as_deref(), net.notice.as_deref());
    if let Ok(mut t) = status_q.single_mut() {
        t.set_if_neq(Text(status));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scene_always_covers_the_window() {
        for w in [Vec2::new(1280.0, 720.0), Vec2::new(844.0, 390.0), Vec2::new(390.0, 844.0), Vec2::new(2560.0, 1080.0)] {
            let s = scene_size(w);
            assert!(s.x >= w.x && s.y >= w.y && (s.x / SCENE.x * 2.0).fract() == 0.0, "{w} {s}");
        }
        assert_eq!(scene_size(Vec2::new(1280.0, 720.0)), SCENE * 2.0);
    }

    #[test]
    fn the_fire_loops_through_every_frame() {
        let tops: Vec<f32> = (0..=SCENE_FRAMES).map(|n| scene_frame((n as f32 + 0.5) / SCENE_FPS).min.y).collect();
        assert_eq!(tops, [0.0, 360.0, 720.0, 1080.0, 0.0]);
    }

    #[test]
    fn an_empty_name_shows_a_quiet_hint() {
        assert_eq!(name_line("", 0.0), (PLACEHOLDER.to_string(), false));
        assert_eq!(name_line("ana", 0.1), ("ana|".to_string(), true));
        assert_eq!(name_line("ana", 0.8).0, "ana");
    }

    #[test]
    fn login_page_defaults() {
        let page = LoginPage::default();
        assert!(page.buffer.is_empty());
    }

    #[test]
    fn steam_players_type_a_name_only_the_first_time() {
        assert!(!wants_name(LoginMode::Steam) && wants_name(LoginMode::FirstName) && wants_name(LoginMode::Name));
        assert!(button_text(LoginMode::Steam).contains("Steam"));
        let on = NetStatus::Connected;
        assert_eq!(status_text(LoginMode::FirstName, &on, None, Some("O nome ana já está em uso")), "O nome ana já está em uso");
        assert!(status_text(LoginMode::Name, &on, Some("ana"), None).contains("ana"));
        assert!(status_text(LoginMode::Wait, &NetStatus::Connecting, None, None).starts_with("Conectando"));
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) mod wasm_login {
    use super::*;
    use std::sync::{Arc, Mutex};
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::{Event, HtmlInputElement, KeyboardEvent};

    #[derive(Resource)]
    pub struct LoginInputBridge {
        pub inner: Arc<Mutex<Bridge>>,
    }

    impl Default for LoginInputBridge {
        fn default() -> Self {
            Self {
                inner: Arc::new(Mutex::new(Bridge::default())),
            }
        }
    }

    pub struct Bridge {
        pub value: String,
        pub submit: bool,
    }

    impl Default for Bridge {
        fn default() -> Self {
            Self {
                value: String::new(),
                submit: false,
            }
        }
    }

    const INPUT_ID: &str = "idlebot-login-input";

    pub fn spawn_html_input(bridge: Res<LoginInputBridge>) {
        build_input(INPUT_ID, bridge.inner.clone());
    }

    pub fn build_input(id: &str, shared: Arc<Mutex<Bridge>>) -> Option<HtmlInputElement> {
        let document = web_sys::window()?.document()?;
        let input = document.create_element("input").ok()?.dyn_into::<HtmlInputElement>().ok()?;
        input.set_id(id);
        input.set_attribute("type", "text").unwrap();
        input.set_attribute("inputmode", "text").unwrap();
        input.set_attribute("autocapitalize", "none").unwrap();
        input.set_attribute("autocomplete", "off").unwrap();
        input.set_attribute("enterkeyhint", "go").unwrap();
        let style = input.style();
        let _ = style.set_property("position", "absolute");
        let _ = style.set_property("left", "50%");
        let _ = style.set_property("top", "50%");
        let _ = style.set_property("transform", "translate(-50%, -120px)");
        let _ = style.set_property("width", "280px");
        let _ = style.set_property("font-size", "18px");
        let _ = style.set_property("padding", "10px 16px");
        let _ = style.set_property("border-radius", "4px");
        let _ = style.set_property("opacity", "0");
        let _ = style.set_property("pointer-events", "none");
        let _ = style.set_property("z-index", "10");
        if let Some(body) = document.body() {
            let _ = body.append_child(&input);
        }

        let b = shared.clone();
        let b_submit = shared;
        let input_val = input.clone();
        let on_input = Closure::wrap(Box::new(move |_e: Event| {
            b.lock().unwrap().value = input_val.value();
        }) as Box<dyn FnMut(Event)>);
        let _ = input.add_event_listener_with_callback("input", on_input.as_ref().unchecked_ref());
        on_input.forget();

        let input_for_key = input.clone();
        let on_key = Closure::wrap(Box::new(move |e: KeyboardEvent| {
            if e.key() == "Enter" {
                b_submit.lock().unwrap().submit = true;
                let _ = input_for_key.blur();
            }
            e.stop_propagation();
        }) as Box<dyn FnMut(KeyboardEvent)>);
        let _ = input.add_event_listener_with_callback("keydown", on_key.as_ref().unchecked_ref());
        on_key.forget();
        Some(input)
    }

    pub fn sync_html_input(
        bridge: Res<LoginInputBridge>,
        mut page: ResMut<LoginPage>,
        mut net: ResMut<Net>,
        name_field_q: Query<&Interaction, With<LoginNameField>>,
        mut seen: Local<String>,
    ) {
        if net.address.is_some() {
            let _ = hide_html_input();
            return;
        }
        for i in &name_field_q {
            if *i == Interaction::Pressed && !crate::pad::active() {
                let Some(window) = web_sys::window() else { break };
                let Some(document) = window.document() else { break };
                let Some(el) = document.get_element_by_id(INPUT_ID) else { break };
                let Ok(input) = el.dyn_into::<HtmlInputElement>() else { break };
                let style = input.style();
                let _ = style.set_property("pointer-events", "auto");
                let _ = style.set_property("opacity", "1");
                input.set_value(&page.buffer);
                seen.clone_from(&page.buffer);
                bridge.inner.lock().unwrap().value.clone_from(&page.buffer);
                let _ = input.focus();
            }
        }

        let mut b = bridge.inner.lock().unwrap();
        if b.value != *seen {
            *seen = b.value.clone();
            page.buffer = b.value.clone();
        }
        if b.submit {
            b.submit = false;
            b.value = String::new();
            seen.clear();
            let _ = hide_html_input();
            submit(&mut net, &mut page);
        }
    }

    fn hide_html_input() -> Result<(), ()> {
        let window = web_sys::window().ok_or(())?;
        let document = window.document().ok_or(())?;
        let el = document.get_element_by_id(INPUT_ID).ok_or(())?;
        let input = el.dyn_into::<HtmlInputElement>().map_err(|_| ())?;
        let style = input.style();
        let _ = style.set_property("pointer-events", "none");
        let _ = style.set_property("opacity", "0");
        let _ = input.blur();
        Ok(())
    }
}
