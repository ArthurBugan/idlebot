use bevy::prelude::*;
use bevy::ui_widgets::Button;
use idlecore_core::crafting::{self as cr, Output, Station, RECIPES};

use crate::inventory::Inventory;
use crate::net::gen::craft_recipe_reducer::craft_recipe;
use crate::net::gen::remove_bots_reducer::remove_bots;
use crate::net::gen::spawn_bots_reducer::spawn_bots;
use crate::net::plugin::Net;
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};

#[derive(Component)]
struct RecipeRow(usize);

#[derive(Component)]
struct RecipeInputs(usize);

#[derive(Component)]
struct RecipeIcon(&'static str);

#[derive(Component)]
struct InputIcon(usize, usize);

#[derive(Component)]
struct RecipeButton(usize, u32);

#[derive(Component)]
struct RecipeButtonLabel;

#[derive(Component)]
struct StationHeader(Station);

#[derive(Component)]
struct CraftStatus;

#[derive(Component)]
struct CraftList;

#[derive(Resource, Default)]
pub struct CraftView {
    pub known: std::collections::HashSet<String>,
    pub near: Vec<Station>,
    pub level: u32,
    next: f64,
}

pub struct ForgePlugin;

impl Plugin for ForgePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CraftView>()
            .add_systems(Startup, spawn_craft_panel)
            .add_systems(Update, (refresh_view, update_craft_panel, handle_craft_clicks, craft_wheel_scroll, bot_keys, update_craft_icons));
    }
}

pub fn item_label(item: &str) -> &str {
    match item {
        cr::STICK => "Graveto",
        cr::FIBER => "Fibra",
        cr::PEBBLE => "Pedrinha",
        cr::ROPE => "Corda",
        cr::WOOD => "Madeira",
        cr::STONE => "Pedra",
        cr::LEATHER => "Couro",
        cr::FEATHER => "Pena",
        cr::BONE => "Osso",
        cr::SLIME_GEL => "Gosma",
        cr::SPORE => "Esporo",
        cr::MUSHROOM => "Cogumelo",
        cr::COAL => "Carvão",
        cr::COPPER_ORE => "Minério de cobre",
        cr::IRON_ORE => "Minério de ferro",
        cr::COPPER_INGOT => "Barra de cobre",
        cr::IRON_INGOT => "Barra de ferro",
        cr::GOLD_ORE => "Minério de ouro",
        cr::GOLD_INGOT => "Barra de ouro",
        cr::METAL_PART => "Peça de metal",
        cr::ARROW => "Flecha",
        cr::SEED => "Semente",
        cr::BANDAGE => "Bandagem",
        cr::POTION => "Poção de cura",
        cr::WORKBENCH => "Bancada",
        cr::FURNACE => "Fornalha",
        cr::ANVIL => "Bigorna",
        cr::CAPITAL_CORE => "Núcleo da capital",
        cr::WATERING_CAN => "Regador",
        other => other,
    }
}

fn text(font: &Handle<Font>, s: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(s),
        TextFont { font: FontSource::Handle(font.clone()), font_size: size.into(), ..default() },
        TextColor(color),
    )
}

fn button(font: &Handle<Font>, i: usize, times: u32) -> impl Bundle {
    (
        RecipeButton(i, times),
        Button,
        Interaction::default(),
        Node {
            width: Val::Px(if times == 1 { 62.0 } else { 34.0 }),
            height: Val::Px(20.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.16, 0.14, 0.10, 0.95)),
        BorderColor::all(panel::ACCENT),
        children![(
            RecipeButtonLabel,
            Text::new(if times == 1 { "Craftar".to_string() } else { format!("×{times}") }),
            TextFont { font: FontSource::Handle(font.clone()), font_size: 11.0.into(), ..default() },
            TextColor(Color::srgb(1.0, 0.9, 0.6)),
        )],
    )
}

