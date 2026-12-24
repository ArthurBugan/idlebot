use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use idlecore_core::shrines as sh;

use super::icons::{Icon, IconSet};
use super::marks::{distance_text, Mark, Places};
use super::travel;
use crate::net::plugin::Net;
use crate::plugins::camera::{globe_fit_zoom, return_to_hero, CameraZoom, MapPan, ZoomGlide};
use crate::ui::theme::{self, ButtonKind};
use crate::world_map::SHOW_BELOW_ZOOM;

const POOL: usize = 120;
const ICON_PX: f32 = 26.0;
const SPACING: f32 = 17.0;
const PICK_PX: f32 = 16.0;
const FINGER_PX: f32 = 28.0;
const DEFAULT_ZOOM: f32 = 22.86;

#[derive(Component)]
pub struct MapRoot;

#[derive(Component)]
pub struct MapIcon(usize);

#[derive(Component)]
pub struct MapLabel(usize);

#[derive(Component)]
pub struct MapCard;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum MapText {
    Title,
    Detail,
    Trip,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum MapButton {
    Open,
    Back,
    Travel,
    Mark,
    Close,
}

#[derive(Component)]
pub struct VisitedText;

const BACK: &str = "Voltar ao personagem [M]";
const MAP_HELP_TOUCH: &str = "Toque marca um lugar · arraste para mover · dois dedos aproximam";
const MAP_HELP: &str = "Clique marca um lugar · botão direito arrasta · roda aproxima";

pub fn spawn_map_ui(mut commands: Commands, minimap: Query<Entity, With<crate::minimap::MinimapRoot>>) {
    let button = |b: MapButton, label: &'static str, kind| {
        (Interaction::default(), b, theme::button_node(), theme::button_paint(kind, true), children![theme::button_label(label, kind, true)])
    };
    if let Ok(root) = minimap.single() {
        commands.entity(root).with_children(|p| {
            p.spawn((Name::new("minimap-opens-map"), Interaction::default(), MapButton::Open, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }));
        });
    }
    commands
        .spawn((
            Name::new("world-map-ui"),
            MapRoot,
            crate::status_hud::GameHud,
            Pickable::IGNORE,
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), display: Display::None, ..default() },
        ))
        .with_children(|p| {
            for i in 0..POOL {
                p.spawn((
                    MapIcon(i),
                    Pickable::IGNORE,
                    ImageNode::default(),
                    Node { position_type: PositionType::Absolute, width: Val::Px(ICON_PX), height: Val::Px(ICON_PX), justify_content: JustifyContent::Center, display: Display::None, ..default() },
                ))
                .with_child((
                    MapLabel(i),
                    Pickable::IGNORE,
                    Node { position_type: PositionType::Absolute, top: Val::Px(ICON_PX), ..default() },
                    theme::text("", theme::FONT_LABEL, theme::TEXT_TITLE),
                    TextLayout::new(Justify::Center, bevy::text::LineBreak::NoWrap),
                ));
            }
            p.spawn((Pickable::IGNORE, Node { position_type: PositionType::Absolute, top: Val::Px(0.0), bottom: Val::Px(if crate::touch::is_touch_device() { 12.0 } else { 24.0 }), left: Val::Px(0.0), right: Val::Px(0.0), flex_direction: FlexDirection::Column, justify_content: JustifyContent::FlexEnd, align_items: AlignItems::Center, row_gap: Val::Px(theme::SPACE_3), ..default() }))
                .with_children(|c| {
                    c.spawn((
                        MapCard,
                        Interaction::default(),
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Px(theme::SPACE_4),
                            top: Val::Px(64.0),
                            width: Val::Px(340.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(theme::SPACE_2),
                            padding: UiRect::all(Val::Px(theme::SPACE_4)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(theme::RADIUS_LG)),
                            display: Display::None,
                            ..default()
                        },
                        theme::vgrad(theme::SURFACE_TOP, theme::SURFACE_BOTTOM),
                        BorderColor::all(theme::GOLD.with_alpha(0.5)),
                    ))
                    .with_children(|card| {
                        card.spawn((MapText::Title, theme::text("", theme::FONT_TITLE, theme::TEXT_TITLE)));
                        card.spawn((MapText::Detail, theme::text("", theme::FONT_BODY, theme::TEXT_BODY)));
                        card.spawn((MapText::Trip, theme::text("", theme::FONT_BODY, theme::TEXT_GOLD)));
                        card.spawn(Node { column_gap: Val::Px(theme::SPACE_3), margin: UiRect::top(Val::Px(theme::SPACE_2)), ..default() }).with_children(|row| {
                            row.spawn(button(MapButton::Travel, "Viajar [Enter]", ButtonKind::Arcane));
                            row.spawn(button(MapButton::Mark, "Marcar aqui", ButtonKind::Secondary));
                            row.spawn(button(MapButton::Close, "Fechar", ButtonKind::Secondary));
                        });
                    });
                    c.spawn(Node { column_gap: Val::Px(theme::SPACE_4), align_items: AlignItems::Center, padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_2)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)), ..default() })
                        .insert((theme::vgrad(theme::HUD_PLATE_TOP.with_alpha(0.95), theme::HUD_PLATE_BOTTOM.with_alpha(0.95)), Pickable::IGNORE))
                        .with_children(|h| {
                            let help = if crate::touch::is_touch_device() { MAP_HELP_TOUCH } else { MAP_HELP };
                            h.spawn((crate::settings::HintText(help), theme::text(help, theme::FONT_LABEL, theme::TEXT_BODY)));
                            h.spawn((VisitedText, theme::text("", theme::FONT_LABEL, theme::TEXT_GOLD)));
                            h.spawn((Interaction::default(), MapButton::Back, theme::button_node(), theme::button_paint(ButtonKind::Primary, true)))
                                .with_child((crate::settings::HintText(BACK), theme::button_label(BACK, ButtonKind::Primary, true)));
                        });
                });
        });
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub center: (f64, f64),
    pub size: Vec2,
    pub zoom: f64,
}

