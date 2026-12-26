use bevy::prelude::*;
use idlecore_core::housing::{self as hs, Group, Layer, Piece, Role, PIECES};

use super::art::{ArtKey, HouseArt};
use super::ask::{about_chest, Asking};
use super::ground::{stored_kinds, Here};
use super::label::Pointed;
use super::land::{self, LandPick, LAND_HINT};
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
    pub land: bool,
    pub wait_release: bool,
    pub group: Group,
    pick: [usize; Group::ALL.len()],
    looks: std::collections::HashMap<usize, u8>,
    last: Option<(Slot, bool)>,
}

impl Default for HouseBuild {
    fn default() -> Self {
        let first = |g: Group| PIECES.iter().position(|p| p.group() == g).unwrap_or(0);
        Self { active: false, land: false, wait_release: false, group: Group::Structure, pick: Group::ALL.map(first), looks: default(), last: None }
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

    pub fn look(&self) -> u8 {
        self.look_of(self.pick[self.group as usize])
    }

    pub fn look_of(&self, i: usize) -> u8 {
        self.looks.get(&i).copied().unwrap_or(0)
    }

    pub fn dress(&mut self, look: u8) {
        self.looks.insert(self.pick[self.group as usize], look);
    }

    pub fn next_look(&mut self) -> bool {
        let n = self.piece().looks.len() as u8;
        if n < 2 {
            return false;
        }
        self.dress((self.look() + 1) % n);
        true
    }

    pub fn choose(&mut self, i: usize) {
        self.land = false;
        self.group = PIECES[i].group();
        self.pick[self.group as usize] = i;
    }

    pub fn step(&mut self, by: i32) {
        if self.land {
            return;
        }
        let mine: Vec<usize> = (0..PIECES.len()).filter(|i| PIECES[*i].group() == self.group).collect();
        let at = mine.iter().position(|i| *i == self.pick[self.group as usize]).unwrap_or(0) as i32;
        self.pick[self.group as usize] = mine[(at + by).rem_euclid(mine.len() as i32) as usize];
    }

    pub fn turn(&mut self, step: i32) {
        let n = Group::ALL.len() as i32;
        let now = if self.land { n } else { self.group as i32 };
        let next = (now + step).rem_euclid(n + 1);
        self.land = next == n;
        if !self.land {
            self.group = Group::ALL[next as usize];
        }
    }
}

pub fn removal_order(selected: Layer) -> [Layer; 5] {
    [selected, Layer::Hang, Layer::Solid, Layer::Floor, Layer::Roof]
}

pub fn problem(here: &Here, me: Vec2, s: Slot, (piece, look): (&Piece, u8), have: impl Fn(&str) -> u64) -> Option<String> {
    let map = here.map;
    if let Err(no) = hs::permit(here, crate::floating_origin::local_to_server(me), s, piece, look) {
        return Some(no.text());
    }
    if piece.role == Role::Hang && !super::view::faces_front(map, s) {
        return Some("Só dá para pendurar na parede vista de frente".to_string());
    }
    let old = map.get(s, piece.layer());
    let missing = piece.missing(|i| have(i) + old.map_or(0, |o| o.cost.iter().filter(|c| c.0 == i).map(|c| u64::from(c.1)).sum()));
    (!missing.is_empty()).then(|| {
        let list: Vec<String> = missing.iter().map(|(i, n)| format!("{n} {}", item_label(i))).collect();
        format!("Falta: {}", list.join(", "))
    })
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct Aim<'w, 's> {
    windows: Query<'w, 's, &'static Window>,
    cameras: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<crate::plugins::camera::MainCam>>,
    widgets: Query<'w, 's, &'static Interaction>,
    minimap: Res<'w, crate::minimap::MinimapState>,
}

impl Aim<'_, '_> {
    pub fn world(&self) -> Option<Vec2> {
        if self.widgets.iter().any(|i| *i != Interaction::None) || crate::minimap::cursor_on_minimap(&self.windows, &self.minimap) {
            return None;
        }
        let (camera, xf) = self.cameras.single().ok()?;
        camera.viewport_to_world_2d(xf, self.windows.single().ok()?.cursor_position()?).ok()
    }
}

#[derive(Component)]
pub struct HouseRoot;

#[derive(Component)]
pub struct HouseBody;

#[derive(Component)]
pub struct HouseTabs;

#[derive(Component)]
pub struct PickedRow(f32);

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
    Look(u8),
    Land(bool),
}

#[derive(Component)]
pub struct HintFor(bool);

fn text(s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(s.into()), TextFont { font: panel::ui_font().into(), font_size: FontSize::Px(size), ..default() }, TextColor(color))
}