fn output_line(r: &cr::Recipe) -> String {
    match r.output {
        Output::Item(_, q) if q > 1 => format!("→ {q} unidades"),
        Output::Item(..) => String::new(),
        Output::Weapon(id) => idlecore_core::player_combat::weapon(id)
            .map(|w| format!("→ arma · dano {}", w.dmg))
            .unwrap_or_default(),
        Output::Armor { def, .. } => format!("→ armadura · defesa +{def}"),
    }
}

fn spawn_craft_panel(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = asset_server.load("fonts/FiraSans-Bold.ttf");
    let root = commands
        .spawn((
            Name::new("craft-tab"),
            TabContent(Tab::Forge),
            Node {
                width: Val::Px(360.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.0),
                display: Display::None,
                ..default()
            },
        ))
        .id();
    let status = commands
        .spawn((CraftStatus, text(&font, "", 11.0, panel::BODY_TEXT)))
        .id();
    let list = commands
        .spawn((
            CraftList,
            crate::plugins::camera::WheelBlocker,
            Interaction::default(),
            Node {
                height: Val::Px(440.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                overflow: Overflow { x: OverflowAxis::Visible, y: OverflowAxis::Scroll },
                ..default()
            },
            ScrollPosition::default(),
        ))
        .id();
    commands.entity(root).add_children(&[status, list]);
    for station in [Station::Hand, Station::Workbench, Station::Furnace, Station::Anvil] {
        let header = commands
            .spawn((StationHeader(station), Node { margin: UiRect::top(Val::Px(4.0)), ..default() }, text(&font, station.label(), 12.0, panel::HEAD_TEXT)))
            .id();
        commands.entity(list).add_child(header);
        for (i, r) in RECIPES.iter().enumerate().filter(|(_, r)| r.station == station) {
            let row = commands
                .spawn((
                    RecipeRow(i),
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(1.0),
                        padding: UiRect::all(Val::Px(5.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(panel::ROW_BG),
                    BorderColor::all(panel::FRAME_BORDER),
                ))
                .id();
            let head = commands
                .spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: Val::Px(4.0), ..default() })
                .id();
            let title = commands.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(6.0), ..default() }).id();
            let icon = commands.spawn((RecipeIcon(r.name), icon_node(28.0))).id();
            let label = commands.spawn(text(&font, r.label, 13.0, Color::srgb(0.95, 0.95, 1.0))).id();
            commands.entity(title).add_children(&[icon, label]);
            let name = title;
            let buttons = commands.spawn(Node { column_gap: Val::Px(3.0), ..default() }).id();
            let b1 = commands.spawn(button(&font, i, 1)).id();
            let b5 = commands.spawn(button(&font, i, 5)).id();
            commands.entity(buttons).add_children(&[b1, b5]);
            commands.entity(head).add_children(&[name, buttons]);
            let inputs_row = commands.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(4.0), ..default() }).id();
            for k in 0..r.inputs.len() {
                let ic = commands.spawn((InputIcon(i, k), icon_node(16.0))).id();
                commands.entity(inputs_row).add_child(ic);
            }
            let inputs_text = commands.spawn((RecipeInputs(i), text(&font, "", 10.0, Color::srgb(1.0, 0.95, 0.6)))).id();
            commands.entity(inputs_row).add_child(inputs_text);
            let inputs = inputs_row;
            let out = commands.spawn(text(&font, &output_line(r), 10.0, Color::srgb(0.7, 0.8, 0.9))).id();
            commands.entity(row).add_children(&[head, inputs, out]);
            commands.entity(list).add_child(row);
        }
    }
}

fn icon_node(size: f32) -> impl Bundle {
    (Node { width: Val::Px(size), height: Val::Px(size), ..default() }, ImageNode::default(), Visibility::Hidden)
}