impl View {
    pub fn to_screen(self, at: (f64, f64)) -> Vec2 {
        Vec2::new(
            (f64::from(self.size.x) * 0.5 + (at.0 - self.center.0) * self.zoom) as f32,
            (f64::from(self.size.y) * 0.5 - (at.1 - self.center.1) * self.zoom) as f32,
        )
    }

    pub fn to_world(self, p: Vec2) -> (f64, f64) {
        (
            self.center.0 + f64::from(p.x - self.size.x * 0.5) / self.zoom,
            self.center.1 - f64::from(p.y - self.size.y * 0.5) / self.zoom,
        )
    }

    fn holds(self, p: Vec2) -> bool {
        p.x > 0.0 && p.y > 0.0 && p.x < self.size.x && p.y < self.size.y
    }
}

pub fn on_earth(at: (f64, f64)) -> bool {
    at.0.abs() <= idlecore_core::earth::EARTH_HALF_W_UNITS && at.1.abs() <= idlecore_core::earth::EARTH_HALF_H_UNITS
}

const STEP_ASIDE: [Vec2; 6] = [Vec2::ZERO, Vec2::new(0.0, -34.0), Vec2::new(38.0, -17.0), Vec2::new(-38.0, -17.0), Vec2::new(0.0, 40.0), Vec2::new(0.0, -68.0)];

pub fn arrange(view: View, marks: impl Iterator<Item = Mark>) -> Vec<(Vec2, Mark)> {
    let mut out: Vec<(Vec2, Mark)> = Vec::new();
    for m in marks {
        if out.len() == POOL {
            break;
        }
        let p = view.to_screen(m.at);
        if !view.holds(p) || out.iter().any(|o| m.icon == Icon::Friend && o.1.icon == m.icon && o.1.title == m.title) {
            continue;
        }
        let tries = if m.icon == Icon::Friend { &STEP_ASIDE[..] } else { &STEP_ASIDE[..1] };
        if let Some(p) = tries.iter().map(|d| p + *d).find(|p| out.iter().all(|o| o.0.distance(*p) >= SPACING)) {
            out.push((p, m));
        }
    }
    out
}