pub const PANEL_SPAN: f32 = 342.0;
pub const BUILD_HINT: &str = "Clique ou arraste para colocar. Botão direito remove e devolve o material. [Q] e [E] trocam a aba, [R] troca a cor.";
const CHIP_TOP: f32 = 62.0;
const SWATCH: f32 = 46.0;
const SWATCH_GAP: f32 = 5.0;
const SWATCHES_WIDE: usize = 6;
const SETTLE_FRAMES: u8 = 3;
pub(super) const RECHECK: f32 = 0.15;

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
                bottom: Val::Px(12.0),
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
            p.spawn((HouseTabs, Node { column_gap: Val::Px(theme::SPACE_2), row_gap: Val::Px(theme::SPACE_2), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }));
            p.spawn((HouseBody, panel::scroll_area(), Node { flex_grow: 1.0, overflow: Overflow::scroll_y(), min_height: Val::Px(0.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_3), ..default() }));
            p.spawn((HouseStatus, text("", theme::FONT_BODY, theme::TEXT_GOLD)));
            for (land, hint) in [(false, BUILD_HINT), (true, LAND_HINT)] {
                p.spawn((HintFor(land), crate::settings::HintText(hint), text(hint, theme::FONT_LABEL, theme::TEXT_MUTED), Node { display: if land { Display::None } else { Display::Flex }, ..default() }));
            }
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

pub fn house_keys(keys: Res<ButtonInput<KeyCode>>, net: Res<Net>, name_edit: Option<Res<crate::social::TextEntry>>, ask: Res<Asking>, mut build: ResMut<HouseBuild>, mut panel: ResMut<CommandPanel>) {
    if net.address.is_none() || name_edit.is_some_and(|e| e.editing()) {
        return;
    }
    build.follow(&mut panel, keys.just_pressed(KeyCode::KeyB));
    if !build.active || ask.0.is_some() {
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
    if keys.just_pressed(KeyCode::KeyR) && !build.land && build.next_look() {
        crate::audio::emit(crate::audio::Cue::UiConfirm, 0.25);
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
            HouseClick::Land(on) => build.land = on,
            HouseClick::Piece(i) => build.choose(i),
            HouseClick::Look(n) => build.dress(n),
        }
        crate::audio::emit(crate::audio::Cue::UiConfirm, 0.25);
    }
}

