use bevy::prelude::*;

use super::panel::{ui_font, CommandPanel, Tab, TabContent, TABS};
use super::theme;
use crate::inventory::ItemIcons;
use idlecore_core::crafting as cr;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum HomeTile {
    Open(Tab),
    Map,
    Options,
}

#[derive(Component)]
struct HomeIcon(&'static str);

#[derive(Component)]
pub(super) struct ShellTitle;

#[derive(Component)]
pub(super) struct ShellBack;

pub struct MobilePlugin;

impl Plugin for MobilePlugin {
    fn build(&self, app: &mut App) {
        if crate::touch::is_touch_device() {
            app.add_systems(Startup, spawn_home).add_systems(Update, (home_clicks, home_icons, shell_title));
        }
    }
}

pub fn title(tab: Tab) -> &'static str {
    if tab == Tab::Shop { "Moradores" } else { TABS.iter().find(|t| t.0 == tab).map_or("Menu", |t| t.1) }
}

pub fn picture(tab: Tab) -> &'static str {
    match tab {
        Tab::Inventory => cr::LEATHER,
        Tab::Forge => cr::ANVIL,
        Tab::Build => cr::STONE,
        Tab::Market => cr::GOLD_INGOT,
        Tab::Professions => "Iron Pickaxe",
        Tab::Skills => "Iron Sword",
        Tab::Journal => crate::food_art::SCROLL_ICON,
        Tab::Collection => cr::MUSHROOM,
        Tab::Stars => crate::food_art::ARCANE_ICON,
        Tab::World => cr::LOG,
        Tab::Home => cr::WORKBENCH,
        Tab::Shop => cr::GOLD_ORE,
        Tab::Social => "Bread",
    }
}

fn tiles() -> Vec<(HomeTile, &'static str, &'static str)> {
    let mut all: Vec<_> = TABS.iter().map(|(tab, name, _)| (HomeTile::Open(*tab), *name, picture(*tab))).collect();
    all.push((HomeTile::Map, "Mapa", cr::FEATHER));
    all.push((HomeTile::Options, "Opções", cr::METAL_PART));
    all
}

fn spawn_home(mut commands: Commands) {
    commands
        .spawn((
            Name::new("mobile-home"),
            TabContent(Tab::Home),
            Node { flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::Center, column_gap: Val::Px(12.0), row_gap: Val::Px(12.0), display: Display::None, ..default() },
        ))
        .with_children(|grid| {
            for (tile, name, icon) in tiles() {
                grid.spawn((
                    tile,
                    bevy::ui_widgets::Button,
                    Interaction::default(),
                    Node { width: Val::Px(128.0), height: Val::Px(98.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: Val::Px(8.0), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_LG)), ..default() },
                    theme::card_paint(),
                ))
                .with_children(|t| {
                    t.spawn((HomeIcon(icon), Node { width: Val::Px(44.0), height: Val::Px(44.0), ..default() }, ImageNode::default(), Visibility::Hidden));
                    t.spawn((Text::new(name), TextFont { font: ui_font().into(), font_size: 15.0.into(), ..default() }, TextColor(theme::TEXT_TITLE), theme::shadow()));
                });
            }
        });
}

fn home_icons(icons: Option<Res<ItemIcons>>, mut faces: Query<(&HomeIcon, &mut ImageNode, &mut Visibility)>, mut done: Local<bool>) {
    let Some(icons) = icons.filter(|_| !*done) else { return };
    for (icon, mut image, mut vis) in &mut faces {
        if let Some(h) = icons.by_item.get(icon.0) {
            image.image = h.clone();
            *vis = Visibility::Inherited;
        }
    }
    *done = true;
}

fn home_clicks(tiles: Query<(&Interaction, &HomeTile), Changed<Interaction>>, back: Query<&Interaction, (With<ShellBack>, Changed<Interaction>)>, mut panel: ResMut<CommandPanel>, mut touch: ResMut<crate::touch::TouchControls>) {
    if back.iter().any(|i| *i == Interaction::Pressed) {
        step_back(&mut panel);
    }
    for (_, tile) in tiles.iter().filter(|(i, _)| **i == Interaction::Pressed) {
        match tile {
            HomeTile::Open(tab) => panel.tab = *tab,
            HomeTile::Map => {
                panel.close();
                touch.tap = Some(KeyCode::KeyM);
            }
            HomeTile::Options => {
                panel.close();
                touch.menu = true;
            }
        }
    }
}

fn step_back(panel: &mut CommandPanel) {
    if matches!(panel.tab, Tab::Home | Tab::Shop) {
        panel.close();
    } else {
        panel.tab = Tab::Home;
    }
}

fn shell_title(panel: Res<CommandPanel>, mut titles: Query<&mut Text, With<ShellTitle>>) {
    if let Ok(mut t) = titles.single_mut() {
        t.set_if_neq(Text::new(title(panel.tab)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_home_screen_reaches_every_window_once() {
        let all = tiles();
        for (tab, name, _) in TABS {
            assert_eq!(all.iter().filter(|t| t.0 == HomeTile::Open(tab)).count(), 1);
            assert_eq!(title(tab), name);
        }
        assert!(all.iter().any(|t| t.0 == HomeTile::Options) && all.iter().any(|t| t.0 == HomeTile::Map));
        assert_eq!(title(Tab::Home), "Menu");
    }

    #[test]
    fn back_goes_home_and_then_to_the_game() {
        let mut panel = CommandPanel { open: true, tab: Tab::Market };
        step_back(&mut panel);
        assert_eq!(panel, CommandPanel { open: true, tab: Tab::Home });
        step_back(&mut panel);
        assert!(!panel.open);
    }
}
