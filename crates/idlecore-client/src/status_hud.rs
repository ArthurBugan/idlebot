use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use idlecore_core::stamina as st;

use crate::player::ClientPlayer;
use crate::skill_art::SkillGlyphs;
use crate::skills_ui as abilities;
use crate::stamina_hud::{StaminaFill, StaminaPrediction, StaminaText};
use crate::ui::panel;
use crate::ui::theme;

const HP_TEXT: Color = Color::srgb(1.0, 0.95, 0.92);
const HP_LOW_TEXT: Color = Color::srgb(1.0, 0.62, 0.55);
const HP_FILL: Color = Color::srgb(0.80, 0.15, 0.18);
const HP_POISONED: Color = Color::srgb(0.56, 0.26, 0.66);
const HP_HIT: Color = Color::srgb(1.0, 0.72, 0.66);
const HP_TRAIL: Color = Color::srgb(0.98, 0.80, 0.55);
const MEAL_TINT: Color = Color::srgb(0.66, 0.90, 0.46);
pub const DODGE_TINT: Color = Color::srgb(0.55, 0.78, 1.0);
const HIT_FLASH_SECS: f32 = 0.35;
const LEAST_SLIVER: f32 = 0.02;

const HEART: [&str; 8] = [
    ".XX...XX.",
    "XHHX.XHHX",
    "XWHHXHHHX",
    "XHHHHHHHX",
    ".XSHHHSX.",
    "..XSHSX..",
    "...XSX...",
    "....X....",
];

const BOLT: [&str; 8] = [
    "...XXXXX.",
    "..XWHHX..",
    ".XWHHX...",
    ".XHHHXXX.",
    "..XXHHSX.",
    "...XHSX..",
    "..XSSX...",
    "..XXX....",
];

const HEART_PAINT: [[u8; 3]; 4] = [[38, 10, 14], [255, 74, 84], [255, 206, 206], [196, 34, 52]];
const BOLT_PAINT: [[u8; 3]; 4] = [[24, 30, 8], [206, 240, 84], [250, 255, 206], [138, 186, 40]];

#[derive(Component)]
pub struct GameHud;

#[derive(Component)]
pub struct ActionBar;

pub fn plate_top(phone: bool, party: bool) -> f32 {
    if phone && !party { 8.0 } else { 64.0 }
}

pub fn tip_fits(phone: bool, plate: bool, party: bool) -> bool {
    !phone || !(plate || party)
}

pub fn bar_shown(hud: bool, building: bool, phone: bool) -> bool {
    hud && !(building && phone)
}

#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct HudView {
    pub playing: bool,
    pub panel: bool,
    pub covered: bool,
}

impl HudView {
    pub fn hud(self) -> bool {
        self.playing && !self.panel && !self.covered
    }

