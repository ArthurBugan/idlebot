use std::collections::HashSet;
use std::sync::atomic::{AtomicU8, Ordering};

use bevy::ecs::system::SystemParam;
use bevy::input::gamepad::Gamepad;
use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::{MouseButtonInput, MouseMotion};
use bevy::prelude::*;
use bevy::ui::{CalculatedClip, UiGlobalTransform, UiSystems};
use bevy::window::{CursorOptions, PrimaryWindow};

mod bindings;
mod hud;
mod nav;

pub use bindings::{badge_label, fill, on_chip_only, Brand, HELP};
pub use hud::PadText;
use bindings::{Act, Mode, Screens};

use crate::net::plugin::Net;
use crate::plugins::camera::{CameraZoom, MapPan, WheelBlocker};
use crate::ui::panel::{CommandPanel, Tab};

static LIVE: AtomicU8 = AtomicU8::new(0);
const ACTIVE: u8 = 4;
const IN_UI: u8 = 8;

#[cfg(target_arch = "wasm32")]
pub fn active() -> bool {
    LIVE.load(Ordering::Relaxed) & ACTIVE != 0
}

pub fn hint(text: &str) -> Option<String> {
    let live = LIVE.load(Ordering::Relaxed);
    (live & ACTIVE != 0).then(|| bindings::rewrite(text, Brand::from_index(live & 3), live & IN_UI != 0, crate::settings::key_named))
}

#[derive(SystemSet, Clone, Debug, Hash, PartialEq, Eq)]
pub struct PadSet;

#[derive(Resource, Default)]
pub struct Pad {
    pub active: bool,
    pub brand: Brand,
    pub walk: Vec2,
    pub sprint: bool,
    pub keys: HashSet<KeyCode>,
    pub back: bool,
    pub menu: bool,
    mode: Mode,
    left: Vec2,
    right: Vec2,
    step: Option<IVec2>,
    held: Vec<(GamepadButton, Act)>,
    focus: Option<Entity>,
    at: Vec2,
    reach: Vec2,
    fresh: bool,
    settle: f32,
}

impl Pad {
    fn holds(&self, act: Act) -> bool {
        self.held.iter().any(|h| h.1 == act)
    }

    fn restart(&mut self) {
        self.focus = None;
        self.fresh = true;
        self.settle = SETTLE;
    }

    fn enter(&mut self, mode: Mode) {
        if self.mode != mode {
            self.mode = mode;
            self.restart();
        }
    }

    fn drop_all(&mut self) {
        self.active = false;
        self.held.clear();
        self.keys.clear();
        self.walk = Vec2::ZERO;
        self.sprint = false;
        self.focus = None;
        self.step = None;
        self.back = false;
        self.menu = false;
    }

    fn press(&mut self, down: &[GamepadButton], struck: &[GamepadButton], chord: bool) -> Vec<Act> {
        self.held.retain(|(b, _)| down.contains(b));
        let mut new = Vec::new();
        for b in struck {
            if let Some(a) = bindings::act(self.mode, *b, chord) {
                self.held.retain(|h| h.0 != *b);
                self.held.push((*b, a));
                new.push(a);
            }
        }
        self.keys = self.held.iter().flat_map(|(_, a)| match a {
            Act::Keys(k) => *k,
            Act::Back => &[KeyCode::Escape],
            _ => &[],
        }).copied().collect();
        self.back = new.contains(&Act::Back);
        self.menu = new.contains(&Act::Menu);
        new
    }
}

const SETTLE: f32 = 0.18;

pub struct PadPlugin;

impl Plugin for PadPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pad>().add_systems(
            PreUpdate,
            (read_pad, aim_world, walk_menus).chain().in_set(PadSet).after(bevy::input::InputSystems).before(UiSystems::Focus),
        );
        hud::register(app);
    }
}

#[derive(SystemParam)]
struct Others<'w, 's> {
    keys: MessageReader<'w, 's, KeyboardInput>,
    clicks: MessageReader<'w, 's, MouseButtonInput>,
    motion: MessageReader<'w, 's, MouseMotion>,
    touch: MessageReader<'w, 's, TouchInput>,
}

impl Others<'_, '_> {
    fn used(&mut self) -> bool {
        let moved: f32 = self.motion.read().map(|m| m.delta.length()).sum();
        self.keys.read().count() + self.clicks.read().count() + self.touch.read().count() > 0 || moved > 3.0
    }
}

