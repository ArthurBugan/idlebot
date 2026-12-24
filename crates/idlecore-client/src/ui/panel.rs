use bevy::prelude::*;
use bevy::ui_widgets::Button;

use super::theme;

pub const TAB_ACTIVE_BG: Color = Color::srgba(0.34, 0.24, 0.14, 0.98);
pub const TAB_HOVER_BG: Color = Color::srgba(0.90, 0.70, 0.40, 0.10);
const TAB_W: f32 = 74.0;
const TAB_H: f32 = 48.0;
const FRAME_W: f32 = 1160.0;
const FRAME_H: f32 = 660.0;
const FRAME_VH: f32 = 86.0;
const FRAME_TOP: f32 = 40.0;

pub fn frame_bottom(screen: f32) -> f32 {
    if crate::touch::is_touch_device() { screen } else { FRAME_TOP + FRAME_H.min(screen * FRAME_VH / 100.0) }
}
pub const GOLD_TEXT: Color = theme::TEXT_GOLD;
pub const MUTED_TEXT: Color = theme::TEXT_MUTED;
pub const TAB_TEXT: Color = Color::srgb(0.80, 0.70, 0.55);
pub const TAB_TEXT_HOT: Color = Color::srgb(1.0, 0.93, 0.66);
pub const HEAD_TEXT: Color = theme::TEXT_TITLE;
pub const BODY_TEXT: Color = theme::TEXT_BODY;
pub const GOOD: Color = theme::GOOD;
pub const FRAME_RADIUS: f32 = theme::RADIUS_LG;
pub const ROW_RADIUS: f32 = theme::RADIUS_MD;

pub const UI_FONT_BYTES: &[u8] = include_bytes!("../../assets/fonts/Inter-SemiBold.ttf");

pub fn ui_font() -> Handle<Font> {
    Handle::default()
}

pub fn install_ui_font(mut fonts: ResMut<Assets<Font>>) {
    let _ = fonts.insert(AssetId::<Font>::default(), Font::from_bytes(UI_FONT_BYTES.to_vec()));
}

pub fn text_shadow() -> TextShadow {
    theme::shadow()
}

pub fn key_badge(font: &Handle<Font>, key: &str) -> impl Bundle {
    (
        Node {
            min_width: Val::Px(17.0),
            height: Val::Px(17.0),
            padding: UiRect::horizontal(Val::Px(4.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::new(Val::Px(1.0), Val::Px(1.0), Val::Px(1.0), Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM)),
            ..default()
        },
        theme::vgrad(Color::srgba(0.24, 0.18, 0.13, 0.95), Color::srgba(0.10, 0.07, 0.055, 0.95)),
        BorderColor { top: theme::GOLD.with_alpha(0.55), left: theme::GOLD.with_alpha(0.4), right: theme::GOLD.with_alpha(0.4), bottom: Color::srgba(0.0, 0.0, 0.0, 0.8) },
        children![(
            crate::settings::KeyHint::named(key),
            Text::new(key.to_string()),
            TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_CAPTION.into(), ..default() },
            TextColor(theme::TEXT_TITLE),
        )],
    )
}

pub fn coin_icon(asset_server: &AssetServer, size: f32) -> impl Bundle {
    (
        Node { width: Val::Px(size), height: Val::Px(size), ..default() },
        ImageNode {
            image: asset_server.load("models/UI/HUD.png"),
            rect: Some(Rect::new(96.0, 80.0, 112.0, 96.0)),
            ..default()
        },
    )
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Inventory,
    Forge,
    Build,
    Market,
    Professions,
    Skills,
    Journal,
    Collection,
    Stars,
    World,
    Home,
    Shop,
    Social,
}

pub const TABS: [(Tab, &str, &str); 11] = [
    (Tab::Inventory, "Mochila", "Tab"),
    (Tab::Forge, "Receitas", "G"),
    (Tab::Build, "Construir", "B"),
    (Tab::Market, "Mercado", "K"),
    (Tab::Professions, "Ofícios", "J"),
    (Tab::Skills, "Habilidades", "H"),
    (Tab::Journal, "Diário", "N"),
    (Tab::Collection, "Coleção", "L"),
    (Tab::Stars, "Talentos", "U"),
    (Tab::World, "Mundo", "X"),
    (Tab::Social, "Amigos", "V"),
];