type Checked = (Slot, &'static str, u8, u64);

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn house_cursor(
    mut commands: Commands,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    aim: Aim,
    me: Res<PlayerTransform>,
    (inv, near, map): (Res<Inventory>, Res<NearChests>, Res<HouseMap>),
    mut art: ResMut<HouseArt>,
    mut images: ResMut<Assets<Image>>,
    (mut build, mut ask, mut pointed): (ResMut<HouseBuild>, ResMut<Asking>, ResMut<Pointed>),
    mut net: ResMut<Net>,
    mut ghosts: Query<(Entity, &mut Sprite, &mut Transform), With<Ghost>>,
    mut status: Query<(&mut Text, &mut TextColor), With<HouseStatus>>,
    mut checked: Local<Option<(Checked, f32, Option<String>)>>,
) {
    let cursor = (build.active && !build.land && ask.0.is_none()).then(|| aim.world()).flatten();
    let Some(cursor) = cursor else {
        for (e, ..) in &ghosts {
            commands.entity(e).despawn();
        }
        build.last = None;
        return;
    };
    let (piece, look) = (build.piece(), build.look());
    let raise = if piece.role == Role::Roof { super::art::WALL_PX as f32 * UNIT } else { 0.0 };
    let slot = under(slot_of(cursor - Vec2::Y * raise), piece);
    let here = me.translation.truncate();
    let key = (slot, piece.id, look, map.version);
    let now = time.elapsed_secs();
    if checked.as_ref().is_none_or(|c| c.0 != key || now - c.1 > RECHECK) {
        let guard = net.conn.lock().unwrap();
        let ground = Here { map: &map, conn: guard.as_ref() };
        *checked = Some((key, now, problem(&ground, here, slot, (piece, look), |i| near.with_bag(&inv, i))));
        let below = slot_of(cursor);
        let seen = super::label::about(&map, below, removal_order(piece.layer()), |o| guard.as_ref().map_or_else(|| o.to_string(), |c| crate::social::name_of(c, o)));
        pointed.point(seen, now);
    }
    let issue = checked.as_ref().and_then(|c| c.2.clone());
    if let Ok((mut t, mut color)) = status.single_mut() {
        t.set_if_neq(Text(issue.clone().unwrap_or_else(|| format!("{} · pronto para colocar", full_name(piece, look)))));
        color.set_if_neq(TextColor(if issue.is_some() { theme::BAD } else { theme::GOOD }));
    }
    if let Some((image, size)) = art.get(art_key(&map, slot, piece, look, false, false), &mut images) {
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
    if build.wait_release {
        build.wait_release = mouse.pressed(MouseButton::Left) || mouse.pressed(MouseButton::Right);
        return;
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
    let stored = |s: Slot| net.conn.lock().unwrap().as_ref().map_or(0, |c| stored_kinds(c, s));
    let question = if removing {
        removal_order(piece.layer()).into_iter().find(|l| map.get(slot, *l).is_some()).filter(|_| map.owner(slot, Layer::Solid) == Some(map.me.as_str())).and_then(|l| about_chest(&map, slot, l, None, stored))
    } else if issue.is_none() {
        about_chest(&map, slot, piece.layer(), Some((piece, look)), stored)
    } else {
        None
    };
    if question.is_some() {
        ask.0 = question;
        return;
    }
    if removing {
        let Some(layer) = removal_order(piece.layer()).into_iter().find(|l| map.get(slot, *l).is_some()) else { return };
        use crate::net::gen::remove_block_reducer::remove_block;
        send_reducer(&mut net, |r| r.remove_block_then(sx, sy, layer as u8, reducer_report("remove_block", tx, 0)));
    } else if issue.is_none() {
        use crate::net::gen::place_block_reducer::place_block;
        send_reducer(&mut net, |r| r.place_block_then(sx, sy, hs::kind_of(piece.id, look), reducer_report("place_block", tx, 0)));
    } else if first {
        crate::audio::emit(crate::audio::Cue::UiError, 0.3);
    }
}

fn under(cursor: Slot, piece: &Piece) -> Slot {
    (cursor.0 - (piece.size.0 - 1) / 2, cursor.1)
}

fn icon_key(piece: &Piece, look: u8) -> ArtKey {
    let mask = if matches!(piece.role, Role::Fence | Role::Gate) { super::art::E | super::art::W } else { 0 };
    ArtKey { mask, ..ArtKey::looked(piece, look) }
}

pub(super) fn full_name(piece: &Piece, look: u8) -> String {
    piece.look_name(look).map_or_else(|| piece.label.to_string(), |l| format!("{} · {l}", piece.label))
}

fn note_of(piece: &Piece) -> Option<String> {
    let size = piece.big().then(|| format!("Ocupa {} por {} espaços", piece.size.0, piece.size.1));
    let lines: Vec<String> = idlecore_core::makers::about(piece.id).map(str::to_string).into_iter().chain(size).collect();
    (!lines.is_empty()).then(|| lines.join(". "))
}

fn cost_line(piece: &Piece, inv: &Inventory, near: &NearChests) -> String {
    piece.cost.iter().map(|(i, n)| stock_line(item_label(i), near.with_bag(inv, i), u64::from(*n), near.count(i))).collect::<Vec<_>>().join(" · ")
}

type UiKey = (Group, &'static str, u8, Vec<String>, bool, Option<land::Face>);

pub fn rebuild_house_ui(
    mut commands: Commands,
    build: Res<HouseBuild>,
    inv: Res<Inventory>,
    near: Res<NearChests>,
    (map, pick): (Res<HouseMap>, Res<LandPick>),
    mut art: ResMut<HouseArt>,
    mut images: ResMut<Assets<Image>>,
    mut root: Query<&mut Node, (With<HouseRoot>, Without<HintFor>)>,
    mut hints: Query<(&HintFor, &mut Node), Without<HouseRoot>>,
    body: Query<Entity, With<HouseBody>>,
    tabs: Query<Entity, With<HouseTabs>>,
    mut scroll: Query<&mut ScrollPosition, With<HouseBody>>,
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
    let key: UiKey = (build.group, build.piece().id, build.look(), PIECES.iter().filter(|p| p.group() == build.group).map(|p| cost_line(p, &inv, &near)).collect(), ready, build.land.then(|| land::face(&map, &pick)));
    if shown.as_ref() == Some(&key) {
        return;
    }
    if shown.as_ref().is_some_and(|k| k.0 != key.0 || k.5.is_some() != key.5.is_some()) {
        for mut s in &mut scroll {
            s.0.y = 0.0;
        }
    }
    for (hint, mut n) in &mut hints {
        let want = if hint.0 == build.land { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
    }
    let face = key.5.clone();
    *shown = Some(key);
    let (Ok(body), Ok(tabs)) = (body.single(), tabs.single()) else { return };
    commands.entity(tabs).despawn_children();
    commands.entity(tabs).with_children(|tabs| {
        for (on, label) in [(false, "Peças"), (true, "Terreno")] {
            let kind = if on == build.land { theme::ButtonKind::Primary } else { theme::ButtonKind::Secondary };
            tabs.spawn((Interaction::default(), HouseClick::Land(on), Node { width: Val::Percent(49.0), padding: UiRect::axes(Val::Px(2.0), Val::Px(5.0)), ..theme::button_node() }, theme::button_paint(kind, true), children![theme::button_label(label, kind, true)]));
        }
        for g in Group::ALL.into_iter().filter(|_| !build.land) {
            let kind = if g == build.group { theme::ButtonKind::Primary } else { theme::ButtonKind::Secondary };
            tabs.spawn((
                Interaction::default(),
                HouseClick::Group(g),
                Node { width: Val::Percent(23.9), padding: UiRect::axes(Val::Px(2.0), Val::Px(3.0)), ..theme::button_node() },
                theme::button_paint(kind, true),
                children![theme::button_label(g.label(), kind, true)],
            ));
        }
    });
    commands.entity(body).despawn_children();
    commands.entity(body).with_children(|b| {
        if let Some(f) = &face {
            land::panel(b, f);
            return;
        }
        for (i, p) in PIECES.iter().enumerate().filter(|(_, p)| p.group() == build.group) {
            let picked = p.id == build.piece().id;
            let icon = art.get(icon_key(p, build.look_of(i)), &mut images);
            let swatches: Vec<(u8, Handle<Image>, Vec2)> = (0..if picked { p.looks.len() as u8 } else { 0 }).filter_map(|n| art.get(icon_key(p, n), &mut images).map(|(h, s)| (n, h, s))).collect();
            let chosen = build.look_of(i);
            b.spawn((
                Interaction::default(),
                HouseClick::Piece(i),
                Node {
                    align_items: AlignItems::Center,
                    flex_shrink: 0.0,
                    column_gap: Val::Px(theme::SPACE_4),
                    padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(3.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                    ..default()
                },
                theme::vgrad(theme::CARD_TOP, theme::CARD_BOTTOM),
                BorderColor::all(if picked { theme::GOLD_BRIGHT } else { theme::CARD_BORDER }),
            ))
            .insert_if(PickedRow(swatches.len().div_ceil(SWATCHES_WIDE) as f32 * (SWATCH + SWATCH_GAP)), || picked)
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
                row.spawn((Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_shrink: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), ..default() }, Pickable::IGNORE)).with_children(|t| {
                    t.spawn((Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), ..default() }, Pickable::IGNORE)).with_children(|top| {
                        top.spawn((text(if picked { full_name(p, chosen) } else { p.label.to_string() }, theme::FONT_BODY, theme::TEXT_TITLE), Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), ..default() }, Pickable::IGNORE));
                        if p.comfort > 0 {
                            top.spawn((text(format!("conforto +{}", p.comfort), theme::FONT_LABEL, theme::TEXT_GOLD), Node { flex_shrink: 0.0, ..default() }, Pickable::IGNORE));
                        }
                    });
                    let line = cost_line(p, &inv, &near);
                    t.spawn((text(line, theme::FONT_LABEL, if can(p) { theme::GOOD } else { theme::BAD }), Pickable::IGNORE));
                    if let Some(note) = note_of(p).filter(|_| picked || p.shelf == Some(Group::Farm)) {
                        t.spawn((text(note, theme::FONT_LABEL, theme::TEXT_MUTED), Pickable::IGNORE));
                    }
                });
            });
            if swatches.len() > 1 {
                b.spawn(Node { flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, column_gap: Val::Px(SWATCH_GAP), row_gap: Val::Px(SWATCH_GAP), ..default() }).with_children(|w| {
                    for (n, image, size) in swatches {
                        let k = (SWATCH - 8.0) / size.max_element();
                        w.spawn((
                            Interaction::default(),
                            HouseClick::Look(n),
                            Node {
                                width: Val::Px(SWATCH),
                                height: Val::Px(SWATCH),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(if n == chosen { 2.0 } else { 1.0 })),
                                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                                ..default()
                            },
                            theme::vgrad(theme::CARD_TOP, theme::CARD_BOTTOM),
                            BorderColor::all(if n == chosen { theme::GOLD_BRIGHT } else { theme::CARD_BORDER }),
                            children![(ImageNode::new(image), Node { width: Val::Px(size.x * k), height: Val::Px(size.y * k), ..default() }, Pickable::IGNORE)],
                        ));
                    }
                });
            }
        }
    });
}

