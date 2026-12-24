use bevy::prelude::*;
use idlecore_core::housing::{self as hs, Layer};

use super::build::full_name;
use super::{HouseBuild, HouseMap, Slot};
use crate::ui::theme;

const LINGER: f32 = 2.5;
const FADE: f32 = super::build::RECHECK * 2.0;

#[derive(Resource, Default)]
pub struct Pointed {
    lines: Vec<String>,
    at: f32,
}

impl Pointed {
    pub fn point(&mut self, lines: Vec<String>, now: f32) {
        self.lines = lines;
        self.at = now;
    }
}

pub fn about(map: &HouseMap, slot: Slot, layers: impl IntoIterator<Item = Layer>, named: impl Fn(&str) -> String) -> Vec<String> {
    let Some((layer, owner)) = layers.into_iter().find_map(|l| map.owner(slot, l).map(|o| (l, o))) else { return Vec::new() };
    let (mut piece, mut look) = (map.get(slot, layer), map.look(slot, layer));
    if piece.is_some_and(|p| p.id == hs::PART) {
        let home = hs::part_anchor(slot, look);
        (piece, look) = (map.get(home, layer), map.look(home, layer));
    }
    let Some(piece) = piece else { return Vec::new() };
    let who = if owner == map.me { "você".to_string() } else { named(owner) };
    let comfort = if piece.comfort > 0 { format!("Conforto +{}", piece.comfort) } else { "Não dá conforto".to_string() };
    vec![full_name(piece, look), format!("Dono: {who}"), comfort]
}

#[derive(Component)]
pub struct LabelRoot;

#[derive(Component)]
pub struct LabelLine(usize);

pub fn spawn_label(mut commands: Commands) {
    commands
        .spawn((
            Name::new("house-label"),
            LabelRoot,
            Node {
                position_type: PositionType::Absolute,
                display: Display::None,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(1.0),
                padding: UiRect::axes(Val::Px(9.0), Val::Px(5.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                ..default()
            },
            theme::vgrad(theme::SURFACE_TOP, theme::SURFACE_BOTTOM),
            BorderColor::all(theme::GOLD.with_alpha(0.45)),
            GlobalZIndex(19),
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            for i in 0..3 {
                let (size, color) = if i == 0 { (theme::FONT_BODY, theme::TEXT_TITLE) } else { (theme::FONT_LABEL, theme::TEXT_MUTED) };
                p.spawn((LabelLine(i), theme::text("", size, color), TextLayout::new(Justify::Left, bevy::text::LineBreak::NoWrap), Pickable::IGNORE));
            }
        });
}

pub fn place_label(at: Vec2, size: Vec2, screen: Vec2) -> Vec2 {
    let right = at.x + 22.0 + size.x <= screen.x;
    let x = if right { at.x + 22.0 } else { at.x - 22.0 - size.x };
    Vec2::new(x, at.y - size.y * 0.5).clamp(Vec2::splat(6.0), (screen - size - 6.0).max(Vec2::splat(6.0)))
}

#[allow(clippy::type_complexity)]
pub fn draw_label(
    time: Res<Time>,
    build: Res<HouseBuild>,
    ask: Res<super::ask::Asking>,
    pointed: Res<Pointed>,
    windows: Query<&Window>,
    mut root: Query<(&mut Node, &ComputedNode), With<LabelRoot>>,
    mut texts: Query<(&LabelLine, &mut Text)>,
    mut last: Local<Vec2>,
) {
    let (Ok((mut node, size)), Ok(window)) = (root.single_mut(), windows.single()) else { return };
    let hold = if crate::touch::is_touch_device() { LINGER } else { FADE };
    let show = build.active && ask.0.is_none() && !pointed.lines.is_empty() && time.elapsed_secs() - pointed.at < hold;
    let want = if show { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
    if !show {
        return;
    }
    for (line, mut t) in &mut texts {
        t.set_if_neq(Text(pointed.lines.get(line.0).cloned().unwrap_or_default()));
    }
    let ui = crate::settings::ui_scale();
    if let Some(c) = window.cursor_position() {
        *last = c / ui;
    }
    let screen = Vec2::new(window.width() / ui - super::PANEL_SPAN, window.height() / ui);
    let at = place_label(*last, size.size() * size.inverse_scale_factor(), screen);
    if node.left != Val::Px(at.x) || node.top != Val::Px(at.y) {
        node.left = Val::Px(at.x);
        node.top = Val::Px(at.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_tells_its_name_owner_and_comfort() {
        let mut m = HouseMap { me: "ana".into(), ..default() };
        m.put_owned((0, 0), hs::get(hs::BED).unwrap(), 1, "ana");
        m.put_owned((1, 0), hs::get("wall_wood").unwrap(), 0, "bia");
        m.put((2, 0), hs::get(hs::BED).unwrap());
        let say = |s| about(&m, s, Layer::ALL, |o| o.to_uppercase());
        assert_eq!(say((0, 0))[..2], ["Cama · Azul".to_string(), "Dono: você".to_string()]);
        assert!(say((0, 0))[2].starts_with("Conforto +"));
        assert_eq!(say((1, 0))[1..], ["Dono: BIA".to_string(), "Não dá conforto".to_string()]);
        assert!(say((2, 0)).is_empty() && say((9, 9)).is_empty());
    }

    #[test]
    fn any_part_of_a_big_piece_answers_for_the_whole() {
        let mut m = HouseMap { me: "ana".into(), ..default() };
        m.put_owned((0, 0), hs::get("barn").unwrap(), 0, "ana");
        let kind = hs::part_kind(2, 1);
        m.put_owned((2, 1), hs::get(&kind).unwrap(), hs::split(&kind).1, "ana");
        assert_eq!(about(&m, (2, 1), Layer::ALL, |o| o.into()), about(&m, (0, 0), Layer::ALL, |o| o.into()));
    }

    #[test]
    fn the_label_has_a_line_for_each_fact() {
        let mut app = App::new();
        app.add_systems(Startup, spawn_label);
        app.update();
        assert_eq!(app.world_mut().query::<&LabelLine>().iter(app.world()).count(), 3);
    }

    #[test]
    fn the_label_stays_on_the_screen_beside_the_cursor() {
        let (size, screen) = (Vec2::new(100.0, 40.0), Vec2::new(400.0, 300.0));
        assert_eq!(place_label(Vec2::new(50.0, 100.0), size, screen), Vec2::new(72.0, 80.0));
        assert_eq!(place_label(Vec2::new(390.0, 100.0), size, screen).x, 268.0);
        assert_eq!(place_label(Vec2::new(50.0, 2.0), size, screen).y, 6.0);
    }
}
