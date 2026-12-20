use std::collections::HashMap;

use bevy::prelude::*;
use bevy::ui_widgets::Button;
use idlecore_core::blueprints as bp;
use idlecore_core::scroll_market as sm;
use spacetimedb_sdk::Table;

use crate::net::gen::market_buy_scroll_reducer::market_buy_scroll;
use crate::net::gen::market_cancel_scroll_reducer::market_cancel_scroll;
use crate::net::gen::market_list_scroll_reducer::market_list_scroll;
use crate::net::gen::ScrollListingTableAccess;
use crate::net::plugin::Net;
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};

#[derive(Component)]
struct MarketList;

#[derive(Component, Clone)]
enum MarketBtn {
    Buy(u64),
    Cancel(u64),
    Price(String, bool),
    List(String),
}

#[derive(Resource, Default)]
struct AskPrices(HashMap<String, u64>);

#[derive(Clone, PartialEq)]
struct Offer {
    id: u64,
    item: String,
    seller: String,
    price: u64,
}

pub struct MarketUiPlugin;

impl Plugin for MarketUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AskPrices>()
            .add_systems(Startup, spawn_market_tab)
            .add_systems(Update, (market_key, rebuild_market, market_buttons));
    }
}

pub fn ask_price(prices: &HashMap<String, u64>, item: &str) -> u64 {
    prices.get(item).copied().unwrap_or_else(|| sm::suggested_price(item).max(sm::MIN_PRICE))
}

pub fn scroll_subtitle(item: &str) -> String {
    match bp::scroll_of(item) {
        Some(b) => {
            let mut parts = vec![format!("Nv {}", b.level())];
            if bp::boss_only(&b) {
                parts.push("Raro · chefes de mundo".to_string());
            } else if let Some(r) = bp::region_label(&b) {
                parts.push(format!("Cai em: {r}"));
            }
            parts.join(" · ")
        }
        None => String::new(),
    }
}

fn spawn_market_tab(mut commands: Commands) {
    let font = panel::ui_font();
    commands
        .spawn((
            Name::new("market_tab"),
            TabContent(Tab::Market),
            Node {
                width: Val::Px(452.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                padding: UiRect::all(Val::Px(12.0)),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|c| {
            c.spawn((
                Text::new("Mercado de pergaminhos"),
                TextFont { font: font.clone().into(), font_size: 15.0.into(), ..default() },
                TextColor(panel::HEAD_TEXT),
            ));
            c.spawn((
                Text::new(format!("Os jogadores definem o preço. Taxa de {}% sobre a venda.", sm::FEE_PCT)),
                TextFont { font: font.clone().into(), font_size: 12.0.into(), ..default() },
                TextColor(panel::MUTED_TEXT),
            ));
            c.spawn((
                MarketList,
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    max_height: Val::Px(420.0),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ScrollPosition::default(),
            ));
        });
}

fn market_key(keys: Res<ButtonInput<KeyCode>>, mut panel: ResMut<CommandPanel>, net: Res<Net>) {
    if net.address.is_some() && keys.just_pressed(KeyCode::KeyK) {
        panel::on_key(&mut panel, Tab::Market);
    }
}

fn offers(net: &Net) -> Vec<Offer> {
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return Vec::new() };
    let mut out: Vec<Offer> = conn
        .db
        .scroll_listing()
        .iter()
        .map(|l| Offer { id: l.listing_id, item: l.item, seller: l.seller, price: l.price })
        .collect();
    out.sort_by(|a, b| a.price.cmp(&b.price).then(a.id.cmp(&b.id)));
    out
}

fn label(font: &Handle<Font>, s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(s.into()), TextFont { font: font.clone().into(), font_size: size.into(), ..default() }, TextColor(color))
}

fn button(font: &Handle<Font>, text: &str, btn: MarketBtn, accent: bool) -> impl Bundle {
    (
        Button,
        Interaction::default(),
        btn,
        Node {
            padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(panel::ROW_RADIUS)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(if accent { Color::srgb(0.30, 0.50, 0.20) } else { panel::CHIP_BG }),
        BorderColor::all(if accent { Color::srgb(0.55, 0.80, 0.35) } else { panel::FRAME_BORDER }),
        children![label(font, text.to_string(), 13.0, Color::srgb(0.97, 0.95, 0.9))],
    )
}

fn row_node() -> impl Bundle {
    (
        Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
            border_radius: BorderRadius::all(Val::Px(panel::ROW_RADIUS)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.25)),
    )
}

#[allow(clippy::too_many_arguments)]
fn rebuild_market(
    mut commands: Commands,
    panel_state: Res<CommandPanel>,
    net: Res<Net>,
    inv: Res<crate::inventory::Inventory>,
    prices: Res<AskPrices>,
    list: Query<Entity, With<MarketList>>,
    time: Res<Time>,
    mut tick: Local<f32>,
    mut shown: Local<Option<(Vec<Offer>, Vec<(String, u64, u64)>)>>,
) {
    if !panel_state.is_open(Tab::Market) {
        *shown = None;
        return;
    }
    *tick += time.delta_secs();
    if shown.is_some() && *tick < 0.3 {
        return;
    }
    *tick = 0.0;
    let me = net.address.clone().unwrap_or_default();
    let offers = offers(&net);
    let mut mine: Vec<(String, u64, u64)> = inv
        .counts
        .iter()
        .filter(|(i, n)| **n > 0 && sm::tradeable(i))
        .map(|(i, n)| (i.clone(), *n, ask_price(&prices.0, i)))
        .collect();
    mine.sort();
    let sig = (offers.clone(), mine.clone());
    if shown.as_ref() == Some(&sig) {
        return;
    }
    *shown = Some(sig);
    let Ok(list) = list.single() else { return };
    commands.entity(list).despawn_children();
    let font = panel::ui_font();
    commands.entity(list).with_children(|col| {
        col.spawn(label(&font, "À venda", 14.0, panel::HEAD_TEXT));
        if offers.is_empty() {
            col.spawn(label(&font, "Nenhum pergaminho à venda agora.", 12.0, panel::MUTED_TEXT));
        }
        for o in &offers {
            col.spawn(row_node()).with_children(|r| {
                r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, ..default() }).with_children(|t| {
                    t.spawn(label(&font, crate::net::forge::display_label(&o.item), 13.0, panel::BODY_TEXT));
                    t.spawn(label(&font, format!("{} · por {}", scroll_subtitle(&o.item), o.seller), 11.0, panel::MUTED_TEXT));
                });
                r.spawn(label(&font, format!("{} ouro", o.price), 13.0, panel::GOLD_TEXT));
                if o.seller == me {
                    r.spawn(button(&font, "Cancelar", MarketBtn::Cancel(o.id), false));
                } else {
                    r.spawn(button(&font, "Comprar", MarketBtn::Buy(o.id), true));
                }
            });
        }
        col.spawn((label(&font, "Seus pergaminhos", 14.0, panel::HEAD_TEXT), Node { margin: UiRect::top(Val::Px(8.0)), ..default() }));
        if mine.is_empty() {
            col.spawn(label(&font, "Você não tem pergaminhos. Eles caem de monstros, elites e chefes de mundo.", 12.0, panel::MUTED_TEXT));
        }
        for (item, n, price) in &mine {
            col.spawn(row_node()).with_children(|r| {
                r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, ..default() }).with_children(|t| {
                    t.spawn(label(&font, format!("{} ×{n}", crate::net::forge::display_label(item)), 13.0, panel::BODY_TEXT));
                    t.spawn(label(&font, format!("{} · você recebe {}", scroll_subtitle(item), sm::seller_gets(*price)), 11.0, panel::MUTED_TEXT));
                });
                r.spawn(button(&font, "-", MarketBtn::Price(item.clone(), false), false));
                r.spawn(label(&font, format!("{price}"), 13.0, panel::GOLD_TEXT));
                r.spawn(button(&font, "+", MarketBtn::Price(item.clone(), true), false));
                r.spawn(button(&font, "Anunciar", MarketBtn::List(item.clone()), true));
            });
        }
    });
}

