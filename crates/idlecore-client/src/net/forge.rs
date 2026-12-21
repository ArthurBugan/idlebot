use bevy::prelude::*;
use bevy::ui_widgets::Button;
use idlecore_core::blueprints::{self as bp, Blueprint, Kind};
use idlecore_core::crafting::{self as cr, Output, Station, RECIPES};

use crate::inventory::Inventory;
use crate::net::gen::craft_recipe_reducer::craft_recipe;
use crate::net::gen::write_scroll_reducer::write_scroll;
use crate::net::gen::remove_bots_reducer::remove_bots;
use crate::net::gen::spawn_bots_reducer::spawn_bots;
use crate::net::plugin::Net;
use crate::professions_ui::{self as pu, ProfLevels};
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};

#[derive(Component)]
struct RecipeRow(usize);

#[derive(Component)]
struct RecipeInputs(usize);

#[derive(Component)]
struct RecipeProfReq(usize);

#[derive(Component)]
struct RecipeIcon(&'static str);

#[derive(Component)]
struct InputIcon(usize, usize);

#[derive(Component)]
struct RecipeButton(usize, u32);

#[derive(Component)]
struct RecipeButtonLabel;

#[derive(Component)]
struct ScrollButton(usize);

#[derive(Component)]
struct StationHeader(Option<Station>);

#[derive(Component)]
struct CraftStatus;

#[derive(Component)]
struct CraftList;

#[derive(Component)]
struct CraftProgressFill;

#[derive(Component)]
struct CraftNearText;

#[derive(Component)]
struct CraftEmpty;

#[derive(Resource, Default)]
pub struct CraftView {
    pub known: std::collections::HashSet<String>,
    pub recipes: std::collections::HashSet<String>,
    loaded: bool,
    pub near: Vec<Station>,
    pub level: u32,
    next: f64,
}

pub struct ForgePlugin;

impl Plugin for ForgePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CraftView>()
            .init_resource::<ProfLevels>()
            .add_systems(Startup, spawn_craft_panel)
            .add_systems(Update, (refresh_view, sync_craft_rows, update_craft_panel, handle_craft_clicks, handle_scroll_clicks, craft_wheel_scroll, bot_keys, update_craft_icons, update_prof_requirements));
    }
}

pub fn item_label(item: &str) -> &str {
    match item {
        cr::STICK => "Graveto",
        cr::CAMPFIRE => "Fogueira",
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
        cr::COOKING_POT => "Panela",
        cr::FISHING_ROD => "Vara de pesca",
        cr::ANY_FISH => "Peixe",
        other => extra_label(other).unwrap_or(other),
    }
}

pub fn blueprints() -> &'static [Blueprint] {
    static ALL: std::sync::OnceLock<Vec<Blueprint>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| bp::all().collect())
}

pub fn display_label(item: &str) -> String {
    match bp::scroll_of(item) {
        Some(b) => format!("Pergaminho: {}", b.label),
        None => item_label(item).to_string(),
    }
}

fn output_name(b: &Blueprint) -> &'static str {
    match b.kind {
        Kind::Craft(r) => r.name,
        Kind::Build(d) => d.name,
    }
}

fn extra_label(item: &str) -> Option<&'static str> {
    static LABELS: std::sync::OnceLock<std::collections::HashMap<&'static str, &'static str>> = std::sync::OnceLock::new();
    let map = LABELS.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        for c in idlecore_core::farming::CROPS {
            m.insert(c.name, c.label);
            m.insert(c.seed, &*Box::leak(format!("Sementes de {}", c.label.to_lowercase()).into_boxed_str()));
        }
        for f in idlecore_core::fishing::FISH {
            m.insert(f.name, f.label);
        }
        for r in RECIPES.iter().filter(|r| r.station.is_cooking()) {
            m.insert(r.name, r.label);
        }
        for g in idlecore_core::upgrade::GRADES {
            m.insert(&*Box::leak(g.item().into_boxed_str()), &*Box::leak(g.label().into_boxed_str()));
        }
        m
    });
    map.get(item).copied()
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
            Text::new(if times == 1 { "Criar".to_string() } else { format!("×{times}") }),
            TextFont { font: FontSource::Handle(font.clone()), font_size: 13.0.into(), ..default() },
            TextColor(Color::srgb(1.0, 0.9, 0.6)),
        )],
    )
}