#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandPanel {
    pub open: bool,
    pub tab: Tab,
}

impl CommandPanel {
    pub fn is_open(&self, tab: Tab) -> bool {
        self.open && self.tab == tab
    }

    pub fn toggle(&mut self, tab: Tab) -> bool {
        let was = *self;
        if !self.open {
            self.open = true;
            self.tab = tab;
        } else if self.tab == tab {
            self.open = false;
        } else {
            self.tab = tab;
        }
        was.open != self.open || was.tab != self.tab
    }

    pub fn close(&mut self) -> bool {
        if !self.open {
            return false;
        }
        self.open = false;
        true
    }
}

pub fn on_key(panel: &mut CommandPanel, tab: Tab) -> bool {
    panel.toggle(tab)
}

#[derive(Component)]
pub struct PanelFrame;

#[derive(Component)]
struct PanelBody;

#[derive(Component)]
struct TabChip(pub Tab);

#[derive(Component)]
struct TabChipLabel(pub Tab);

#[derive(Component)]
struct TabChipIcon(pub Tab);

#[derive(Component)]
struct TabChipUnderline(pub Tab);

#[derive(Component)]
struct PanelCloseBtn;

#[derive(Component)]
struct PanelGoldText;

#[derive(Component)]
pub struct TabContent(pub Tab);


pub struct PanelPlugin;

impl Plugin for PanelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CommandPanel>()
            .add_systems(PreStartup, install_ui_font)
            .add_systems(Startup, spawn_panel_frame)
            .add_systems(
                Update,
                (
                    command_panel_keys,
                    adopt_tab_contents,
                    sync_panel_tabs,
                    update_panel_chrome,
                    tab_icons,
                    panel_button_clicks,
                    update_panel_gold,
                    animate_panel,
                    wheel_scroll, scroll_cues,
                )
                    .chain(),
            )
            .add_plugins((theme::ThemePlugin, super::mobile::MobilePlugin));
    }
}

