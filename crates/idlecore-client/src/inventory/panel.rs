use super::*;
use crate::ui::kit;

pub(super) fn spawn_chest_tab(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Name::new("chest-tab"),
            ChestTabRoot,
            Node { display: Display::None, ..kit::fill_column(theme::SPACE_3 - 2.0) },
        ))
        .with_children(|tab| {
            tab.spawn(kit::title("Baú"));
            tab.spawn(Node { column_gap: Val::Px(theme::SPACE_2), row_gap: Val::Px(theme::SPACE_2), flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|row| {
                let phone = crate::touch::is_touch_device();
                for (action, label, short) in [
                    (ChestDepositBtn::Matching, "Guardar repetidos", "Repetidos"),
                    (ChestDepositBtn::Materials, "Guardar materiais", "Materiais"),
                    (ChestDepositBtn::Active, "Guardar item ativo", "Item ativo"),
                ] {
                    let label = if phone { short } else { label };
                    let kind = if action == ChestDepositBtn::Active { theme::ButtonKind::Secondary } else { theme::ButtonKind::Primary };
                    row.spawn((
                        action,
                        Interaction::default(),
                        Node { flex_grow: 1.0, padding: UiRect::horizontal(Val::Px(theme::SPACE_2)), ..theme::button_node() },
                        theme::button_paint(kind, true),
                        children![theme::button_label(label, kind, true)],
                    ));
                }
            });
            tab.spawn((
                Name::new("chest-rows"),
                crate::plugins::camera::WheelBlocker,
                Interaction::default(),
                Node {
                    flex_wrap: FlexWrap::Wrap,
                    flex_direction: FlexDirection::Row,
                    align_content: AlignContent::FlexStart,
                    column_gap: Val::Px(theme::SPACE_2),
                    ..kit::fill_list()
                },
                ScrollPosition::default(),
                ChestRowList,
            ));
        });
}

fn worn_column(row: &mut ChildSpawnerCommands, font: &Handle<Font>, slots: &[u8]) {
    row.spawn(Node { flex_direction: FlexDirection::Column, justify_content: JustifyContent::SpaceBetween, row_gap: Val::Px(theme::SPACE_2), ..default() }).with_children(|col| {
        for slot in slots {
            col.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, width: Val::Px(62.0), ..default() }).with_children(|c| {
                c.spawn(slot_bundle(EquipSlot(*slot), CELL_SIZE)).with_children(|cell| spawn_texts(cell, font, 0));
                c.spawn(theme::text(ac::slot_name(*slot), theme::FONT_CAPTION, theme::TEXT_MUTED));
            });
        }
    });
}

fn spawn_character(pane: &mut ChildSpawnerCommands, font: &Handle<Font>) {
    pane.spawn(kit::title("Equipamento"));
    pane.spawn(Node { column_gap: Val::Px(theme::SPACE_3), align_items: AlignItems::Stretch, flex_shrink: 0.0, ..default() }).with_children(|row| {
        worn_column(row, font, &ac::EQUIP_SLOTS[..3]);
        row.spawn((
            Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)), overflow: Overflow::clip(), ..default() },
            theme::vgrad(Color::srgba(0.42, 0.32, 0.20, 0.50), Color::srgba(0.16, 0.11, 0.07, 0.60)),
            BorderColor::all(theme::GOLD.with_alpha(0.35)),
        ))
        .with_children(|b| crate::skins::portrait::spawn(b, None, 300.0));
        worn_column(row, font, &ac::EQUIP_SLOTS[3..]);
        row.spawn(Node { flex_direction: FlexDirection::Column, width: Val::Px(112.0), row_gap: Val::Px(theme::SPACE_2 + 1.0), ..default() }).with_children(|col| {
            for (i, name) in GEAR_STATS.iter().enumerate() {
                col.spawn((Node { flex_grow: 1.0, justify_content: JustifyContent::Center, row_gap: Val::ZERO, padding: UiRect::axes(Val::Px(theme::SPACE_3 + 2.0), Val::Px(theme::SPACE_1)), ..theme::card_node() }, theme::card_paint())).with_children(|c| {
                    c.spawn(theme::text(*name, theme::FONT_CAPTION, theme::TEXT_MUTED));
                    c.spawn((GearStatsText(i), theme::text("", theme::FONT_TITLE, theme::TEXT_GOLD)));
                });
            }
        });
    });
    pane.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2), flex_shrink: 0.0, ..default() }).with_children(|m| {
        m.spawn((crate::mastery_hud::MasteryText, theme::text("", theme::FONT_LABEL, theme::TEXT_BODY)));
        m.spawn(theme::bar_track(8.0)).with_child((crate::mastery_hud::MasteryBarFill, theme::bar_fill(Color::srgb(0.72, 0.88, 1.0), Color::srgb(0.30, 0.52, 0.85), 0.0)));
    });
}

