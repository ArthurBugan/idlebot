use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use bevy::ui::{UiGlobalTransform, UiSystems};

use crate::inventory::{HotbarSlot, Inventory, ItemIcons, HOTBAR_BASE};
use crate::skills_ui::Tone;
use crate::ui::panel::{CommandPanel, Tab};
use crate::plugins::camera::{globe_fit_zoom, push_map, CameraZoom, MapPan};
use crate::ui::theme;
use crate::world_map::SHOW_BELOW_ZOOM;
use idlecore_core::skills::Slot;

const STICK_RADIUS: f32 = 62.0;
const STICK_REST: Vec2 = Vec2::new(108.0, 104.0);
const SPRINT_PULL: f32 = 1.35;
const DEAD_ZONE: f32 = 0.18;
const DRAG_PX: f32 = 12.0;
const HOLD_SECS: f64 = 0.45;
const AIM_TILES: f32 = 1.6;

#[derive(Resource, Default)]
pub struct TouchControls {
    pub move_vec: Vec2,
    pub sprint: bool,
    pub keys: HashSet<KeyCode>,
    pub tap: Option<KeyCode>,
    pub aim: Option<f32>,
    pub zoom_in: bool,
    pub zoom_out: bool,
    pub menu: bool,
    pub map_tap: Option<Vec2>,
}

#[derive(Component)]
struct TouchRoot;

#[derive(Component)]
struct StickBase;

#[derive(Component)]
struct StickKnob;

#[derive(Component)]
struct FightButton;

#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum TouchButton {
    Attack,
    Dodge,
    Skill(Slot),
    Interact,
    Bag,
    Home,
    Talk,
    Map,
}

impl TouchButton {
    fn key(self) -> Option<KeyCode> {
        Some(match self {
            Self::Attack => KeyCode::KeyF,
            Self::Dodge => KeyCode::Space,
            Self::Skill(Slot::Q) => KeyCode::KeyQ,
            Self::Skill(Slot::E) => KeyCode::KeyE,
            Self::Skill(Slot::R) => KeyCode::KeyR,
            Self::Interact => KeyCode::KeyT,
            Self::Bag => KeyCode::Tab,
            Self::Home => return None,
            Self::Talk => KeyCode::Enter,
            Self::Map => KeyCode::KeyM,
        })
    }

    fn aims(self) -> bool {
        matches!(self, Self::Attack | Self::Skill(_))
    }
}

#[derive(Component)]
struct SkillFace(Slot);

#[derive(Component)]
struct SkillVeil(Slot);

#[derive(Component)]
struct AttackFace;

#[derive(Clone, Copy)]
enum Finger {
    Stick(Vec2),
    Button(TouchButton),
    World(Vec2, f64),
    Free,
    Idle,
}

#[cfg(target_arch = "wasm32")]
pub fn is_touch_device() -> bool {
    static TOUCH: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *TOUCH.get_or_init(|| web_sys::window().map(|w| w.navigator().max_touch_points() > 0).unwrap_or(false))
}

#[cfg(all(not(target_arch = "wasm32"), not(test)))]
pub fn is_touch_device() -> bool {
    static TOUCH: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *TOUCH.get_or_init(|| std::env::var_os("IDLEBOT_TOUCH").is_some())
}

#[cfg(test)]
pub fn is_touch_device() -> bool {
    false
}

pub fn pull(start: Vec2, now: Vec2, radius: f32) -> (Vec2, bool) {
    let raw = (now - start) / radius;
    let len = raw.length();
    if len < DEAD_ZONE {
        return (Vec2::ZERO, false);
    }
    let dir = raw / len * len.min(1.0);
    (Vec2::new(dir.x, -dir.y), len >= SPRINT_PULL)
}

pub fn nearest_foe(me: Vec2, reach: f32, foes: impl Iterator<Item = Vec2>) -> Option<Vec2> {
    foes.filter(|f| f.distance(me) <= reach && f.distance(me) > 0.01).min_by(|a, b| a.distance_squared(me).total_cmp(&b.distance_squared(me)))
}

pub fn pinch(from: f32, now: f32) -> Option<bool> {
    let ratio = now / from;
    if ratio > 1.2 {
        Some(true)
    } else if ratio < 1.0 / 1.2 {
        Some(false)
    } else {
        None
    }
}

pub fn hint(text: &str) -> Option<String> {
    is_touch_device().then(|| touch_words(text))
}