fn spawn_panel_frame(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = ui_font();

    let wrapper = commands
        .spawn((
            Name::new("command-panel-wrapper"),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Start,
                ..default()
            },
            GlobalZIndex(20),
            Pickable::IGNORE,
        ))
        .id();

    let phone = crate::touch::is_touch_device();
    let frame = commands
        .spawn((
            Name::new("command-panel-frame"),
            PanelFrame,
            Node {
                margin: UiRect::top(Val::Px(if phone { 0.0 } else { FRAME_TOP })),
                width: if phone { Val::Percent(100.0) } else { Val::Px(FRAME_W) },
                max_width: Val::Percent(100.0),
                height: if phone { Val::Percent(100.0) } else { Val::Px(FRAME_H) },
                flex_direction: FlexDirection::Column,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(FRAME_RADIUS)),
                display: Display::None,
                overflow: Overflow::clip_y(),
                max_height: Val::Vh(if phone { 100.0 } else { FRAME_VH }),
                ..default()
            },
            theme::surface(),
            UiTransform::default(),
        ))
        .id();
    let rim = commands.spawn(theme::inner_rim(3.0, FRAME_RADIUS - 3.0)).id();

    let rail = commands
        .spawn((
            Name::new("command-panel-rail"),
            Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: Val::Px(theme::SPACE_1),
                padding: UiRect::new(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_3), Val::Px(0.0)),
                border: UiRect::bottom(Val::Px(1.0)),
                ..default()
            },
            theme::vgrad(theme::RAIL_TOP, theme::RAIL_BOTTOM),
            BorderColor::all(theme::GOLD.with_alpha(0.45)),
        ))
        .id();

    let mut chips = Vec::new();
    let touch = phone;
    for (tab, label, key) in TABS.into_iter().filter(|_| !touch) {
        let chip = commands
            .spawn((
                Name::new(format!("panel-tab-{:?}", tab).to_lowercase()),
                TabChip(tab),
                Button,
                Interaction::default(),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: Val::Px(2.0),
                    width: Val::Px(TAB_W),
                    height: Val::Px(TAB_H),
                    border: UiRect::new(Val::Px(1.0), Val::Px(1.0), Val::Px(1.0), Val::Px(0.0)),
                    border_radius: BorderRadius::top(Val::Px(ROW_RADIUS)),
                    position_type: PositionType::Relative,
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
            ))
            .id();
        let label_e = commands
            .spawn((
                TabChipLabel(tab),
                Text::new(label),
                TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_CAPTION.into(), ..default() },
                TextLayout::new(Justify::Center, bevy::text::LineBreak::NoWrap),
                TextColor(TAB_TEXT),
                text_shadow(),
            ))
            .id();
        let icon_e = commands
            .spawn((TabChipIcon(tab), Node { width: Val::Px(24.0), height: Val::Px(24.0), ..default() }, ImageNode::default(), Visibility::Hidden))
            .id();
        let key_e = commands
            .spawn((
                crate::settings::KeyHint::named(key),
                Text::new(key),
                TextFont { font: FontSource::Handle(font.clone()), font_size: 10.0.into(), ..default() },
                TextColor(TAB_TEXT.with_alpha(0.75)),
                text_shadow(),
                Node { position_type: PositionType::Absolute, top: Val::Px(2.0), right: Val::Px(5.0), ..default() },
                Pickable::IGNORE,
            ))
            .id();
        let underline = commands
            .spawn((
                TabChipUnderline(tab),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(-1.0),
                    left: Val::Px(8.0),
                    right: Val::Px(8.0),
                    height: Val::Px(2.0),
                    border_radius: BorderRadius::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(theme::GOLD_BRIGHT),
                theme::glow(theme::GOLD_BRIGHT.with_alpha(0.7), 0.0, 6.0),
                Visibility::Hidden,
            ))
            .id();
        commands.entity(chip).add_children(&[icon_e, label_e, key_e, underline]);
        chips.push(chip);
    }
    if touch {
        chips.push(
            commands
                .spawn((
                    super::mobile::ShellBack,
                    Interaction::default(),
                    Node { min_height: Val::Px(38.0), margin: UiRect::bottom(Val::Px(6.0)), ..theme::button_node() },
                    theme::button_paint(theme::ButtonKind::Secondary, true),
                    children![theme::button_label("‹  Voltar", theme::ButtonKind::Secondary, true)],
                ))
                .id(),
        );
        chips.push(
            commands
                .spawn((
                    super::mobile::ShellTitle,
                    Text::new(""),
                    TextFont { font: FontSource::Handle(font.clone()), font_size: 20.0.into(), ..default() },
                    TextColor(theme::TEXT_TITLE),
                    text_shadow(),
                    Node { margin: UiRect::left(Val::Px(theme::SPACE_4)), ..default() },
                ))
                .id(),
        );
    }
    let close_btn = commands
        .spawn((
            Name::new("panel-close-chip"),
            PanelCloseBtn,
            Interaction::default(),
            Node {
                width: Val::Px(if touch { 40.0 } else { 26.0 }),
                height: Val::Px(if touch { 38.0 } else { 26.0 }),
                margin: UiRect::new(Val::Px(6.0), Val::ZERO, Val::ZERO, Val::Px(4.0)),
                padding: UiRect::ZERO,
                ..theme::button_node()
            },
            theme::button_paint(theme::ButtonKind::Danger, true),
            children![theme::button_label("X", theme::ButtonKind::Danger, true)],
        ))
        .id();

    let body = commands
        .spawn((
            Name::new("command-panel-body"),
            PanelBody,
            scroll_area(),
            Node {
                overflow: Overflow::scroll_y(),
                min_height: Val::Px(0.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: Val::Px(theme::SPACE_2),
                padding: UiRect::all(Val::Px(theme::SPACE_4)),
                ..default()
            },
        ))
        .id();

    let spacer = commands.spawn(Node { flex_grow: 1.0, min_width: Val::Px(16.0), ..default() }).id();
    let gold = commands
        .spawn((
            Name::new("panel-gold"),
            Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(0.0)),
                height: Val::Px(24.0),
                margin: UiRect::bottom(Val::Px(4.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(12.0)),
                ..default()
            },
            theme::vgrad(Color::srgba(0.0, 0.0, 0.0, 0.55), Color::srgba(0.12, 0.09, 0.05, 0.6)),
            BorderColor::all(theme::GOLD.with_alpha(0.35)),
        ))
        .with_children(|g| {
            g.spawn(coin_icon(&asset_server, 16.0));
            g.spawn((
                PanelGoldText,
                Text::new("0"),
                TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_HEADING.into(), ..default() },
                TextColor(GOLD_TEXT),
                text_shadow(),
            ));
        })
        .id();

    commands.entity(rail).add_children(&chips);
    commands.entity(rail).add_children(&[spacer, gold, close_btn]);
    commands.entity(frame).add_children(&[rim, rail, body]);
    commands.entity(wrapper).add_child(frame);
}