fn update_craft_icons(
    panel: Res<CommandPanel>,
    view: Res<CraftView>,
    icons: Option<Res<crate::inventory::ItemIcons>>,
    mut outs: Query<(&RecipeIcon, &mut ImageNode, &mut Visibility), Without<InputIcon>>,
    mut ins: Query<(&InputIcon, &mut ImageNode, &mut Visibility), Without<RecipeIcon>>,
) {
    if !panel.is_open(Tab::Forge) {
        return;
    }
    let Some(icons) = icons else { return };
    let set = |item: &str, img: &mut ImageNode, vis: &mut Visibility| {
        let h = icons.by_item.get(item);
        let want = if h.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
        if let Some(h) = h {
            if img.image.id() != h.id() {
                img.image = h.clone();
            }
        }
    };
    for (r, mut img, mut vis) in &mut outs {
        set(r.0, &mut img, &mut vis);
    }
    for (ii, mut img, mut vis) in &mut ins {
        let item = RECIPES[ii.0].inputs[ii.1].0;
        if view.known.contains(item) {
            set(item, &mut img, &mut vis);
        } else if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
    }
}

fn refresh_view(
    time: Res<Time>,
    net: Res<Net>,
    panel: Res<CommandPanel>,
    mut view: ResMut<CraftView>,
) {
    if !panel.is_open(Tab::Forge) || time.elapsed_secs_f64() < view.next {
        return;
    }
    view.next = time.elapsed_secs_f64() + 0.3;
    let Some(me) = net.address.clone() else { return };
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    use crate::net::gen::{ItemKnownTableAccess, PlayerTableAccess, WorldObjectTableAccess};
    use spacetimedb_sdk::Table;
    view.known = conn.db.item_known().iter().filter(|k| k.player == me).map(|k| k.item).collect();
    let Some(p) = conn.db.player().address().find(&me) else { return };
    view.level = p.level.max(1);
    let mut near = vec![Station::Hand];
    for o in conn.db.world_object().iter() {
        let Some(st) = Station::of_object(&o.kind) else { continue };
        if near.contains(&st) {
            continue;
        }
        let c = idlecore_core::grid::TileCoord::from_id(o.hex_id);
        let (cx, cy) = idlecore_core::grid::tile_center_global(c.x, c.y);
        let (x, y) = (cx + o.offset_x as f64, cy + o.offset_y as f64);
        if (x - p.position_x).hypot(y - p.position_y) <= cr::STATION_REACH - 0.3 {
            near.push(st);
        }
    }
    view.near = near;
}

fn craftable_times(r: &cr::Recipe, inv: &Inventory) -> u64 {
    r.inputs
        .iter()
        .map(|(i, n)| inv.counts.get(*i).copied().unwrap_or(0) / *n as u64)
        .min()
        .unwrap_or(0)
}

