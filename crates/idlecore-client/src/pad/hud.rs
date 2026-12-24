use bevy::prelude::*;

use super::bindings::{self, Brand, Mode};
use super::Pad;
use crate::net::login::LoginPage;
use crate::net::plugin::Net;
use crate::social::TextEntry;
use crate::ui::panel::{self, CommandPanel};
use crate::ui::theme::{self, ButtonKind};

#[derive(Component)]
struct Ring;

#[derive(Component)]
struct Legend;

#[derive(Component)]
struct LegendText;

#[derive(Component)]
pub struct Keyboard;

#[derive(Component, Clone, Copy)]
enum Cell {
    Letter(char),
    Case,
    Erase,
    Space,
    Send,
}

#[derive(Component)]
struct CellText(char);

#[derive(Component, Clone, Copy)]
pub struct PadText(pub &'static str);

pub fn register(app: &mut App) {
    app.add_systems(Startup, (spawn_overlay, spawn_keyboard)).add_systems(Update, (show_ring, show_legend, show_keyboard, type_name, name_buttons));
}

fn spawn_overlay(mut commands: Commands) {
    commands.spawn((
        Name::new("pad-focus"),
        Ring,
        Pickable::IGNORE,
        Node { position_type: PositionType::Absolute, border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)), display: Display::None, ..default() },
        BorderColor::all(theme::GOLD_BRIGHT),
        Outline::new(Val::Px(1.0), Val::ZERO, Color::srgba(0.0, 0.0, 0.0, 0.75)),
        GlobalZIndex(9_400),
    ));
    commands
        .spawn((
            Name::new("pad-legend"),
            Legend,
            Pickable::IGNORE,
            Node { position_type: PositionType::Absolute, top: Val::Px(8.0), left: Val::Px(0.0), right: Val::Px(0.0), justify_content: JustifyContent::Center, display: Display::None, ..default() },
            GlobalZIndex(9_300),
        ))
        .with_child((
            Pickable::IGNORE,
            Node { padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(3.0)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)), ..default() },
            theme::vgrad(theme::HUD_PLATE_TOP, theme::HUD_PLATE_BOTTOM),
            children![(LegendText, Pickable::IGNORE, theme::text("", theme::FONT_LABEL, theme::TEXT_TITLE))],
        ));
}

const LETTERS: &str = "abcdefghijklmnopqrstuvwxyz0123456789_";