#[derive(SystemParam)]
struct Things<'w> {
    net: Res<'w, Net>,
    menu: ResMut<'w, crate::settings::SettingsMenu>,
    panel: ResMut<'w, CommandPanel>,
    house: ResMut<'w, crate::housing::HouseBuild>,
    zoom: Res<'w, CameraZoom>,
    inv: ResMut<'w, crate::inventory::Inventory>,
    entry: ResMut<'w, crate::social::TextEntry>,
    welcome: Res<'w, crate::welcome::Welcome>,
}

impl Things<'_> {
    fn screens(&self) -> Screens {
        Screens {
            logged_out: self.net.address.is_none(),
            typing: self.entry.editing(),
            menu: self.menu.open,
            panel: self.panel.open,
            map: self.zoom.scale < crate::world_map::SHOW_BELOW_ZOOM,
            house: self.house.active,
            welcome: self.welcome.is_open(),
        }
    }
}

const TABS: [Tab; 10] = [Tab::Inventory, Tab::Forge, Tab::Market, Tab::Professions, Tab::Skills, Tab::Journal, Tab::Collection, Tab::Stars, Tab::World, Tab::Social];

fn turn_tab(now: Tab, step: i32) -> Tab {
    let at = TABS.iter().position(|t| *t == now).unwrap_or(0) as i32;
    TABS[(at + step).rem_euclid(TABS.len() as i32) as usize]
}

#[allow(clippy::too_many_arguments)]
fn read_pad(
    time: Res<Time>,
    pads: Query<(&Gamepad, Option<&Name>)>,
    mut others: Others,
    mut things: Things,
    mut pad: ResMut<Pad>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut cursors: Query<&mut CursorOptions, With<PrimaryWindow>>,
    mut repeat: Local<nav::Repeat>,
    mut sent: Local<[bool; 2]>,
) {
    let other = others.used();
    let (mut down, mut struck) = (Vec::new(), Vec::new());
    let (mut left, mut right, mut dpad) = (Vec2::ZERO, Vec2::ZERO, Vec2::ZERO);
    let mut brand = None;
    for (g, name) in &pads {
        let now: Vec<_> = g.get_just_pressed().copied().collect();
        let (l, r) = (nav::curve(g.left_stick()), nav::curve(g.right_stick()));
        if !now.is_empty() || l != Vec2::ZERO || r != Vec2::ZERO {
            brand = Some(Brand::of(g.vendor_id(), name.map_or("", |n| n.as_str())));
        }
        down.extend(g.get_pressed().copied());
        struck.extend(now);
        left += l;
        right += r;
        dpad += g.dpad();
    }
    let was = pad.active;
    if let Some(b) = brand {
        pad.active = true;
        pad.brand = b;
    } else if pad.active && (other || pads.is_empty()) {
        pad.drop_all();
    }
    if !was && !pad.active {
        return;
    }
    let screens = things.screens();
    pad.enter(bindings::mode(screens));
    if pad.active {
        let chord = down.contains(&GamepadButton::LeftTrigger2);
        down.extend(struck.iter().copied());
        for a in pad.press(&down, &struck, chord) {
            match a {
                Act::Hotbar(s) => things.inv.active = (things.inv.active as i32 + s).rem_euclid(9) as usize,
                Act::Piece(s) => things.house.step(s),
                Act::Tabs(_) if screens.menu => {
                    things.menu.turn_page();
                    pad.restart();
                }
                Act::Tabs(s) if screens.panel => {
                    things.panel.tab = turn_tab(things.panel.tab, s);
                    pad.restart();
                    crate::audio::emit(crate::audio::Cue::UiClick, 0.3);
                }
                _ => {}
            }
        }
        (pad.left, pad.right) = (left.clamp_length_max(1.0), right.clamp_length_max(1.0));
        let on_foot = matches!(pad.mode, Mode::World | Mode::Build);
        pad.walk = if on_foot { pad.left } else { Vec2::ZERO };
        pad.sprint = chord && pad.mode == Mode::World;
        let dir = (pad.mode == Mode::Ui).then(|| nav::heading(if dpad != Vec2::ZERO { dpad } else { left })).flatten();
        pad.step = repeat.step(dir, time.delta_secs());
    }
    for (i, (act, button)) in [(Act::Click, MouseButton::Left), (Act::AltClick, MouseButton::Right)].into_iter().enumerate() {
        let want = pad.holds(act);
        if want != sent[i] {
            sent[i] = want;
            if want { mouse.press(button) } else { mouse.release(button) }
        }
    }
    if let Ok(mut c) = cursors.single_mut() {
        if c.visible == pad.active {
            c.visible = !pad.active;
        }
    }
    let live = pad.brand as u8 | if pad.active { ACTIVE } else { 0 } | if screens.panel { IN_UI } else { 0 };
    LIVE.store(live, Ordering::Relaxed);
}