#[derive(Default)]
struct PanelMotion {
    was_open: bool,
    tab: Option<Tab>,
    since_open: f32,
}

fn animate_panel(
    time: Res<Time>,
    panel: Res<CommandPanel>,
    mut motion: Local<PanelMotion>,
    mut frame: Query<&mut UiTransform, With<PanelFrame>>,
    mut body: Query<&mut ScrollPosition, With<PanelBody>>,
) {
    let dt = time.delta_secs();
    if panel.open && !motion.was_open {
        motion.since_open = 0.0;
    }
    if motion.tab != Some(panel.tab) {
        if let Ok(mut scroll) = body.single_mut() {
            *scroll = ScrollPosition::default();
        }
    }
    motion.was_open = panel.open;
    motion.tab = Some(panel.tab);
    if !panel.open {
        return;
    }
    motion.since_open += dt;
    if let Ok(mut t) = frame.single_mut() {
        let k = theme::open_scale(motion.since_open);
        let want = UiTransform { scale: Vec2::splat(k), translation: Val2::px(0.0, (1.0 - k) * -60.0), ..default() };
        if *t != want {
            *t = want;
        }
    }
}

#[derive(Component)]
pub struct WheelScroll;

const THUMB_MIN: f32 = 24.0;

#[derive(Component)]
struct ScrollThumb;

pub fn scroll_area() -> impl Bundle {
    (WheelScroll, crate::plugins::camera::WheelBlocker, Interaction::default(), ScrollPosition::default())
}

pub fn scrolled(at: f32, step: f32, hidden: f32) -> f32 {
    (at - step).clamp(0.0, hidden.max(0.0))
}

pub fn thumb(at: f32, seen: f32, all: f32) -> Option<(f32, f32)> {
    if seen <= 0.0 || all <= seen + 1.0 {
        return None;
    }
    let size = (seen * seen / all).max(THUMB_MIN).min(seen);
    Some(((at / (all - seen)).clamp(0.0, 1.0) * (seen - size), size))
}

#[allow(clippy::type_complexity)]
fn scroll_cues(
    mut commands: Commands,
    areas: Query<(Entity, &ScrollPosition, &ComputedNode, &Node, &InheritedVisibility), (With<WheelScroll>, Without<ScrollThumb>)>,
    mut thumbs: Query<(Entity, &ChildOf, &mut Node), With<ScrollThumb>>,
) {
    let mut have: std::collections::HashMap<Entity, Entity> = thumbs.iter().map(|(e, parent, _)| (parent.parent(), e)).collect();
    for (area, pos, node, style, seen) in &areas {
        if !seen.get() || style.overflow.y != OverflowAxis::Scroll {
            continue;
        }
        let k = node.inverse_scale_factor;
        let want = thumb(pos.y, node.size.y * k, node.content_size.y * k);
        match (have.remove(&area), want) {
            (Some(e), Some((top, height))) => {
                let Ok((_, _, mut n)) = thumbs.get_mut(e) else { continue };
                if n.top != Val::Px(top) || n.height != Val::Px(height) {
                    n.top = Val::Px(top);
                    n.height = Val::Px(height);
                }
            }
            (None, Some((top, height))) => {
                commands.entity(area).with_child((
                    ScrollThumb,
                    bevy::ui::IgnoreScroll(BVec2::TRUE),
                    Node { position_type: PositionType::Absolute, right: Val::Px(0.0), top: Val::Px(top), width: Val::Px(3.0), height: Val::Px(height), border_radius: BorderRadius::all(Val::Px(1.5)), ..default() },
                    BackgroundColor(theme::GOLD.with_alpha(0.75)),
                    Pickable::IGNORE,
                    ZIndex(5),
                ));
            }
            (Some(e), None) => commands.entity(e).despawn(),
            (None, None) => {}
        }
    }
}

