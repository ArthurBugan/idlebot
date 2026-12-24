use super::*;
use crate::status_hud::{spawn_vital, ChipKind, Vital};

pub(super) fn slot_bundle(marker: impl Component, size: f32) -> impl Bundle {
    (
        marker,
        Button,
        Node {
            position_type: PositionType::Relative,
            width: Val::Px(size),
            height: Val::Px(size),
            margin: UiRect::all(Val::Px(2.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM + 1.0)),
            ..default()
        },
        BackgroundColor(SLOT_BG),
        theme::vgrad(Color::srgba(0.0, 0.0, 0.0, 0.42), Color::srgba(1.0, 0.9, 0.7, 0.04)),
        BorderColor::all(SLOT_BORDER),
        Outline::new(Val::Px(1.0), Val::ZERO, Color::srgba(0.85, 0.65, 0.4, 0.10)),
        BoxShadow::new(Color::NONE, Val::Px(0.0), Val::Px(0.0), Val::Px(0.0), Val::Px(8.0)),
        Hovered::default(),
        Interaction::default(),
    )
}

pub fn slot_border(picked: bool, active: bool, hovered: bool, rarity: Option<u8>) -> Color {
    if picked {
        PICKED_BORDER
    } else if active {
        ACTIVE_BORDER
    } else if hovered {
        SLOT_HOVER_BORDER
    } else {
        match rarity {
            Some(r) if r != ac::RARITY_COMMON => theme::rarity_frame(r),
            _ => SLOT_BORDER,
        }
    }
}

pub fn slot_glow(picked: bool, active: bool, rarity: Option<u8>) -> Color {
    if picked {
        PICKED_BORDER.with_alpha(0.55)
    } else if active {
        ACTIVE_BORDER.with_alpha(0.5)
    } else {
        rarity.and_then(theme::rarity_glow).unwrap_or(Color::NONE)
    }
}

pub(super) fn spawn_texts(parent: &mut ChildSpawnerCommands, font: &Handle<Font>, _slot: usize) {
    parent.spawn((
        Name::new("slot-icon"),
        SlotIcon,
        Node {
            width: Val::Percent(ICON_SHARE),
            height: Val::Percent(ICON_SHARE),
            ..default()
        },
        ImageNode::default(),
        Visibility::Hidden,
    ));
    parent.spawn((
        SlotCount,
        Text::new(""),
        TextFont { font: FontSource::Handle(font.clone()), font_size: 13.0.into(), ..default() },
        TextColor(Color::srgb(1.0, 0.97, 0.88)),
        TextShadow { color: Color::srgba(0.0, 0.0, 0.0, 1.0), offset: Vec2::new(1.0, 1.0) },
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(3.0),
            bottom: Val::Px(0.0),
            ..default()
        },
        Pickable::IGNORE,
    ));
    spawn_lock_mark(parent);
}

pub(super) fn spawn_cooldown(parent: &mut ChildSpawnerCommands, font: &Handle<Font>, slot: usize) {
    parent
        .spawn((
            CooldownVeil(slot),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            FocusPolicy::Pass,
            Pickable::IGNORE,
        ))
        .with_children(|veil| {
            veil.spawn((
                CooldownFill(slot),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    height: Val::Percent(0.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.02, 0.015, 0.01, 0.68)),
                FocusPolicy::Pass,
            ));
            veil.spawn((
                CooldownText(slot),
                Text::new(""),
                TextFont {
                    font: FontSource::Handle(font.clone()),
                    font_size: 15.0.into(),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.95, 0.82)),
                theme::deep_shadow(),
                FocusPolicy::Pass,
            ));
        });
}