fn scroll_button(font: &Handle<Font>, i: usize) -> impl Bundle {
    (
        ScrollButton(i),
        Button,
        Interaction::default(),
        Node {
            width: Val::Px(70.0),
            height: Val::Px(20.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.20, 0.16, 0.10, 0.95)),
        BorderColor::all(Color::srgb(0.75, 0.62, 0.38)),
        children![(
            Text::new("Pergaminho"),
            TextFont { font: FontSource::Handle(font.clone()), font_size: 12.0.into(), ..default() },
            TextColor(Color::srgb(0.95, 0.85, 0.65)),
        )],
    )
}

fn output_line(b: &Blueprint) -> String {
    let Kind::Craft(r) = b.kind else {
        return "> construção · use o menu de construir".to_string();
    };
    match r.output {
        Output::Item(_, q) if q > 1 => format!("> {q} unidades"),
        Output::Item(..) => String::new(),
        Output::Weapon(id) => idlecore_core::player_combat::weapon(id)
            .map(|w| format!("> arma · dano {}", w.dmg))
            .unwrap_or_default(),
        Output::Armor { def, .. } => format!("> armadura · defesa +{def}"),
    }
}

fn spawn_craft_panel(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = crate::ui::panel::ui_font();
    let root = commands
        .spawn((
            Name::new("craft-tab"),
            TabContent(Tab::Forge),
            Node {
                width: Val::Px(452.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                display: Display::None,
                ..default()
            },
        ))
        .id();
    let header = commands
        .spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), ..default() })
        .with_children(|h| {
            h.spawn((CraftStatus, text(&font, "", 14.0, panel::HEAD_TEXT)));
            h.spawn((
                Node { height: Val::Px(6.0), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
            ))
            .with_child((
                CraftProgressFill,
                Node { width: Val::Percent(0.0), height: Val::Percent(100.0), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() },
                BackgroundColor(panel::GOLD_TEXT),
            ));
            h.spawn((CraftNearText, text(&font, "", 13.0, panel::BODY_TEXT)));
        })
        .id();
    let empty = commands
        .spawn((
            CraftEmpty,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(22.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(panel::ROW_RADIUS)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.22)),
            BorderColor::all(Color::srgba(0.62, 0.45, 0.27, 0.35)),
        ))
        .with_children(|e| {
            e.spawn((
                Node { width: Val::Px(40.0), height: Val::Px(40.0), ..default() },
                ImageNode {
                    image: asset_server.load("models/Icons/RPG_icons/Extras/Books.png"),
                    rect: Some(Rect::new(16.0, 48.0, 32.0, 64.0)),
                    ..default()
                },
            ));
            e.spawn(text(&font, "Você ainda não conhece nenhuma receita", 15.0, panel::HEAD_TEXT));
            e.spawn((
                text(&font, "Colete materiais, derrote monstros ou leia pergaminhos com [E] para descobrir receitas.", 13.0, panel::BODY_TEXT),
                TextLayout::justify(Justify::Center),
            ));
        })
        .id();
    let list = commands
        .spawn((
            CraftList,
            crate::plugins::camera::WheelBlocker,
            Interaction::default(),
            Node {
                max_height: Val::Px(380.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.0),
                overflow: Overflow { x: OverflowAxis::Visible, y: OverflowAxis::Scroll },
                ..default()
            },
            ScrollPosition::default(),
        ))
        .id();
    let footer = commands
        .spawn((
            text(&font, "Dica: quem conhece uma receita pode copiá-la num Pergaminho (3 Fibras + 1 Graveto) para vender ou trocar.", 12.0, panel::MUTED_TEXT),
            Node { margin: UiRect::top(Val::Px(2.0)), ..default() },
        ))
        .id();
    commands.entity(root).add_children(&[header, empty, list, footer]);
}

#[derive(Default)]
struct BuiltRows {
    built: Option<usize>,
}

