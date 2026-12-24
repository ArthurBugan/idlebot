use bevy::prelude::*;

use super::theme;
use crate::inventory::ItemIcons;

const TAB_MIN_H: f32 = 480.0;

pub fn fill_column(gap: f32) -> Node {
    let phone = crate::touch::is_touch_device();
    Node {
        flex_direction: FlexDirection::Column,
        flex_grow: 1.0,
        min_height: if phone { Val::Auto } else { Val::Px(0.0) },
        row_gap: Val::Px(gap),
        ..default()
    }
}

pub fn tab_root() -> Node {
    let least = if crate::touch::is_touch_device() { Val::Auto } else { Val::Px(TAB_MIN_H) };
    Node { display: Display::None, min_height: least, flex_shrink: 0.0, ..fill_column(theme::SPACE_3) }
}

pub fn pane_row() -> Node {
    Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(theme::SPACE_3), ..fill_column(0.0) }
}

pub fn pane_node(share: f32) -> Node {
    Node {
        flex_grow: share,
        flex_basis: Val::Px(0.0),
        min_width: Val::Px(0.0),
        padding: UiRect::all(Val::Px(theme::SPACE_4 - 2.0)),
        border: UiRect::all(Val::Px(1.0)),
        border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
        ..fill_column(theme::SPACE_3 - 2.0)
    }
}

pub fn fixed_pane(width: f32) -> Node {
    Node { width: Val::Px(width), flex_grow: 0.0, flex_shrink: 0.0, flex_basis: Val::Auto, ..pane_node(0.0) }
}

pub fn pane_paint() -> impl Bundle {
    (theme::vgrad(Color::srgba(0.0, 0.0, 0.0, 0.26), Color::srgba(0.0, 0.0, 0.0, 0.14)), BorderColor::all(theme::GOLD.with_alpha(0.22)))
}

pub fn fill_list() -> Node {
    if crate::touch::is_touch_device() {
        return fill_column(theme::SPACE_2 + 1.0);
    }
    Node { flex_basis: Val::Px(0.0), overflow: Overflow::scroll_y(), ..fill_column(theme::SPACE_2 + 1.0) }
}

pub fn scroll_list() -> Node {
    Node { flex_basis: Val::Px(0.0), min_height: Val::Px(0.0), overflow: Overflow::scroll_y(), ..fill_column(theme::SPACE_2 + 1.0) }
}

pub fn split_row() -> Node {
    let height = if crate::touch::is_touch_device() { Val::Vh(80.0) } else { Val::Auto };
    Node { height, ..pane_row() }
}

pub fn side_pane(width: f32) -> Node {
    let phone = crate::touch::is_touch_device();
    Node { overflow: if phone { Overflow::scroll_y() } else { Overflow::visible() }, ..fixed_pane(width) }
}

pub fn title(text: impl Into<String>) -> impl Bundle {
    theme::section_header_in(Node { flex_shrink: 0.0, margin: UiRect::ZERO, ..theme::section_header_node() }, text)
}

pub fn art_of(item: &str) -> &str {
    if let Some(b) = idlecore_core::blueprints::scroll_of(item) {
        return crate::net::forge::output_name(&b);
    }
    if item == idlecore_core::crafting::RETURN_SCROLL {
        return crate::food_art::SCROLL_ICON;
    }
    if idlecore_core::upgrade::grade_of_item(item).is_some() { crate::food_art::ARCANE_ICON } else { item }
}

const ICON_FIT: f32 = 0.86;

pub fn icon(parent: &mut ChildSpawnerCommands, icons: Option<&ItemIcons>, item: &str, size: f32, lit: bool) {
    let color = if lit { Color::WHITE } else { Color::srgba(0.0, 0.0, 0.0, 0.8) };
    let image = icons.and_then(|i| i.by_item.get(art_of(item))).cloned();
    parent.spawn((
        Node { width: Val::Px(size * ICON_FIT), height: Val::Px(size * ICON_FIT), margin: UiRect::all(Val::Px(size * (1.0 - ICON_FIT) / 2.0)), flex_shrink: 0.0, ..default() },
        if image.is_some() { Visibility::Inherited } else { Visibility::Hidden },
        ImageNode { image: image.unwrap_or_default(), color, ..default() },
        Pickable::IGNORE,
    ));
}

pub fn well(size: f32) -> impl Bundle {
    (
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM + 1.0)),
            ..default()
        },
        theme::vgrad(Color::srgba(0.36, 0.27, 0.19, 0.55), Color::srgba(0.20, 0.15, 0.10, 0.55)),
        BorderColor::all(theme::GOLD.with_alpha(0.35)),
    )
}

pub fn pill(text: impl Into<String>, color: Color) -> impl Bundle {
    (
        Node {
            height: Val::Px(18.0),
            flex_shrink: 0.0,
            padding: UiRect::horizontal(Val::Px(theme::SPACE_3)),
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(9.0)),
            ..default()
        },
        BackgroundColor(color.with_alpha(0.14)),
        BorderColor::all(color.with_alpha(0.7)),
        children![theme::text(text, theme::FONT_CAPTION, color)],
    )
}

pub fn pips(parent: &mut ChildSpawnerCommands, have: u32, all: u32, color: Color) {
    parent.spawn(Node { column_gap: Val::Px(4.0), align_items: AlignItems::Center, ..default() }).with_children(|r| {
        for i in 0..all {
            let on = i < have;
            r.spawn((
                Node { width: Val::Px(8.0), height: Val::Px(8.0), border: UiRect::all(Val::Px(1.0)), ..default() },
                BackgroundColor(if on { color } else { Color::srgba(0.0, 0.0, 0.0, 0.5) }),
                BorderColor::all(color.with_alpha(if on { 1.0 } else { 0.45 })),
                UiTransform::from_rotation(Rot2::degrees(45.0)),
            ));
        }
    });
}

pub fn fact(parent: &mut ChildSpawnerCommands, name: &str, value: impl Into<String>, color: Color) {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_width: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(theme::SPACE_1),
                padding: UiRect::axes(Val::Px(theme::SPACE_3 + 2.0), Val::Px(theme::SPACE_2 + 1.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                ..default()
            },
            theme::card_paint(),
        ))
        .with_children(|c| {
            c.spawn(theme::text(name, theme::FONT_CAPTION, theme::TEXT_MUTED));
            c.spawn(theme::text(value, theme::FONT_HEADING, color));
        });
}

pub fn empty_state(parent: &mut ChildSpawnerCommands, icons: Option<&ItemIcons>, item: &str, head: &str, line: &str) {
    parent
        .spawn((
            Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_4), flex_shrink: 0.0, ..theme::card_node() },
            theme::card_paint(),
        ))
        .with_children(|c| {
            c.spawn(well(40.0)).with_children(|w| icon(w, icons, item, 28.0, true));
            c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_1), flex_shrink: 1.0, min_width: Val::Px(0.0), ..default() }).with_children(|t| {
                t.spawn(theme::text(head, theme::FONT_BODY, theme::TEXT_TITLE));
                t.spawn(theme::text(line, theme::FONT_LABEL, theme::TEXT_MUTED));
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrolls_and_stones_borrow_a_picture() {
        assert_eq!(art_of(&idlecore_core::blueprints::scroll_item("rope")), idlecore_core::crafting::ROPE);
        assert_eq!(art_of(&idlecore_core::upgrade::GRADES[0].item()), crate::food_art::ARCANE_ICON);
        assert_eq!(art_of(idlecore_core::crafting::WOOD), idlecore_core::crafting::WOOD);
    }
}