fn touch_words(text: &str) -> String {
    const WORDS: &[(&str, &str)] = &[
        (crate::housing::BUILD_HINT, "Toque para colocar. Segure o dedo para remover e receber o material de volta."),
        (crate::housing::LAND_HINT, "Toque nos terrenos que você quer e depois em Comprar. Segure o dedo em um terreno seu e vazio para vender."),
        ("Clique num", "Toque num"),
        ("Clique em", "Toque em"),
        ("Fechar [B]", "Fechar"),
        ("aperte [T]", "toque em [Usar]"),
        ("Aperte [T]", "Toque em [Usar]"),
        ("[T]", "[Usar]"),
        ("[Espaço]", "[Esquivar]"),
        ("[F]", "[Atacar]"),
        ("[Tab]", "[Mochila]"),
        ("[I]", "[Mochila]"),
        ("[G]", "[Menu]"),
        ("[B]", "[Menu]"),
        ("[K]", "[Menu]"),
        ("[J]", "[Menu]"),
        ("[H]", "[Menu]"),
        ("[N]", "[Menu]"),
        ("[L]", "[Menu]"),
        ("[U]", "[Menu]"),
        ("[X]", "[Menu]"),
        ("[M]", "[Mapa]"),
        ("[Q]", "[1]"),
        ("[E]", "[2]"),
        ("[R]", "[especial]"),
        ("  [1–9]", ""),
    ];
    WORDS.iter().fold(text.to_string(), |t, (from, to)| t.replace(from, to))
}

pub fn mobile_scale(window: Vec2) -> f32 {
    (window.x / 900.0).min(window.y / 420.0).clamp(0.5, 2.0)
}

pub fn sideways(window: Vec2) -> bool {
    window.x >= window.y
}

pub struct TouchPlugin;

impl Plugin for TouchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TouchControls>();
        if !is_touch_device() {
            return;
        }
        app.add_systems(Startup, (spawn_touch_controls, spawn_turn_notice))
            .add_systems(PreUpdate, (map_fingers, read_fingers).chain().in_set(crate::pad::PadSet).after(bevy::input::InputSystems).before(UiSystems::Focus))
            .add_systems(PreUpdate, tap_on_release.after(UiSystems::Focus))
            .add_systems(Update, (drag_scroll, draw_stick, touch_visibility, touch_faces, turn_notice));
    }
}

const fn arc(step: i32) -> (f32, f32) {
    match step {
        0 => (184.0, 38.0),
        1 => (166.0, 108.0),
        2 => (108.0, 152.0),
        _ => (38.0, 164.0),
    }
}

