use super::*;
use crate::inventory::ItemIcons;
use crate::net::hud::{reducer_report, send_reducer};
use crate::ui::kit;
use crate::ui::theme::ButtonKind;

const TILE: f32 = 54.0;
const SECTIONS: [Station; 6] = [Station::Hand, Station::Workbench, Station::Furnace, Station::Anvil, Station::Kitchen, Station::Campfire];

#[derive(Resource, Default, Clone, PartialEq)]
struct Choice {
    station: Option<Station>,
    recipe: Option<usize>,
}

#[derive(Component)]
struct Side;

#[derive(Component)]
struct Grid;

#[derive(Component)]
struct Detail;

#[derive(Component)]
struct Tile(usize);

#[derive(Component)]
struct Filter(Option<Station>);

#[derive(Component, Clone, Copy)]
enum Act {
    Make(usize, u32),
    Copy(usize),
}

pub(super) fn register(app: &mut App) {
    app.init_resource::<Choice>().add_systems(Startup, spawn_tab).add_systems(Update, (choose, act, side_and_grid, paint_tiles, detail).chain());
}

fn spawn_tab(mut commands: Commands) {
    commands.spawn((Name::new("craft-tab"), TabContent(Tab::Forge), kit::tab_root())).with_children(|tab| {
        tab.spawn(kit::split_row()).with_children(|row| {
            row.spawn((Side, panel::scroll_area(), kit::side_pane(190.0), kit::pane_paint()));
            row.spawn((kit::pane_node(1.0), kit::pane_paint())).with_child((
                Grid,
                panel::scroll_area(),
                Node {
                    display: Display::Grid,
                    grid_template_columns: vec![RepeatedGridTrack::minmax(GridTrackRepetition::AutoFill, MinTrackSizingFunction::Px(TILE), MaxTrackSizingFunction::Fraction(1.0))],
                    align_content: AlignContent::FlexStart,
                    column_gap: Val::Px(5.0),
                    row_gap: Val::Px(5.0),
                    ..kit::scroll_list()
                },
            ));
            row.spawn((Detail, panel::scroll_area(), kit::side_pane(316.0), kit::pane_paint()));
        });
    });
}

pub fn station_icon(station: Option<Station>) -> &'static str {
    match station {
        None => crate::food_art::SCROLL_ICON,
        Some(Station::Hand) => cr::ROPE,
        Some(Station::Workbench) => cr::WORKBENCH,
        Some(Station::Furnace) => cr::FURNACE,
        Some(Station::Anvil) => cr::ANVIL,
        Some(Station::Kitchen) => cr::COOKING_POT,
        Some(Station::Campfire) => cr::CAMPFIRE,
    }
}

pub fn shelf(station: Option<Station>, known: &std::collections::HashSet<String>) -> Vec<usize> {
    let all = blueprints();
    let mut list: Vec<usize> = (0..all.len()).filter(|i| station.is_none_or(|s| all[*i].recipe.station == s)).collect();
    list.sort_by_key(|i| (!known.contains(all[*i].id), all[*i].tier(), *i));
    list
}

