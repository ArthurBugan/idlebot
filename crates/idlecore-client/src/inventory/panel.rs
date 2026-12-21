use super::*;

pub(super) fn spawn_inventory_panel(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = crate::ui::panel::ui_font();
    let panel_id = commands
        .spawn((
            Name::new("inventory-tab"),
            TabContent(Tab::Inventory),
            Node {
                width: Val::Px(9.0 * (CELL_SIZE + 4.0) + 20.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|panel| {
            panel
                .spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), ..default() })
                .with_children(|h| {
                    h.spawn(theme::section_header_in(Node { flex_grow: 1.0, ..theme::section_header_node() }, "Equipamento"));
                    h.spawn((
                        GearStatsText,
                        Text::new(""),
                        TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_LABEL.into(), ..default() },
                        TextColor(theme::TEXT_GOLD),
                        theme::shadow(),
                        Node { margin: UiRect::top(Val::Px(theme::SPACE_2)), ..default() },
                    ));
                });
            panel
                .spawn((theme::card_paint(), Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_4), padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_3)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)), ..default() }))
                .with_children(|card| {
                    card.spawn(Node { column_gap: Val::Px(theme::SPACE_2), ..default() })
                        .with_children(|row| {
                            for slot in ac::EQUIP_SLOTS {
                                row.spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    row_gap: Val::Px(1.0),
                                    ..default()
                                })
                                .with_children(|col| {
                                    col.spawn(slot_bundle(EquipSlot(slot), CELL_SIZE))
                                        .with_children(|cell| spawn_texts(cell, &font, 0));
                                    col.spawn((
                                        Text::new(ac::slot_name(slot)),
                                        TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_CAPTION.into(), ..default() },
                                        TextColor(theme::TEXT_MUTED),
                                    ));
                                });
                            }
                        });
                    card.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, row_gap: Val::Px(theme::SPACE_2), ..default() })
                        .with_children(|m| {
                            m.spawn((
                                crate::mastery_hud::MasteryText,
                                Text::new(""),
                                TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_LABEL.into(), ..default() },
                                TextColor(theme::TEXT_BODY),
                                theme::shadow(),
                            ));
                            m.spawn(theme::bar_track(7.0))
                                .with_child((crate::mastery_hud::MasteryBarFill, theme::bar_fill(Color::srgb(0.72, 0.88, 1.0), Color::srgb(0.30, 0.52, 0.85), 0.0)));
                        });
                });
            crate::upgrade_ui::spawn_box(panel);
            for row in 0..4 {
                if row == 0 || row == 3 {
                    panel.spawn(theme::section_header_in(
                        Node { margin: UiRect::new(Val::ZERO, Val::ZERO, Val::Px(if row == 3 { 6.0 } else { 2.0 }), Val::Px(2.0)), ..theme::section_header_node() },
                        if row == 0 { "Mochila" } else { "Barra rápida  [1–9]" },
                    ));
                }
                panel
                    .spawn((Node {
                        display: Display::Flex,
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(0.0),
                        ..default()
                    },))
                    .with_children(|row_node| {
                        for col in 0..9 {
                            let idx = row * 9 + col;
                            row_node
                                .spawn(slot_bundle(InvSlot(idx), CELL_SIZE))
                                .with_children(|cell| spawn_texts(cell, &font, idx));
                        }
                    });
            }
            panel.spawn(theme::divider());
            panel.spawn((
                Text::new("Clique em dois espaços para trocar · Botão direito equipa · [T] usa"),
                TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_CAPTION.into(), ..default() },
                TextColor(theme::TEXT_MUTED),
                Node { align_self: AlignSelf::Center, ..default() },
            ));
        })
        .id();

    let chest_id = commands
        .spawn((
            Name::new("chest-tab"),
            ChestTabRoot,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                margin: UiRect::top(Val::Px(6.0)),
                border: UiRect::top(Val::Px(1.0)),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|tab| {
            tab.spawn((
                Text::new("Baú"),
                TextFont { font: FontSource::Handle(font.clone()), font_size: 13.0.into(), ..default() },
                TextColor(Color::srgb(0.85, 0.66, 0.28)),
            ));
            tab.spawn((
                Button,
                Interaction::default(),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(22.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(5.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.16, 0.32, 0.2)),
                BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                ChestDepositBtn,
            ))
            .with_child((
                Text::new("Guardar tudo do item ativo"),
                TextFont { font: FontSource::Handle(font.clone()), font_size: 13.0.into(), ..default() },
                TextColor(TEXT_COLOR),
            ));
            tab.spawn((
                Name::new("chest-rows"),
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    width: Val::Percent(100.0),
                    ..default()
                },
                ChestRowList,
            ));
        })
        .id();
    commands.entity(panel_id).add_child(chest_id);

    let tip_id = commands
        .spawn((
            Name::new("slot-tooltip"),
            SlotTooltip,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                max_width: Val::Px(320.0),
                padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_3)),
                border: UiRect::new(Val::Px(1.0), Val::Px(1.0), Val::Px(3.0), Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                ..default()
            },
            theme::vgrad(Color::srgba(0.15, 0.105, 0.08, 0.98), Color::srgba(0.07, 0.05, 0.04, 0.98)),
            BorderColor::all(theme::GOLD),
            Outline::new(Val::Px(1.0), Val::ZERO, theme::INK),
            theme::drop_shadow(),
            Text::new(""),
            TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_BODY.into(), ..default() },
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordBoundary),
            TextColor(theme::TEXT_BODY),
            theme::shadow(),
            Visibility::Hidden,
            GlobalZIndex(10_000),
        ))
        .id();
    commands.insert_resource(TooltipRoot(Some(tip_id)));
}
