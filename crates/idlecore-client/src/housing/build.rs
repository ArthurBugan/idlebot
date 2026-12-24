use bevy::prelude::*;
use idlecore_core::housing::{self as hs, Group, Layer, Piece, Role, PIECES};

use super::art::HouseArt;
use super::view::{art_key, place_sprite, UNIT};
use super::{slot_of, HouseMap, Reveal, Slot};
use crate::inventory::{stock_line, Inventory, NearChests};
use crate::net::forge::item_label;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::player::PlayerTransform;
use crate::ui::panel::{self, CommandPanel, Tab};
use crate::ui::theme;

#[derive(Resource)]
pub struct HouseBuild {
    pub active: bool,
    pub group: Group,
    pick: [usize; Group::ALL.len()],
    last: Option<(Slot, bool)>,
}

impl Default for HouseBuild {
    fn default() -> Self {
        let first = |g: Group| PIECES.iter().position(|p| p.group() == g).unwrap_or(0);
        Self { active: false, group: Group::Structure, pick: Group::ALL.map(first), last: None }
    }
}

impl HouseBuild {
    fn follow(&mut self, panel: &mut CommandPanel, key: bool) {
        let tab = panel.is_open(Tab::Build);
        if tab || key {
            self.active = tab || !self.active;
        }
        if self.active && (tab || key) {
            panel.close();
        }
    }

    pub fn piece(&self) -> &'static Piece {
        &PIECES[self.pick[self.group as usize]]
    }

    pub fn choose(&mut self, i: usize) {
        self.group = PIECES[i].group();
        self.pick[self.group as usize] = i;
    }

    pub fn step(&mut self, by: i32) {
        let mine: Vec<usize> = (0..PIECES.len()).filter(|i| PIECES[*i].group() == self.group).collect();
        let at = mine.iter().position(|i| *i == self.pick[self.group as usize]).unwrap_or(0) as i32;
        self.pick[self.group as usize] = mine[(at + by).rem_euclid(mine.len() as i32) as usize];
    }

    pub fn turn(&mut self, step: i32) {
        let n = Group::ALL.len() as i32;
        self.group = Group::ALL[(self.group as i32 + step).rem_euclid(n) as usize];
    }
}

pub fn removal_order(selected: Layer) -> [Layer; 4] {
    [selected, Layer::Solid, Layer::Floor, Layer::Roof]
}

pub fn problem(map: &HouseMap, me: Vec2, s: Slot, piece: &Piece, have: impl Fn(&str) -> u64) -> Option<String> {
    let c = Vec2::from(idlecore_core::slots::slot_center(s.0, s.1));
    if c.distance(me) as f64 > hs::REACH {
        return Some("Longe demais: chegue mais perto".to_string());
    }
    if idlecore_core::landmarks::covers(s.0, s.1) {
        return Some("Não dá para construir num lugar antigo".to_string());
    }
    let old = map.get(s, piece.layer());
    if old.is_some_and(|o| !piece.replaces(o)) {
        return Some("Esse espaço já está ocupado".to_string());
    }
    if piece.role == Role::Roof && !hs::roof_supported(s.0, s.1, |x, y| map.encloses((x, y))) {
        return Some("O telhado precisa de uma parede por perto".to_string());
    }
    let missing = piece.missing(|i| have(i) + old.map_or(0, |o| o.cost.iter().filter(|c| c.0 == i).map(|c| u64::from(c.1)).sum()));
    (!missing.is_empty()).then(|| {
        let list: Vec<String> = missing.iter().map(|(i, n)| format!("{n} {}", item_label(i))).collect();
        format!("Falta: {}", list.join(", "))
    })
}

#[derive(Component)]
pub struct HouseRoot;

#[derive(Component)]
pub struct HouseBody;

#[derive(Component)]
pub struct HouseStatus;

#[derive(Component)]
pub struct RoomChip;

#[derive(Component)]
pub struct RoomChipText;

#[derive(Component)]
pub struct Ghost;

#[derive(Component, Clone, Copy)]
pub enum HouseClick {
    Close,
    Group(Group),
    Piece(usize),
}

fn text(s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(s.into()), TextFont { font: panel::ui_font().into(), font_size: FontSize::Px(size), ..default() }, TextColor(color))
}

pub const PANEL_SPAN: f32 = 342.0;
const CHIP_TOP: f32 = 62.0;