fn can_make(i: usize, view: &CraftView, inv: &Inventory, near: &NearChests, levels: &ProfLevels) -> bool {
    let b = &blueprints()[i];
    view.recipes.contains(b.id) && view.near.iter().any(|n| b.recipe.station.satisfied_by(*n)) && craftable_times(b, inv, near) > 0 && view.level >= b.level() && prof_ok(b, levels)
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn side_and_grid(
    mut commands: Commands,
    panel: Res<CommandPanel>,
    view: Res<CraftView>,
    icons: Option<Res<ItemIcons>>,
    mut pick: ResMut<Choice>,
    side: Query<Entity, With<Side>>,
    mut grid: Query<(Entity, &mut ScrollPosition), With<Grid>>,
    mut shown: Local<Option<(usize, Option<Station>, Vec<Station>, bool)>>,
) {
    if !panel.is_open(Tab::Forge) {
        *shown = None;
        return;
    }
    let key = (view.recipes.len(), pick.station, view.near.clone(), icons.is_some());
    if shown.as_ref() == Some(&key) {
        return;
    }
    let (Ok(side), Ok((grid, mut scroll))) = (side.single(), grid.single_mut()) else { return };
    let same_list = shown.as_ref().is_some_and(|s| (s.0, s.1, s.3) == (key.0, key.1, key.3));
    *shown = Some(key);
    let icons = icons.as_deref();
    let shelf_now = shelf(pick.station, &view.recipes);
    if pick.recipe.is_none_or(|r| !shelf_now.contains(&r)) {
        pick.recipe = shelf_now.first().copied();
    }
    commands.entity(side).despawn_children().with_children(|col| {
        let total = blueprints().len();
        let mine = blueprints().iter().filter(|b| view.recipes.contains(b.id)).count();
        col.spawn(kit::title("Receitas"));
        col.spawn(theme::text(format!("Você conhece {mine} de {total}"), theme::FONT_LABEL, theme::TEXT_MUTED));
        col.spawn(theme::bar_track(7.0)).with_child(theme::bar_fill(theme::GOLD_BRIGHT, Color::srgb(0.70, 0.46, 0.16), mine as f32 / total.max(1) as f32));
        col.spawn(Node { row_gap: Val::Px(4.0), ..kit::fill_column(0.0) }).with_children(|list| {
            for station in std::iter::once(None).chain(SECTIONS.into_iter().map(Some)) {
                let on = pick.station == station;
                let here = station.is_some_and(|s| view.near.iter().any(|n| s.satisfied_by(*n)));
                let ids = shelf(station, &view.recipes);
                let have = ids.iter().filter(|i| view.recipes.contains(blueprints()[**i].id)).count();
                list.spawn((
                    Filter(station),
                    Interaction::default(),
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(theme::SPACE_3),
                        padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_2)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD - 1.0)),
                        flex_grow: 1.0,
                        max_height: Val::Px(52.0),
                        ..default()
                    },
                    BackgroundColor(if on { panel::TAB_ACTIVE_BG } else { Color::srgba(0.0, 0.0, 0.0, 0.20) }),
                    BorderColor::all(if on { theme::GOLD } else { theme::CARD_BORDER }),
                ))
                .with_children(|r| {
                    kit::icon(r, icons, station_icon(station), 24.0, true);
                    r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, ..default() }).with_children(|t| {
                        t.spawn(theme::text(station.map_or("Todas", |s| s.label()), theme::FONT_BODY, if on { panel::TAB_TEXT_HOT } else { theme::TEXT_BODY }));
                        if here && station != Some(Station::Hand) {
                            t.spawn(theme::text("Aqui perto", theme::FONT_CAPTION, theme::GOOD));
                        }
                    });
                    r.spawn(theme::text(format!("{have}/{}", ids.len()), theme::FONT_CAPTION, theme::TEXT_MUTED));
                });
            }
        });
        col.spawn(theme::text("Fique perto da estação para usar as receitas dela.", theme::FONT_CAPTION, theme::TEXT_MUTED));
    });
    if same_list {
        return;
    }
    scroll.y = 0.0;
    commands.entity(grid).despawn_children().with_children(|g| {
        for i in shelf_now {
            let b = &blueprints()[i];
            let known = view.recipes.contains(b.id);
            g.spawn((Tile(i), Interaction::default(), kit::well(TILE))).entry::<Node>().and_modify(|mut n| n.width = Val::Auto).entity().with_children(|t| {
                kit::icon(t, icons, output_name(b), TILE * 0.66, known);
                if !known {
                    t.spawn((theme::text(tier_badge(b), 10.0, theme::TEXT_BODY), Node { position_type: PositionType::Absolute, right: Val::Px(3.0), bottom: Val::Px(0.0), ..default() }));
                }
            });
        }
    });
}

fn paint_tiles(
    panel: Res<CommandPanel>,
    view: Res<CraftView>,
    inv: Res<Inventory>,
    near: Res<NearChests>,
    levels: Res<ProfLevels>,
    pick: Res<Choice>,
    mut tiles: Query<(&Tile, &Interaction, &mut BorderColor, &mut BackgroundGradient)>,
) {
    if !panel.is_open(Tab::Forge) {
        return;
    }
    for (tile, hover, mut border, mut paint) in &mut tiles {
        let known = view.recipes.contains(blueprints()[tile.0].id);
        let edge = if pick.recipe == Some(tile.0) {
            theme::GOLD_BRIGHT
        } else if *hover != Interaction::None {
            theme::GOLD
        } else if can_make(tile.0, &view, &inv, &near, &levels) {
            theme::GOOD.with_alpha(0.75)
        } else {
            theme::GOLD.with_alpha(if known { 0.35 } else { 0.12 })
        };
        border.set_if_neq(BorderColor::all(edge));
        let want = if known {
            theme::vgrad(Color::srgba(0.36, 0.27, 0.19, 0.75), Color::srgba(0.20, 0.15, 0.10, 0.75))
        } else {
            theme::vgrad(Color::srgba(0.50, 0.41, 0.31, 0.60), Color::srgba(0.38, 0.30, 0.22, 0.60))
        };
        paint.set_if_neq(want);
    }
}

