use bevy::prelude::*;
use idlecore_core::crafting as cr;
use idlecore_core::mounts::{self as mt, Mount, MOUNTS};
use idlecore_core::shop::{self as sh, Good};
use spacetimedb_sdk::Table;

use crate::inventory::ItemIcons;
use crate::market_ui::{button_with, label, price_pill, row_node};
use crate::net::gen::buy_vehicle_reducer::buy_vehicle;
use crate::net::gen::care_vehicle_reducer::care_vehicle;
use crate::net::gen::shop_buy_reducer::shop_buy;
use crate::net::gen::PlayerVehicleTableAccess;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};
use crate::ui::theme;

const BULK: u32 = 5;

#[derive(Component)]
struct ShopList;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
enum ShopBtn {
    Mount(&'static str),
    Care(&'static str),
    Good(&'static str, u32),
}

#[derive(Clone, Copy, PartialEq, Default)]
struct Purse {
    gold: u64,
    level: u32,
    kept: [Option<u32>; MOUNTS.len()],
}

pub struct ShopUiPlugin;

impl Plugin for ShopUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_shop_tab).add_systems(Update, (rebuild_shop, shop_buttons));
    }
}

fn spawn_shop_tab(mut commands: Commands) {
    commands
        .spawn((
            Name::new("shop_tab"),
            TabContent(Tab::Shop),
            Node { width: Val::Px(452.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2), display: Display::None, ..default() },
        ))
        .with_children(|c| {
            c.spawn(theme::text("Mercador da vila", theme::FONT_TITLE, panel::HEAD_TEXT));
            c.spawn(theme::text("Preços fixos, iguais em todas as vilas.", theme::FONT_LABEL, panel::MUTED_TEXT));
            c.spawn((
                ShopList,
                Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2 + 1.0), max_height: Val::Vh(panel::list_height(52.0)), overflow: Overflow::scroll_y(), ..default() },
                panel::scroll_area(),
            ));
        });
}

fn mount_line(m: &Mount, kept: Option<u32>, purse: &Purse) -> (String, Option<(ShopBtn, u64, bool)>) {
    match kept {
        None => {
            let why = m.buy_refusal(false, purse.level, purse.gold);
            let about = if m.name == mt::BOAT { "Navega em rios e mares, 4 vezes mais rápido" } else { "Anda 2 vezes mais rápido" };
            let line = why.clone().unwrap_or_else(|| about.to_string());
            (line, Some((ShopBtn::Mount(m.name), m.price, why.is_none())))
        }
        Some(d) if d >= mt::FULL => ("É seu · em perfeito estado".to_string(), None),
        Some(d) => {
            let cost = m.care_cost(d);
            (format!("É seu · estado {d}%"), Some((ShopBtn::Care(m.name), cost, purse.gold >= cost)))
        }
    }
}

fn use_of(item: &str) -> &'static str {
    match item {
        cr::SEED => "Planta o que nasce na região, ou uma árvore em terra não arada",
        cr::ARROW => "Munição de arco",
        cr::ROPE => "Usada para fabricar ferramentas e arcos",
        cr::FISHING_ROD => "Segure perto da água e use [T]",
        _ => "",
    }
}

fn good_line(g: &Good, purse: &Purse) -> (String, bool) {
    let why = g.refusal(1, purse.level, purse.gold);
    let about = match (sh::decor(g.item), idlecore_core::crafting::heal_of(g.item), idlecore_core::farming::crop_of_seed(g.item)) {
        (Some(p), ..) => format!("Conforto +{} · coloque em Construir", p.comfort),
        (_, Some(h), _) => format!("Recupera {h} de vida"),
        (.., Some(c)) => format!("Cresce em {} min · colheita paga {} de ouro", c.growth_secs / 60, idlecore_core::farming::reward(c).0),
        _ => use_of(g.item).to_string(),
    };
    let ok = why.is_none();
    (why.unwrap_or(about), ok)
}

fn read_purse(net: &Net, player: Option<&crate::player::ClientPlayer>) -> Purse {
    let guard = net.conn.lock().unwrap();
    let kept = MOUNTS.each_ref().map(|m| {
        let conn = guard.as_ref()?;
        conn.db.player_vehicle().iter().find(|v| Some(&v.player) == net.address.as_ref() && mt::get(&v.vehicle_type) == Some(m)).map(|v| v.durability)
    });
    Purse { gold: player.map_or(0, |p| p.gold), level: player.map_or(1, |p| p.level), kept }
}

fn icon(icons: Option<&ItemIcons>, item: &str) -> impl Bundle {
    let image = icons.and_then(|i| i.by_item.get(item)).cloned();
    let vis = if image.is_some() { Visibility::Inherited } else { Visibility::Hidden };
    (Node { width: Val::Px(30.0), height: Val::Px(30.0), flex_shrink: 0.0, ..default() }, ImageNode { image: image.unwrap_or_default(), ..default() }, vis)
}

