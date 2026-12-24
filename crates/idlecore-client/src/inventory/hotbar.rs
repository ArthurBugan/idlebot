use super::*;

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
            width: Val::Percent(78.0),
            height: Val::Percent(78.0),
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

pub(super) fn spawn_hotbar(mut commands: Commands, asset_server: Res<AssetServer>, mut images: ResMut<Assets<Image>>) {
    let font: Handle<Font> = crate::ui::panel::ui_font();
    let hearts = crate::status_hud::heart_images(&mut images);
    commands.insert_resource(hearts.clone());
    commands
        .spawn((
            Name::new("hotbar"),
            crate::status_hud::GameHud,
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
            bar.spawn((
                ActiveItemLabel,
                Text::new(""),
                TextFont {
                    font: FontSource::Handle(font.clone()),
                    font_size: theme::FONT_HEADING.into(),
                    ..default()
                },
                TextColor(theme::TEXT_TITLE),
                theme::deep_shadow(),
            ));
            bar.spawn((
                Name::new("hud-console"),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(theme::SPACE_2),
                    padding: UiRect::new(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_2), Val::Px(theme::SPACE_3)),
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
                crate::status_hud::spawn_status_row(console, &font, &hearts, bar_width());
                console
                    .spawn((
                        Name::new("hotbar-xp"),
                        Node {
                            width: Val::Px(bar_width()),
                            height: Val::Px(16.0),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(theme::SPACE_3),
                            ..default()
                        },
                    ))
                    .with_children(|row| {
                        row.spawn((
                            Node {
                                height: Val::Px(16.0),
                                padding: UiRect::horizontal(Val::Px(6.0)),
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                ..default()
                            },
                            theme::vgrad(Color::srgb(0.36, 0.27, 0.12), Color::srgb(0.20, 0.14, 0.06)),
                            BorderColor::all(theme::GOLD.with_alpha(0.8)),
                        ))
                        .with_child((
                            Text::new("Nv 1"),
                            TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_LABEL.into(), ..default() },
                            TextColor(theme::GOLD_BRIGHT),
                            theme::shadow(),
                            XpLevelText,
                        ));
                        row.spawn((Node { flex_grow: 1.0, ..theme::bar_track_node(8.0) }, theme::bar_track_paint()))
                            .with_child((XpBarFill, theme::bar_fill(Color::srgb(0.70, 0.95, 0.40), Color::srgb(0.30, 0.62, 0.16), 0.0)));
                        row.spawn((
                            Text::new("0 / 100"),
                            TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_LABEL.into(), ..default() },
                            TextColor(theme::TEXT_BODY),
                            theme::shadow(),
                            XpNeededText,
                        ));
                    });
                console
                    .spawn((
                        Name::new("hotbar-slots"),
                        Node {
                            display: Display::Flex,
                            justify_content: JustifyContent::Center,
                            padding: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.35)),
                    ))
                    .with_children(|row| {
                        for i in 0..9 {
                            row.spawn(slot_bundle(HotbarSlot(i), bar_slot()))
                                .with_children(|cell| {
                                    spawn_texts(cell, &font, i);
                                    spawn_cooldown(cell, &font, i);
                                    cell.spawn((
                                        crate::settings::KeyHint::named(&(i + 1).to_string()),
                                        Text::new((i + 1).to_string()),
                                        TextFont { font: FontSource::Handle(font.clone()), font_size: 10.0.into(), ..default() },
                                        TextColor(Color::srgba(1.0, 0.92, 0.75, 0.7)),
                                        theme::shadow(),
                                        Node { position_type: PositionType::Absolute, left: Val::Px(4.0), top: Val::Px(1.0), ..default() },
                                        Pickable::IGNORE,
                                    ));
                                });
                        }
                        crate::skills_ui::spawn_skill_slots(row, &font);
                    });
            });
        });
}

#[derive(Component)]
pub(super) struct XpLevelText;

#[derive(Component)]
pub(super) struct GearStatsText;

pub(super) fn update_gear_stats(player: Query<&ClientPlayer>, mut text: Query<&mut Text, With<GearStatsText>>) {
    let (Ok(p), Ok(mut t)) = (player.single(), text.single_mut()) else { return };
    let want = if p.gear_dmg + p.gear_def + p.gear_hp + p.gear_crit > 0 {
        format!("Dano +{}  ·  Defesa +{}  ·  Vida +{}  ·  Crítico {}%", p.gear_dmg, p.gear_def, p.gear_hp, p.gear_crit)
    } else {
        "Sem bônus de equipamento".to_string()
    };
    if t.0 != want {
        t.0 = want;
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
        needed_text.set_if_neq(Text(format!("{into} / {needed}")));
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