#[derive(Clone, PartialEq)]
struct Need {
    item: &'static str,
    name: String,
    have: u64,
    need: u64,
    chests: u64,
}

fn needs(b: &Blueprint, view: &CraftView, inv: &Inventory, near: &NearChests) -> Vec<Need> {
    let known = |i: &str| view.known.contains(i) || (i == cr::ANY_FISH && idlecore_core::fishing::FISH.iter().any(|f| view.known.contains(f.name)));
    b.inputs()
        .iter()
        .map(|(item, n)| {
            let chests = cr::have_input(item, |x| near.count(x));
            let have = cr::have_input(item, |x| inv.counts.get(x).copied().unwrap_or(0)).saturating_add(chests);
            Need { item, name: if known(item) { item_label(item).to_string() } else { "???".to_string() }, have, need: u64::from(*n), chests }
        })
        .collect()
}

fn copy_needs(b: &Blueprint, inv: &Inventory, near: &NearChests) -> Vec<Need> {
    let one = |(item, need): (&'static str, u64)| Need { item, name: item_label(item).to_string(), have: near.with_bag(inv, item), need, chests: near.count(item) };
    bp::copy_cost(b).into_iter().map(one).collect()
}

fn copy_line(needs: &[Need]) -> String {
    let list: Vec<String> = needs.iter().map(|n| format!("{} {}/{}", n.name, n.have, n.need)).collect();
    format!("Gasta {}. Serve para vender ou trocar.", list.join(" e "))
}

pub fn blocker(b: &Blueprint, here: bool, level: u32, prof: Option<(String, bool)>, times: u32) -> Option<String> {
    if level < b.level() {
        Some(format!("Requer nível {}", b.level()))
    } else if let Some((line, false)) = prof {
        Some(line)
    } else if !here {
        Some(format!("Chegue perto de: {}", b.recipe.station.label()))
    } else if times == 0 {
        Some("Faltam materiais".to_string())
    } else {
        None
    }
}

#[derive(Clone, PartialEq)]
struct Face {
    recipe: usize,
    known: bool,
    needs: Vec<Need>,
    copy: Vec<Need>,
    times: u32,
    blocker: Option<String>,
    icons: bool,
}

#[allow(clippy::too_many_arguments)]
fn detail(
    mut commands: Commands,
    panel: Res<CommandPanel>,
    view: Res<CraftView>,
    inv: Res<Inventory>,
    near: Res<NearChests>,
    levels: Res<ProfLevels>,
    icons: Option<Res<ItemIcons>>,
    pick: Res<Choice>,
    body: Query<Entity, With<Detail>>,
    mut shown: Local<Option<Face>>,
) {
    if !panel.is_open(Tab::Forge) {
        *shown = None;
        return;
    }
    let (Some(recipe), Ok(body)) = (pick.recipe, body.single()) else { return };
    let b = &blueprints()[recipe];
    let times = craftable_times(b, &inv, &near);
    let here = view.near.iter().any(|n| b.recipe.station.satisfied_by(*n));
    let face = Face {
        recipe,
        known: view.recipes.contains(b.id),
        needs: needs(b, &view, &inv, &near),
        copy: copy_needs(b, &inv, &near),
        times,
        blocker: blocker(b, here, view.level, pu::requirement_line(b.recipe, &levels), times),
        icons: icons.is_some(),
    };
    if shown.as_ref() == Some(&face) {
        return;
    }
    let icons = icons.as_deref();
    commands.entity(body).despawn_children().with_children(|col| {
        col.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_4), ..default() }).with_children(|h| {
            h.spawn(kit::well(72.0)).with_children(|w| kit::icon(w, icons, output_name(b), 52.0, face.known));
            h.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2), flex_shrink: 1.0, min_width: Val::Px(0.0), ..default() }).with_children(|t| {
                t.spawn(theme::text(if face.known { b.label } else { "Receita desconhecida" }, theme::FONT_TITLE, theme::TEXT_TITLE));
                t.spawn(theme::text(station_line(b), theme::FONT_LABEL, theme::TEXT_MUTED));
            });
        });
        if face.known {
            known_detail(col, b, &face, icons);
        } else {
            unknown_detail(col, b, icons);
        }
    });
    *shown = Some(face);
}