fn sync_craft_rows(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    panel: Res<CommandPanel>,
    view: Res<CraftView>,
    mut state: Local<BuiltRows>,
    list: Query<(Entity, Option<&Children>), With<CraftList>>,
) {
    let Ok((list, children)) = list.single() else { return };
    let open = panel.is_open(Tab::Forge);
    let want = open.then_some(view.recipes.len());
    if state.built == want {
        return;
    }
    if let Some(children) = children {
        for c in children.iter() {
            commands.entity(c).despawn();
        }
    }
    state.built = want;
    if open {
        let font: Handle<Font> = crate::ui::panel::ui_font();
        spawn_rows(&mut commands, &font, list, &view.recipes);
    }
}

fn spawn_rows(commands: &mut Commands, font: &Handle<Font>, list: Entity, known: &std::collections::HashSet<String>) {
    let font = font.clone();
    let sections = [Some(Station::Hand), Some(Station::Workbench), Some(Station::Furnace), Some(Station::Anvil), Some(Station::Kitchen), Some(Station::Campfire), None];
    for station in sections {
        let title = station.map(|s| s.label()).unwrap_or("Construções");
        let header = commands
            .spawn((StationHeader(station), Node { margin: UiRect::top(Val::Px(4.0)), ..default() }, text(&font, title, 14.0, panel::HEAD_TEXT)))
            .id();
        commands.entity(list).add_child(header);
        let in_section = |b: &Blueprint| match b.kind {
            Kind::Craft(r) => Some(r.station) == station,
            Kind::Build(_) => station.is_none(),
        };
        for (i, r) in blueprints().iter().enumerate().filter(|(_, b)| in_section(b) && known.contains(b.id)) {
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
            let icon = commands.spawn((RecipeIcon(output_name(r)), icon_node(28.0))).id();
            let label = commands.spawn(text(&font, r.label, 14.0, Color::srgb(0.95, 0.95, 1.0))).id();
            commands.entity(title).add_children(&[icon, label]);
            let name = title;
            let buttons = commands.spawn(Node { column_gap: Val::Px(3.0), ..default() }).id();
            let sc = commands.spawn(scroll_button(&font, i)).id();
            commands.entity(buttons).add_child(sc);
            if matches!(r.kind, Kind::Craft(_)) {
                let b1 = commands.spawn(button(&font, i, 1)).id();
                let b5 = commands.spawn(button(&font, i, 5)).id();
                commands.entity(buttons).add_children(&[b1, b5]);
            }
            commands.entity(head).add_children(&[name, buttons]);
            let inputs_row = commands.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(4.0), ..default() }).id();
            for k in 0..r.inputs().len() {
                let ic = commands.spawn((InputIcon(i, k), icon_node(16.0))).id();
                commands.entity(inputs_row).add_child(ic);
            }
            let inputs_text = commands.spawn((RecipeInputs(i), text(&font, "", 12.0, Color::srgb(1.0, 0.95, 0.6)))).id();
            commands.entity(inputs_row).add_child(inputs_text);
            let inputs = inputs_row;
            let out = commands.spawn(text(&font, &output_line(r), 12.0, Color::srgb(0.7, 0.8, 0.9))).id();
            commands.entity(row).add_children(&[head, inputs, out]);
            if let Kind::Craft(rc) = r.kind {
                if let Some((req, _)) = pu::requirement_line(rc, &ProfLevels::default()) {
                    let req_e = commands.spawn((RecipeProfReq(i), text(&font, &req, 12.0, pu::requirement_color(false)))).id();
                    commands.entity(row).add_child(req_e);
                }
            }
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
        let item = blueprints()[ii.0].inputs()[ii.1].0;
        if view.known.contains(item) {
            set(item, &mut img, &mut vis);
        } else if *vis != Visibility::Hidden {
            vis.set_if_neq(Visibility::Hidden);
        }
    }
}