fn slot_row(panel: &mut ChildSpawnerCommands, font: &Handle<Font>, slots: std::ops::Range<usize>, size: f32) {
    panel.spawn(Node { justify_content: JustifyContent::Center, flex_shrink: 0.0, ..default() }).with_children(|r| {
        for idx in slots {
            r.spawn(slot_bundle(InvSlot(idx), size)).with_children(|cell| spawn_texts(cell, font, idx));
        }
    });
}

pub(super) fn spawn_inventory_panel(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = crate::ui::panel::ui_font();
    commands.spawn((Name::new("inventory-tab"), TabContent(Tab::Inventory), kit::tab_root())).with_children(|tab| {
        tab.spawn(kit::pane_row()).with_children(|columns| {
            columns.spawn(Node { flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), ..kit::fill_column(theme::SPACE_3) }).with_children(|left| {
                left.spawn((Node { flex_basis: Val::Auto, flex_grow: 0.0, flex_shrink: 0.0, ..kit::pane_node(0.0) }, kit::pane_paint())).with_children(|pane| spawn_character(pane, &font));
                crate::upgrade_ui::spawn_box(left);
            });
            columns.spawn(Node { width: Val::Px(9.0 * (CELL_SIZE + 4.0) + 22.0), flex_grow: 0.0, flex_shrink: 0.0, ..kit::fill_column(theme::SPACE_3) }).with_children(|right| {
                right.spawn((Node { flex_basis: Val::Auto, flex_grow: 0.0, flex_shrink: 0.0, row_gap: Val::Px(theme::SPACE_1), ..kit::pane_node(0.0) }, kit::pane_paint())).with_children(|pane| {
                    spawn_bag_header(pane);
                    for from in (0..HOTBAR_BASE).step_by(BAG_COLS) {
                        slot_row(pane, &font, from..from + BAG_COLS, BAG_CELL);
                    }
                    pane.spawn(theme::section_header_in(Node { margin: UiRect::vertical(Val::Px(theme::SPACE_2)), ..theme::section_header_node() }, "Barra rápida  [1–9]"));
                    slot_row(pane, &font, HOTBAR_BASE..TOTAL_SLOTS, CELL_SIZE);
                    pane.spawn((BagHint, theme::text(crate::settings::hint(&hint_text(BagMode::Normal, 0)), theme::FONT_CAPTION, theme::TEXT_MUTED), Node { align_self: AlignSelf::Center, ..default() }));
                });
                right.spawn((kit::pane_node(1.0), kit::pane_paint())).with_children(|pane| {
                    spawn_chest_tab(pane);
                    pane.spawn((ChestAway, Node { justify_content: JustifyContent::Center, ..kit::fill_column(theme::SPACE_3) })).with_children(|c| {
                        c.spawn(Node { align_items: AlignItems::Center, justify_content: JustifyContent::Center, column_gap: Val::Px(theme::SPACE_4), ..default() }).with_children(|r| {
                            r.spawn(kit::well(56.0)).with_child((
                                Node { width: Val::Px(40.0), height: Val::Px(40.0), ..default() },
                                crate::art::picture(&asset_server, "ui_chest"),
                            ));
                            r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2), max_width: Val::Px(360.0), ..default() }).with_children(|t| {
                                t.spawn(theme::text("Nenhum baú por perto", theme::FONT_HEADING, theme::TEXT_TITLE));
                                t.spawn(theme::text(crate::settings::hint("Construa um baú no seu terreno com [B] e chegue perto dele: o conteúdo aparece aqui, e as receitas usam o que está guardado."), theme::FONT_LABEL, theme::TEXT_MUTED));
                            });
                        });
                    });
                });
            });
        });
    });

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
    compare::spawn_compare_card(&mut commands);
}