pub(super) fn spawn_hotbar(mut commands: Commands, glyphs: Res<crate::skill_art::SkillGlyphs>, mut images: ResMut<Assets<Image>>) {
    let font: Handle<Font> = crate::ui::panel::ui_font();
    let phone = crate::touch::is_touch_device();
    commands
        .spawn((
            Name::new("hotbar"),
            crate::status_hud::GameHud,
            crate::status_hud::ActionBar,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(8.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|bar| {
            bar.spawn((
                ToastCard,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(184.0),
                    max_width: Val::Px(520.0),
                    padding: UiRect::axes(Val::Px(theme::SPACE_4 + 2.0), Val::Px(theme::SPACE_2 + 2.0)),
                    border: UiRect::new(Val::Px(3.0), Val::Px(1.0), Val::Px(1.0), Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                theme::vgrad(Color::srgba(0.16, 0.10, 0.07, 0.94), Color::srgba(0.08, 0.05, 0.04, 0.94)),
                BorderColor { left: Color::srgb(1.0, 0.55, 0.35), top: Color::srgba(1.0, 0.6, 0.4, 0.3), right: Color::srgba(1.0, 0.6, 0.4, 0.3), bottom: Color::srgba(1.0, 0.6, 0.4, 0.3) },
                theme::drop_shadow(),
                UiTransform::default(),
                Visibility::Hidden,
            ))
            .with_child((
                ToastText,
                Text::new(""),
                TextLayout::new(Justify::Center, bevy::text::LineBreak::WordBoundary),
                TextFont { font: FontSource::Handle(font.clone()), font_size: 14.0.into(), ..default() },
                TextColor(Color::srgb(1.0, 0.86, 0.66)),
                theme::shadow(),
            ));
            bar.spawn((UnderPanel, Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), min_height: Val::Px(22.0), ..default() }, Pickable::IGNORE)).with_children(|notes| {
                crate::status_hud::spawn_chip(notes, ChipKind::Rested);
                crate::status_hud::spawn_chip(notes, ChipKind::Meal);
                notes.spawn((ActiveItemLabel, theme::text("", theme::FONT_HEADING, theme::TEXT_TITLE)));
                crate::status_hud::spawn_chip(notes, ChipKind::Ammo);
            });
            bar.spawn((
                Name::new("hud-console"),
                UnderPanel,
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(theme::SPACE_3),
                    padding: UiRect::axes(Val::Px(theme::SPACE_4 - 2.0), Val::Px(theme::SPACE_3 + 1.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_LG)),
                    ..default()
                },
                theme::vgrad(theme::HUD_PLATE_TOP, theme::HUD_PLATE_BOTTOM),
                BorderColor { top: theme::GOLD.with_alpha(0.35), left: theme::GOLD.with_alpha(0.5), right: theme::GOLD.with_alpha(0.5), bottom: theme::GOLD },
                Outline::new(Val::Px(1.0), Val::ZERO, Color::srgba(0.0, 0.0, 0.0, 0.6)),
                BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.45), Val::Px(0.0), Val::Px(4.0), Val::Px(0.0), Val::Px(16.0)),
            ))
            .with_children(|console| {
                let grows = |share: f32| Node { flex_grow: share, flex_basis: Val::Px(0.0), margin: UiRect::horizontal(Val::Px(2.0)), ..default() };
                let still = || Node { margin: UiRect::horizontal(Val::Px(2.0)), ..default() };
                if phone {
                    console.spawn(Node { column_gap: Val::Px(theme::SPACE_2), ..default() }).with_children(|row| {
                        spawn_vital(row, &mut images, Vital::Life, grows(1.6));
                        spawn_vital(row, &mut images, Vital::Breath, grows(1.0));
                    });
                    console.spawn(Node::default()).with_children(|row| item_slots(row, &font));
                } else {
                    let block = || Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_3), ..default() };
                    console.spawn(Node::default()).with_children(|row| {
                        row.spawn(block()).with_children(|b| {
                            spawn_vital(b, &mut images, Vital::Life, still());
                            b.spawn(Node::default()).with_children(|r| item_slots(r, &font));
                        });
                        row.spawn((
                            Node { width: Val::Px(1.0), margin: UiRect::horizontal(Val::Px(theme::SPACE_3)), ..default() },
                            BackgroundColor(theme::GOLD.with_alpha(0.4)),
                            Pickable::IGNORE,
                        ));
                        row.spawn(block()).with_children(|b| {
                            spawn_vital(b, &mut images, Vital::Breath, still());
                            b.spawn(Node::default()).with_children(|r| {
                                crate::skills_ui::spawn_skill_slots(r, &font);
                                crate::status_hud::spawn_dodge(r, &glyphs);
                            });
                        });
                    });
                }
                spawn_xp(console);
            });
        });
}