pub fn scroll_to_show(scroll: f32, view: f32, top: f32, height: f32) -> f32 {
    let height = height.min(view);
    if top < 0.0 {
        (scroll + top).max(0.0)
    } else if top + height > view {
        scroll + top + height - view
    } else {
        scroll
    }
}

pub fn keep_pick_in_view(
    build: Res<HouseBuild>,
    mut seen: Local<(usize, u8)>,
    row: Query<(&PickedRow, &ComputedNode, &UiGlobalTransform)>,
    mut body: Query<(&mut ScrollPosition, &ComputedNode, &UiGlobalTransform), With<HouseBody>>,
) {
    let pick = build.pick[build.group as usize];
    if seen.0 != pick {
        *seen = (pick, SETTLE_FRAMES);
    }
    if !build.active || seen.1 == 0 {
        return;
    }
    seen.1 -= 1;
    let (Ok((extra, row, at)), Ok((mut scroll, view, view_at))) = (row.single(), body.single_mut()) else { return };
    if seen.1 > 0 || view.size.y < 1.0 {
        return;
    }
    let k = view.inverse_scale_factor;
    let top = ((at.translation.y - row.size.y * 0.5) - (view_at.translation.y - view.size.y * 0.5)) * k;
    let next = scroll_to_show(scroll.0.y, view.size.y * k, top, row.size.y * k + extra.0);
    if (next - scroll.0.y).abs() > 0.5 {
        scroll.0.y = next;
    }
}