    pub fn talk(self) -> bool {
        self.playing && !self.covered
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn hide_hud_until_login(
    net: Res<crate::net::plugin::Net>,
    panel: Res<panel::CommandPanel>,
    menu: Res<crate::settings::SettingsMenu>,
    zoom: Res<crate::plugins::camera::CameraZoom>,
    me: Query<&ClientPlayer>,
    mut view: ResMut<HudView>,
    house: Res<crate::housing::HouseBuild>,
    mut q: Query<(&mut Visibility, Has<ActionBar>), (With<GameHud>, Without<crate::places::map::MapRoot>)>,
) {
    let fallen = me.iter().any(|p| p.death_until_utc > crate::time_ext::now_unix_secs());
    let now = HudView { playing: net.address.is_some(), panel: panel.open, covered: crate::stream::on() || menu.open || fallen || zoom.scale < crate::world_map::SHOW_BELOW_ZOOM };
    view.set_if_neq(now);
    let bar = bar_shown(now.hud(), house.active, crate::touch::is_touch_device());
    for (mut v, is_bar) in &mut q {
        let shown = if is_bar { bar } else { now.hud() };
        let want = if shown { Visibility::Inherited } else { Visibility::Hidden };
        v.set_if_neq(want);
    }
}

#[cfg(test)]
mod view_tests {
    use super::*;

    #[test]
    fn notices_stay_readable_over_a_panel_but_nothing_covers_the_map() {
        let play = HudView { playing: true, ..default() };
        assert!(play.hud() && play.talk());
        assert!(!HudView { panel: true, ..play }.hud() && HudView { panel: true, ..play }.talk());
        assert!(!HudView { covered: true, ..play }.hud() && !HudView { covered: true, ..play }.talk());
        assert!(!HudView::default().talk());
    }

    #[test]
    fn on_a_phone_the_tip_gives_its_place_to_a_boss_or_the_party() {
        assert!(tip_fits(false, true, true) && tip_fits(true, false, false));
        assert!(!tip_fits(true, true, false) && !tip_fits(true, false, true));
        assert_eq!((plate_top(false, false), plate_top(true, false), plate_top(true, true)), (64.0, 8.0, 64.0));
    }

    #[test]
    fn the_action_bar_makes_room_for_building_on_a_phone() {
        assert!(!bar_shown(true, true, true) && bar_shown(true, true, false) && bar_shown(true, false, true));
        assert!(!bar_shown(false, false, false));
    }
}

#[derive(Component)]
pub struct HpNumber;

#[derive(Component)]
pub struct HpFill;

#[derive(Component)]
pub struct HpTrail;

#[derive(Component)]
pub struct HpHeart;

#[derive(Component)]
pub struct ActionChip(pub ChipKind);

#[derive(Component)]
pub struct ActionChipLabel(pub ChipKind);

#[derive(Component)]
pub struct DodgeChip;

#[derive(Component)]
pub struct DodgeVeil;

#[derive(Component)]
pub struct DodgeTime;

#[derive(Component)]
pub struct DodgeCost;

#[derive(Component)]
pub struct DodgeTip;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChipKind {
    Ammo,
    Rested,
    Meal,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vital {
    Life,
    Breath,
}

pub fn life_fraction(hp: u32, max: u32) -> f32 {
    if hp == 0 || max == 0 {
        return 0.0;
    }
    (hp as f32 / max as f32).clamp(LEAST_SLIVER, 1.0)
}

fn pixel_icon(rows: &[&str], paint: [[u8; 3]; 4]) -> Image {
    let (w, h) = (rows[0].len() as u32, rows.len() as u32);
    let data = rows
        .iter()
        .flat_map(|r| r.chars())
        .flat_map(|c| match "XHWS".find(c) {
            Some(i) => [paint[i][0], paint[i][1], paint[i][2], 255],
            None => [0, 0, 0, 0],
        })
        .collect();
    let mut img = Image::new(
        Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::nearest();
    img
}

fn chip_style(ready: bool) -> (Color, Color) {
    if ready {
        (theme::GOLD.with_alpha(0.75), theme::TEXT_BODY)
    } else {
        (theme::BAD.with_alpha(0.65), theme::BAD)
    }
}

fn bar_shine() -> impl Bundle {
    (
        Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), top: Val::Px(0.0), bottom: Val::Px(0.0), ..default() },
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            ColorStop::percent(Color::srgba(1.0, 1.0, 1.0, 0.24), 0.0),
            ColorStop::percent(Color::srgba(1.0, 1.0, 1.0, 0.07), 45.0),
            ColorStop::percent(Color::srgba(0.0, 0.0, 0.0, 0.05), 50.0),
            ColorStop::percent(Color::srgba(0.0, 0.0, 0.0, 0.34), 100.0),
        ])),
        Pickable::IGNORE,
    )
}

fn filled(color: Color) -> impl Bundle {
    (
        Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), bottom: Val::Px(0.0), width: Val::Percent(100.0), ..default() },
        BackgroundColor(color),
        Pickable::IGNORE,
    )
}