pub fn pick(shown: &[(Vec2, Mark)], cursor: Vec2, reach: f32) -> Option<&Mark> {
    shown.iter().filter(|s| s.0.distance(cursor) <= reach).min_by(|a, b| a.0.distance(cursor).total_cmp(&b.0.distance(cursor))).map(|s| &s.1)
}

#[derive(SystemParam)]
pub struct MapView<'w, 's> {
    windows: Query<'w, 's, &'static Window>,
    cameras: Query<'w, 's, &'static Transform, With<Camera2d>>,
    zoom: Res<'w, CameraZoom>,
}

impl MapView<'_, '_> {
    fn view(&self) -> Option<View> {
        let (w, cam) = (self.windows.single().ok()?, self.cameras.single().ok()?);
        (self.zoom.scale < SHOW_BELOW_ZOOM).then(|| View {
            center: crate::floating_origin::local_to_server(cam.translation.truncate()),
            size: Vec2::new(w.width(), w.height()),
            zoom: f64::from(self.zoom.scale),
        })
    }

    fn cursor(&self) -> Option<Vec2> {
        self.windows.single().ok()?.cursor_position()
    }
}

fn shown(view: View, places: &Places) -> Vec<(Vec2, Mark)> {
    let me = Mark { icon: Icon::Me, at: places.me, title: "Você".to_string(), detail: String::new(), spent: false, shrine: None, locked: false };
    let chosen = places.chosen.clone().filter(|c| c.icon != Icon::Personal);
    let is_village = |m: &&Mark| m.icon == Icon::Village;
    let (villages, others) = (places.marks.iter().filter(is_village), places.marks.iter().filter(move |m| !is_village(m)));
    arrange(view, places.personal_mark().into_iter().chain(chosen).chain([me]).chain(villages.cloned()).chain(places.friends.iter().cloned()).chain(others.cloned()))
}

pub fn closest_trip(marks: &[Mark], me: (f64, f64)) -> Option<Mark> {
    let here = sh::near(me.0, me.1)?.id();
    let far = |m: &Mark| sh::distance_km(me, m.at);
    marks.iter().filter(|m| m.shrine.is_some_and(|s| s != here)).min_by(|a, b| far(a).total_cmp(&far(b))).cloned()
}

pub fn closest_locked(marks: &[Mark], me: (f64, f64)) -> Option<Mark> {
    let far = |m: &Mark| sh::distance_km(me, m.at);
    marks.iter().filter(|m| m.locked).min_by(|a, b| far(a).total_cmp(&far(b))).cloned()
}

fn depart(net: &mut Net, places: &Places, at: (f64, f64)) {
    if let Some(id) = places.chosen.as_ref().and_then(|m| m.shrine).filter(|_| sh::near(at.0, at.1).is_some()) {
        travel::go(net, id);
    }
}

fn leave(zoom: &mut CameraZoom, pan: &mut MapPan, places: &mut Places) {
    zoom.scale = places.back_zoom.take().unwrap_or(DEFAULT_ZOOM);
    pan.center = None;
    places.chosen = None;
}

fn go_back(zoom: &CameraZoom, pan: &mut MapPan, glide: &mut ZoomGlide, places: &mut Places) {
    return_to_hero(zoom, pan, glide, places.back_zoom.unwrap_or(DEFAULT_ZOOM));
    places.chosen = None;
}