pub fn update_house_status(
    build: Res<HouseBuild>,
    map: Res<HouseMap>,
    reveal: Res<Reveal>,
    sites: Res<super::sites::SiteLog>,
    themes: Res<crate::themes::Themes>,
    (herd, workshop): (Res<crate::beasts::Herd>, Res<super::workshop::Workshop>),
    rivers: Res<crate::world_floor::Rivers>,
    me: Res<PlayerTransform>,
    view: Res<crate::status_hud::HudView>,
    mut chip: Query<&mut Node, With<RoomChip>>,
    boss: Query<(&Node, &ComputedNode), (Or<(With<crate::boss_hud::BossBar>, With<crate::event_hud::EventPlate>)>, Without<RoomChip>)>,
    mut label: Query<&mut Text, With<RoomChipText>>,
) {
    let line = crate::places::hint(me.translation.truncate()).or_else(|| herd.line.clone()).or_else(|| workshop.line.clone()).or_else(|| rivers.near.map(|f| f.name().to_string())).or_else(|| themes.line.clone()).or_else(|| sites.line.clone()).or_else(|| room_line(&map, &reveal, build.active)).filter(|_| view.hud()).map(|l| crate::settings::hint(&l));
    if let Ok(mut n) = chip.single_mut() {
        let want = if line.is_some() { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
        let shown = boss.iter().find(|(b, _)| b.display != Display::None);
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
    let bed = room.cells.iter().any(|c| map.get(*c, Layer::Solid).is_some_and(Piece::is_bed));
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

    fn at(map: &HouseMap) -> Here<'_> {
        Here { map, conn: None }
    }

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
        assert_eq!(problem(&at(&m), center((8, 0)), (8, 0), (wall, 0), rich), None);
        assert!(problem(&at(&m), center((8, 0)), (40, 0), (wall, 0), rich).unwrap().contains("Longe"));
        assert!(problem(&at(&m), center((8, 0)), (8, 0), (wall, 0), |_| 0).unwrap().contains("2 Pedra"));
        assert!(problem(&at(&m), center((20, 0)), (20, 0), (hs::get("roof_slate").unwrap(), 0), rich).unwrap().contains("parede"));
    }

    #[test]
    fn the_preview_says_whose_land_and_whose_house_it_is() {
        let mut m = house(6, 5);
        let wall = hs::get("wall_stone").unwrap();
        let say = |m: &HouseMap, s: Slot| problem(&at(m), center(s), s, (wall, 0), |_| 99).unwrap_or_default();
        m.lots.remove(&(2, 0));
        assert!(say(&m, (8, 0)).contains("Compre este terreno"));
        m.lots.insert((2, 0), super::super::Lot { owner: "caio".into(), paid: 0 });
        assert!(say(&m, (8, 0)).contains("outro jogador"));
        m.friends.insert("caio".into());
        assert_eq!(say(&m, (8, 0)), "");
        m.put_owned((0, 2), hs::get("wall_wood").unwrap(), 0, "bia");
        assert!(say(&m, (0, 2)).contains("construção é de outro jogador"));
        assert!(problem(&at(&m), center((1, 0)), (1, 0), (hs::get("wall_wood").unwrap(), 0), |_| 99).unwrap().contains("já está aqui"));
    }

    #[test]
    fn swapping_a_wall_counts_the_material_that_comes_back() {
        let m = house(6, 5);
        let window = hs::get("window_wood").unwrap();
        let have = |i: &str| u64::from(i == idlecore_core::crafting::STONE);
        assert_eq!(problem(&at(&m), center((0, 2)), (0, 2), (window, 0), have), None);
        assert!(problem(&at(&m), center((0, 2)), (0, 2), (hs::get("wall_wood").unwrap(), 0), |_| 99).is_some());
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
        assert_eq!(b.group, Group::Room);
        b.turn(5);
        assert!(b.land && b.piece().id != hs::BED);
        b.step(1);
        b.turn(1);
        assert!(!b.land && b.group == Group::Structure);
        b.turn(2);
        assert_eq!(b.piece().id, hs::BED);
    }

    #[test]
    fn the_list_scrolls_only_when_the_pick_is_hidden() {
        assert_eq!(scroll_to_show(40.0, 300.0, 10.0, 50.0), 40.0);
        assert_eq!(scroll_to_show(40.0, 300.0, -30.0, 50.0), 10.0);
        assert_eq!(scroll_to_show(0.0, 300.0, 280.0, 50.0), 30.0);
        assert_eq!(scroll_to_show(0.0, 300.0, 100.0, 900.0), 100.0);
    }

    #[test]
    fn each_piece_remembers_its_colour() {
        let at = |id: &str| PIECES.iter().position(|p| p.id == id).unwrap();
        let mut b = HouseBuild::default();
        b.choose(at(hs::BED));
        assert!(b.next_look() && b.next_look());
        b.choose(at("table"));
        assert_eq!(b.look(), 0);
        b.choose(at(hs::BED));
        assert_eq!(b.look(), 2);
        b.dress(PIECES[at(hs::BED)].looks.len() as u8 - 1);
        assert!(b.next_look() && b.look() == 0);
        b.choose(at("barrel_pile"));
        assert!(!b.next_look());
        assert_eq!(full_name(b.piece(), 0), "Pilha de barris");
        assert_eq!(full_name(hs::get(hs::BED).unwrap(), 1), "Cama · Azul");
    }

    #[test]
    fn big_pieces_need_room_and_wall_pieces_need_a_wall() {
        let m = house(6, 5);
        let rich = |_: &str| 99;
        let say = |id: &str, s: Slot, look: u8| problem(&at(&m), center(s), s, (hs::get(id).unwrap(), look), rich);
        assert_eq!(say("barn", (8, 0), 0), None);
        assert!(say("barn", (-2, 1), 0).unwrap().contains("3 por 2"));
        assert!(say("picture", (3, 2), 0).unwrap().contains("pendura"));
        assert!(say("picture", (0, 2), 0).unwrap().contains("frente"));
        assert_eq!(say("curtain", (3, 4), 2), None);
        assert!(say("door_wood", (2, 0), 0).is_some());
        assert_eq!(say("door_wood", (2, 0), 1), None);
        assert_eq!(under((8, 0), hs::get("barn").unwrap()), (7, 0));
        assert!(note_of(hs::get("barn").unwrap()).unwrap().contains("Ocupa 3 por 2"));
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