fn item_slots(row: &mut ChildSpawnerCommands, font: &Handle<Font>) {
    for i in 0..9 {
        row.spawn((slot_bundle(HotbarSlot(i), bar_slot()), BarCell)).with_children(|cell| {
            spawn_texts(cell, font, i);
            spawn_cooldown(cell, font, i);
            key_plate(cell, &(i + 1).to_string());
        });
    }
}

pub(crate) fn key_plate(cell: &mut ChildSpawnerCommands, key: &str) {
    if crate::touch::is_touch_device() {
        return;
    }
    cell.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(-3.0),
            top: Val::Px(-5.0),
            min_width: Val::Px(15.0),
            height: Val::Px(15.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::horizontal(Val::Px(theme::SPACE_2)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.11, 0.08, 0.06)),
        BorderColor::all(theme::GOLD.with_alpha(0.55)),
        Pickable::IGNORE,
    ))
    .with_child((crate::settings::KeyHint::named(key), theme::text(key, 10.0, theme::TEXT_TITLE), Pickable::IGNORE));
}

fn spawn_xp(console: &mut ChildSpawnerCommands) {
    console
        .spawn((Name::new("hotbar-xp"), Node { height: Val::Px(16.0), align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), margin: UiRect::horizontal(Val::Px(2.0)), ..default() }))
        .with_children(|row| {
            row.spawn((
                Node { height: Val::Px(16.0), padding: UiRect::horizontal(Val::Px(theme::SPACE_3)), align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() },
                theme::vgrad(Color::srgb(0.36, 0.27, 0.12), Color::srgb(0.20, 0.14, 0.06)),
                BorderColor::all(theme::GOLD.with_alpha(0.8)),
            ))
            .with_child((XpLevelText, theme::text("Nv 1", theme::FONT_LABEL, theme::GOLD_BRIGHT)));
            row.spawn((Node { flex_grow: 1.0, ..theme::bar_track_node(8.0) }, theme::bar_track_paint()))
                .with_child((XpBarFill, theme::bar_fill(Color::srgb(1.0, 0.84, 0.44), Color::srgb(0.76, 0.50, 0.16), 0.0)));
            row.spawn((XpNeededText, theme::text("", theme::FONT_LABEL, theme::TEXT_BODY)));
        });
}

pub(super) fn clear_for_panel(windows: Query<&Window>, panel: Res<CommandPanel>, mut parts: Query<&mut Node, With<UnderPanel>>) {
    let Ok(w) = windows.single() else { return };
    let tall = w.height() / crate::settings::ui_scale();
    let want = if panel.open && crate::ui::panel::frame_bottom(tall) > tall - BAR_SPAN { Display::None } else { Display::Flex };
    for mut n in &mut parts {
        if n.display != want {
            n.display = want;
        }
    }
}

pub(super) fn fit_bar(windows: Query<&Window>, mut cells: Query<&mut Node, With<BarCell>>) {
    let Ok(w) = windows.single() else { return };
    let size = Val::Px(fitted_slot(w.width() / crate::settings::ui_scale()));
    for mut n in &mut cells {
        if n.width != size {
            n.width = size;
            n.height = size;
        }
    }
}

#[derive(Component)]
pub(super) struct XpLevelText;

#[derive(Component)]
pub(super) struct GearStatsText(pub usize);

pub(super) const GEAR_STATS: [&str; 4] = ["Dano extra", "Defesa", "Vida extra", "Crítico"];

pub(super) fn update_gear_stats(player: Query<&ClientPlayer>, mut texts: Query<(&GearStatsText, &mut Text)>) {
    let Ok(p) = player.single() else { return };
    let want = [format!("+{}", p.gear_dmg), format!("+{}", p.gear_def), format!("+{}", p.gear_hp), format!("{}%", p.gear_crit)];
    let line = || GEAR_STATS.iter().zip(&want).map(|(name, v)| format!("{name} {v}")).collect::<Vec<_>>().join(" · ");
    for (stat, mut text) in &mut texts {
        text.set_if_neq(Text(want.get(stat.0).cloned().unwrap_or_else(line)));
    }
}

#[derive(Component)]
pub(super) struct XpNeededText;

#[derive(Component)]
pub(super) struct XpBarFill;

#[derive(Component)]
pub(super) struct CooldownVeil(pub usize);

#[derive(Component)]
pub(super) struct CooldownFill(pub usize);

#[derive(Component)]
pub(super) struct CooldownText(pub usize);