pub fn tier_badge(b: &Blueprint) -> String {
    match cooking_need(b) {
        Some(n) => format!("Cul. {n}"),
        None => format!("Nv {}", b.level()),
    }
}

pub fn station_line(b: &Blueprint) -> String {
    match cooking_need(b) {
        Some(n) => format!("{} · Culinária {n}", b.recipe.station.label()),
        None => format!("{} · nível {}", b.recipe.station.label(), b.level()),
    }
}

fn cooking_need(b: &Blueprint) -> Option<u32> {
    (b.tier() > b.level()).then(|| b.tier())
}

fn known_detail(col: &mut ChildSpawnerCommands, b: &Blueprint, face: &Face, icons: Option<&ItemIcons>) {
    let line = output_line(b);
    if !line.is_empty() {
        col.spawn(theme::text(line, theme::FONT_LABEL, Color::srgb(0.66, 0.78, 0.90)));
    }
    col.spawn(kit::title("Materiais"));
    col.spawn((panel::scroll_area(), kit::fill_list())).with_children(|list| {
        for n in &face.needs {
            let ok = n.have >= n.need;
            list.spawn((Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), flex_grow: 1.0, flex_shrink: 0.0, max_height: Val::Px(64.0), ..theme::card_node() }, theme::card_paint())).with_children(|r| {
                kit::icon(r, icons, n.item, 30.0, n.name != "???");
                r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_shrink: 1.0, min_width: Val::Px(0.0), ..default() }).with_children(|t| {
                    t.spawn(theme::text(n.name.clone(), theme::FONT_BODY, theme::TEXT_BODY));
                    if n.chests > 0 {
                        t.spawn(theme::text(format!("{} no baú", n.chests), theme::FONT_CAPTION, theme::TEXT_MUTED));
                    }
                });
                r.spawn(theme::text(format!("{}/{}", n.have, n.need), theme::FONT_BODY, if ok { theme::GOOD } else { theme::BAD }));
            });
        }
    });
    if let Some(why) = &face.blocker {
        col.spawn(theme::text(why.clone(), theme::FONT_LABEL, theme::BAD));
    }
    let button = |row: &mut ChildSpawnerCommands, label: String, act: Act, kind: ButtonKind, on: bool| {
        row.spawn((act, Interaction::default(), Node { flex_grow: 1.0, min_height: Val::Px(30.0), ..theme::button_node() }, theme::button_paint(kind, on), children![theme::button_label(label, kind, on)]));
    };
    let ready = face.blocker.is_none();
    let id = face.recipe;
    col.spawn(Node { column_gap: Val::Px(theme::SPACE_2 + 1.0), ..default() }).with_children(|r| {
        for n in [1, 5, MAX_TIMES] {
            button(r, times_label(n, face.times), Act::Make(id, n), ButtonKind::Primary, ready && times_to_send(n, face.times).is_some());
        }
    });
    let paid = face.copy.iter().all(|n| n.have >= n.need);
    col.spawn(Node::default()).with_children(|r| button(r, "Copiar em pergaminho".to_string(), Act::Copy(id), ButtonKind::Secondary, paid));
    col.spawn(theme::text(copy_line(&face.copy), theme::FONT_CAPTION, if paid { theme::TEXT_MUTED } else { theme::BAD }));
}

fn unknown_detail(col: &mut ChildSpawnerCommands, b: &Blueprint, icons: Option<&ItemIcons>) {
    col.spawn(kit::title("Como descobrir"));
    let place = match bp::region_label(b) {
        _ if bp::boss_only(b) => "Só chefes de mundo soltam o pergaminho.".to_string(),
        Some(r) => format!("O pergaminho cai em: {r}."),
        None => "O pergaminho cai em qualquer região.".to_string(),
    };
    let ways = [
        (crate::food_art::SCROLL_ICON, "Ache o pergaminho", place),
        (cr::STONE, "Junte materiais", "Coletar materiais novos pode dar a ideia da receita.".to_string()),
        (cr::GOLD_INGOT, "Compre no Mercado", crate::settings::hint("Outros jogadores vendem pergaminhos na aba Mercado [K].")),
    ];
    for (item, head, line) in ways {
        kit::empty_state(col, icons, item, head, &line);
    }
}