fn spawn_touch_controls(mut commands: Commands) {
    let circle = |right: f32, bottom: f32, size: f32| Node {
        position_type: PositionType::Absolute,
        right: Val::Px(right - size / 2.0 + 12.0),
        bottom: Val::Px(bottom - size / 2.0 + 12.0),
        width: Val::Px(size),
        height: Val::Px(size),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border: UiRect::all(Val::Px(2.0)),
        border_radius: BorderRadius::all(Val::Percent(50.0)),
        overflow: Overflow::clip(),
        ..default()
    };
    let paint = |edge: Color| (theme::vgrad(Color::srgba(0.24, 0.17, 0.12, 0.82), Color::srgba(0.09, 0.06, 0.05, 0.86)), BorderColor::all(edge));
    let word = |text: &str, size: f32| (Text::new(text), TextFont { font: crate::ui::panel::ui_font().into(), font_size: size.into(), ..default() }, TextColor(theme::TEXT_TITLE), TextLayout::new(Justify::Center, bevy::text::LineBreak::WordBoundary), theme::shadow());
    commands
        .spawn((
            Name::new("touch-controls"),
            TouchRoot,
            Node { position_type: PositionType::Absolute, left: Val::ZERO, right: Val::ZERO, top: Val::ZERO, bottom: Val::ZERO, display: Display::None, ..default() },
            GlobalZIndex(6),
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            root.spawn((
                StickBase,
                Node { position_type: PositionType::Absolute, width: Val::Px(STICK_RADIUS * 2.0), height: Val::Px(STICK_RADIUS * 2.0), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Percent(50.0)), ..default() },
                BackgroundColor(Color::srgba(0.08, 0.06, 0.05, 0.38)),
                BorderColor::all(theme::GOLD.with_alpha(0.4)),
            ));
            root.spawn((
                StickKnob,
                Node { position_type: PositionType::Absolute, width: Val::Px(54.0), height: Val::Px(54.0), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Percent(50.0)), ..default() },
                paint(theme::GOLD.with_alpha(0.75)),
            ));
            root.spawn((TouchButton::Attack, FightButton, circle(56.0, 56.0, 104.0), paint(theme::GOLD_BRIGHT))).with_children(|b| {
                b.spawn((AttackFace, Node { width: Val::Px(58.0), height: Val::Px(58.0), ..default() }, ImageNode::default(), Visibility::Hidden));
            });
            let (x, y) = arc(0);
            root.spawn((TouchButton::Dodge, FightButton, circle(x - 24.0, y - 6.0, 60.0), paint(Color::srgb(0.55, 0.78, 1.0)))).with_child(word("Esquiva", 13.0));
            for (i, slot) in [Slot::Q, Slot::E, Slot::R].into_iter().enumerate() {
                let (x, y) = arc(i as i32 + 1);
                root.spawn((TouchButton::Skill(slot), FightButton, circle(x - 12.0, y, 60.0), paint(crate::skills_ui::slot_accent(slot)))).with_children(|b| {
                    b.spawn((SkillVeil(slot), Node { position_type: PositionType::Absolute, left: Val::ZERO, right: Val::ZERO, bottom: Val::ZERO, height: Val::Percent(0.0), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.62))));
                    b.spawn((SkillFace(slot), word("", 11.0)));
                });
            }
            root.spawn((TouchButton::Interact, FightButton, circle(44.0, 236.0, 62.0), paint(theme::GOOD))).with_child(word("Usar", 15.0));
            for (i, (button, text)) in [(TouchButton::Home, "Menu"), (TouchButton::Bag, "Bolsa"), (TouchButton::Talk, "Falar"), (TouchButton::Map, "Mapa")].into_iter().enumerate() {
                root.spawn((
                    button,
                    Node { position_type: PositionType::Absolute, right: Val::Px(14.0 + 66.0 * i as f32), top: Val::Px(10.0), width: Val::Px(58.0), height: Val::Px(40.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(10.0)), ..default() },
                    paint(theme::GOLD.with_alpha(0.6)),
                ))
                .with_child(word(text, 14.0));
            }
        });
}

#[derive(Component)]
struct TurnNotice;