const BUILD_RANGE: f32 = idlecore_core::housing::REACH as f32 - 2.5;
const BUILD_SPEED: f32 = 26.0;
const MAP_SPEED: f32 = 620.0;
const FRONT: f32 = idlecore_core::slots::SLOT_SIZE as f32 * 1.1;

fn clear_of_hud(at: Vec2, screen: Vec2, scale: f32) -> Vec2 {
    let (low, high) = (Vec2::splat(20.0), screen - Vec2::new(crate::housing::PANEL_SPAN + 48.0, 160.0) * scale);
    at.clamp(low, high.max(low))
}

fn put(window: &mut Mut<Window>, at: Vec2) {
    window.bypass_change_detection().set_cursor_position(Some(at));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn aim_world(
    time: Res<Time>,
    mut pad: ResMut<Pad>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<crate::plugins::camera::MainCam>>,
    me: Res<crate::player::PlayerTransform>,
    facing: Res<crate::player::PlayerOrientation>,
    player: Query<&crate::player::ClientPlayer>,
    mobs: Query<&Transform, With<crate::net::td::TdMobMarker>>,
    zoom: Res<CameraZoom>,
    mut pan: ResMut<MapPan>,
) {
    if !pad.active || pad.mode == Mode::Ui {
        return;
    }
    let (Ok(mut window), Ok((camera, xf))) = (windows.single_mut(), cameras.single()) else { return };
    let (body, dt) = (me.translation.truncate(), time.delta_secs().min(0.05));
    let ahead = Vec2::from_angle(facing.facing_angle);
    let fresh = std::mem::take(&mut pad.fresh);
    let at = match pad.mode {
        Mode::Map => {
            let size = Vec2::new(window.width(), window.height());
            let want = if fresh { size * 0.5 } else { pad.at + pad.left * Vec2::new(1.0, -1.0) * MAP_SPEED * dt };
            let edge = 24.0;
            let at = want.clamp(Vec2::splat(edge), (size - edge).max(Vec2::splat(edge)));
            let drag = (at - want) + pad.right * Vec2::new(-1.0, 1.0) * MAP_SPEED * dt;
            if drag != Vec2::ZERO {
                crate::plugins::camera::push_map(&mut pan, xf.translation().truncate(), drag, zoom.scale);
            }
            at
        }
        Mode::Build => {
            pad.reach = if fresh { ahead * FRONT * 1.5 } else { (pad.reach + pad.right * BUILD_SPEED * dt).clamp_length_max(BUILD_RANGE) };
            let Ok(want) = camera.world_to_viewport(xf, (body + pad.reach).extend(0.0)) else { return };
            let at = clear_of_hud(want, Vec2::new(window.width(), window.height()), crate::settings::ui_scale());
            if let Ok(w) = camera.viewport_to_world_2d(xf, at) {
                pad.reach = w - body;
            }
            at
        }
        _ => {
            let manual = pad.right != Vec2::ZERO;
            let dir = if manual { pad.right.normalize() } else { ahead };
            let striking = pad.holds(Act::Click) || [KeyCode::KeyQ, KeyCode::KeyE, KeyCode::KeyR].iter().any(|k| pad.keys.contains(k));
            let range = player.single().map_or(1, |p| p.weapon_def().range_hexes.max(1)) as f32 * idlecore_core::world_gen::WorldGenConfig::TILE_SIZE * 1.6;
            let foe = striking.then(|| nav::assist(body, dir, manual, range, mobs.iter().map(|t| t.translation.truncate() + Vec2::Y * 1.6))).flatten();
            let Ok(at) = camera.world_to_viewport(xf, foe.unwrap_or(body + dir * FRONT).extend(0.0)) else { return };
            at
        }
    };
    pad.at = at;
    put(&mut window, at);
}

type Widgets<'w, 's> = Query<'w, 's, (Entity, &'static ComputedNode, &'static UiGlobalTransform, &'static InheritedVisibility, Option<&'static CalculatedClip>), (With<Interaction>, Without<WheelBlocker>)>;

fn rect_of(node: &ComputedNode, xf: &UiGlobalTransform) -> Rect {
    Rect::from_center_size(xf.translation, node.size)
}

fn scrolls(node: &ComputedNode, style: &Node) -> bool {
    style.overflow.y == OverflowAxis::Scroll && node.size.min_element() > 2.0 && node.content_size.y > node.size.y + 1.0
}

fn above(parents: &Query<&ChildOf>, e: Entity, test: impl FnMut(&Entity) -> bool) -> Option<Entity> {
    parents.iter_ancestors(e).find(test)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn walk_menus(
    time: Res<Time>,
    mut pad: ResMut<Pad>,
    things: Things,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    widgets: Widgets,
    parents: Query<&ChildOf>,
    menu_root: Query<Entity, With<crate::settings::MenuRoot>>,
    (panel_root, welcome_root, first_choice): (Query<Entity, With<crate::ui::panel::PanelFrame>>, Query<Entity, With<crate::welcome::WelcomeRoot>>, Query<Entity, With<crate::welcome::FirstChoice>>),
    login_roots: Query<Entity, Or<(With<crate::net::login::LoginPageRoot>, With<hud::Keyboard>, With<crate::skins::pick::PickRoot>)>>,
    (login_button, keyboards, picks): (Query<Entity, With<crate::net::login::LoginButton>>, Query<Entity, With<hud::Keyboard>>, Query<Entity, With<crate::skins::pick::PickRoot>>),
    mut lists: Query<(Entity, &mut ScrollPosition, &ComputedNode, &UiGlobalTransform, &Node, &InheritedVisibility)>,
) {
    if !pad.active || pad.mode != Mode::Ui {
        return;
    }
    let Ok(mut window) = windows.single_mut() else { return };
    let scope: Option<Vec<Entity>> = if things.entry.held {
        Some(login_roots.iter().filter(|e| picks.contains(*e)).collect())
    } else if things.entry.editing() {
        Some(keyboards.iter().collect())
    } else if things.net.address.is_none() {
        Some(login_roots.iter().collect())
    } else if things.menu.open {
        Some(menu_root.iter().collect())
    } else if things.welcome.is_open() {
        Some(welcome_root.iter().collect())
    } else if things.panel.tab != Tab::Inventory {
        Some(panel_root.iter().collect())
    } else {
        None
    };
    let shown: Vec<_> = widgets
        .iter()
        .filter(|(e, node, _, seen, _)| {
            seen.get() && node.size.min_element() > 2.0 && scope.as_ref().is_none_or(|s| above(&parents, *e, |a| s.contains(a)).is_some())
        })
        .collect();
    let holders: HashSet<Entity> = shown.iter().flat_map(|w| parents.iter_ancestors(w.0)).collect();
    let spots: Vec<nav::Spot> = shown
        .iter()
        .filter(|w| !holders.contains(&w.0))
        .map(|(e, node, xf, _, clip)| nav::Spot {
            id: *e,
            rect: rect_of(node, xf),
            visible: clip.is_none_or(|c| c.contains_point(xf.translation)),
            inner: above(&parents, *e, |a| lists.get(*a).is_ok_and(|l| l.4.overflow.y == OverflowAxis::Scroll)).is_some(),
            list: above(&parents, *e, |a| lists.get(*a).is_ok_and(|(_, _, n, _, style, _)| scrolls(n, style))),
        })
        .collect();
    pad.settle -= time.delta_secs();
    if pad.settle <= 0.0 || pad.step.is_some() {
        pad.fresh &= pad.focus.is_none();
    }
    let old = pad.focus.filter(|_| !pad.fresh).and_then(|f| spots.iter().find(|s| s.id == f)).copied();
    let mut now = match old {
        Some(s) => Some(s),
        None if pad.fresh => login_button.single().ok().filter(|_| things.net.address.is_none()).or_else(|| first_choice.single().ok()).and_then(|b| spots.iter().find(|s| s.id == b).copied()).or_else(|| nav::first(&spots)),
        None => nav::nearest(&spots, pad.at * window.scale_factor()),
    };
    let mut roll = -pad.right.y * 900.0 * time.delta_secs().min(0.05);
    if let (Some(from), Some(dir)) = (now, pad.step) {
        let to = nav::next(&spots, from, dir);
        if to.is_none() {
            roll += dir.y as f32 * 60.0;
        }
        if let Some(to) = to {
            now = Some(to);
            if let Some((_, mut pos, node, xf, ..)) = to.list.and_then(|l| lists.get_mut(l).ok()) {
                let by = nav::reveal(to.rect, rect_of(node, xf), 10.0 / node.inverse_scale_factor);
                if by != 0.0 {
                    let hidden = (node.content_size.y - node.size.y).max(0.0) * node.inverse_scale_factor;
                    pos.y = (pos.y + by * node.inverse_scale_factor).clamp(0.0, hidden);
                }
            }
        }
    }
    if roll != 0.0 {
        let inside = |e: Entity| scope.as_ref().is_none_or(|s| above(&parents, e, |a| s.contains(a)).is_some());
        let list = now.and_then(|s| s.list).or_else(|| {
            let open = lists.iter().filter(|(e, _, n, _, style, seen)| seen.get() && scrolls(n, style) && inside(*e));
            open.max_by(|a, b| (a.2.size.x * a.2.size.y).total_cmp(&(b.2.size.x * b.2.size.y))).map(|l| l.0)
        });
        if let Some((_, mut pos, node, ..)) = list.and_then(|l| lists.get_mut(l).ok()) {
            let hidden = (node.content_size.y - node.size.y).max(0.0) * node.inverse_scale_factor;
            pos.y = (pos.y + roll).clamp(0.0, hidden);
        }
        if now.is_some_and(|s| !s.visible) {
            now = nav::nearest(&spots, pad.at * window.scale_factor()).or(now);
        }
    }
    pad.focus = now.map(|s| s.id);
    if let Some(s) = now {
        pad.at = s.rect.center() / window.scale_factor();
    }
    let at = pad.at;
    put(&mut window, at);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_button_keeps_its_meaning_until_it_is_released() {
        let mut p = Pad { active: true, mode: Mode::Ui, ..default() };
        let east = [GamepadButton::East];
        assert_eq!(p.press(&east, &east, false), vec![Act::Back]);
        assert!(p.back && p.keys.contains(&KeyCode::Escape));
        p.enter(Mode::World);
        assert!(p.press(&east, &[], false).is_empty());
        assert!(!p.back && !p.keys.contains(&KeyCode::Space));
        p.press(&[], &[], false);
        assert!(p.keys.is_empty());
        p.press(&east, &east, false);
        assert!(p.keys.contains(&KeyCode::Space));
    }

    #[test]
    fn attack_and_trigger_share_one_click() {
        let mut p = Pad { active: true, ..default() };
        let (x, rt) = (GamepadButton::West, GamepadButton::RightTrigger2);
        p.press(&[x, rt], &[x, rt], false);
        assert!(p.holds(Act::Click));
        p.press(&[rt], &[], false);
        assert!(p.holds(Act::Click));
        p.press(&[], &[], false);
        assert!(!p.holds(Act::Click));
    }

    #[test]
    fn putting_the_controller_down_releases_everything() {
        let mut p = Pad { active: true, sprint: true, walk: Vec2::X, ..default() };
        p.press(&[GamepadButton::South], &[GamepadButton::South], false);
        p.drop_all();
        assert!(!p.active && !p.sprint && p.keys.is_empty() && p.held.is_empty() && p.walk == Vec2::ZERO);
    }

    #[test]
    fn the_build_cursor_never_hides_behind_the_piece_list() {
        let screen = Vec2::new(1280.0, 720.0);
        assert_eq!(clear_of_hud(Vec2::new(600.0, 300.0), screen, 1.0), Vec2::new(600.0, 300.0));
        assert_eq!(clear_of_hud(Vec2::new(1200.0, 700.0), screen, 1.0), Vec2::new(890.0, 560.0));
        assert_eq!(clear_of_hud(Vec2::new(-5.0, 9.0), Vec2::new(200.0, 100.0), 1.0), Vec2::splat(20.0));
    }

    #[test]
    fn shoulder_buttons_walk_every_tab_but_build() {
        let mut seen = vec![Tab::Inventory];
        while seen.len() < TABS.len() {
            seen.push(turn_tab(*seen.last().unwrap(), 1));
        }
        assert!(!seen.contains(&Tab::Build) && seen[9] == Tab::Social);
        assert_eq!(turn_tab(Tab::Social, 1), Tab::Inventory);
        assert_eq!(turn_tab(Tab::Inventory, -1), Tab::Social);
    }
}