fn enter(zoom: &mut CameraZoom, pan: &mut MapPan, glide: &mut ZoomGlide, windows: &Query<&Window>, places: &mut Places) {
    if let Ok(w) = windows.single() {
        places.back_zoom = Some(glide.0.take().unwrap_or(zoom.scale));
        zoom.scale = globe_fit_zoom(w.width(), w.height());
        if !on_earth(places.me) {
            *pan = MapPan { center: Some((0.0, 0.0)), anchor_zoom: zoom.scale, gliding: false };
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    Open,
    Close,
    Stay,
}

pub fn toggle(pressed: bool, typing: bool, playing: bool, on_map: bool) -> Toggle {
    match (pressed && !typing && playing, on_map) {
        (false, _) => Toggle::Stay,
        (true, true) => Toggle::Close,
        (true, false) => Toggle::Open,
    }
}

pub fn open_from_shrine(
    windows: Query<&Window>,
    mut zoom: ResMut<CameraZoom>,
    mut pan: ResMut<MapPan>,
    mut glide: ResMut<ZoomGlide>,
    mut places: ResMut<Places>,
    mut last: Local<bool>,
) {
    let on_map = zoom.scale < SHOW_BELOW_ZOOM;
    let toggled = std::mem::take(&mut places.bypass_change_detection().open_map);
    let arrived = std::mem::take(&mut places.bypass_change_detection().arrived);
    if on_map && (toggled || arrived) {
        leave(&mut zoom, &mut pan, &mut places);
    } else if toggled {
        enter(&mut zoom, &mut pan, &mut glide, &windows, &mut places);
        places.chosen = closest_trip(&places.marks, places.me).or_else(|| closest_locked(&places.marks, places.me));
    }
    if *last && !on_map {
        places.chosen = None;
        places.back_zoom = None;
        pan.center = None;
    }
    *last = on_map;
}

#[allow(clippy::too_many_arguments)]
pub fn map_buttons(
    clicks: Query<(&Interaction, &MapButton), Changed<Interaction>>,
    keys: Res<ButtonInput<KeyCode>>,
    name_edit: Option<Res<crate::social::TextEntry>>,
    windows: Query<&Window>,
    me: Res<crate::player::PlayerTransform>,
    mut net: ResMut<Net>,
    mut panel: ResMut<crate::ui::panel::CommandPanel>,
    mut zoom: ResMut<CameraZoom>,
    mut pan: ResMut<MapPan>,
    mut glide: ResMut<ZoomGlide>,
    mut places: ResMut<Places>,
) {
    for (i, b) in &clicks {
        if *i != Interaction::Pressed {
            continue;
        }
        crate::audio::emit(crate::audio::Cue::UiConfirm, 0.25);
        match b {
            MapButton::Open => enter(&mut zoom, &mut pan, &mut glide, &windows, &mut places),
            MapButton::Back => go_back(&zoom, &mut pan, &mut glide, &mut places),
            MapButton::Close => places.chosen = None,
            MapButton::Mark => {
                if let Some(m) = places.chosen.take() {
                    places.set_personal(Some(m.at));
                }
            }
            MapButton::Travel => {
                depart(&mut net, &places, crate::floating_origin::local_to_server(me.translation.truncate()));
            }
        }
    }
    let typing = name_edit.is_some_and(|e| e.editing());
    match toggle(keys.just_pressed(KeyCode::KeyM), typing, net.address.is_some(), zoom.scale < SHOW_BELOW_ZOOM) {
        Toggle::Open => {
            panel.close();
            enter(&mut zoom, &mut pan, &mut glide, &windows, &mut places);
        }
        Toggle::Close => go_back(&zoom, &mut pan, &mut glide, &mut places),
        Toggle::Stay => {}
    }
    if zoom.scale < SHOW_BELOW_ZOOM && !typing && keys.just_pressed(KeyCode::Enter) && !travel::movement_held() {
        depart(&mut net, &places, crate::floating_origin::local_to_server(me.translation.truncate()));
    }
}

pub fn map_clicks(
    mouse: Res<ButtonInput<MouseButton>>,
    map: MapView,
    widgets: Query<&Interaction>,
    mut touch: ResMut<crate::touch::TouchControls>,
    net: Res<Net>,
    mut places: ResMut<Places>,
) {
    let tap = touch.bypass_change_detection().map_tap.take();
    if (tap.is_none() && !mouse.just_pressed(MouseButton::Left)) || net.address.is_none() || places.me == (0.0, 0.0) {
        return;
    }
    let (Some(view), Some(cursor)) = (map.view(), tap.or_else(|| map.cursor())) else { return };
    if tap.is_none() && widgets.iter().any(|i| *i != Interaction::None) {
        return;
    }
    let hit = pick(&shown(view, &places), cursor, if tap.is_some() { FINGER_PX } else { PICK_PX }).cloned();
    match hit {
        Some(m) if m.icon == Icon::Personal => places.set_personal(None),
        Some(m) if m.icon == Icon::Me => places.chosen = None,
        Some(m) => places.chosen = Some(m),
        None if places.chosen.is_some() => places.chosen = None,
        None => {
            let at = view.to_world(cursor);
            if on_earth(at) {
                places.set_personal(Some(at));
            }
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn place_icons(
    map: MapView,
    places: Res<Places>,
    icons: Res<IconSet>,
    seen: Res<super::explored::Explored>,
    mut root: Query<&mut Node, (With<MapRoot>, Without<MapIcon>, Without<MapButton>)>,
    mut visited: Query<&mut Text, (With<VisitedText>, Without<MapLabel>)>,
    mut nodes: Query<(&MapIcon, &mut Node, &mut ImageNode), Without<MapRoot>>,
    mut labels: Query<(&MapLabel, &mut Text)>,
) {
    let view = map.view();
    let set = |n: &mut Mut<Node>, on: bool| {
        let want = if on { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
    };
    let Ok(mut root) = root.single_mut() else { return };
    set(&mut root, view.is_some());
    let Some(view) = view else { return };
    if let Ok(mut t) = visited.single_mut() {
        t.set_if_neq(Text::new(super::explored::count_line(seen.areas.len())));
    }
    let list = shown(view, &places);
    for (icon, mut node, mut image) in &mut nodes {
        let item = list.get(icon.0);
        set(&mut node, item.is_some());
        let Some((p, m)) = item else { continue };
        let (left, top) = {
            let p = p / crate::settings::ui_scale();
            (Val::Px((p.x - ICON_PX * 0.5).round()), Val::Px((p.y - ICON_PX * 0.5).round()))
        };
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
        let want = icons.get(m.icon, m.spent, m.badge());
        if image.image != want {
            image.image = want;
        }
    }
    for (label, mut text) in &mut labels {
        let want = list.get(label.0).filter(|(_, m)| matches!(m.icon, Icon::Village | Icon::Me | Icon::Friend)).map_or("", |(_, m)| m.title.as_str());
        if text.0 != want {
            text.0 = want.to_string();
        }
    }
}

pub fn trip_line(m: &Mark, from: Option<sh::Shrine>, level: u32, gold: u64) -> (String, bool) {
    let Some(goal) = m.shrine.and_then(sh::Shrine::of_id) else { return (String::new(), false) };
    let Some(from) = from else { return ("Vá até um santuário para viajar".to_string(), false) };
    if from.id() == goal.id() {
        return ("Você está neste santuário".to_string(), false);
    }
    let price = sh::cost(sh::distance_km(from.position(), goal.position()), level);
    if gold < price {
        return (format!("Viagem: {price} de ouro (você tem {gold})"), false);
    }
    (format!("Viagem: {price} de ouro"), true)
}

#[allow(clippy::type_complexity)]
pub fn update_card(
    map: MapView,
    me: Res<crate::player::PlayerTransform>,
    places: Res<Places>,
    mut card: Query<&mut Node, (With<MapCard>, Without<MapButton>)>,
    mut texts: Query<(&MapText, &mut Text, &mut Node), (Without<MapCard>, Without<MapButton>)>,
    mut buttons: Query<(&MapButton, &mut Node), Without<MapCard>>,
) {
    let Ok(mut card) = card.single_mut() else { return };
    let item = map.view().and_then(|v| {
        let hover = || pick(&shown(v, &places), map.cursor()?, PICK_PX).cloned();
        places.chosen.clone().or_else(hover)
    });
    let set = |n: &mut Mut<Node>, on: bool| {
        let want = if on { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
    };
    set(&mut card, item.is_some());
    let Some(m) = item else { return };
    let here = crate::floating_origin::local_to_server(me.translation.truncate());
    let (trip, can) = trip_line(&m, sh::near(here.0, here.1), places.level, places.gold);
    for (which, mut text, mut node) in &mut texts {
        let line = match which {
            MapText::Title => m.title.clone(),
            MapText::Detail if matches!(m.icon, Icon::Personal | Icon::Me) => m.detail.clone(),
            MapText::Detail => format!("{} · a {}", m.detail, distance_text(here, m.at)),
            MapText::Trip => trip.clone(),
        };
        set(&mut node, !line.is_empty());
        if text.0 != line {
            text.0 = line;
        }
    }
    let chosen = places.chosen.is_some();
    for (b, mut node) in &mut buttons {
        match b {
            MapButton::Travel => set(&mut node, chosen && can),
            MapButton::Mark | MapButton::Close => set(&mut node, chosen),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::marks::village_marks;
    use super::*;
    use idlecore_core::earth::{EARTH_HALF_H_UNITS, EARTH_HALF_W_UNITS};
    use idlecore_core::villages::VILLAGES;

    fn globe() -> View {
        View { center: (0.0, 0.0), size: Vec2::new(1280.0, 720.0), zoom: f64::from(globe_fit_zoom(1280.0, 720.0)) }
    }

    #[test]
    fn the_whole_earth_fits_and_clicks_land_where_the_icon_is() {
        let v = globe();
        for at in [(EARTH_HALF_W_UNITS, EARTH_HALF_H_UNITS), (-EARTH_HALF_W_UNITS, -EARTH_HALF_H_UNITS)] {
            assert!(v.holds(v.to_screen(at)));
        }
        for m in village_marks(None) {
            let back = v.to_world(v.to_screen(m.at));
            let half_pixel = 0.5 / v.zoom;
            assert!((back.0 - m.at.0).abs() < half_pixel && (back.1 - m.at.1).abs() < half_pixel);
        }
        assert!(!on_earth(v.to_world(Vec2::ZERO)));
    }

    #[test]
    fn close_zoom_keeps_precision_far_from_the_origin() {
        let c = VILLAGES[5].center();
        let v = View { center: c, size: Vec2::new(1280.0, 720.0), zoom: 8.0 };
        assert_eq!(v.to_screen(c), Vec2::new(640.0, 360.0));
        assert_eq!(v.to_screen((c.0 + 1.0, c.1 + 1.0)), Vec2::new(648.0, 352.0));
        let w = v.to_world(Vec2::new(648.0, 352.0));
        assert!((w.0 - c.0 - 1.0).abs() < 1e-6 && (w.1 - c.1 - 1.0).abs() < 1e-6);
    }

    #[test]
    fn crowded_icons_give_way_to_the_first_one() {
        let v = globe();
        let marks: Vec<Mark> = village_marks(None);
        let twice = marks.iter().cloned().chain(marks.iter().cloned());
        let shown = arrange(v, twice);
        assert_eq!(shown.len(), VILLAGES.len());
        assert_eq!(pick(&shown, shown[2].0 + Vec2::new(4.0, 0.0), PICK_PX).unwrap().title, shown[2].1.title);
        assert!(pick(&shown, Vec2::new(1.0, 1.0), PICK_PX).is_none());
    }

    fn click_world(at: Vec2, places: Places) -> World {
        let mut w = World::new();
        let mut window = Window { resolution: (1280, 720).into(), ..default() };
        window.set_cursor_position(Some(at));
        w.spawn(window);
        w.spawn((Camera2d, Transform::default()));
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Left);
        w.insert_resource(mouse);
        w.insert_resource(CameraZoom { scale: globe_fit_zoom(1280.0, 720.0) });
        w.insert_resource(crate::touch::TouchControls::default());
        let mut net = Net::default();
        net.address = Some("ana".into());
        w.insert_resource(net);
        w.insert_resource(places);
        w
    }

    #[test]
    fn clicking_sets_clears_and_selects() {
        use bevy::ecs::system::RunSystemOnce;
        let base = || super::super::marks::tests::places((-5.0e6, 1.0e6), None);
        let mut w = click_world(Vec2::new(900.0, 500.0), base());
        w.run_system_once(map_clicks).unwrap();
        let set = w.resource::<Places>().personal.expect("marker placed");
        w.run_system_once(map_clicks).unwrap();
        assert_eq!(w.resource::<Places>().personal, None);
        let map = View { center: crate::floating_origin::local_to_server(Vec2::ZERO), size: Vec2::new(1280.0, 720.0), zoom: globe().zoom };
        assert!((map.to_screen(set) - Vec2::new(900.0, 500.0)).length() < 0.01);
        let village = village_marks(None).remove(3);
        let mut w = click_world(map.to_screen(village.at), base());
        w.run_system_once(map_clicks).unwrap();
        let p = w.resource::<Places>();
        assert_eq!((p.chosen.as_ref().map(|c| c.title.as_str()), p.personal), (Some(village.title.as_str()), None));
    }

    #[test]
    fn a_tap_marks_the_ground_and_reaches_icons_with_a_finger() {
        use bevy::ecs::system::RunSystemOnce;
        let base = || super::super::marks::tests::places((-5.0e6, 1.0e6), None);
        let map = View { center: crate::floating_origin::local_to_server(Vec2::ZERO), size: Vec2::new(1280.0, 720.0), zoom: globe().zoom };
        let village = village_marks(None).remove(3);
        let at = map.to_screen(village.at) + Vec2::new(22.0, 0.0);
        let tap = |at: Vec2| {
            let mut w = click_world(Vec2::ZERO, base());
            w.insert_resource(ButtonInput::<MouseButton>::default());
            w.resource_mut::<crate::touch::TouchControls>().map_tap = Some(at);
            w.run_system_once(map_clicks).unwrap();
            assert!(w.resource::<crate::touch::TouchControls>().map_tap.is_none());
            let p = w.resource::<Places>();
            (p.personal, p.chosen.as_ref().map(|c| c.title.clone()))
        };
        assert_eq!(tap(at), (None, Some(village.title.clone())));
        let set = tap(Vec2::new(900.0, 500.0)).0.expect("marker placed");
        assert!((map.to_screen(set) - Vec2::new(900.0, 500.0)).length() < 0.01);
    }

    #[test]
    fn m_opens_and_closes_the_map_but_not_while_typing() {
        assert_eq!(toggle(true, false, true, false), Toggle::Open);
        assert_eq!(toggle(true, false, true, true), Toggle::Close);
        for (pressed, typing, playing) in [(false, false, true), (true, true, true), (true, false, false)] {
            assert_eq!(toggle(pressed, typing, playing, false), Toggle::Stay);
        }
    }

    #[test]
    fn friends_beside_me_step_aside_and_stay_readable() {
        let me = VILLAGES[2].center();
        let friend = |n: &str| super::super::friends::Friend { name: n.into(), level: 3, at: me }.mark();
        let mut places = super::super::marks::tests::places(me, None);
        places.friends = ["Ana", "Bia", "Caio", "Davi"].map(friend).to_vec();
        let list = shown(globe(), &places);
        for n in ["Ana", "Bia", "Caio", "Davi", "Você"] {
            assert!(list.iter().any(|(_, m)| m.title == n), "{n} is missing");
        }
        places.chosen = Some(friend("Bia"));
        let again = shown(globe(), &places);
        assert_eq!(again.iter().filter(|(_, m)| m.title == "Bia").count(), 1);
        assert!(list.iter().enumerate().all(|(i, a)| list[..i].iter().all(|b| a.0.distance(b.0) >= SPACING)));
    }

    #[test]
    fn a_shrine_suggests_the_closest_trip() {
        let marks = village_marks(None);
        assert_ne!(closest_trip(&marks, marks[2].at).unwrap().title, marks[2].title);
        assert!(closest_trip(&marks, (0.0, 0.0)).is_none());
        let new = village_marks(Some(&[0]));
        assert!(closest_trip(&new, marks[0].at).is_none());
        assert!(closest_locked(&new, marks[0].at).is_some_and(|m| m.locked && m.detail.contains("a pé")));
    }

    #[test]
    fn the_trip_line_explains_what_is_missing() {
        let m = village_marks(None);
        let at = Some(sh::Shrine::Village(&VILLAGES[0]));
        assert!(trip_line(&m[1], None, 1, 999).0.contains("santuário"));
        assert!(!trip_line(&m[0], at, 1, 999).1);
        assert!(!trip_line(&m[1], at, 1, 3).1);
        assert!(trip_line(&m[1], at, 1, 999).1);
        assert_eq!(trip_line(&Mark { shrine: None, ..m[1].clone() }, at, 1, 999), (String::new(), false));
        let locked = village_marks(Some(&[0])).remove(1);
        assert!(!trip_line(&locked, at, 1, 999).1);
    }
}