pub fn chip_top(boss: Option<(f32, f32)>) -> f32 {
    boss.map_or(CHIP_TOP, |(top, height)| (top + height + 8.0).max(CHIP_TOP))
}

pub fn spawn_house_ui(mut commands: Commands) {
    commands
        .spawn((
            Name::new("house-build"),
            HouseRoot,
            Interaction::default(),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(12.0),
                top: Val::Px(70.0),
                width: Val::Px(PANEL_SPAN - 12.0),
                max_height: Val::Percent(86.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(theme::SPACE_3),
                padding: UiRect::all(Val::Px(theme::SPACE_4)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_LG)),
                display: Display::None,
                ..default()
            },
            theme::vgrad(theme::SURFACE_TOP, theme::SURFACE_BOTTOM),
            BorderColor::all(theme::GOLD.with_alpha(0.5)),
            GlobalZIndex(20),
        ))
        .with_children(|p| {
            p.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|h| {
                h.spawn((text("Construir casa", theme::FONT_TITLE, theme::TEXT_TITLE), theme::shadow()));
                h.spawn((
                    Interaction::default(),
                    HouseClick::Close,
                    theme::button_node(),
                    theme::button_paint(theme::ButtonKind::Secondary, true),
                    children![(crate::settings::HintText("Fechar [B]"), theme::button_label("Fechar [B]", theme::ButtonKind::Secondary, true))],
                ));
            });
            p.spawn((HouseBody, panel::scroll_area(), Node { overflow: Overflow::scroll_y(), min_height: Val::Px(0.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_3), ..default() }));
            p.spawn((HouseStatus, text("", theme::FONT_BODY, theme::TEXT_GOLD)));
            p.spawn((crate::settings::HintText("Clique ou arraste para colocar. Botão direito remove e devolve o material. [Q] e [E] trocam a aba."), text("Clique ou arraste para colocar. Botão direito remove e devolve o material. [Q] e [E] trocam a aba.", theme::FONT_LABEL, theme::TEXT_MUTED)));
        });
    commands.spawn((
        Name::new("room-chip"),
        RoomChip,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(CHIP_TOP),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            justify_content: JustifyContent::Center,
            display: Display::None,
            ..default()
        },
        Pickable::IGNORE,
        children![(
            Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)), ..default() },
            theme::vgrad(theme::HUD_PLATE_TOP, theme::HUD_PLATE_BOTTOM),
            Pickable::IGNORE,
            children![(RoomChipText, text("", theme::FONT_BODY, theme::TEXT_TITLE))],
        )],
    ));
}

pub fn house_keys(keys: Res<ButtonInput<KeyCode>>, net: Res<Net>, name_edit: Option<Res<crate::social::TextEntry>>, mut build: ResMut<HouseBuild>, mut panel: ResMut<CommandPanel>) {
    if net.address.is_none() || name_edit.is_some_and(|e| e.editing()) {
        return;
    }
    build.follow(&mut panel, keys.just_pressed(KeyCode::KeyB));
    if !build.active {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) || panel.open {
        build.active = false;
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        build.turn(-1);
    }
    if keys.just_pressed(KeyCode::KeyE) {
        build.turn(1);
    }
}

