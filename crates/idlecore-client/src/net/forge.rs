use bevy::prelude::*;
use idlecore_core::blueprints::{self as bp, Blueprint};
use idlecore_core::crafting::{self as cr, Output, Station, RECIPES};

use crate::inventory::{Inventory, NearChests};
use crate::net::gen::craft_batch_reducer::craft_batch;
use crate::net::gen::write_scroll_reducer::write_scroll;
use crate::net::gen::remove_bots_reducer::remove_bots;
use crate::net::gen::spawn_bots_reducer::spawn_bots;
use crate::net::plugin::Net;
use crate::professions_ui::{self as pu, ProfLevels};
use crate::ui::theme;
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

const MAX_TIMES: u32 = u32::MAX;

#[derive(Component)]
struct RecipeButton(usize, u32);

#[derive(Component)]
struct RecipeButtonLabel(usize, u32);

#[derive(Component)]
struct ScrollButton(usize);

#[derive(Component)]
struct StationHeader(Station);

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
        cr::GREAT_POTION => "Grande poção de cura",
        cr::TONIC => "Tônico de fôlego",
        cr::BAIT => "Isca",
        idlecore_core::livestock::FEED => "Ração",
        idlecore_core::livestock::EGG => "Ovo",
        idlecore_core::livestock::MILK => "Leite",
        idlecore_core::livestock::WOOL => "Lã",
        "Chicken" => "Galinha",
        "Sheep" => "Ovelha",
        "Cow" => "Vaca",
        cr::WORKBENCH => "Bancada",
        cr::FURNACE => "Fornalha",
        cr::ANVIL => "Bigorna",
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
    b.recipe.name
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
        for r in &idlecore_core::landmarks::REGIONS {
            m.insert(r.relic, r.relic_label);
        }
        for d in idlecore_core::shop::DECOR {
            if let Some(p) = idlecore_core::shop::decor(d.item) {
                m.insert(d.item, p.label);
            }
        }
        for v in &idlecore_core::mounts::MOUNTS {
            m.insert(v.name, v.label);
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

fn times_label(times: u32, possible: u32) -> String {
    match times {
        1 => "Criar".to_string(),
        MAX_TIMES if possible > 0 => format!("Máx {possible}"),
        MAX_TIMES => "Máx".to_string(),
        n => format!("×{n}"),
    }
}

fn times_to_send(times: u32, possible: u32) -> Option<u32> {
    match times {
        MAX_TIMES => (possible > 0).then_some(possible),
        n => (possible >= n).then_some(n),
    }
}

fn button(i: usize, times: u32) -> impl Bundle {
    let kind = theme::ButtonKind::Primary;
    (
        RecipeButton(i, times),
        Interaction::default(),
        Node { min_width: Val::Px(if times == 1 { 58.0 } else { 34.0 }), padding: UiRect::horizontal(Val::Px(theme::SPACE_3)), ..theme::button_node() },
        theme::button_paint(kind, false),
        children![(RecipeButtonLabel(i, times), theme::button_label(times_label(times, 0), kind, false))],
    )
}

fn scroll_button(i: usize) -> impl Bundle {
    let kind = theme::ButtonKind::Secondary;
    (
        ScrollButton(i),
        Interaction::default(),
        Node { padding: UiRect::horizontal(Val::Px(theme::SPACE_3)), ..theme::button_node() },
        theme::button_paint(kind, true),
        children![theme::button_label("Pergaminho", kind, true)],
    )
}

fn output_line(b: &Blueprint) -> String {
    match b.recipe.output {
        Output::Item(_, q) if q > 1 => format!("> {q} unidades"),
        Output::Item(..) => String::new(),
        Output::Weapon(id) => idlecore_core::player_combat::weapon(id)
            .map(|w| {
                let effect = idlecore_core::materials::effect_of(id).map(|e| format!(" · {}", e.describe())).unwrap_or_default();
                format!("> arma · dano {} + bônus · nível {}{effect}", w.dmg, idlecore_core::materials::craft_level(&w.name))
            })
            .unwrap_or_default(),
        Output::Armor { def, .. } => format!("> armadura · defesa +{def} ou mais · nível {}", idlecore_core::materials::craft_level(b.recipe.name)),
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
            h.spawn((CraftStatus, text(&font, "", theme::FONT_TITLE, panel::HEAD_TEXT)));
            h.spawn(theme::bar_track(7.0)).with_child((CraftProgressFill, theme::bar_fill(theme::GOLD_BRIGHT, Color::srgb(0.70, 0.46, 0.16), 0.0)));
            h.spawn((CraftNearText, text(&font, "", theme::FONT_LABEL, panel::MUTED_TEXT)));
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
            theme::card_paint(),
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
                (crate::settings::HintText("Colete materiais, derrote monstros ou leia pergaminhos com [T] para descobrir receitas."), text(&font, "Colete materiais, derrote monstros ou leia pergaminhos com [T] para descobrir receitas.", 13.0, panel::BODY_TEXT)),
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
                max_height: Val::Vh(crate::ui::panel::list_height(48.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(theme::SPACE_2 + 1.0),
                overflow: Overflow { x: OverflowAxis::Visible, y: OverflowAxis::Scroll },
                ..default()
            },
            ScrollPosition::default(),
        ))
        .id();
    let footer = commands
        .spawn((
            text(&font, "Dica: quem conhece uma receita pode copiá-la num Pergaminho (3 Fibras + 1 Graveto) para vender ou trocar.", theme::FONT_CAPTION, panel::MUTED_TEXT),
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
    let sections = [Station::Hand, Station::Workbench, Station::Furnace, Station::Anvil, Station::Kitchen, Station::Campfire];
    for station in sections {
        let title = station.label();
        let header = commands
            .spawn((StationHeader(station), theme::section_header_in(Node { margin: UiRect::new(Val::ZERO, Val::ZERO, Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_1)), ..theme::section_header_node() }, title)))
            .id();
        commands.entity(list).add_child(header);
        let in_section = |b: &Blueprint| b.recipe.station == station;
        for (i, r) in blueprints().iter().enumerate().filter(|(_, b)| in_section(b) && known.contains(b.id)) {
            let row = commands
                .spawn((
                    RecipeRow(i),
                    theme::card_node(),
                    theme::card_paint(),
                ))
                .id();
            let head = commands
                .spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: Val::Px(4.0), ..default() })
                .id();
            let title = commands.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(6.0), ..default() }).id();
            let icon = commands.spawn((RecipeIcon(output_name(r)), icon_node(28.0))).id();
            let label = commands.spawn((text(&font, r.label, theme::FONT_HEADING, panel::HEAD_TEXT), theme::shadow())).id();
            commands.entity(title).add_children(&[icon, label]);
            let name = title;
            let buttons = commands.spawn(Node { column_gap: Val::Px(theme::SPACE_2), ..default() }).id();
            let sc = commands.spawn(scroll_button(i)).id();
            commands.entity(buttons).add_child(sc);
            let b1 = commands.spawn(button(i, 1)).id();
            let b5 = commands.spawn(button(i, 5)).id();
            let all = commands.spawn(button(i, MAX_TIMES)).id();
            commands.entity(buttons).add_children(&[b1, b5, all]);
            commands.entity(head).add_children(&[name, buttons]);
            let inputs_row = commands.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(4.0), ..default() }).id();
            for k in 0..r.inputs().len() {
                let ic = commands.spawn((InputIcon(i, k), icon_node(16.0))).id();
                commands.entity(inputs_row).add_child(ic);
            }
            let inputs_text = commands.spawn((RecipeInputs(i), text(&font, "", theme::FONT_LABEL, Color::srgb(1.0, 0.92, 0.66)))).id();
            commands.entity(inputs_row).add_child(inputs_text);
            let inputs = inputs_row;
            let out = commands.spawn(text(&font, &output_line(r), theme::FONT_CAPTION, Color::srgb(0.66, 0.78, 0.90))).id();
            commands.entity(row).add_children(&[head, inputs, out]);
            if let Some((req, _)) = pu::requirement_line(r.recipe, &ProfLevels::default()) {
                let req_e = commands.spawn((RecipeProfReq(i), text(&font, &req, 12.0, pu::requirement_color(false)))).id();
                commands.entity(row).add_child(req_e);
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
                near.extend(crate::places::stations_near(p.position_x, p.position_y));
                view.near = near;
            }
        }
    }
    for id in fresh {
        if let Some(b) = bp::get(&id) {
            net.push(crate::net::plugin::NetEvent::Notice(format!("Nova receita descoberta: {}", b.label)));
        }
    }
}