pub fn spawn_vital(parent: &mut ChildSpawnerCommands, images: &mut Assets<Image>, vital: Vital, node: Node) {
    let height = if crate::touch::is_touch_device() { 20.0 } else { 24.0 };
    parent
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM + 1.0)),
                flex_shrink: 0.0,
                flex_grow: node.flex_grow,
                flex_basis: node.flex_basis,
                margin: node.margin,
                ..theme::bar_track_node(height)
            },
            theme::bar_track_paint(),
        ))
        .with_children(|track| {
            let shade = theme::text("", theme::FONT_HEADING, HP_TEXT);
            let mut icon = |rows: &[&str], paint| ImageNode::new(images.add(pixel_icon(rows, paint)));
            let spot = Node { position_type: PositionType::Absolute, left: Val::Px(6.0), width: Val::Px(18.0), height: Val::Px(16.0), ..default() };
            match vital {
                Vital::Life => {
                    track.spawn((HpTrail, theme::bar_trail(HP_TRAIL)));
                    track.spawn((HpFill, filled(HP_FILL), theme::SmoothFill::at(1.0))).with_child(bar_shine());
                    for at in [25.0, 50.0, 75.0] {
                        track.spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(at), top: Val::Px(0.0), bottom: Val::Px(0.0), width: Val::Px(1.0), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.32)), Pickable::IGNORE));
                    }
                    track.spawn((HpHeart, spot, icon(&HEART, HEART_PAINT), UiTransform::default()));
                    track.spawn((HpNumber, shade));
                }
                Vital::Breath => {
                    track.spawn((StaminaFill, filled(crate::stamina_hud::VIGOR_COLOR))).with_child(bar_shine());
                    track.spawn((spot, icon(&BOLT, BOLT_PAINT)));
                    track.spawn((StaminaText, shade));
                }
            }
        });
}

pub fn spawn_chip(row: &mut ChildSpawnerCommands, kind: ChipKind) {
    row.spawn((
        ActionChip(kind),
        Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            height: Val::Px(22.0),
            padding: UiRect::horizontal(Val::Px(theme::SPACE_3)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(11.0)),
            display: Display::None,
            ..default()
        },
        theme::vgrad(Color::srgba(0.20, 0.15, 0.11, 0.92), Color::srgba(0.08, 0.06, 0.045, 0.92)),
        BorderColor::all(chip_style(true).0),
    ))
    .with_children(|chip| {
        if kind != ChipKind::Ammo {
            chip.spawn((
                Node { width: Val::Px(6.0), height: Val::Px(6.0), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() },
                BackgroundColor(if kind == ChipKind::Meal { MEAL_TINT } else { Color::srgb(1.0, 0.70, 0.30) }),
                theme::glow(Color::srgba(1.0, 0.6, 0.2, 0.8), 0.0, 5.0),
            ));
        }
        chip.spawn((ActionChipLabel(kind), theme::text("", theme::FONT_LABEL, panel::BODY_TEXT), TextLayout::new(Justify::Left, bevy::text::LineBreak::NoWrap)));
    });
}

pub fn spawn_dodge(row: &mut ChildSpawnerCommands, glyphs: &SkillGlyphs) {
    row.spawn((DodgeChip, abilities::ability_frame(DODGE_TINT))).with_children(|chip| {
        chip.spawn((abilities::ability_face(), ImageNode::new(glyphs.dodge()), Pickable::IGNORE));
        chip.spawn((DodgeVeil, abilities::ability_veil()));
        chip.spawn((DodgeTime, abilities::ability_time()));
        chip.spawn((DodgeCost, abilities::ability_cost("")));
        crate::inventory::key_plate(chip, "Espaço");
        chip.spawn((DodgeTip, abilities::ability_tip())).with_children(|t| {
            t.spawn((theme::text("Esquiva", theme::FONT_HEADING, theme::TEXT_TITLE), Pickable::IGNORE));
            t.spawn((theme::text("Salto rápido para longe do golpe.", theme::FONT_LABEL, theme::TEXT_BODY), Pickable::IGNORE));
            t.spawn((theme::text(format!("Recarga {}", idlecore_core::skills::cooldown_label(idlecore_core::action_combat::DODGE_CD_MS)), theme::FONT_LABEL, theme::TEXT_MUTED), Pickable::IGNORE));
        });
    });
}

pub fn heart_beat(t: f32, low: bool) -> f32 {
    if !low {
        return 1.0;
    }
    let phase = (t * 1.6).rem_euclid(1.0);
    let beat = if phase < 0.12 {
        (phase / 0.12 * std::f32::consts::PI).sin()
    } else if phase < 0.30 {
        0.6 * ((phase - 0.12) / 0.18 * std::f32::consts::PI).sin()
    } else {
        0.0
    };
    1.0 + 0.2 * beat
}