pub(super) fn update_hotbar_xp_bar(
    player: Query<&ClientPlayer>,
    time: Res<Time>,
    mut throttle: Local<f32>,
    mut fills: Query<&mut theme::SmoothFill, With<XpBarFill>>,
    mut texts: ParamSet<(
        Query<&mut Text, With<XpLevelText>>,
        Query<&mut Text, With<XpNeededText>>,
    )>,
) {
    *throttle += time.delta_secs();
    if *throttle < 0.25 {
        return;
    }
    let Ok(player) = player.single() else {
        return;
    };
    *throttle = 0.0;

    let (label, into, needed, frac) = xp_view(player.xp);
    if let Ok(mut fill) = fills.single_mut() {
        fill.set(frac);
    }
    if let Ok(mut level_text) = texts.p0().single_mut() {
        level_text.set_if_neq(Text(label));
    }
    if let Ok(mut needed_text) = texts.p1().single_mut() {
        needed_text.set_if_neq(Text(xp_line(into, needed)));
    }
}

pub fn xp_line(into: u64, needed: u64) -> String {
    if needed == 0 { "Nível máximo".to_string() } else { format!("{into} / {needed} XP") }
}

pub fn count_label(n: u64) -> String {
    match n {
        0..=9_999 => n.to_string(),
        10_000..=999_999 => format!("{}k", n / 1_000),
        _ => format!("{}M", n / 1_000_000),
    }
}

pub fn xp_view(xp: u64) -> (String, u64, u64, f32) {
    use idlecore_core::constellation as cs;
    let cap = idlecore_core::zones::LEVEL_CAP;
    if xp < cs::cap_xp() {
        let (level, into, needed, frac) = idlecore_core::progression::level_progress(xp);
        return (format!("Nv {level}"), into, needed, frac);
    }
    let (stars, into, needed) = cs::progress(xp);
    (format!("Nv {cap} +{stars}"), into, needed, if needed == 0 { 1.0 } else { into as f32 / needed as f32 })
}

pub(super) fn update_hotbar_cooldown(
    player: Query<&ClientPlayer>,
    inventory: Res<Inventory>,
    mut veils: Query<(&CooldownVeil, &mut Node)>,
    mut fills: Query<(&mut Node, &CooldownFill), Without<CooldownVeil>>,
    mut texts: Query<(&mut Text, &CooldownText), (Without<CooldownFill>, Without<CooldownVeil>)>,
) {
    let Ok(p) = player.single() else {
        return;
    };
    let now = crate::time_ext::now_unix_secs();
    let left = p.action_cd_until_utc.saturating_sub(now);
    let total = idlecore_core::actions::ACTION_COOLDOWN_SECS as f32;
    let frac = (left as f32 / total).clamp(0.0, 1.0);
    let on = left > 0;

    for (veil, mut node) in &mut veils {
        let want = if on && veil.0 == inventory.active {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != want {
            node.display = want;
        }
    }

    for (mut fill, which) in &mut fills {
        if which.0 == inventory.active {
            if fill.height != Val::Percent(100.0 * frac) {
                fill.height = Val::Percent(100.0 * frac);
            }
        }
    }

    for (mut text, which) in &mut texts {
        if which.0 == inventory.active {
            text.set_if_neq(Text(if left > 0 { format!("{left}s") } else { "".into() }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_shrinks_to_leave_room_for_the_map() {
        assert_eq!(fitted_slot(1280.0), DESK_SLOT);
        assert_eq!(fitted_slot(1920.0), DESK_SLOT);
        let small = fitted_slot(1024.0);
        assert!(small < DESK_SLOT);
        assert!(BAR_CELLS * (small + 4.0) + BAR_TRIM <= 1024.0 - 2.0 * MAP_SIDE);
        assert_eq!(fitted_slot(500.0), DESK_SLOT_MIN);
    }

    #[test]
    fn big_piles_stay_short() {
        assert_eq!(count_label(7), "7");
        assert_eq!(count_label(9_999), "9999");
        assert_eq!(count_label(12_480), "12k");
        assert_eq!(count_label(3_200_000), "3M");
    }

    #[test]
    fn xp_text_handles_the_cap() {
        assert_eq!(xp_line(10, 100), "10 / 100 XP");
        assert_eq!(xp_line(0, 0), "Nível máximo");
    }
}