fn choose(filters: Query<(&Interaction, &Filter), Changed<Interaction>>, tiles: Query<(&Interaction, &Tile), Changed<Interaction>>, mut pick: ResMut<Choice>) {
    for (_, f) in filters.iter().filter(|(i, _)| **i == Interaction::Pressed) {
        pick.station = f.0;
        crate::audio::emit(crate::audio::Cue::UiTab, 0.25);
    }
    for (_, t) in tiles.iter().filter(|(i, _)| **i == Interaction::Pressed) {
        pick.recipe = Some(t.0);
        crate::audio::emit(crate::audio::Cue::UiClick, 0.25);
    }
}

fn act(view: Res<CraftView>, inv: Res<Inventory>, near: Res<NearChests>, mut net: ResMut<Net>, q: Query<(&Interaction, &Act, &theme::ThemedButton), Changed<Interaction>>) {
    for (_, act, _) in q.iter().filter(|(i, _, b)| **i == Interaction::Pressed && b.enabled) {
        let tx = net.sender();
        match *act {
            Act::Make(i, n) => {
                let b = &blueprints()[i];
                if !view.near.iter().any(|s| b.recipe.station.satisfied_by(*s)) {
                    continue;
                }
                let Some(times) = times_to_send(n, craftable_times(b, &inv, &near)) else { continue };
                let cue = crate::audio::craft_cue(b.recipe.station);
                send_reducer(&mut net, |r| {
                    crate::audio::expect_ok("craft", cue);
                    r.craft_batch_then(b.recipe.id.to_string(), times, reducer_report("craft", tx.clone(), 0))
                });
            }
            Act::Copy(i) => send_reducer(&mut net, |r| r.write_scroll_then(blueprints()[i].id.to_string(), reducer_report("scroll", tx, 0))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_recipes_come_first_and_every_recipe_has_a_place() {
        let known: std::collections::HashSet<String> = ["rope".to_string()].into();
        let all = shelf(None, &known);
        assert_eq!(blueprints()[all[0]].id, "rope");
        assert_eq!(all.len(), blueprints().len());
        assert_eq!(SECTIONS.iter().map(|s| shelf(Some(*s), &known).len()).sum::<usize>(), all.len());
    }

    #[test]
    fn copying_shows_what_it_costs_from_bag_and_chests() {
        let mut inv = Inventory::default();
        inv.counts.insert(cr::GOLD_INGOT.into(), 4);
        let mut near = NearChests::default();
        near.totals.insert(cr::GOLD_INGOT.into(), 3);
        let n = copy_needs(&bp::get("gold_sword").unwrap(), &inv, &near);
        assert_eq!((n[1].have, n[1].need), (7, 10));
        assert!(copy_line(&n).contains("7/10"));
    }

    #[test]
    fn pressing_a_tile_or_a_station_changes_the_choice() {
        let mut app = App::new();
        app.init_resource::<Choice>().add_systems(Update, choose);
        app.world_mut().spawn((Tile(7), Interaction::Pressed));
        app.world_mut().spawn((Tile(9), Interaction::Hovered));
        app.world_mut().spawn((Filter(Some(Station::Anvil)), Interaction::Pressed));
        app.update();
        let pick = app.world().resource::<Choice>();
        assert_eq!((pick.recipe, pick.station), (Some(7), Some(Station::Anvil)));
    }

    #[test]
    fn hard_dishes_show_the_cooking_level_they_ask_for() {
        let of = |id: &str| idlecore_core::blueprints::all().find(|b| b.id == id).unwrap();
        assert_eq!((tier_badge(&of("golden_banquet")), tier_badge(&of("bread"))), ("Cul. 50".to_string(), "Nv 1".to_string()));
        assert_eq!(station_line(&of("jungle_feast")), "Panela · Culinária 44");
        assert!(station_line(&of("iron_sword")).ends_with("nível 18"));
    }

    #[test]
    fn the_reason_shown_is_the_first_thing_to_solve() {
        let b = bp::get("rope").unwrap();
        assert_eq!(blocker(&b, true, 60, None, 1), None);
        assert_eq!(blocker(&b, true, 60, None, 0).unwrap(), "Faltam materiais");
        assert!(blocker(&b, false, 60, None, 0).unwrap().starts_with("Chegue perto"));
        assert_eq!(blocker(&b, false, 60, Some(("Requer Forja 5".into(), false)), 0).unwrap(), "Requer Forja 5");
    }
}