pub fn announce_rest(player: Query<&ClientPlayer>, mut net: ResMut<crate::net::plugin::Net>, mut last: Local<Option<u64>>) {
    let Ok(p) = player.single() else { return };
    let prev = last.replace(p.rested_until_utc);
    if prev.is_some_and(|v| p.rested_until_utc > v + 5) {
        net.push(crate::net::plugin::NetEvent::ServerMessage(
            "Fogueira: ponto de retorno definido · Descansado por 10 min".to_string(),
        ));
    }
}

#[allow(clippy::type_complexity)]
pub fn update_life(
    time: Res<Time>,
    player: Query<&ClientPlayer>,
    mut fill: Query<(&mut theme::SmoothFill, &mut BackgroundColor), With<HpFill>>,
    mut trail: Query<&mut theme::TrailFill, With<HpTrail>>,
    mut heart: Query<&mut UiTransform, With<HpHeart>>,
    mut number: Query<(&mut Text, &mut TextColor), With<HpNumber>>,
    mut last_hp: Local<Option<u32>>,
    mut flash: Local<f32>,
) {
    let Ok(p) = player.single() else { return };
    let max = idlecore_core::player_combat::player_max_hp(p.level) + p.gear_hp;
    let hp = if p.hp == 0 && p.death_until_utc == 0 { max } else { p.hp };
    if last_hp.is_some_and(|h| hp < h) {
        *flash = HIT_FLASH_SECS;
    }
    *last_hp = Some(hp);
    *flash = (*flash - time.delta_secs()).max(0.0);
    let low = hp * 10 <= max * 3;
    let t = time.elapsed_secs();
    let share = life_fraction(hp, max);
    if let Ok((mut fill, mut paint)) = fill.single_mut() {
        fill.set(share);
        let base = if p.poisoned_until_utc > crate::time_ext::now_unix_secs() { HP_POISONED } else { HP_FILL };
        paint.set_if_neq(BackgroundColor(base.mix(&HP_HIT, 0.5 * *flash / HIT_FLASH_SECS)));
    }
    if let Ok(mut trail) = trail.single_mut() {
        trail.set(share);
    }
    if let Ok(mut xf) = heart.single_mut() {
        xf.set_if_neq(UiTransform::from_scale(Vec2::splat(heart_beat(t, low && hp > 0))));
    }
    if let Ok((mut text, mut color)) = number.single_mut() {
        text.set_if_neq(Text(format!("{hp} / {max}")));
        let c = if low { HP_TEXT.mix(&HP_LOW_TEXT, 0.55 + 0.45 * theme::pulse(t, 1.6)) } else { HP_TEXT };
        color.set_if_neq(TextColor(c));
    }
}

#[allow(clippy::type_complexity)]
pub fn update_dodge(
    player: Query<&ClientPlayer>,
    stamina: Res<StaminaPrediction>,
    mut chip: Query<(&Interaction, &mut BorderColor), With<DodgeChip>>,
    mut nodes: ParamSet<(Query<&mut Node, With<DodgeVeil>>, Query<&mut Node, With<DodgeTip>>)>,
    mut texts: ParamSet<(Query<&mut Text, With<DodgeTime>>, Query<(&mut Text, &mut TextColor), With<DodgeCost>>)>,
) {
    let (Ok(p), Ok((hover, mut border))) = (player.single(), chip.single_mut()) else { return };
    let now_ms = crate::time_ext::now_unix_ms();
    let left = p.dodge_cd_until_ms.saturating_sub(now_ms);
    let cost = st::cost_of(st::Use::Dodge, stamina.level());
    let tired = stamina.exhausted(now_ms);
    let hovered = *hover != Interaction::None;
    let edge = if hovered {
        theme::GOLD_BRIGHT
    } else if tired {
        theme::BAD.with_alpha(0.65)
    } else {
        DODGE_TINT.with_alpha(if left > 0 { 0.35 } else { 0.8 })
    };
    border.set_if_neq(BorderColor::all(edge));
    let veil = Val::Percent(100.0 * theme::cooldown_fraction(p.dodge_cd_until_ms, now_ms, idlecore_core::action_combat::DODGE_CD_MS));
    if let Ok(mut n) = nodes.p0().single_mut() {
        if n.height != veil {
            n.height = veil;
        }
    }
    let tip = if hovered { Display::Flex } else { Display::None };
    if let Ok(mut n) = nodes.p1().single_mut() {
        if n.display != tip {
            n.display = tip;
        }
    }
    if let Ok(mut t) = texts.p0().single_mut() {
        t.set_if_neq(Text(if left > 0 { format!("{:.1}", left as f32 / 1000.0) } else { String::new() }));
    }
    if let Ok((mut t, mut c)) = texts.p1().single_mut() {
        t.set_if_neq(Text(if left > 0 { String::new() } else { (cost.round() as u32).to_string() }));
        c.set_if_neq(TextColor(if tired { theme::BAD } else { abilities::COST_TEXT }));
    }
}

