use std::collections::HashMap;

use bevy::prelude::*;
use idlecore_core::blueprints as bp;
use idlecore_core::scroll_market as sm;
use spacetimedb_sdk::Table;

use crate::net::gen::market_buy_scroll_reducer::market_buy_scroll;
use crate::net::gen::market_cancel_scroll_reducer::market_cancel_scroll;
use crate::net::gen::market_list_scroll_reducer::market_list_scroll;
use crate::net::gen::ScrollListingTableAccess;
use crate::net::plugin::Net;
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};
use crate::ui::theme;

#[derive(Component)]
struct MarketList;

#[derive(Component)]
struct MarketFee;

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
    seller_name: String,
    price: u64,
}

pub struct MarketUiPlugin;

impl Plugin for MarketUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AskPrices>()
            .add_systems(Startup, spawn_market_tab)
            .add_systems(Update, (market_key, rebuild_market, market_buttons, show_fee));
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
    commands
        .spawn((
            Name::new("market_tab"),
            TabContent(Tab::Market),
            Node {
                width: Val::Px(452.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(theme::SPACE_2),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|c| {
            c.spawn(theme::text("Mercado de pergaminhos", theme::FONT_TITLE, panel::HEAD_TEXT));
            c.spawn((MarketFee, theme::text("", theme::FONT_LABEL, panel::MUTED_TEXT)));
            c.spawn((
                MarketList,
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(theme::SPACE_2 + 1.0),
                    max_height: Val::Vh(panel::list_height(50.0)),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                panel::scroll_area(),
            ));
        });
}

fn market_key(keys: Res<ButtonInput<KeyCode>>, mut panel: ResMut<CommandPanel>, net: Res<Net>) {
    if net.address.is_some() && keys.just_pressed(KeyCode::KeyK) {
        panel::on_key(&mut panel, Tab::Market);
    }
}

fn show_fee(themes: Res<crate::themes::Themes>, mut q: Query<&mut Text, With<MarketFee>>) {
    for mut t in &mut q {
        t.set_if_neq(Text(format!("Os jogadores definem o preço. Taxa de {}% sobre a venda.", themes.market_fee_pct())));
    }
}

fn offers(net: &Net) -> Vec<Offer> {
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return Vec::new() };
    let mut out: Vec<Offer> = conn
        .db
        .scroll_listing()
        .iter()
        .map(|l| Offer { id: l.listing_id, item: l.item, seller_name: crate::social::name_of(conn, &l.seller), seller: l.seller, price: l.price })
        .collect();
    out.sort_by(|a, b| a.price.cmp(&b.price).then(a.id.cmp(&b.id)));
    out
}

fn empty_note(font: &Handle<Font>, s: &str) -> impl Bundle {
    (
        Node { padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_3)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)), justify_content: JustifyContent::Center, ..default() },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.18)),
        BorderColor::all(theme::GOLD.with_alpha(0.12)),
        children![(label(font, s.to_string(), theme::FONT_LABEL, panel::MUTED_TEXT), TextLayout::justify(Justify::Center))],
    )
}

pub(crate) fn label(font: &Handle<Font>, s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(s.into()), TextFont { font: font.clone().into(), font_size: size.into(), ..default() }, TextColor(color))
}

pub(crate) fn button_with<B: Component>(node: Node, text: &str, btn: B, kind: theme::ButtonKind, on: bool) -> impl Bundle {
    (
        Interaction::default(),
        btn,
        node,
        theme::button_paint(kind, on),
        children![theme::button_label(text.to_string(), kind, on)],
    )
}

fn button(text: &str, btn: MarketBtn, kind: theme::ButtonKind) -> impl Bundle {
    button_with(theme::button_node(), text, btn, kind, true)
}

fn step_button(text: &str, btn: MarketBtn) -> impl Bundle {
    button_with(Node { width: Val::Px(24.0), padding: UiRect::ZERO, ..theme::button_node() }, text, btn, theme::ButtonKind::Secondary, true)
}

pub(crate) fn price_pill(font: &Handle<Font>, price: u64) -> impl Bundle {
    (
        Node {
            min_width: Val::Px(58.0),
            height: Val::Px(22.0),
            padding: UiRect::horizontal(Val::Px(theme::SPACE_3)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(11.0)),
            ..default()
        },
        theme::vgrad(Color::srgba(0.0, 0.0, 0.0, 0.5), Color::srgba(0.12, 0.09, 0.05, 0.5)),
        BorderColor::all(theme::GOLD.with_alpha(0.35)),
        children![(label(font, format!("{price} ouro"), theme::FONT_BODY, panel::GOLD_TEXT), theme::shadow())],
    )
}

pub(crate) fn row_node() -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(theme::SPACE_3),
            ..theme::card_node()
        },
        theme::card_paint(),
    )
}

#[allow(clippy::too_many_arguments)]
fn rebuild_market(
    mut commands: Commands,
    panel_state: Res<CommandPanel>,
    net: Res<Net>,
    inv: Res<crate::inventory::Inventory>,
    prices: Res<AskPrices>,
    themes: Res<crate::themes::Themes>,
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
        col.spawn(theme::section_header("À venda"));
        if offers.is_empty() {
            col.spawn(empty_note(&font, "Nenhum pergaminho à venda agora."));
        }
        for o in &offers {
            col.spawn(row_node()).with_children(|r| {
                r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, ..default() }).with_children(|t| {
                    t.spawn(label(&font, crate::net::forge::display_label(&o.item), theme::FONT_BODY, panel::HEAD_TEXT));
                    t.spawn(label(&font, format!("{} · por {}", scroll_subtitle(&o.item), o.seller_name), 11.0, panel::MUTED_TEXT));
                });
                r.spawn(price_pill(&font, o.price));
                if o.seller == me {
                    r.spawn(button("Cancelar", MarketBtn::Cancel(o.id), theme::ButtonKind::Danger));
                } else {
                    r.spawn(button("Comprar", MarketBtn::Buy(o.id), theme::ButtonKind::Primary));
                }
            });
        }
        col.spawn(theme::section_header_in(Node { margin: UiRect::top(Val::Px(theme::SPACE_3)), ..theme::section_header_node() }, "Seus pergaminhos"));
        if mine.is_empty() {
            col.spawn(empty_note(&font, "Você não tem pergaminhos. Eles caem de monstros, elites e chefes de mundo."));
        }
        for (item, n, price) in &mine {
            col.spawn(row_node()).with_children(|r| {
                r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, ..default() }).with_children(|t| {
                    t.spawn(label(&font, format!("{} ×{n}", crate::net::forge::display_label(item)), theme::FONT_BODY, panel::HEAD_TEXT));
                    t.spawn(label(&font, format!("{} · você recebe {}", scroll_subtitle(item), sm::seller_gets(*price, themes.market_fee_pct())), 11.0, panel::MUTED_TEXT));
                });
                r.spawn(step_button("-", MarketBtn::Price(item.clone(), false)));
                r.spawn(price_pill(&font, *price));
                r.spawn(step_button("+", MarketBtn::Price(item.clone(), true)));
                r.spawn(button("Anunciar", MarketBtn::List(item.clone()), theme::ButtonKind::Primary));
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