fn spawn_keyboard(mut commands: Commands) {
    commands
        .spawn((
            Name::new("pad-keyboard"),
            Keyboard,
            Node { position_type: PositionType::Absolute, bottom: Val::Px(12.0), left: Val::Px(0.0), right: Val::Px(0.0), justify_content: JustifyContent::Center, display: Display::None, ..default() },
            GlobalZIndex(41),
        ))
        .with_children(|root| {
            root.spawn((
                Node { width: Val::Px(560.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::Center, column_gap: Val::Px(4.0), row_gap: Val::Px(4.0), padding: UiRect::all(Val::Px(8.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(panel::ROW_RADIUS)), ..default() },
                theme::surface(),
            ))
            .with_children(|grid| {
                let mut key = |cell: Cell, label: String| {
                    let mut e = grid.spawn((
                        Interaction::default(),
                        cell,
                        Node { width: Val::Px(if cell_is_wide(&cell) { 86.0 } else { 36.0 }), height: Val::Px(30.0), padding: UiRect::ZERO, ..theme::button_node() },
                        theme::button_paint(ButtonKind::Secondary, true),
                    ));
                    match cell {
                        Cell::Letter(c) => e.with_child((CellText(c), theme::button_label(&label, ButtonKind::Secondary, true))),
                        _ => e.with_child(theme::button_label(&label, ButtonKind::Secondary, true)),
                    };
                };
                for c in LETTERS.chars() {
                    key(Cell::Letter(c), c.to_string());
                }
                key(Cell::Case, "⇧".to_string());
                key(Cell::Erase, "⌫".to_string());
                key(Cell::Space, "Espaço".to_string());
                key(Cell::Send, "OK".to_string());
            });
        });
}

fn display(node: &mut Mut<Node>, on: bool) {
    let want = if on { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
}

fn show_ring(pad: Res<Pad>, scale: Res<UiScale>, spots: Query<(&ComputedNode, &UiGlobalTransform)>, mut ring: Query<&mut Node, With<Ring>>) {
    let Ok(mut node) = ring.single_mut() else { return };
    let rect = match pad.mode {
        _ if !pad.active => None,
        Mode::Ui => pad.focus.and_then(|f| spots.get(f).ok()).map(|(n, xf)| {
            let r = super::rect_of(n, xf).inflate(2.0);
            let k = n.inverse_scale_factor;
            (r.min * k, r.size() * k)
        }),
        Mode::Map => Some((pad.at / scale.0 - 9.0, Vec2::splat(18.0))),
        _ => None,
    };
    display(&mut node, rect.is_some());
    let Some((at, size)) = rect else { return };
    let want = [Val::Px(at.x), Val::Px(at.y), Val::Px(size.x), Val::Px(size.y)];
    if [node.left, node.top, node.width, node.height] != want {
        [node.left, node.top, node.width, node.height] = want;
    }
}

fn show_legend(pad: Res<Pad>, net: Res<Net>, command: Res<CommandPanel>, menu: Res<crate::settings::SettingsMenu>, mut root: Query<&mut Node, With<Legend>>, mut text: Query<&mut Text, With<LegendText>>) {
    let (Ok(mut node), Ok(mut text)) = (root.single_mut(), text.single_mut()) else { return };
    let line = if pad.active { bindings::legend(pad.mode, menu.open, command.open, net.address.is_none()) } else { "" };
    display(&mut node, !line.is_empty());
    if !line.is_empty() {
        text.set_if_neq(Text(bindings::fill(line, pad.brand)));
    }
}

fn cell_is_wide(cell: &Cell) -> bool {
    matches!(cell, Cell::Space | Cell::Send)
}

fn show_keyboard(pad: Res<Pad>, net: Res<Net>, entry: Res<TextEntry>, mut root: Query<&mut Node, With<Keyboard>>) {
    if let Ok(mut node) = root.single_mut() {
        display(&mut node, pad.active && (net.address.is_none() || entry.writing()));
    }
}

fn type_name(mut page: ResMut<LoginPage>, mut entry: ResMut<TextEntry>, keys: Query<(&Interaction, &Cell), Changed<Interaction>>, mut labels: Query<(&CellText, &mut Text)>, mut upper: Local<bool>) {
    for (i, cell) in &keys {
        if *i != Interaction::Pressed {
            continue;
        }
        match *cell {
            Cell::Letter(c) => {
                let c = if *upper { c.to_ascii_uppercase() } else { c };
                if entry.writing() { entry.push(c) } else { page.push(c) }
            }
            Cell::Erase => {
                if entry.writing() { entry.buffer.pop() } else { page.buffer.pop() };
            }
            Cell::Space => entry.push(' '),
            Cell::Send => entry.submit(),
            Cell::Case => {
                *upper = !*upper;
                for (c, mut t) in &mut labels {
                    t.set_if_neq(Text(if *upper { c.0.to_ascii_uppercase() } else { c.0 }.to_string()));
                }
            }
        }
        crate::audio::emit(crate::audio::Cue::UiClick, 0.25);
    }
}

fn name_buttons(pad: Res<Pad>, mut texts: Query<(Ref<PadText>, &mut Text)>, mut last: Local<Option<Brand>>) {
    let all = *last != Some(pad.brand);
    *last = Some(pad.brand);
    for (p, mut t) in &mut texts {
        if all || p.is_added() {
            t.set_if_neq(Text(bindings::fill(p.0, pad.brand)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keyboard_only_offers_characters_the_name_accepts() {
        let mut page = LoginPage::default();
        for c in LETTERS.chars() {
            assert!(c.is_alphanumeric() || c == '_');
            page.push(c);
        }
        assert_eq!(page.buffer, LETTERS.chars().take(20).collect::<String>());
        page.buffer.clear();
        page.push('!');
        assert!(page.buffer.is_empty());
    }
}