#[allow(clippy::type_complexity)]
fn market_buttons(
    q: Query<(&Interaction, &MarketBtn), Changed<Interaction>>,
    mut net: ResMut<Net>,
    mut prices: ResMut<AskPrices>,
) {
    for (i, btn) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        let tx = net.sender();
        match btn.clone() {
            MarketBtn::Buy(id) => crate::net::hud::send_reducer(&mut net, |r| r.market_buy_scroll_then(id, crate::net::hud::reducer_report("market_buy", tx.clone(), 0))),
            MarketBtn::Cancel(id) => crate::net::hud::send_reducer(&mut net, |r| r.market_cancel_scroll_then(id, crate::net::hud::reducer_report("market_cancel", tx.clone(), 0))),
            MarketBtn::Price(item, up) => {
                let p = sm::step_price(ask_price(&prices.0, &item), up);
                prices.0.insert(item, p);
            }
            MarketBtn::List(item) => {
                let price = ask_price(&prices.0, &item);
                crate::net::hud::send_reducer(&mut net, |r| r.market_list_scroll_then(item, price, crate::net::hud::reducer_report("market_list", tx.clone(), 0)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ask_price_defaults_to_suggestion_and_remembers_edits() {
        let item = bp::scroll_item("rope");
        let mut m = HashMap::new();
        assert_eq!(ask_price(&m, &item), sm::suggested_price(&item));
        m.insert(item.clone(), 77);
        assert_eq!(ask_price(&m, &item), 77);
    }

    #[test]
    fn subtitles_name_level_and_origin() {
        assert!(scroll_subtitle(&bp::scroll_item("rope")).starts_with("Nv "));
        let gold = bp::all().find(bp::boss_only).unwrap();
        assert!(scroll_subtitle(&bp::scroll_item(gold.id)).contains("chefes de mundo"));
        let iron = bp::all().find(|b| bp::uses(b, idlecore_core::crafting::IRON_INGOT) && !bp::boss_only(b) && b.level() > 6).unwrap();
        assert!(scroll_subtitle(&bp::scroll_item(iron.id)).contains("Deserto"));
        assert_eq!(scroll_subtitle("Wood"), "");
    }
}