fn wheel_scroll(
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    mut areas: Query<(&Interaction, &mut ScrollPosition, &ComputedNode), With<WheelScroll>>,
) {
    let line = |e: &bevy::input::mouse::MouseWheel| if e.unit == bevy::input::mouse::MouseScrollUnit::Line { e.y * 34.0 } else { e.y };
    let step = wheel.read().map(line).sum::<f32>();
    if step == 0.0 {
        return;
    }
    for (hover, mut pos, node) in &mut areas {
        if *hover != Interaction::None {
            pos.y = scrolled(pos.y, step, (node.content_size().y - node.size().y) * node.inverse_scale_factor);
        }
    }
}

fn command_panel_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut panel: ResMut<CommandPanel>,
) {
    if keys.just_pressed(KeyCode::Tab)
        || keys.just_pressed(KeyCode::KeyI)
    {
        on_key(&mut panel, Tab::Inventory);
    }
    if keys.just_pressed(KeyCode::KeyG) {
        on_key(&mut panel, Tab::Forge);
    }
    if keys.just_pressed(KeyCode::Escape) {
        panel.close();
    }
}

fn adopt_tab_contents(
    mut commands: Commands,
    frame_body: Query<Entity, With<PanelBody>>,
    strays: Query<(Entity, &TabContent), Without<ChildOf>>,
    mut retry: Local<bool>,
) {
    if *retry {
        return;
    }
    let Ok(body) = frame_body.single() else { return };
    let strays: Vec<Entity> = strays.iter().map(|(e, _)| e).collect();
    if strays.is_empty() {
        *retry = true;
        return;
    }
    for entity in strays {
        commands.entity(body).add_child(entity);
    }
}