#[allow(clippy::type_complexity)]
fn update_craft_panel(
    panel: Res<CommandPanel>,
    view: Res<CraftView>,
    inv: Res<Inventory>,
    mut rows: Query<(&RecipeRow, &mut Node, &mut BackgroundColor)>,
    mut inputs: Query<(&RecipeInputs, &mut Text), (Without<RecipeButtonLabel>, Without<CraftStatus>)>,
    mut buttons: Query<(&RecipeButton, &mut BackgroundColor), Without<RecipeRow>>,
    mut headers: Query<(&StationHeader, &mut Node), Without<RecipeRow>>,
    mut status: Query<&mut Text, With<CraftStatus>>,
) {
    if !panel.is_open(Tab::Forge) {
        return;
    }
    let known = |i: &str| view.known.contains(i);
    let mut hidden = 0;
    let mut shown_by_station: std::collections::HashMap<Station, usize> = Default::default();
    for (row, mut node, mut bg) in &mut rows {
        let r = &RECIPES[row.0];
        let visible = cr::discovered(r, known);
        let want = if visible { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
        if !visible {
            hidden += 1;
            continue;
        }
        *shown_by_station.entry(r.station).or_default() += 1;
        let ok = view.near.contains(&r.station) && craftable_times(r, &inv) > 0 && view.level >= cr::required_level(r);
        let tint = if ok { Color::srgba(0.12, 0.18, 0.13, 0.95) } else { panel::ROW_BG };
        if bg.0 != tint {
            bg.0 = tint;
        }
    }
    for (h, mut node) in &mut headers {
        let want = if shown_by_station.get(&h.0).copied().unwrap_or(0) > 0 { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    for (ri, mut t) in &mut inputs {
        let r = &RECIPES[ri.0];
        let s: Vec<String> = r
            .inputs
            .iter()
            .map(|(i, n)| {
                let have = inv.counts.get(*i).copied().unwrap_or(0);
                let name = if known(i) { item_label(i) } else { "???" };
                format!("{name} {have}/{n}")
            })
            .collect();
        let need = cr::required_level(r);
        let mut want = s.join("  ·  ");
        if need > view.level.max(1) {
            want = format!("Requer nível {need}  ·  {want}");
        }
        if t.0 != want {
            t.0 = want;
        }
    }
    for (b, mut bg) in &mut buttons {
        let r = &RECIPES[b.0];
        let ok = view.near.contains(&r.station) && craftable_times(r, &inv) >= b.1 as u64 && view.level >= cr::required_level(r);
        let tint = if ok { Color::srgba(0.18, 0.30, 0.16, 0.95) } else { Color::srgba(0.12, 0.10, 0.10, 0.8) };
        if bg.0 != tint {
            bg.0 = tint;
        }
    }
    if let Ok(mut t) = status.single_mut() {
        let near: Vec<&str> = view.near.iter().filter(|s| **s != Station::Hand).map(|s| s.label()).collect();
        let want = format!(
            "Perto: {}   ·   {} receitas por descobrir\nColete coisas do chão com [E] para descobrir receitas.",
            if near.is_empty() { "nenhuma estação".to_string() } else { near.join(", ") },
            hidden
        );
        if t.0 != want {
            t.0 = want;
        }
    }
}

fn handle_craft_clicks(
    panel: Res<CommandPanel>,
    view: Res<CraftView>,
    inv: Res<Inventory>,
    mut net: ResMut<Net>,
    q: Query<(&Interaction, &RecipeButton), Changed<Interaction>>,
) {
    if !panel.is_open(Tab::Forge) {
        return;
    }
    for (interaction, b) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let r = &RECIPES[b.0];
        if !view.near.contains(&r.station) {
            net.push(crate::net::plugin::NetEvent::ServerMessage(format!("Precisa estar perto de uma {}", r.station.label())));
            continue;
        }
        let times = (b.1 as u64).min(craftable_times(r, &inv)).max(1) as u32;
        let id = r.id.to_string();
        let tx = net.sender();
        super::hud::send_reducer(&mut net, |rd| {
            rd.craft_recipe_then(id.clone(), times, super::hud::reducer_report("craft", tx.clone(), 0))
        });
    }
}

fn bot_keys(keys: Res<ButtonInput<KeyCode>>, mut net: ResMut<Net>) {
    let tx = net.sender();
    if keys.just_pressed(KeyCode::F9) {
        super::hud::send_reducer(&mut net, |r| r.spawn_bots_then(4, super::hud::reducer_report("spawn_bots", tx.clone(), 0)));
    } else if keys.just_pressed(KeyCode::F10) {
        super::hud::send_reducer(&mut net, |r| r.remove_bots_then(super::hud::reducer_report("remove_bots", tx.clone(), 0)));
    }
}

fn craft_wheel_scroll(
    panel: Res<CommandPanel>,
    mut scroll: MessageReader<bevy::input::mouse::MouseWheel>,
    mut list: Query<&mut ScrollPosition, With<CraftList>>,
) {
    if !panel.is_open(Tab::Forge) {
        scroll.clear();
        return;
    }
    let Ok(mut pos) = list.single_mut() else { scroll.clear(); return };
    for ev in scroll.read() {
        pos.y -= ev.y * 24.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ingredient_has_a_label() {
        for r in RECIPES {
            for (i, _) in r.inputs {
                assert_ne!(item_label(i), "", "{i}");
            }
        }
    }
}