fn prof_ok(b: &Blueprint, levels: &ProfLevels) -> bool {
    pu::requirement_met(b.recipe, levels)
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
        let r = blueprints()[req.0].recipe;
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

fn craftable_times(b: &Blueprint, inv: &Inventory, near: &NearChests) -> u32 {
    let have = |x: &str| inv.counts.get(x).copied().unwrap_or(0).saturating_add(near.count(x));
    idlecore_core::gather::max_times(b.recipe.inputs, have)
}

#[allow(clippy::type_complexity)]
fn update_craft_panel(
    panel: Res<CommandPanel>,
    view: Res<CraftView>,
    inv: Res<Inventory>,
    near: Res<NearChests>,
    levels: Res<ProfLevels>,
    mut labels: Query<(&RecipeButtonLabel, &mut Text), (Without<CraftStatus>, Without<CraftNearText>)>,
    mut rows: Query<(&RecipeRow, &mut Node, &mut BorderColor)>,
    mut inputs: Query<(&RecipeInputs, &mut Text), (Without<RecipeButtonLabel>, Without<CraftStatus>)>,
    mut buttons: Query<(&RecipeButton, &mut theme::ThemedButton), Without<RecipeRow>>,
    mut headers: Query<(&StationHeader, &mut Node), Without<RecipeRow>>,
    mut status: Query<&mut Text, (With<CraftStatus>, Without<CraftNearText>)>,
    mut near_text: Query<&mut Text, (With<CraftNearText>, Without<CraftStatus>, Without<RecipeInputs>)>,
    mut fill: Query<&mut theme::SmoothFill, With<CraftProgressFill>>,
    mut empty: Query<&mut Node, (With<CraftEmpty>, Without<RecipeRow>, Without<StationHeader>)>,
) {
    if !panel.is_open(Tab::Forge) {
        return;
    }
    let known = |i: &str| {
        view.known.contains(i) || (i == cr::ANY_FISH && idlecore_core::fishing::FISH.iter().any(|f| view.known.contains(f.name)))
    };
    let mut shown_by_station: std::collections::HashMap<Station, usize> = Default::default();
    for (row, mut node, mut border) in &mut rows {
        let r = &blueprints()[row.0];
        let visible = view.recipes.contains(r.id);
        let want = if visible { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
        if !visible {
            continue;
        }
        *shown_by_station.entry(r.recipe.station).or_default() += 1;
        let ok = view.near.iter().any(|n| r.recipe.station.satisfied_by(*n)) && craftable_times(r, &inv, &near) > 0 && view.level >= r.level() && prof_ok(r, &levels);
        let tint = if ok { theme::GOOD.with_alpha(0.55) } else { theme::CARD_BORDER };
        if border.top != tint {
            *border = BorderColor::all(tint);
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
                let chests = cr::have_input(i, |x| near.count(x));
                let have = cr::have_input(i, |x| inv.counts.get(x).copied().unwrap_or(0)).saturating_add(chests);
                let name = if known(i) { item_label(i) } else { "???" };
                crate::inventory::stock_line(name, have, u64::from(*n), chests)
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
    for (b, mut themed) in &mut buttons {
        let r = &blueprints()[b.0];
        let ok = view.near.iter().any(|n| r.recipe.station.satisfied_by(*n)) && times_to_send(b.1, craftable_times(r, &inv, &near)).is_some() && view.level >= r.level() && prof_ok(r, &levels);
        if themed.enabled != ok {
            themed.enabled = ok;
        }
    }
    for (l, mut t) in &mut labels {
        if l.1 == MAX_TIMES {
            t.set_if_neq(Text(times_label(l.1, craftable_times(&blueprints()[l.0], &inv, &near))));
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
    if let Ok(mut f) = fill.single_mut() {
        f.set(known as f32 / total.max(1) as f32);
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
    near: Res<NearChests>,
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
        let r = blueprints()[b.0].recipe;
        if !view.near.iter().any(|n| r.station.satisfied_by(*n)) {
            net.push(crate::net::plugin::NetEvent::Notice(format!("Precisa estar perto de uma {}", r.station.label())));
            continue;
        }
        let Some(times) = times_to_send(b.1, craftable_times(&blueprints()[b.0], &inv, &near)) else {
            net.push(crate::net::plugin::NetEvent::Notice("Faltam materiais".to_string()));
            continue;
        };
        let id = r.id.to_string();
        let tx = net.sender();
        let cue = crate::audio::craft_cue(r.station);
        super::hud::send_reducer(&mut net, |rd| {
            crate::audio::expect_ok("craft", cue);
            rd.craft_batch_then(id.clone(), times, super::hud::reducer_report("craft", tx.clone(), 0))
        });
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
    fn quantity_buttons_send_what_they_promise() {
        assert_eq!(times_label(1, 0), "Criar");
        assert_eq!(times_label(5, 0), "×5");
        assert_eq!(times_label(MAX_TIMES, 12), "Máx 12");
        assert_eq!(times_to_send(5, 4), None);
        assert_eq!(times_to_send(5, 9), Some(5));
        assert_eq!(times_to_send(MAX_TIMES, 9), Some(9));
        assert_eq!(times_to_send(MAX_TIMES, 0), None);
    }

    #[test]
    fn chests_feed_recipes() {
        let mut near = NearChests::default();
        near.totals.insert(cr::FIBER.into(), 7);
        near.totals.insert(cr::WOOD.into(), 500);
        near.totals.insert(cr::STONE.into(), 500);
        let mut inv = Inventory::default();
        inv.counts.insert(cr::FIBER.into(), 2);
        assert_eq!(craftable_times(&bp::get("rope").unwrap(), &inv, &near), 3);
        inv.counts.insert(cr::FIBER.into(), u64::MAX);
        assert_eq!(craftable_times(&bp::get("rope").unwrap(), &inv, &near), idlecore_core::gather::MAX_CRAFT_BATCH);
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