fn sync_panel_tabs(
    panel: Res<CommandPanel>,
    mut frame: Query<&mut Node, With<PanelFrame>>,
    contents: Query<(&TabContent, &mut Node), Without<PanelFrame>>,
) {
    if let Ok(mut node) = frame.single_mut() {
        let want = if panel.open { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    for (tab, mut node) in contents {
        if node.width != Val::Percent(100.0) {
            node.width = Val::Percent(100.0);
            node.min_width = Val::Px(452.0);
        }
        let want = if panel.is_open(tab.0) { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
}

fn update_panel_gold(
    panel: Res<CommandPanel>,
    player: Query<&crate::player::ClientPlayer>,
    mut text: Query<&mut Text, With<PanelGoldText>>,
) {
    if !panel.open {
        return;
    }
    let (Ok(p), Ok(mut t)) = (player.single(), text.single_mut()) else { return };
    let want = p.gold.to_string();
    if t.0 != want {
        t.0 = want;
    }
}

fn panel_button_clicks(
    mut panel: ResMut<CommandPanel>,
    chips: Query<(&Interaction, &TabChip), Changed<Interaction>>,
    closes: Query<&Interaction, (With<PanelCloseBtn>, Changed<Interaction>)>,
) {
    for (interaction, chip) in &chips {
        if *interaction == Interaction::Pressed {
            panel.toggle(chip.0);
        }
    }
    if let Ok(i) = closes.single() {
        if *i == Interaction::Pressed {
            panel.close();
        }
    }
}

fn tab_icons(icons: Option<Res<crate::inventory::ItemIcons>>, mut faces: Query<(&TabChipIcon, &mut ImageNode, &mut Visibility)>, mut done: Local<bool>) {
    let Some(icons) = icons.filter(|_| !*done) else { return };
    for (icon, mut image, mut vis) in &mut faces {
        if let Some(h) = icons.by_item.get(super::mobile::picture(icon.0)) {
            image.image = h.clone();
            *vis = Visibility::Inherited;
        }
    }
    *done = true;
}

fn update_panel_chrome(
    panel: Res<CommandPanel>,
    chips: Query<(&TabChip, &Interaction, &mut BackgroundColor, &mut BorderColor)>,
    labels: Query<(&TabChipLabel, &mut TextColor)>,
    underlines: Query<(&TabChipUnderline, &mut Visibility)>,
) {
    for (chip, interaction, mut bg, mut border) in chips {
        let active = panel.is_open(chip.0);
        let hovered = matches!(interaction, Interaction::Hovered | Interaction::Pressed);
        let want_bg = if active {
            TAB_ACTIVE_BG
        } else if hovered {
            TAB_HOVER_BG
        } else {
            Color::NONE
        };
        if bg.0 != want_bg {
            bg.0 = want_bg;
        }
        let want_border = if active {
            theme::GOLD
        } else if hovered {
            theme::GOLD.with_alpha(0.4)
        } else {
            Color::NONE
        };
        if border.top != want_border {
            *border = BorderColor::all(want_border);
        }
    }
    for (label, mut color) in labels {
        let want = if panel.is_open(label.0) { TAB_TEXT_HOT } else { TAB_TEXT };
        if color.0 != want {
            color.0 = want;
        }
    }
    for (underline, mut vis) in underlines {
        let want = if panel.is_open(underline.0) { Visibility::Visible } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scroll_mark_shows_only_when_there_is_more() {
        assert_eq!(thumb(0.0, 300.0, 300.0), None);
        assert_eq!(thumb(0.0, 300.0, 600.0), Some((0.0, 150.0)));
        assert_eq!(thumb(300.0, 300.0, 600.0), Some((150.0, 150.0)));
        assert_eq!(thumb(0.0, 300.0, 90_000.0).unwrap().1, THUMB_MIN);
    }

    #[test]
    fn every_tab_name_fits_a_fixed_width_and_the_row_fits_the_window() {
        assert!(TABS.iter().all(|t| t.1.chars().count() as f32 * 6.4 <= TAB_W));
        assert!(TABS.len() as f32 * (TAB_W + theme::SPACE_1) + 160.0 <= FRAME_W);
    }

    #[test]
    fn every_tab_has_its_own_picture() {
        let pictures: std::collections::HashSet<_> = TABS.iter().map(|t| super::super::mobile::picture(t.0)).collect();
        assert_eq!(pictures.len(), TABS.len());
    }

    fn p(open: bool, tab: Tab) -> CommandPanel {
        CommandPanel { open, tab }
    }

    #[test]
    fn scrolling_stops_at_both_ends() {
        assert_eq!(scrolled(0.0, 34.0, 50.0), 0.0);
        assert_eq!(scrolled(30.0, -34.0, 50.0), 50.0);
        assert_eq!(scrolled(0.0, -34.0, -10.0), 0.0);
    }

    #[test]
    fn default_shell_is_closed_on_inventory() {
        assert_eq!(CommandPanel::default(), p(false, Tab::Inventory));
    }

    #[test]
    fn the_window_always_fits_the_screen() {
        for tall in [576.0, 720.0, 900.0, 1080.0, 1440.0] {
            assert!(frame_bottom(tall) <= tall, "{tall}");
        }
        assert_eq!(frame_bottom(1080.0), FRAME_TOP + FRAME_H);
    }

    #[test]
    fn closed_panel_opens_onto_the_pressed_tab() {
        let mut panel = CommandPanel::default();
        assert!(on_key(&mut panel, Tab::Forge));
        assert_eq!(panel, p(true, Tab::Forge));
    }

    #[test]
    fn pressing_the_active_tab_key_closes() {
        let mut panel = p(true, Tab::Forge);
        on_key(&mut panel, Tab::Forge);
        assert_eq!(panel, p(false, Tab::Forge));
    }

    #[test]
    fn pressing_another_tab_key_switches_without_closing() {
        let mut panel = p(true, Tab::Inventory);
        on_key(&mut panel, Tab::Build);
        assert_eq!(panel, p(true, Tab::Build));
    }

    #[test]
    fn reopening_after_close_restores_the_pressed_tab() {
        let mut panel = p(true, Tab::Build);
        panel.close();
        on_key(&mut panel, Tab::Inventory);
        assert_eq!(panel, p(true, Tab::Inventory));
    }

    #[test]
    fn esc_only_closes_and_never_reopens() {
        let mut panel = p(true, Tab::Forge);
        assert!(panel.close());
        assert_eq!(panel, p(false, Tab::Forge));
        assert!(!panel.close());
        assert_eq!(panel, p(false, Tab::Forge));
    }

    #[test]
    fn skills_tab_toggles_like_the_others() {
        let mut panel = p(true, Tab::Professions);
        assert!(on_key(&mut panel, Tab::Skills));
        assert_eq!(panel, p(true, Tab::Skills));
        on_key(&mut panel, Tab::Skills);
        assert_eq!(panel, p(false, Tab::Skills));
    }

    #[test]
    fn is_open_requires_both_open_and_tab_match() {
        let panel = p(true, Tab::Inventory);
        assert!(panel.is_open(Tab::Inventory));
        assert!(!panel.is_open(Tab::Forge));
        assert!(!p(false, Tab::Inventory).is_open(Tab::Inventory));
    }
}
