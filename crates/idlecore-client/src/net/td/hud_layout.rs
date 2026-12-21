use super::*;

#[derive(Component)]
pub(super) struct TdBannerRoot;

#[derive(Component)]
pub(super) struct TdBannerText;

#[derive(Component)]
pub struct TdBuildRow(pub &'static str);

#[derive(Component)]
pub struct TdBuildGroupHeader(pub usize);

#[derive(Component)]
pub struct TdBuildEmpty;

#[derive(Component)]
pub(super) struct TdBuildRowIcon;

#[derive(Component)]
pub(super) struct TdBuildCost;

#[derive(Component)]
pub(super) struct TdSelPanelRoot;
#[derive(Component)]
pub(super) struct TdSelHeader;
#[derive(Component)]
pub(super) struct TdSelHpBar;
#[derive(Component)]
pub(super) struct TdSelStats;
#[derive(Component)]
pub(super) struct TdSelXp;
#[derive(Component)]
pub(super) struct TdSelActions;
#[derive(Component)]
pub(super) struct TdSelUpgrade;
#[derive(Component)]
pub(super) struct TdSelUpgradeTxt;
#[derive(Component)]
pub(super) struct TdSelRemove;
#[derive(Component)]
pub(super) struct TdSelRemoveTxt;
#[derive(Component)]
pub(super) struct TdSelRefund;

#[derive(Component)]
pub(super) struct TdSelectFx;

#[derive(Component)]
pub(super) struct TdNextRaidRoot;

#[derive(Component)]
pub(super) struct TdNextRaidText;

#[derive(Component)]
pub(super) struct TdNextRaidBar;

#[derive(Component)]
pub(super) struct TdStatsRoot;

#[derive(Component)]
pub(super) struct TdStatGoldVal;

#[derive(Component)]
pub(super) struct TdCapLevelVal;

#[derive(Component)]
pub(super) struct TdCapHpBar;

#[derive(Component)]
pub(super) struct TdCapHpVal;

pub(super) const NEXT_RAID_BAR_W: f32 = 132.0;

pub(super) fn spawn_td_hud(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: bevy::text::FontSource = crate::ui::panel::ui_font().into();

    commands
        .spawn((
            Name::new("td_banner"),
            TdBannerRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(110.0),
                left: Val::Percent(25.0),
                width: Val::Percent(50.0),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Text::default(),
                    TextFont {
                        font: font.clone(),
                        font_size: FontSize::Px(20.0),
                        ..default()
                    },
                    TextLayout::new(Justify::Center, bevy::text::LineBreak::NoWrap),
                    TextShadow {
                        color: Color::BLACK,
                        offset: Vec2::new(1.0, 1.0),
                    },
                ))
                .with_child((
                    TextSpan::new(""),
                    TextColor(Color::srgb(1.0, 0.35, 0.3)),
                    TdBannerText,
                ));
        });

    commands
        .spawn((
            Name::new("td_next_raid_widget"),
            TdNextRaidRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(20.0),
                left: Val::Px(20.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)),
                column_gap: Val::Px(4.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(9.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.13, 0.09, 0.07, 0.85)),
            BorderColor::all(Color::srgb(0.55, 0.4, 0.0)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("NEXT RAID"),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.78, 0.15)),
                TextShadow {
                    color: Color::BLACK,
                    offset: Vec2::new(1.0, 1.0),
                },
            ));
            parent.spawn((
                Text::new("--:--"),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                TextShadow {
                    color: Color::BLACK,
                    offset: Vec2::new(1.0, 1.0),
                },
                TdNextRaidText,
            ));
            parent
                .spawn((
                    Node {
                        width: Val::Px(NEXT_RAID_BAR_W),
                        height: Val::Px(6.0),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)),
                ))
                .with_child((
                    Node {
                        width: Val::Px(NEXT_RAID_BAR_W),
                        height: Val::Px(6.0),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(1.0, 0.78, 0.15)),
                    TdNextRaidBar,
                ));
        });

    commands
        .spawn((
            Name::new("td_stats_panel"),
            TdStatsRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(122.0),
                left: Val::Px(20.0),
                width: Val::Px(176.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(10.0)),
                row_gap: Val::Px(5.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(9.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.13, 0.09, 0.07, 0.85)),
            BorderColor::all(Color::srgb(0.66, 0.48, 0.28)),
        ))
        .with_children(|parent| {
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Text::new("GOLD"),
                        TextFont {
                            font: font.clone(),
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.84, 0.0)),
                        TextShadow {
                            color: Color::BLACK,
                            offset: Vec2::new(1.0, 1.0),
                        },
                    ));
                    row.spawn((
                        Text::new("-"),
                        TextFont {
                            font: font.clone(),
                            font_size: FontSize::Px(17.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        TextShadow {
                            color: Color::BLACK,
                            offset: Vec2::new(1.0, 1.0),
                        },
                        TdStatGoldVal,
                    ));
                });
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(2.0),
                    ..default()
                })
                .with_children(|cap_row| {
                    cap_row
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|inner| {
                            inner.spawn((
                                Text::new("CAPITAL"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: FontSize::Px(14.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(1.0, 0.84, 0.0)),
                                TextShadow {
                                    color: Color::BLACK,
                                    offset: Vec2::new(1.0, 1.0),
                                },
                                TdCapLevelVal,
                            ));
                            inner.spawn((
                                Text::new("-"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: FontSize::Px(15.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                TextShadow {
                                    color: Color::BLACK,
                                    offset: Vec2::new(1.0, 1.0),
                                },
                                TdCapHpVal,
                            ));
                        });
                    cap_row
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(7.0),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)),
                        ))
                        .with_child((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(7.0),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.25, 0.9, 0.3)),
                            TdCapHpBar,
                        ));
                });
        });

    commands
        .spawn((
            Name::new("td_build_tab"),
            TabContent(Tab::Build),
            Node {
                width: Val::Px(452.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: Val::Px(5.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|panel| {
                panel.spawn((
                    Text::new("Escolha uma construção e aperte [T] no espaço iluminado"),
                    TextFont {
                        font: font.clone(),
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(crate::ui::panel::BODY_TEXT),
                ));
                panel
                    .spawn((
                        TdBuildEmpty,
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(6.0),
                            padding: UiRect::axes(Val::Px(16.0), Val::Px(22.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(crate::ui::panel::ROW_RADIUS)),
                            ..default()
                        },
                        crate::ui::theme::card_paint(),
                    ))
                    .with_children(|e| {
                        e.spawn((
                            Text::new("Nenhuma construção descoberta"),
                            TextFont { font: font.clone(), font_size: FontSize::Px(15.0), ..default() },
                            TextColor(crate::ui::panel::HEAD_TEXT),
                        ));
                        e.spawn((
                            Text::new("Muros, torres e armadilhas são descobertos como as receitas: coletando, lutando ou lendo pergaminhos."),
                            TextFont { font: font.clone(), font_size: FontSize::Px(13.0), ..default() },
                            TextColor(crate::ui::panel::BODY_TEXT),
                            TextLayout::justify(Justify::Center),
                        ));
                    });
                for (gi, (label, kinds)) in BUILD_GROUPS.iter().enumerate() {
                    panel.spawn((
                        TdBuildGroupHeader(gi),
                        crate::ui::theme::section_header_in(
                            Node { margin: UiRect::new(Val::ZERO, Val::ZERO, Val::Px(crate::ui::theme::SPACE_3), Val::Px(crate::ui::theme::SPACE_1)), ..crate::ui::theme::section_header_node() },
                            *label,
                        ),
                    ));
                    for kind in kinds.iter().copied() {
                    let cost = cfg::defense_kind(kind)
                        .map(|d| d.cost.iter().map(|(i, q)| format!("{q}×{i}")).collect::<Vec<_>>().join("  "))
                        .unwrap_or_default();
                    panel
                        .spawn((
                            Name::new(format!("td_build_row_{kind}")),
                            Button,
                            Interaction::default(),
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(38.0),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                padding: UiRect::horizontal(Val::Px(crate::ui::theme::SPACE_3 + 2.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(crate::ui::theme::RADIUS_MD)),
                                ..default()
                            },
                            BackgroundColor(crate::ui::panel::ROW_BG),
                            crate::ui::theme::vgrad(Color::srgba(1.0, 0.9, 0.7, 0.06), Color::srgba(0.0, 0.0, 0.0, 0.2)),
                            BorderColor::all(crate::ui::theme::CARD_BORDER),
                            TdBuildRow(kind),
                        ))
                        .with_children(|row| {
                            row.spawn((
                                TdBuildRowIcon,
                                ImageNode::default(),
                                Node {
                                    width: Val::Px(26.0),
                                    height: Val::Px(26.0),
                                    margin: UiRect::right(Val::Px(6.0)),
                                    ..default()
                                },
                            ));
                            row.spawn((
                                Text::new(kind_display(kind)),
                                TextFont {
                                    font: font.clone(),
                                    font_size: FontSize::Px(14.0),
                                    ..default()
                                },
                                TextColor(TEXT_COLOR),
                                TextShadow {
                                    color: Color::BLACK,
                                    offset: Vec2::new(1.0, 1.0),
                                },
                                TextLayout::new(
                                    Justify::Left,
                                    bevy::text::LineBreak::NoWrap,
                                ),
                            ));
                            row.spawn((
                                Text::new(cost),
                                TextFont {
                                    font: font.clone(),
                                    font_size: FontSize::Px(13.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(1.0, 0.85, 0.4)),
                                TdBuildCost,
                            ));
                        });
                    }
                }
            });

    commands
        .spawn((
            Name::new("td_select_panel_root"),
            TdSelPanelRoot,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(18.0),
                bottom: Val::Px(150.0),
                width: Val::Px(250.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(9.0)),
                row_gap: Val::Px(3.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(9.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.15, 0.10, 0.08, 0.9)),
            BorderColor::all(Color::srgb(0.28, 0.62, 0.5)),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("-"),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                TextShadow { color: Color::BLACK, offset: Vec2::new(1.0, 1.0) },
                TdSelHeader,
            ));
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(7.0),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)),
                ))
                .with_child((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(7.0),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.25, 0.9, 0.3)),
                    TdSelHpBar,
                ));
            panel.spawn((
                Text::new("-"),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(TEXT_COLOR),
                TdSelStats,
            ));
            panel.spawn((
                Text::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.65, 0.95, 0.7)),
                TdSelXp,
            ));
            panel
                .spawn((Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, display: Display::None, ..default() }, TdSelActions))
                .with_children(|actions| {
                    actions.spawn((
                        Button,
                        Interaction::default(),
                        Node {
                            flex_grow: 1.0,
                            margin: UiRect::horizontal(Val::Px(2.0)),
                            padding: UiRect::horizontal(Val::Px(9.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.1, 0.18, 0.3)),
                        BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                        TdSelUpgrade,
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new("Melhorar"),
                            TextFont {
                                font: font.clone(),
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.65, 0.95, 0.7)),
                            TextShadow { color: Color::BLACK, offset: Vec2::new(0.5, 0.5) },
                            TdSelUpgradeTxt,
                        ));
                    });
                    actions.spawn((
                        Button,
                        Interaction::default(),
                        Node {
                            flex_grow: 1.0,
                            margin: UiRect::horizontal(Val::Px(2.0)),
                            padding: UiRect::horizontal(Val::Px(9.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.1, 0.18, 0.3)),
                        BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                        TdSelRemove,
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new("Remover"),
                            TextFont {
                                font: font.clone(),
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.5, 0.35)),
                            TextShadow { color: Color::BLACK, offset: Vec2::new(0.5, 0.5) },
                            TdSelRemoveTxt,
                        ));
                    });
                });
            panel.spawn((
                Text::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(TEXT_COLOR),
                TdSelRefund,
            ));
        });
}