fn refresh_view(
    time: Res<Time>,
    mut net: ResMut<Net>,
    panel: Res<CommandPanel>,
    mut view: ResMut<CraftView>,
    mut since: Local<Option<f64>>,
) {
    let now = time.elapsed_secs_f64();
    if now < view.next {
        return;
    }
    view.next = now + if panel.is_open(Tab::Forge) { 0.3 } else { 0.6 };
    let Some(me) = net.address.clone() else { return };
    let mut fresh: Vec<String> = Vec::new();
    {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        use crate::net::gen::{ItemKnownTableAccess, PlayerTableAccess, RecipeKnownTableAccess, WorldObjectTableAccess};
        use spacetimedb_sdk::Table;
        let recipes: std::collections::HashSet<String> = conn.db.recipe_known().iter().filter(|k| k.player == me).map(|k| k.recipe).collect();
        if view.loaded {
            fresh = recipes.difference(&view.recipes).cloned().collect();
        } else if now - *since.get_or_insert(now) > 6.0 {
            view.loaded = true;
        }
        view.recipes = recipes;
        if panel.is_open(Tab::Forge) {
            view.known = conn.db.item_known().iter().filter(|k| k.player == me).map(|k| k.item).collect();
            if let Some(p) = conn.db.player().address().find(&me) {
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
        }
    }
    for id in fresh {
        if let Some(b) = bp::get(&id) {
            net.push(crate::net::plugin::NetEvent::ServerMessage(format!("Nova receita descoberta: {}", b.label)));
        }
    }
}

fn prof_ok(b: &Blueprint, levels: &ProfLevels) -> bool {
    match b.kind {
        Kind::Craft(r) => pu::requirement_met(r, levels),
        Kind::Build(_) => true,
    }
}

fn update_prof_requirements(
    panel: Res<CommandPanel>,
    levels: Res<ProfLevels>,
    mut q: Query<(&RecipeProfReq, &mut Text, &mut TextColor)>,
) {
    if !panel.is_open(Tab::Forge) {
        return;
    }
    for (req, mut t, mut color) in &mut q {
        let Kind::Craft(r) = blueprints()[req.0].kind else { continue };
        let Some((line, met)) = pu::requirement_line(r, &levels) else { continue };
        if t.0 != line {
            t.0 = line;
        }
        let want = pu::requirement_color(met);
        if color.0 != want {
            color.0 = want;
        }
    }
}

fn craftable_times(r: &Blueprint, inv: &Inventory) -> u64 {
    r.inputs()
        .iter()
        .map(|(i, n)| cr::have_input(i, |x| inv.counts.get(x).copied().unwrap_or(0)) / *n as u64)
        .min()
        .unwrap_or(0)
}

#[allow(clippy::type_complexity)]
fn update_craft_panel(
    panel: Res<CommandPanel>,
    view: Res<CraftView>,
    inv: Res<Inventory>,
    levels: Res<ProfLevels>,
    mut rows: Query<(&RecipeRow, &mut Node, &mut BackgroundColor)>,
    mut inputs: Query<(&RecipeInputs, &mut Text), (Without<RecipeButtonLabel>, Without<CraftStatus>)>,
    mut buttons: Query<(&RecipeButton, &mut BackgroundColor), Without<RecipeRow>>,
    mut headers: Query<(&StationHeader, &mut Node), Without<RecipeRow>>,
    mut status: Query<&mut Text, (With<CraftStatus>, Without<CraftNearText>)>,
    mut near_text: Query<&mut Text, (With<CraftNearText>, Without<CraftStatus>, Without<RecipeInputs>)>,
    mut fill: Query<&mut Node, (With<CraftProgressFill>, Without<RecipeRow>, Without<StationHeader>, Without<CraftEmpty>)>,
    mut empty: Query<&mut Node, (With<CraftEmpty>, Without<RecipeRow>, Without<StationHeader>)>,
) {
    if !panel.is_open(Tab::Forge) {
        return;
    }
    let known = |i: &str| {
        view.known.contains(i) || (i == cr::ANY_FISH && idlecore_core::fishing::FISH.iter().any(|f| view.known.contains(f.name)))
    };
    let mut shown_by_station: std::collections::HashMap<Option<Station>, usize> = Default::default();
    for (row, mut node, mut bg) in &mut rows {
        let r = &blueprints()[row.0];
        let visible = view.recipes.contains(r.id);
        let want = if visible { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
        if !visible {
            continue;
        }
        *shown_by_station.entry(station_of(r)).or_default() += 1;
        let ok = station_of(r).is_none_or(|s| view.near.iter().any(|n| s.satisfied_by(*n))) && craftable_times(r, &inv) > 0 && view.level >= r.level() && prof_ok(r, &levels);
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
        let r = &blueprints()[ri.0];
        let s: Vec<String> = r
            .inputs()
            .iter()
            .map(|(i, n)| {
                let have = cr::have_input(i, |x| inv.counts.get(x).copied().unwrap_or(0));
                let name = if known(i) { item_label(i) } else { "???" };
                format!("{name} {have}/{n}")
            })
            .collect();
        let need = r.level();
        let mut want = s.join("  ·  ");
        if need > view.level.max(1) {
            want = format!("Requer nível {need}  ·  {want}");
        }
        if t.0 != want {
            t.0 = want;
        }
    }
    for (b, mut bg) in &mut buttons {
        let r = &blueprints()[b.0];
        let ok = station_of(r).is_none_or(|s| view.near.iter().any(|n| s.satisfied_by(*n))) && craftable_times(r, &inv) >= b.1 as u64 && view.level >= r.level() && prof_ok(r, &levels);
        let tint = if ok { Color::srgba(0.18, 0.30, 0.16, 0.95) } else { Color::srgba(0.12, 0.10, 0.10, 0.8) };
        if bg.0 != tint {
            bg.0 = tint;
        }
    }
    let total = blueprints().len();
    let known = blueprints().iter().filter(|b| view.recipes.contains(b.id)).count();
    if let Ok(mut t) = status.single_mut() {
        let want = format!("Receitas conhecidas: {known} de {total}");
        if t.0 != want {
            t.0 = want;
        }
    }
    if let Ok(mut n) = fill.single_mut() {
        let w = Val::Percent(100.0 * known as f32 / total.max(1) as f32);
        if n.width != w {
            n.width = w;
        }
    }
    if let Ok(mut n) = empty.single_mut() {
        let want = if known == 0 { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
    }
    if let Ok(mut t) = near_text.single_mut() {
        let near: Vec<&str> = view.near.iter().filter(|s| **s != Station::Hand).map(|s| s.label()).collect();
        let want = if near.is_empty() {
            "Estação por perto: nenhuma (receitas à mão funcionam em qualquer lugar)".to_string()
        } else {
            format!("Estação por perto: {}", near.join(", "))
        };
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
        let Kind::Craft(r) = blueprints()[b.0].kind else { continue };
        if !view.near.iter().any(|n| r.station.satisfied_by(*n)) {
            net.push(crate::net::plugin::NetEvent::ServerMessage(format!("Precisa estar perto de uma {}", r.station.label())));
            continue;
        }
        let times = (b.1 as u64).min(craftable_times(&blueprints()[b.0], &inv)).max(1) as u32;
        let id = r.id.to_string();
        let tx = net.sender();
        super::hud::send_reducer(&mut net, |rd| {
            rd.craft_recipe_then(id.clone(), times, super::hud::reducer_report("craft", tx.clone(), 0))
        });
    }
}

fn station_of(b: &Blueprint) -> Option<Station> {
    match b.kind {
        Kind::Craft(r) => Some(r.station),
        Kind::Build(_) => None,
    }
}

fn handle_scroll_clicks(
    panel: Res<CommandPanel>,
    mut net: ResMut<Net>,
    q: Query<(&Interaction, &ScrollButton), Changed<Interaction>>,
) {
    if !panel.is_open(Tab::Forge) {
        return;
    }
    for (interaction, b) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let id = blueprints()[b.0].id.to_string();
        let tx = net.sender();
        super::hud::send_reducer(&mut net, |rd| {
            rd.write_scroll_then(id.clone(), super::hud::reducer_report("scroll", tx.clone(), 0))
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
    fn arcane_items_have_portuguese_labels() {
        assert_eq!(item_label("Arcane:baixo"), "Aprimoramento Arcano (baixo)");
        assert_eq!(display_label("Arcane:altissimo"), "Aprimoramento Arcano (altíssimo)");
    }

    #[test]
    fn every_ingredient_has_a_label() {
        for r in RECIPES {
            for (i, _) in r.inputs {
                assert_ne!(item_label(i), "", "{i}");
            }
        }
    }
}