fn row(col: &mut ChildSpawnerCommands, icons: Option<&ItemIcons>, item: &str, name: String, line: String, ok: bool, price: Option<u64>, buttons: &[(String, ShopBtn, bool)]) {
    let font = panel::ui_font();
    col.spawn(row_node()).with_children(|r| {
        r.spawn(icon(icons, item));
        r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: Val::Px(0.0), ..default() }).with_children(|t| {
            t.spawn(label(&font, name, theme::FONT_BODY, panel::HEAD_TEXT));
            t.spawn(label(&font, line, 11.0, if ok { panel::MUTED_TEXT } else { theme::BAD }));
        });
        if let Some(p) = price {
            r.spawn(price_pill(&font, p));
        }
        for (text, btn, on) in buttons {
            let kind = theme::ButtonKind::Primary;
            r.spawn(button_with(theme::button_node(), text, *btn, kind, *on));
        }
    });
}

fn heading(text: &'static str, first: bool) -> impl Bundle {
    let gap = if first { 0.0 } else { theme::SPACE_3 };
    theme::section_header_in(Node { margin: UiRect::top(Val::Px(gap)), ..theme::section_header_node() }, text)
}

fn rebuild_shop(
    mut commands: Commands,
    state: Res<CommandPanel>,
    net: Res<Net>,
    icons: Option<Res<ItemIcons>>,
    player: Query<&crate::player::ClientPlayer>,
    list: Query<Entity, With<ShopList>>,
    mut shown: Local<Option<(Purse, bool)>>,
) {
    if !state.is_open(Tab::Shop) {
        *shown = None;
        return;
    }
    let purse = read_purse(&net, player.single().ok());
    let now = Some((purse, icons.is_some()));
    if *shown == now {
        return;
    }
    *shown = now;
    let Ok(list) = list.single() else { return };
    let icons = icons.as_deref();
    commands.entity(list).despawn_children();
    commands.entity(list).with_children(|col| {
        col.spawn(heading("Montarias", true));
        for (m, kept) in MOUNTS.iter().zip(purse.kept) {
            let (line, act) = mount_line(m, kept, &purse);
            let ok = act.is_none_or(|a| a.2);
            let buttons: Vec<_> = act.iter().map(|(b, _, on)| (if matches!(b, ShopBtn::Care(_)) { "Cuidar" } else { "Comprar" }.to_string(), *b, *on)).collect();
            row(col, icons, m.name, m.label.to_string(), line, ok, act.map(|a| a.1), &buttons);
        }
        for (title, goods) in [("Itens básicos", sh::BASICS), ("Decoração rara", sh::DECOR)] {
            col.spawn(heading(title, false));
            for g in goods {
                let (line, ok) = good_line(g, &purse);
                let name = crate::net::forge::item_label(g.item);
                let name = if g.qty > 1 { format!("{name} ×{}", g.qty) } else { name.to_string() };
                let mut buttons = vec![("Comprar".to_string(), ShopBtn::Good(g.item, 1), ok)];
                if sh::decor(g.item).is_none() {
                    buttons.push((format!("×{BULK}"), ShopBtn::Good(g.item, BULK), g.refusal(BULK, purse.level, purse.gold).is_none()));
                }
                row(col, icons, g.item, name, line, ok, Some(g.price), &buttons);
            }
        }
    });
}

fn shop_buttons(q: Query<(&Interaction, &ShopBtn), Changed<Interaction>>, mut net: ResMut<Net>) {
    for (_, btn) in q.iter().filter(|(i, _)| **i == Interaction::Pressed) {
        let tx = net.sender();
        match *btn {
            ShopBtn::Mount(name) => send_reducer(&mut net, |r| r.buy_vehicle_then(name.to_string(), reducer_report("market_buy", tx, 0))),
            ShopBtn::Care(name) => send_reducer(&mut net, |r| r.care_vehicle_then(name.to_string(), reducer_report("market_buy", tx, 0))),
            ShopBtn::Good(item, lots) => send_reducer(&mut net, |r| r.shop_buy_then(item.to_string(), lots, reducer_report("market_buy", tx, 0))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mount_is_sold_once_and_then_cared_for() {
        let rich = Purse { gold: 50_000, level: 60, ..default() };
        let horse = mt::get(mt::HORSE).unwrap();
        assert_eq!(mount_line(horse, None, &rich).1, Some((ShopBtn::Mount(mt::HORSE), 1_500, true)));
        assert_eq!(mount_line(horse, Some(100), &rich).1, None);
        let (line, act) = mount_line(horse, Some(40), &rich);
        assert!(line.contains("40%"));
        assert_eq!(act, Some((ShopBtn::Care(mt::HORSE), 180, true)));
        let poor = Purse { gold: 10, level: 3, ..default() };
        assert!(mount_line(horse, None, &poor).0.contains("nível 10"));
        assert!(!mount_line(horse, Some(40), &poor).1.unwrap().2);
    }

    #[test]
    fn every_good_says_what_it_does_or_what_is_missing() {
        let rich = Purse { gold: 50_000, level: 60, ..default() };
        assert!(sh::DECOR.iter().all(|g| good_line(g, &rich).0.contains("Conforto")));
        assert!(good_line(sh::get("Sunflower Seeds").unwrap(), &rich).0.contains("54 de ouro"));
        let (line, ok) = good_line(sh::get("fountain").unwrap(), &Purse { gold: 0, level: 60, ..default() });
        assert!(!ok && line.contains("Falta ouro"));
        assert!(sh::goods().all(|g| !good_line(g, &rich).0.is_empty()));
        assert!(sh::goods().all(|g| crate::net::forge::item_label(g.item) != g.item), "sem nome em português");
    }
}
