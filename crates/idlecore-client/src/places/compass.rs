use bevy::prelude::*;

use super::icons::{Icon, IconSet};
use super::marks::{distance_text, Places};
use crate::net::plugin::{Net, NetEvent};
use crate::plugins::camera::CameraZoom;
use crate::ui::theme;

const ARRIVED: f64 = 10.0;
const HALF: f32 = 45.0;

#[derive(Component)]
pub struct Compass;

#[derive(Component)]
pub struct CompassArrow;

#[derive(Component)]
pub struct CompassText;

pub fn spawn_compass(mut commands: Commands, icons: Res<IconSet>) {
    commands
        .spawn((
            Name::new("marker-compass"),
            Compass,
            crate::status_hud::GameHud,
            Pickable::IGNORE,
            Node { position_type: PositionType::Absolute, width: Val::Px(HALF * 2.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(theme::SPACE_1), display: Display::None, ..default() },
        ))
        .with_children(|c| {
            c.spawn((CompassArrow, Pickable::IGNORE, Node { width: Val::Px(28.0), height: Val::Px(28.0), ..default() }, ImageNode::new(icons.get(Icon::Arrow, false, super::icons::Badge::None)), UiTransform::default()));
            c.spawn((CompassText, Pickable::IGNORE, theme::text("", theme::FONT_LABEL, theme::TEXT_GOLD)));
        });
}

pub fn edge_point(dir: Vec2, size: Vec2) -> Vec2 {
    let reach = Vec2::new(size.x * 0.36, size.y * 0.32);
    let lift = if dir.y < 0.0 { 0.7 } else { 1.0 };
    size * 0.5 + Vec2::new(dir.x * reach.x, -dir.y * reach.y * lift)
}

pub fn heading(me: (f64, f64), goal: (f64, f64)) -> Option<Vec2> {
    let world = 2.0 * idlecore_core::earth::EARTH_HALF_W_UNITS;
    let (dx, dy) = (goal.0 - me.0, goal.1 - me.1);
    let dx = if dx.abs() > world / 2.0 { dx - world * dx.signum() } else { dx };
    let d = dx.hypot(dy);
    (d > ARRIVED).then(|| Vec2::new((dx / d) as f32, (dy / d) as f32))
}

#[allow(clippy::type_complexity)]
pub fn update_compass(
    net: Res<Net>,
    zoom: Res<CameraZoom>,
    windows: Query<&Window>,
    me: Res<crate::player::PlayerTransform>,
    mut places: ResMut<Places>,
    voyage: Res<super::voyage::Voyage>,
    mut root: Query<&mut Node, With<Compass>>,
    mut arrow: Query<&mut UiTransform, With<CompassArrow>>,
    mut text: Query<&mut Text, With<CompassText>>,
) {
    let (Ok(mut node), Ok(window)) = (root.single_mut(), windows.single()) else { return };
    let here = crate::floating_origin::local_to_server(me.translation.truncate());
    let ready = net.address.is_some() && places.me != (0.0, 0.0);
    let goal = places.personal.or(voyage.guide()).filter(|_| ready);
    let dir = goal.and_then(|g| heading(here, g));
    if places.personal.is_some() && goal.is_some() && dir.is_none() {
        places.set_personal(None);
        net.push(NetEvent::Notice("Você chegou ao seu marcador".to_string()));
    }
    let shown = dir.filter(|_| zoom.scale >= crate::world_map::SHOW_BELOW_ZOOM);
    let want = if shown.is_some() { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
    let (Some(dir), Some(goal)) = (shown, goal) else { return };
    let at = edge_point(dir, Vec2::new(window.width(), window.height()) / crate::settings::ui_scale());
    node.left = Val::Px(at.x - HALF);
    node.top = Val::Px(at.y - 22.0);
    if let Ok(mut t) = arrow.single_mut() {
        t.rotation = Rot2::radians(-dir.y.atan2(dir.x));
    }
    if let Ok(mut t) = text.single_mut() {
        let line = distance_text(here, goal);
        if t.0 != line {
            t.0 = line;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrow_points_to_the_marker_and_stops_on_arrival() {
        assert_eq!(heading((0.0, 0.0), (100.0, 0.0)), Some(Vec2::X));
        assert_eq!(heading((0.0, 0.0), (0.0, -100.0)), Some(Vec2::NEG_Y));
        assert_eq!(heading((0.0, 0.0), (5.0, 5.0)), None);
        let w = idlecore_core::earth::EARTH_HALF_W_UNITS;
        assert!(heading((w - 100.0, 0.0), (-w + 100.0, 0.0)).unwrap().x > 0.99);
    }

    #[test]
    fn the_arrow_stays_on_screen() {
        let size = Vec2::new(1280.0, 720.0);
        for i in 0..16 {
            let p = edge_point(Vec2::from_angle(i as f32 * 0.4), size);
            assert!(p.x > 100.0 && p.x < size.x - 100.0 && p.y > 60.0 && p.y < size.y - 60.0);
        }
        assert!(edge_point(Vec2::Y, size).y < size.y * 0.5);
    }
}