pub fn update_chips(
    inv: Res<crate::inventory::Inventory>,
    themes: Res<crate::themes::Themes>,
    player: Query<&ClientPlayer>,
    mut chips: Query<(&ActionChip, &mut Node, &mut BorderColor)>,
    mut labels: Query<(&ActionChipLabel, &mut Text, &mut TextColor)>,
) {
    let Ok(p) = player.single() else { return };
    let ammo = p.weapon_def().ammo.map(|a| (a, inv.counts.get(a).copied().unwrap_or(0)));
    let rested = p.rested_until_utc.saturating_sub(crate::time_ext::now_unix_secs());
    let meal = themes.meal.map(|(m, until)| (m, until.saturating_sub(crate::time_ext::now_unix_secs()))).filter(|m| m.1 > 0);
    let has_ammo = ammo.is_some_and(|(_, n)| n > 0);
    for (chip, mut node, mut border) in &mut chips {
        let (show, ready) = match chip.0 {
            ChipKind::Ammo => (ammo.is_some(), has_ammo),
            ChipKind::Rested => (rested > 0, true),
            ChipKind::Meal => (meal.is_some(), true),
        };
        let want = if show { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
        border.set_if_neq(BorderColor::all(chip_style(ready).0));
    }
    for (label, mut text, mut color) in &mut labels {
        let (want, c) = match (label.0, ammo) {
            (ChipKind::Rested, _) => (format!("Descansado {}:{:02}", rested / 60, rested % 60), Color::srgb(1.0, 0.78, 0.42)),
            (ChipKind::Meal, _) => match meal {
                Some((m, left)) => (format!("{} {}:{:02}", crate::net::forge::item_label(m.food), left / 60, left % 60), MEAL_TINT),
                None => continue,
            },
            (ChipKind::Ammo, Some((name, n))) => (format!("{} ×{n}", crate::net::forge::display_label(crate::inventory::normalize_item_name(name))), chip_style(has_ammo).1),
            (ChipKind::Ammo, None) => continue,
        };
        text.set_if_neq(Text(want));
        color.set_if_neq(TextColor(c));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_life_bar_never_looks_empty_while_you_are_alive() {
        assert_eq!(life_fraction(100, 100), 1.0);
        assert_eq!(life_fraction(50, 100), 0.5);
        assert_eq!(life_fraction(1, 5_000), LEAST_SLIVER);
        assert_eq!(life_fraction(0, 100), 0.0);
        assert_eq!(life_fraction(10, 0), 0.0);
        assert_eq!(life_fraction(120, 100), 1.0);
    }

    #[test]
    fn the_heart_only_beats_when_life_is_low() {
        assert!((0..40).all(|i| heart_beat(i as f32 * 0.05, false) == 1.0));
        let peak = (0..200).map(|i| heart_beat(i as f32 * 0.005, true)).fold(0.0, f32::max);
        assert!(peak > 1.1 && peak <= 1.2 + 1e-4);
        assert!((0..200).all(|i| heart_beat(i as f32 * 0.005, true) >= 1.0));
    }

    #[test]
    fn bar_icons_are_even_grids_with_known_paint() {
        for rows in [HEART, BOLT] {
            assert!(rows.iter().all(|r| r.len() == rows[0].len() && r.chars().all(|c| ".XHWS".contains(c))));
        }
        let img = pixel_icon(&HEART, HEART_PAINT);
        assert_eq!((img.width(), img.height()), (9, 8));
    }

    #[test]
    fn a_chip_turns_red_when_it_runs_out() {
        assert_eq!(chip_style(false).1, theme::BAD);
        assert_ne!(chip_style(true).0, chip_style(false).0);
    }
}