pub fn house_clicks(clicks: Query<(&Interaction, &HouseClick), Changed<Interaction>>, mut build: ResMut<HouseBuild>) {
    for (i, click) in &clicks {
        if *i != Interaction::Pressed {
            continue;
        }
        match *click {
            HouseClick::Close => build.active = false,
            HouseClick::Group(g) => build.group = g,
            HouseClick::Piece(i) => build.choose(i),
        }
        crate::audio::emit(crate::audio::Cue::UiConfirm, 0.25);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn house_cursor(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    widgets: Query<&Interaction>,
    minimap: Res<crate::minimap::MinimapState>,
    me: Res<PlayerTransform>,
    inv: Res<Inventory>,
    near: Res<NearChests>,
    map: Res<HouseMap>,
    mut art: ResMut<HouseArt>,
    mut images: ResMut<Assets<Image>>,
    mut build: ResMut<HouseBuild>,
    mut net: ResMut<Net>,
    mut ghosts: Query<(Entity, &mut Sprite, &mut Transform), With<Ghost>>,
    mut status: Query<(&mut Text, &mut TextColor), With<HouseStatus>>,
) {
    let on_ui = widgets.iter().any(|i| *i != Interaction::None) || crate::minimap::cursor_on_minimap(&windows, &minimap);
    let cursor = (build.active && !on_ui)
        .then(|| {
            let (camera, xf) = cameras.single().ok()?;
            camera.viewport_to_world_2d(xf, windows.single().ok()?.cursor_position()?).ok()
        })
        .flatten();
    let Some(cursor) = cursor else {
        for (e, ..) in &ghosts {
            commands.entity(e).despawn();
        }
        build.last = None;
        return;
    };
    let piece = build.piece();
    let raise = if piece.role == Role::Roof { super::art::WALL_PX as f32 * UNIT } else { 0.0 };
    let slot = slot_of(cursor - Vec2::Y * raise);
    let here = me.translation.truncate();
    let issue = problem(&map, here, slot, piece, |i| near.with_bag(&inv, i));
    let same = map.get(slot, piece.layer()).is_some_and(|o| o.id == piece.id);
    if let Ok((mut t, mut color)) = status.single_mut() {
        let want = match (&issue, same) {
            (Some(p), false) => p.clone(),
            _ => format!("{} pronta para colocar", piece.label),
        };
        if t.0 != want {
            t.0 = want;
        }
        color.set_if_neq(TextColor(if issue.is_some() && !same { theme::BAD } else { theme::GOOD }));
    }
    if let Some((image, size)) = art.get(art_key(&map, slot, piece, false, false), &mut images) {
        let at = place_sprite(piece, slot, slot.1) + Vec3::Z * if piece.role == Role::Floor { 1.0 } else { 0.4 };
        let tint = if issue.is_none() { Color::srgba(0.75, 1.0, 0.75, 0.75) } else { Color::srgba(1.0, 0.4, 0.4, 0.55) };
        match ghosts.single_mut() {
            Ok((_, mut sprite, mut tf)) => {
                *sprite = Sprite { image, custom_size: Some(size * UNIT), color: tint, ..default() };
                tf.translation = at;
            }
            Err(_) => {
                commands.spawn((
                    Ghost,
                    Sprite { image, custom_size: Some(size * UNIT), color: tint, ..default() },
                    bevy::sprite::Anchor::BOTTOM_CENTER,
                    Transform::from_translation(at),
                ));
            }
        }
    }
    let removing = mouse.pressed(MouseButton::Right);
    if !removing && !mouse.pressed(MouseButton::Left) {
        build.last = None;
        return;
    }
    if build.last == Some((slot, removing)) {
        return;
    }
    let first = build.last.is_none();
    build.last = Some((slot, removing));
    let tx = net.sender();
    let (sx, sy) = slot;
    if removing {
        let Some(layer) = removal_order(piece.layer()).into_iter().find(|l| map.get(slot, *l).is_some()) else { return };
        use crate::net::gen::remove_block_reducer::remove_block;
        send_reducer(&mut net, |r| r.remove_block_then(sx, sy, layer as u8, reducer_report("remove_block", tx, 0)));
    } else if issue.is_none() {
        use crate::net::gen::place_block_reducer::place_block;
        send_reducer(&mut net, |r| r.place_block_then(sx, sy, piece.id.to_string(), reducer_report("place_block", tx, 0)));
    } else if first {
        crate::audio::emit(crate::audio::Cue::UiError, 0.3);
    }
}

fn cost_line(piece: &Piece, inv: &Inventory, near: &NearChests) -> String {
    piece.cost.iter().map(|(i, n)| stock_line(item_label(i), near.with_bag(inv, i), u64::from(*n), near.count(i))).collect::<Vec<_>>().join(" · ")
}

type UiKey = (Group, &'static str, Vec<String>, bool);

pub fn rebuild_house_ui(
    mut commands: Commands,
    build: Res<HouseBuild>,
    inv: Res<Inventory>,
    near: Res<NearChests>,
    mut art: ResMut<HouseArt>,
    mut images: ResMut<Assets<Image>>,
    mut root: Query<&mut Node, With<HouseRoot>>,
    body: Query<Entity, With<HouseBody>>,
    mut shown: Local<Option<UiKey>>,
) {
    let Ok(mut node) = root.single_mut() else { return };
    let want = if build.active { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
    if !build.active {
        return;
    }
    let can = |p: &Piece| p.missing(|i| near.with_bag(&inv, i)).is_empty();
    let ready = art.sources.is_some();
    let key: UiKey = (build.group, build.piece().id, PIECES.iter().filter(|p| p.group() == build.group).map(|p| cost_line(p, &inv, &near)).collect(), ready);
    if shown.as_ref() == Some(&key) {
        return;
    }
    *shown = Some(key);
    let Ok(body) = body.single() else { return };
    commands.entity(body).despawn_children();
    commands.entity(body).with_children(|b| {
        b.spawn(Node { column_gap: Val::Px(theme::SPACE_2), ..default() }).with_children(|tabs| {
            for g in Group::ALL {
                let kind = if g == build.group { theme::ButtonKind::Primary } else { theme::ButtonKind::Secondary };
                tabs.spawn((
                    Interaction::default(),
                    HouseClick::Group(g),
                    Node { flex_grow: 1.0, padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)), ..theme::button_node() },
                    theme::button_paint(kind, true),
                    children![theme::button_label(g.label(), kind, true)],
                ));
            }
        });
        for (i, p) in PIECES.iter().enumerate().filter(|(_, p)| p.group() == build.group) {
            let picked = p.id == build.piece().id;
            let icon = art.get(super::art::ArtKey::plain(p), &mut images);
            b.spawn((
                Interaction::default(),
                HouseClick::Piece(i),
                Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(theme::SPACE_4),
                    padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(3.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                    ..default()
                },
                theme::vgrad(theme::CARD_TOP, theme::CARD_BOTTOM),
                BorderColor::all(if picked { theme::GOLD_BRIGHT } else { theme::CARD_BORDER }),
            ))
            .with_children(|row| {
                row.spawn((
                    Node { width: Val::Px(38.0), height: Val::Px(38.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                    Pickable::IGNORE,
                ))
                .with_children(|slot| {
                    if let Some((image, size)) = icon {
                        let k = 36.0 / size.max_element();
                        slot.spawn((ImageNode::new(image), Node { width: Val::Px(size.x * k), height: Val::Px(size.y * k), ..default() }, Pickable::IGNORE));
                    }
                });
                row.spawn((Node { flex_direction: FlexDirection::Column, ..default() }, Pickable::IGNORE)).with_children(|t| {
                    t.spawn((text(p.label, theme::FONT_BODY, theme::TEXT_TITLE), Pickable::IGNORE));
                    let mut line = cost_line(p, &inv, &near);
                    if p.comfort > 0 {
                        line.push_str(&format!("  ·  conforto +{}", p.comfort));
                    }
                    t.spawn((text(line, theme::FONT_LABEL, if can(p) { theme::GOOD } else { theme::BAD }), Pickable::IGNORE));
                });
            });
        }
    });
}

pub fn update_house_status(
    build: Res<HouseBuild>,
    map: Res<HouseMap>,
    reveal: Res<Reveal>,
    sites: Res<super::sites::SiteLog>,
    themes: Res<crate::themes::Themes>,
    herd: Res<crate::beasts::Herd>,
    rivers: Res<crate::world_floor::Rivers>,
    me: Res<PlayerTransform>,
    mut chip: Query<&mut Node, With<RoomChip>>,
    boss: Query<(&Node, &ComputedNode), (With<crate::boss_hud::BossBar>, Without<RoomChip>)>,
    mut label: Query<&mut Text, With<RoomChipText>>,
) {
    let line = crate::places::hint(me.translation.truncate()).or_else(|| herd.line.clone()).or_else(|| rivers.near.map(|f| f.name().to_string())).or_else(|| themes.line.clone()).or_else(|| sites.line.clone()).or_else(|| room_line(&map, &reveal, build.active)).map(|l| crate::settings::hint(&l));
    if let Ok(mut n) = chip.single_mut() {
        let want = if line.is_some() { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
        let shown = boss.single().ok().filter(|(b, _)| b.display != Display::None);
        let top = Val::Px(chip_top(shown.map(|(b, c)| (if let Val::Px(t) = b.top { t } else { 0.0 }, c.size().y * c.inverse_scale_factor()))));
        if n.top != top {
            n.top = top;
        }
    }
    if let (Ok(mut t), Some(line)) = (label.single_mut(), line) {
        if t.0 != line {
            t.0 = line;
        }
    }
}

pub fn room_line(map: &HouseMap, reveal: &Reveal, building: bool) -> Option<String> {
    let room = reveal.room.as_ref()?;
    if !room.sealed {
        return None;
    }
    let bed = room.cells.iter().any(|c| map.get(*c, Layer::Solid).is_some_and(|p| p.id == hs::BED));
    let status = room.status();
    match (room.is_home(), bed) {
        (true, true) => Some(format!("{status} · [T] na cama descansa")),
        (true, false) => Some(format!("{status} · falta uma cama")),
        (false, _) => building.then_some(status),
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::house;
    use super::*;

    fn center(s: Slot) -> Vec2 {
        Vec2::from(idlecore_core::slots::slot_center(s.0, s.1))
    }

    #[test]
    fn the_build_tab_and_the_key_both_open_the_house_builder() {
        let mut build = HouseBuild::default();
        let mut panel = CommandPanel { open: true, tab: Tab::Build };
        build.follow(&mut panel, false);
        assert!(build.active && !panel.open);
        build.follow(&mut panel, false);
        assert!(build.active);
        build.follow(&mut panel, true);
        assert!(!build.active);
        panel.open = true;
        panel.tab = Tab::Inventory;
        build.follow(&mut panel, true);
        assert!(build.active && !panel.open);
    }

    #[test]
    fn the_place_line_moves_below_the_boss_bar() {
        assert_eq!(chip_top(None), CHIP_TOP);
        assert_eq!(chip_top(Some((64.0, 80.0))), 152.0);
        assert_eq!(chip_top(Some((0.0, 0.0))), CHIP_TOP);
    }

    #[test]
    fn building_explains_what_is_wrong() {
        let m = house(6, 5);
        let wall = hs::get("wall_stone").unwrap();
        let rich = |_: &str| 99;
        assert_eq!(problem(&m, center((8, 0)), (8, 0), wall, rich), None);
        assert!(problem(&m, center((8, 0)), (40, 0), wall, rich).unwrap().contains("Longe"));
        assert!(problem(&m, center((8, 0)), (8, 0), wall, |_| 0).unwrap().contains("2 Pedra"));
        assert!(problem(&m, center((20, 0)), (20, 0), hs::get("roof_slate").unwrap(), rich).unwrap().contains("parede"));
    }

    #[test]
    fn swapping_a_wall_counts_the_material_that_comes_back() {
        let m = house(6, 5);
        let window = hs::get("window_wood").unwrap();
        let have = |i: &str| u64::from(i == idlecore_core::crafting::STONE);
        assert_eq!(problem(&m, center((0, 2)), (0, 2), window, have), None);
        assert!(problem(&m, center((0, 2)), (0, 2), hs::get("wall_wood").unwrap(), |_| 99).is_some());
    }

    #[test]
    fn cost_shows_bag_and_chests() {
        let mut inv = Inventory::default();
        inv.counts.insert("Wood".into(), 4);
        let mut near = NearChests::default();
        near.totals.insert("Wood".into(), 8);
        assert_eq!(cost_line(hs::get("wall_wood").unwrap(), &inv, &near), "Madeira 12/2 (8 no baú)");
        assert_eq!(cost_line(hs::get("wall_stone").unwrap(), &inv, &near), "Pedra 0/2");
    }

    #[test]
    fn tabs_remember_their_piece() {
        let mut b = HouseBuild::default();
        let bed = PIECES.iter().position(|p| p.id == hs::BED).unwrap();
        b.choose(bed);
        assert_eq!(b.piece().id, hs::BED);
        b.turn(1);
        assert_eq!(b.group, Group::Rare);
        b.turn(1);
        assert_eq!(b.group, Group::Structure);
        b.turn(-2);
        assert_eq!(b.piece().id, hs::BED);
    }

    #[test]
    fn right_click_starts_with_the_layer_being_edited() {
        assert_eq!(removal_order(Layer::Roof)[0], Layer::Roof);
        assert_eq!(removal_order(Layer::Floor)[0], Layer::Floor);
    }

    #[test]
    fn room_line_guides_the_player() {
        let mut m = house(6, 5);
        let mut r = Reveal::default();
        r.update(&m, (2, 2));
        assert!(room_line(&m, &r, false).unwrap().contains("falta uma cama"));
        m.put((3, 3), hs::get(hs::BED).unwrap());
        assert!(room_line(&m, &r, false).unwrap().contains("[T]"));
        r.update(&m, (30, 30));
        assert_eq!(room_line(&m, &r, true), None);
    }
}