fn spawn_turn_notice(mut commands: Commands, assets: Res<AssetServer>) {
    commands
        .spawn((
            TurnNotice,
            Node { position_type: PositionType::Absolute, left: Val::ZERO, right: Val::ZERO, top: Val::ZERO, bottom: Val::ZERO, flex_direction: FlexDirection::Column, row_gap: Val::Px(34.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, display: Display::None, ..default() },
            theme::vgrad(Color::srgb(0.10, 0.08, 0.20), Color::srgb(0.42, 0.20, 0.32)),
            GlobalZIndex(20_000),
        ))
        .with_children(|c| {
            c.spawn((Node { width: Val::Px(472.0), height: Val::Px(120.0), ..default() }, ImageNode { image: assets.load("models/cf/UI/Logo.png"), ..default() }));
            c.spawn((
                Node { width: Val::Px(210.0), height: Val::Px(120.0), border: UiRect::all(Val::Px(6.0)), border_radius: BorderRadius::all(Val::Px(20.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                BackgroundColor(Color::srgb(0.07, 0.05, 0.10)),
                BorderColor::all(theme::GOLD_BRIGHT),
            ))
            .with_child((Text::new("↻"), TextFont { font: crate::ui::panel::ui_font().into(), font_size: 60.0.into(), ..default() }, TextColor(theme::GOLD_BRIGHT)));
            c.spawn((Text::new("Vire o celular de lado\npara jogar"), TextFont { font: crate::ui::panel::ui_font().into(), font_size: 34.0.into(), ..default() }, TextColor(theme::TEXT_TITLE), TextLayout::new(Justify::Center, bevy::text::LineBreak::WordBoundary), Node { max_width: Val::Percent(80.0), ..default() }));
        });
}

fn turn_notice(windows: Query<&Window>, mut notice: Query<&mut Node, With<TurnNotice>>) {
    let (Ok(w), Ok(mut node)) = (windows.single(), notice.single_mut()) else { return };
    let want = if sideways(Vec2::new(w.width(), w.height())) { Display::None } else { Display::Flex };
    if node.display != want {
        node.display = want;
    }
}

type Boxes<'w, 's, T> = Query<'w, 's, (&'static T, &'static ComputedNode, &'static UiGlobalTransform, &'static InheritedVisibility)>;

fn covers(node: &ComputedNode, xf: &UiGlobalTransform, at: Vec2) -> bool {
    Rect::from_center_size(xf.translation, node.size).contains(at)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn read_fingers(
    time: Res<Time>,
    touches: Res<Touches>,
    mut windows: Query<&mut Window>,
    buttons: Boxes<TouchButton>,
    hotbar: Boxes<HotbarSlot>,
    widgets: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<Interaction>>,
    root: Query<&Node, With<TouchRoot>>,
    house: Res<crate::housing::HouseBuild>,
    me: Res<crate::player::PlayerTransform>,
    player: Query<&crate::player::ClientPlayer>,
    (mobs, rivals): (Query<&Transform, With<crate::net::td::TdMobMarker>>, Query<&Transform, With<crate::net::plugin::RemotePlayerMarker>>),
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    (mut panel, mut inv, mut out): (ResMut<CommandPanel>, ResMut<Inventory>, ResMut<TouchControls>),
    zoom: Res<CameraZoom>,
    (mut fingers, mut clicked, mut pinch_from): (Local<HashMap<u64, Finger>>, Local<Option<MouseButton>>, Local<Option<f32>>),
) {
    let Ok(mut window) = windows.single_mut() else { return };
    out.keys.clear();
    out.move_vec = Vec2::ZERO;
    out.sprint = false;
    if let Some(key) = out.tap.take() {
        out.keys.insert(key);
    }
    if let Some(button) = clicked.take() {
        mouse.release(button);
        window.bypass_change_detection().set_cursor_position(None);
    }
    if root.single().map_or(true, |n| n.display == Display::None) || zoom.scale < SHOW_BELOW_ZOOM {
        fingers.clear();
        return;
    }
    let (density, ui, now) = (window.scale_factor(), crate::settings::ui_scale(), time.elapsed_secs_f64());
    let rest = Vec2::new(STICK_REST.x * ui, window.height() - STICK_REST.y * ui);
    let foe_angle = || {
        let body = me.translation.truncate();
        let reach = (player.single().map_or(1, |p| p.weapon_def().range_hexes.max(1)) as f32 * AIM_TILES + 1.0) * idlecore_core::world_gen::WorldGenConfig::TILE_SIZE;
        let duel = crate::net::td::duel_ground(body);
        let foes = mobs.iter().chain(rivals.iter().filter(|_| duel)).map(|t| t.translation.truncate() + Vec2::Y * 1.6);
        nearest_foe(body, reach, foes).map(|f| (f - body).to_angle())
    };
    if crate::settings::live().hold_attack && fingers.values().any(|f| matches!(f, Finger::Button(TouchButton::Attack))) {
        out.aim = foe_angle();
    }
    for t in touches.iter_just_pressed() {
        let at = t.position();
        let px = at * density;
        let finger = if let Some((b, ..)) = buttons.iter().find(|(_, n, xf, v)| v.get() && covers(n, xf, px)) {
            if *b == TouchButton::Home {
                panel.open = true;
                panel.tab = Tab::Home;
            }
            if b.aims() {
                out.aim = foe_angle();
            }
            Finger::Button(*b)
        } else if let Some((slot, ..)) = hotbar.iter().find(|(_, n, xf, v)| v.get() && covers(n, xf, px)) {
            inv.active = slot.0;
            Finger::Idle
        } else if widgets.iter().any(|(n, xf, v)| v.get() && covers(n, xf, px)) {
            Finger::Idle
        } else if house.active && at.distance(rest) > STICK_RADIUS * 1.5 * ui {
            Finger::World(at, now)
        } else if at.x < window.width() * 0.42 && !fingers.values().any(|f| matches!(f, Finger::Stick(_))) {
            Finger::Stick(if at.distance(rest) < STICK_RADIUS * ui { rest } else { at })
        } else {
            Finger::Free
        };
        fingers.insert(t.id(), finger);
    }
    let open: Vec<Vec2> = fingers.iter().filter(|(_, f)| matches!(f, Finger::Free | Finger::World(..) | Finger::Stick(_))).filter_map(|(id, _)| touches.get_pressed(*id).map(|t| t.position())).collect();
    let pinching = open.len() == 2 && fingers.values().any(|f| !matches!(f, Finger::Stick(_) | Finger::Button(_)));
    if pinching {
        let gap = open[0].distance(open[1]).max(1.0);
        if let Some(closer) = pinch(*pinch_from.get_or_insert(gap), gap) {
            (out.zoom_in, out.zoom_out) = (closer, !closer);
            *pinch_from = Some(gap);
        }
        for f in fingers.values_mut() {
            if matches!(f, Finger::World(..)) {
                *f = Finger::Free;
            }
        }
    } else {
        *pinch_from = None;
    }
    let mut gone = Vec::new();
    let mut click = None;
    for (id, finger) in fingers.iter() {
        let live = touches.get_pressed(*id);
        let short = touches.just_pressed(*id);
        match (finger, live) {
            (Finger::Stick(start), Some(t)) if !pinching => {
                (out.move_vec, out.sprint) = pull(*start, t.position(), STICK_RADIUS * ui);
            }
            (Finger::Button(b), _) if live.is_some() || short => out.keys.extend(b.key()),
            (Finger::World(start, since), Some(t)) if now - since >= HOLD_SECS && t.position().distance(*start) < DRAG_PX * 2.0 => {
                click = Some((*start, MouseButton::Right));
                gone.push(*id);
            }
            (Finger::World(start, _), None) if !touches.just_canceled(*id) => click = Some((*start, MouseButton::Left)),
            _ => {}
        }
        if live.is_none() {
            gone.push(*id);
        }
    }
    for id in gone {
        fingers.remove(&id);
    }
    if let Some((at, button)) = click {
        window.bypass_change_detection().set_cursor_position(Some(at));
        mouse.press(button);
        *clicked = Some(button);
    }
}

const PINCH_POWER: f32 = 3.0;

pub fn pinched(zoom: f32, from: f32, now: f32, floor: f32) -> f32 {
    (zoom * (now / from.max(1.0)).clamp(0.5, 2.0).powf(PINCH_POWER)).clamp(floor, SHOW_BELOW_ZOOM * 2.5)
}

pub fn hold_point(center: (f64, f64), off: Vec2, before: f32, after: f32) -> (f64, f64) {
    let k = 1.0 / f64::from(before.max(1e-9)) - 1.0 / f64::from(after.max(1e-9));
    (center.0 + f64::from(off.x) * k, center.1 - f64::from(off.y) * k)
}

#[derive(Default)]
struct MapHand {
    on: Vec<u64>,
    dragged: bool,
    gap: Option<f32>,
    last: Option<Vec2>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn map_fingers(
    touches: Res<Touches>,
    windows: Query<&Window>,
    cameras: Query<&Transform, With<crate::plugins::camera::MainCam>>,
    widgets: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<Interaction>>,
    (menu, welcome): (Res<crate::settings::SettingsMenu>, Res<crate::welcome::Welcome>),
    mut zoom: ResMut<CameraZoom>,
    mut pan: ResMut<MapPan>,
    mut out: ResMut<TouchControls>,
    mut hand: Local<MapHand>,
) {
    let (Ok(window), Ok(camera)) = (windows.single(), cameras.single()) else { return };
    if zoom.scale >= SHOW_BELOW_ZOOM || menu.open || welcome.is_open() {
        *hand = MapHand::default();
        return;
    }
    for t in touches.iter_just_pressed() {
        if !widgets.iter().any(|(n, xf, v)| v.get() && covers(n, xf, t.position() * window.scale_factor())) {
            hand.on.push(t.id());
        }
    }
    let down: Vec<_> = hand.on.iter().filter_map(|id| touches.get_pressed(*id)).collect();
    let eye = camera.translation.truncate();
    let moved = down.iter().any(|t| t.position().distance(t.start_position()) > DRAG_PX);
    let several = down.len() > 1;
    match down[..] {
        [a] if hand.dragged || moved => {
            let from = if hand.dragged { a.position() } else { a.start_position() };
            let step = a.position() - hand.last.replace(a.position()).unwrap_or(from);
            if step != Vec2::ZERO {
                pan.center = None;
                push_map(&mut pan, eye, step, zoom.scale);
            }
            hand.gap = None;
        }
        [a, b, ..] => {
            hand.last = None;
            let gap = a.position().distance(b.position()).max(1.0);
            let from = hand.gap.replace(gap).unwrap_or(gap);
            let next = pinched(zoom.scale, from, gap, globe_fit_zoom(window.width(), window.height()));
            if next != zoom.scale {
                let center = idlecore_core::grid::local_to_global(eye.x, eye.y);
                let off = (a.position() + b.position()) * 0.5 - Vec2::new(window.width(), window.height()) * 0.5;
                *pan = MapPan { center: Some(hold_point(center, off, zoom.scale, next)), anchor_zoom: next, gliding: false };
                zoom.scale = next;
            }
        }
        _ => {}
    }
    hand.dragged |= moved || several;
    if let [id] = hand.on[..] {
        if !hand.dragged && touches.just_released(id) {
            out.map_tap = touches.get_released(id).map(|t| t.position());
        }
    }
    hand.on.retain(|id| touches.get_pressed(*id).is_some());
    if hand.on.is_empty() {
        *hand = MapHand::default();
    }
}

#[derive(Default)]
struct Pending {
    on: Vec<Entity>,
    from: Vec2,
}

fn tap_on_release(touches: Res<Touches>, mut widgets: Query<(Entity, &mut Interaction)>, mut pending: Local<Option<Pending>>) {
    if touches.any_just_pressed() {
        let on: Vec<Entity> = widgets
            .iter_mut()
            .filter(|(_, i)| **i == Interaction::Pressed)
            .map(|(e, mut i)| {
                *i = Interaction::Hovered;
                e
            })
            .collect();
        if !on.is_empty() {
            *pending = touches.iter_just_pressed().next().map(|t| Pending { on, from: t.position() });
        }
    }
    let Some(p) = pending.as_ref() else { return };
    let moved = touches.iter().chain(touches.iter_just_released()).any(|t| t.start_position() == p.from && t.position().distance(p.from) > DRAG_PX);
    if moved || touches.any_just_canceled() {
        *pending = None;
        return;
    }
    if touches.any_just_released() {
        for e in &p.on {
            if let Ok((_, mut i)) = widgets.get_mut(*e) {
                *i = Interaction::Pressed;
            }
        }
        *pending = None;
    }
}

#[allow(clippy::type_complexity)]
fn drag_scroll(touches: Res<Touches>, windows: Query<&Window>, mut lists: Query<(&mut ScrollPosition, &ComputedNode, &UiGlobalTransform, &Node, &InheritedVisibility)>) {
    let Ok(density) = windows.single().map(|w| w.scale_factor()) else { return };
    for t in touches.iter().filter(|t| t.delta().y != 0.0 && t.position().distance(t.start_position()) > DRAG_PX) {
        let at = t.start_position() * density;
        let list = lists
            .iter_mut()
            .filter(|(_, n, xf, style, v)| v.get() && style.overflow.y == OverflowAxis::Scroll && n.content_size.y > n.size.y + 1.0 && covers(n, xf, at))
            .min_by(|a, b| (a.1.size.x * a.1.size.y).total_cmp(&(b.1.size.x * b.1.size.y)));
        if let Some((mut pos, n, ..)) = list {
            pos.y = crate::ui::panel::scrolled(pos.y, t.delta().y / crate::settings::ui_scale(), (n.content_size.y - n.size.y) * n.inverse_scale_factor);
        }
    }
}

#[allow(clippy::type_complexity)]
fn draw_stick(
    windows: Query<&Window>,
    touches: Res<Touches>,
    out: Res<TouchControls>,
    mut base: Query<&mut Node, (With<StickBase>, Without<StickKnob>)>,
    mut knob: Query<&mut Node, (With<StickKnob>, Without<StickBase>)>,
) {
    let (Ok(w), Ok(mut base), Ok(mut knob)) = (windows.single(), base.single_mut(), knob.single_mut()) else { return };
    let ui = crate::settings::ui_scale();
    let rest = Vec2::new(STICK_REST.x, w.height() / ui - STICK_REST.y);
    let start = (out.move_vec != Vec2::ZERO)
        .then(|| touches.iter().find(|t| t.start_position().x < w.width() * 0.42).map(|t| t.start_position() / ui))
        .flatten()
        .filter(|s| s.distance(rest) >= STICK_RADIUS)
        .unwrap_or(rest);
    let put = |node: &mut Mut<Node>, at: Vec2, half: f32| {
        let (left, top) = (Val::Px(at.x - half), Val::Px(at.y - half));
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
    };
    put(&mut base, start, STICK_RADIUS);
    put(&mut knob, start + Vec2::new(out.move_vec.x, -out.move_vec.y) * STICK_RADIUS, 27.0);
}

#[allow(clippy::type_complexity)]
fn touch_visibility(
    net: Res<crate::net::plugin::Net>,
    panel: Res<CommandPanel>,
    menu: Res<crate::settings::SettingsMenu>,
    house: Res<crate::housing::HouseBuild>,
    (view, entry, welcome, zoom): (Res<crate::status_hud::HudView>, Res<crate::social::TextEntry>, Res<crate::welcome::Welcome>, Res<CameraZoom>),
    mut root: Query<&mut Node, (With<TouchRoot>, Without<FightButton>)>,
    mut fight: Query<&mut Node, (With<FightButton>, Without<TouchRoot>)>,
) {
    let show = |on: bool| if on { Display::Flex } else { Display::None };
    let visible = show(net.address.is_some() && !panel.open && !menu.open && !entry.held && !welcome.is_open() && zoom.scale >= SHOW_BELOW_ZOOM);
    for mut node in &mut root {
        if node.display != visible {
            node.display = visible;
        }
    }
    let fighting = show(!house.active && !view.covered);
    for mut node in &mut fight {
        if node.display != fighting {
            node.display = fighting;
        }
    }
}

#[allow(clippy::type_complexity)]
fn touch_faces(
    inv: Res<Inventory>,
    icons: Option<Res<ItemIcons>>,
    state: Res<crate::skills_ui::SkillState>,
    player: Query<&crate::player::ClientPlayer>,
    mut attack: Query<(&mut ImageNode, &mut Visibility), With<AttackFace>>,
    mut names: Query<(&SkillFace, &mut Text, &mut TextColor)>,
    mut veils: Query<(&SkillVeil, &mut Node)>,
) {
    let Ok(p) = player.single() else { return };
    if let (Ok((mut image, mut vis)), Some(icons)) = (attack.single_mut(), icons) {
        let worn = inv.equipped_in(idlecore_core::action_combat::SLOT_WEAPON).map(|g| g.base.as_str()).unwrap_or("Wood Sword");
        if let Some(icon) = icons.by_item.get(worn) {
            if image.image.id() != icon.id() {
                image.image = icon.clone();
            }
            vis.set_if_neq(Visibility::Inherited);
        }
    }
    for (face, mut text, mut color) in &mut names {
        let view = crate::skills_ui::slot_view(&state, face.0, p.weapon);
        let want = if view.tone == Tone::Cooling { view.sub } else { view.name };
        if text.0 != want {
            text.0 = want;
        }
        color.set_if_neq(TextColor(if view.tone == Tone::Ready || view.tone == Tone::Cooling { theme::TEXT_TITLE } else { theme::TEXT_MUTED }));
    }
    for (veil, mut node) in &mut veils {
        let want = Val::Percent((crate::skills_ui::slot_view(&state, veil.0, p.weapon).veil * 100.0).round());
        if node.height != want {
            node.height = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stick_walks_then_runs_and_ignores_a_resting_thumb() {
        let c = Vec2::new(100.0, 300.0);
        assert_eq!(pull(c, c + Vec2::new(5.0, 0.0), 62.0), (Vec2::ZERO, false));
        let (dir, run) = pull(c, c + Vec2::new(0.0, -62.0), 62.0);
        assert!(dir.abs_diff_eq(Vec2::Y, 1e-4) && !run);
        let (dir, run) = pull(c, c + Vec2::new(200.0, 0.0), 62.0);
        assert!(dir.abs_diff_eq(Vec2::X, 1e-4) && run);
    }

    #[test]
    fn the_nearest_enemy_in_reach_is_aimed_at() {
        let foes = [Vec2::new(30.0, 0.0), Vec2::new(0.0, 12.0), Vec2::new(-90.0, 0.0)];
        assert_eq!(nearest_foe(Vec2::ZERO, 40.0, foes.into_iter()), Some(Vec2::new(0.0, 12.0)));
        assert_eq!(nearest_foe(Vec2::ZERO, 5.0, foes.into_iter()), None);
    }

    #[test]
    fn every_fight_button_presses_the_key_of_the_same_action() {
        let all = [TouchButton::Attack, TouchButton::Dodge, TouchButton::Skill(Slot::Q), TouchButton::Skill(Slot::E), TouchButton::Skill(Slot::R), TouchButton::Interact, TouchButton::Map];
        let keys: HashSet<KeyCode> = all.iter().filter_map(|b| b.key()).collect();
        assert_eq!(keys.len(), all.len());
        assert!(TouchButton::Attack.aims() && !TouchButton::Dodge.aims());
    }

    #[test]
    fn two_fingers_zoom_only_after_a_clear_move() {
        assert_eq!(pinch(100.0, 110.0), None);
        assert_eq!(pinch(100.0, 130.0), Some(true));
        assert_eq!(pinch(100.0, 70.0), Some(false));
    }

    fn map_app() -> App {
        let mut app = App::new();
        app.init_resource::<Touches>().init_resource::<TouchControls>().init_resource::<MapPan>().init_resource::<crate::settings::SettingsMenu>().init_resource::<crate::welcome::Welcome>();
        app.add_message::<bevy::input::touch::TouchInput>();
        app.insert_resource(CameraZoom { scale: 0.01, ..default() });
        app.add_systems(PreUpdate, (bevy::input::touch::touch_screen_input_system, map_fingers).chain());
        app.world_mut().spawn((Camera2d, crate::plugins::camera::MainCam, Transform::default()));
        app.world_mut().spawn(Window { resolution: (844, 390).into(), ..default() });
        app
    }

    fn finger(app: &mut App, phase: bevy::input::touch::TouchPhase, x: f32, y: f32) {
        app.world_mut().write_message(bevy::input::touch::TouchInput { phase, position: Vec2::new(x, y), window: Entity::PLACEHOLDER, force: None, id: 1 });
        app.update();
    }

    #[test]
    fn one_finger_taps_or_drags_the_map() {
        use bevy::input::touch::TouchPhase::{Ended, Moved, Started};
        let mut app = map_app();
        finger(&mut app, Started, 300.0, 200.0);
        app.update();
        finger(&mut app, Ended, 300.0, 200.0);
        assert_eq!(app.world().resource::<TouchControls>().map_tap, Some(Vec2::new(300.0, 200.0)));
        assert!(app.world().resource::<MapPan>().center.is_none());
        app.world_mut().resource_mut::<TouchControls>().map_tap = None;
        finger(&mut app, Started, 300.0, 200.0);
        finger(&mut app, Moved, 360.0, 200.0);
        let there = app.world().resource::<MapPan>().center.unwrap();
        assert!((there.0 + 6000.0).abs() < 1.0, "60 px at 0.01 px per unit");
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(app.world().resource::<MapPan>().center, Some(there), "a resting finger does not move the map");
        finger(&mut app, Ended, 360.0, 200.0);
        assert!(app.world().resource::<TouchControls>().map_tap.is_none());
        assert!(app.world().resource::<MapPan>().center.unwrap().0 < 0.0);
    }

    #[test]
    fn a_pinch_on_the_map_keeps_the_ground_under_the_fingers() {
        assert_eq!(pinched(1.0, 100.0, 100.0, 0.1), 1.0);
        assert!(pinched(1.0, 100.0, 120.0, 0.1) > 1.5 && pinched(1.0, 100.0, 80.0, 0.1) < 0.6);
        assert_eq!(pinched(0.11, 100.0, 10.0, 0.1), 0.1);
        let (center, off, z0, z1) = ((500.0, -40.0), Vec2::new(200.0, -90.0), 0.02, 0.05);
        let next = hold_point(center, off, z0, z1);
        let under = |c: (f64, f64), z: f32| (c.0 + f64::from(off.x) / f64::from(z), c.1 - f64::from(off.y) / f64::from(z));
        let (a, b) = (under(center, z0), under(next, z1));
        assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3);
    }

    #[test]
    fn hints_name_buttons_that_exist_on_the_screen() {
        assert_eq!(touch_words("ache capim e aperte [T] perto dele"), "ache capim e toque em [Usar] perto dele");
        assert_eq!(touch_words("Equipe em [H]"), "Equipe em [Menu]");
    }

    #[test]
    fn the_interface_fits_a_phone_and_asks_to_turn_it() {
        let phone = Vec2::new(844.0, 390.0);
        let s = mobile_scale(phone);
        assert!(phone.x / s >= 900.0 - 0.5 && phone.y / s >= 420.0 - 0.5);
        assert!(sideways(phone) && !sideways(Vec2::new(390.0, 844.0)));
    }
}
