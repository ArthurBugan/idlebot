use std::collections::HashMap;

use bevy::prelude::*;
use idlecore_core::blueprints as bp;
use idlecore_core::gear_market as gm;
use idlecore_core::scroll_market as sm;
use spacetimedb_sdk::Table;

use crate::net::gen::market_buy_scroll_reducer::market_buy_scroll;
use crate::net::gen::market_cancel_scroll_reducer::market_cancel_scroll;
use crate::net::gen::market_list_scroll_reducer::market_list_scroll;
use crate::net::gen::market_buy_gear_reducer::market_buy_gear;
use crate::net::gen::market_cancel_gear_reducer::market_cancel_gear;
use crate::net::gen::market_list_gear_reducer::market_list_gear;
use crate::net::gen::{GearListingTableAccess, GearTableAccess, GearUpgradeTableAccess, ItemLockTableAccess, ScrollListingTableAccess};
use crate::net::plugin::Net;
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};
use crate::ui::{kit, theme};

#[derive(Component)]
struct MarketList;

#[derive(Component)]
struct MineList;

#[derive(Component)]
struct MarketFee;

#[derive(Component, Clone)]
enum MarketBtn {
    Buy(u64),
    Cancel(u64),
    Price(String, bool),
    List(String),
    BuyGear(u64),
    CancelGear(u64),
    GearPrice(u64, u64),
    ListGear(u64, u64),
}

#[derive(Resource, Default)]
struct AskPrices(HashMap<String, u64>);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Piece {
    pub id: u64,
    pub base: String,
    pub name: String,
    pub rarity: u8,
    pub level: u32,
    pub stats: [u32; 4],
    pub plus: u8,
}

#[derive(Clone, PartialEq)]
struct GearOffer {
    piece: Piece,
    seller: String,
    seller_name: String,
    price: u64,
}

pub fn piece_name(p: &Piece) -> String {
    idlecore_core::upgrade::plus_name(&crate::net::forge::gear_label(&p.name), p.plus)
}

pub fn piece_line(p: &Piece) -> String {
    let mut parts = vec![format!("Nv {}", p.level)];
    for (n, what) in p.stats.iter().zip(["dano", "defesa", "vida", "% crítico"]) {
        match (*n, what) {
            (0, _) => {}
            (n, "% crítico") => parts.push(format!("+{n}% crítico")),
            (n, what) => parts.push(format!("+{n} {what}")),
        }
    }
    parts.join(" · ")
}

fn gear_key(id: u64) -> String {
    format!("gear:{id}")
}

fn gear_goods(net: &Net, prices: &HashMap<String, u64>) -> (Vec<GearOffer>, Vec<(Piece, u64)>) {
    let me = net.address.clone().unwrap_or_default();
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return Default::default() };
    let mut offers: Vec<GearOffer> = conn
        .db
        .gear_listing()
        .iter()
        .map(|l| GearOffer {
            piece: Piece { id: l.gear_id, base: l.base, name: l.name, rarity: l.rarity, level: l.item_level, stats: [l.dmg, l.def, l.hp, l.crit_pct], plus: l.upgrade },
            seller_name: crate::social::name_of(conn, &l.seller),
            seller: l.seller,
            price: l.price,
        })
        .collect();
    offers.sort_by(|a, b| a.price.cmp(&b.price).then(a.piece.id.cmp(&b.piece.id)));
    let locked = |id: u64| conn.db.item_lock().iter().any(|l| l.player == me && l.item == gear_key(id));
    let mut mine: Vec<(Piece, u64)> = conn
        .db
        .gear()
        .iter()
        .filter(|g| g.owner == me && !g.equipped && !locked(g.gear_id))
        .map(|g| {
            let plus = conn.db.gear_upgrade().gear_id().find(&g.gear_id).map_or(0, |u| u.level);
            let price = prices.get(&gear_key(g.gear_id)).copied().unwrap_or_else(|| gm::suggested_price(g.item_level, g.rarity, plus));
            (Piece { id: g.gear_id, base: g.base, name: g.name, rarity: g.rarity, level: g.item_level, stats: [g.dmg, g.def, g.hp, g.crit_pct], plus }, price)
        })
        .collect();
    mine.sort_by(|a, b| b.0.rarity.cmp(&a.0.rarity).then(b.0.level.cmp(&a.0.level)).then(a.0.id.cmp(&b.0.id)));
    (offers, mine)
}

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

const FEW_SCROLLS: usize = 3;

fn spawn_market_tab(mut commands: Commands) {
    commands.spawn((Name::new("market_tab"), TabContent(Tab::Market), kit::tab_root())).with_children(|tab| {
        tab.spawn(kit::split_row()).with_children(|row| {
            row.spawn((kit::pane_node(1.35), kit::pane_paint())).with_children(|c| {
                c.spawn((MarketList, kit::fill_column(theme::SPACE_3 - 2.0)));
            });
            row.spawn((kit::pane_node(1.0), kit::pane_paint())).with_children(|c| {
                c.spawn((MineList, kit::fill_column(theme::SPACE_3 - 2.0)));
                c.spawn((MarketFee, theme::text("", theme::FONT_LABEL, panel::GOLD_TEXT)));
            });
        });
    });
}

#[derive(Clone, Debug, PartialEq)]
pub struct Guide {
    pub art: &'static str,
    pub known: bool,
    pub count: usize,
    pub name: String,
    pub line: String,
    pub price: u64,
}

pub fn guide(known: &std::collections::HashSet<String>) -> Vec<Guide> {
    let mut all: Vec<_> = crate::net::forge::blueprints().iter().filter(|b| sm::tradeable(&bp::scroll_item(b.id))).collect();
    all.sort_by_key(|b| (!known.contains(b.id), b.level(), b.id));
    let mut rows: Vec<Guide> = Vec::new();
    for b in all {
        let item = bp::scroll_item(b.id);
        let (line, price) = (scroll_subtitle(&item), sm::suggested_price(&item));
        let mine = known.contains(b.id);
        if let Some(same) = rows.iter_mut().find(|r| !mine && !r.known && r.line == line && r.price == price) {
            same.count += 1;
            continue;
        }
        let name = if mine { b.label.to_string() } else { String::new() };
        rows.push(Guide { art: crate::net::forge::output_name(b), known: mine, count: 1, name, line, price });
    }
    for r in rows.iter_mut().filter(|r| !r.known) {
        r.name = if r.count == 1 { "1 receita a descobrir".to_string() } else { format!("{} receitas a descobrir", r.count) };
    }
    rows
}

fn market_key(keys: Res<ButtonInput<KeyCode>>, mut panel: ResMut<CommandPanel>, net: Res<Net>) {
    if net.address.is_some() && keys.just_pressed(KeyCode::KeyK) {
        panel::on_key(&mut panel, Tab::Market);
    }
}

fn show_fee(themes: Res<crate::themes::Themes>, mut q: Query<&mut Text, With<MarketFee>>) {
    for mut t in &mut q {
        t.set_if_neq(Text(format!("Você define o preço. Taxa de {}% sobre a venda.", themes.market_fee_pct())));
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

fn button(text: &str, btn: MarketBtn, kind: theme::ButtonKind, on: bool) -> impl Bundle {
    button_with(theme::button_node(), text, btn, kind, on)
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
            flex_shrink: 0.0,
            ..theme::card_node()
        },
        theme::card_paint(),
    )
}

type Shown = (Vec<Offer>, Vec<(String, u64, u64)>, usize, bool, Vec<GearOffer>, Vec<(Piece, u64)>, bool);

fn at_board(net: &Net, me: &str) -> bool {
    use crate::net::gen::PlayerTableAccess;
    let guard = net.conn.lock().unwrap();
    let row = guard.as_ref().and_then(|c| c.db.player().address().find(&me.to_string()));
    row.is_some_and(|p| sm::at_board(p.position_x, p.position_y))
}

fn walk_notice(col: &mut ChildSpawnerCommands) {
    col.spawn((Node { flex_shrink: 0.0, ..theme::card_node() }, theme::card_paint())).with_children(|c| {
        c.spawn(theme::text(format!("{}.", sm::TOO_FAR), theme::FONT_LABEL, theme::TEXT_GOLD));
    });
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
    own: Query<Entity, With<MineList>>,
    (view, icons): (Res<crate::net::forge::CraftView>, Option<Res<crate::inventory::ItemIcons>>),
    time: Res<Time>,
    mut tick: Local<f32>,
    mut shown: Local<Option<Shown>>,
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
    let (gear_offers, my_gear) = gear_goods(&net, &prices.0);
    let here = at_board(&net, &me);
    let sig = (offers.clone(), mine.clone(), view.recipes.len(), icons.is_some(), gear_offers.clone(), my_gear.clone(), here);
    if shown.as_ref() == Some(&sig) {
        return;
    }
    *shown = Some(sig);
    let (Ok(list), Ok(own)) = (list.single(), own.single()) else { return };
    let font = panel::ui_font();
    let icons = icons.as_deref();
    let picture = |r: &mut ChildSpawnerCommands, item: &str| {
        r.spawn(kit::well(34.0)).with_children(|w| kit::icon(w, icons, item, 24.0, true));
    };
    let words = |r: &mut ChildSpawnerCommands, head: String, line: String| {
        r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), ..default() }).with_children(|t| {
            t.spawn(theme::text(head, theme::FONT_BODY, panel::HEAD_TEXT));
            t.spawn(theme::text(line, theme::FONT_CAPTION, panel::MUTED_TEXT));
        });
    };
    let named = |r: &mut ChildSpawnerCommands, p: &Piece, line: String| {
        r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), ..default() }).with_children(|t| {
            t.spawn(theme::text(piece_name(p), theme::FONT_BODY, crate::net::loot::rarity_color(p.rarity, 1.0)));
            t.spawn(theme::text(line, theme::FONT_CAPTION, panel::MUTED_TEXT));
        });
    };
    let total = offers.len() + gear_offers.len();
    commands.entity(list).despawn_children().with_children(|col| {
        col.spawn(kit::title(if total == 0 { "À venda".to_string() } else { format!("À venda · {total}") }));
        if !here {
            walk_notice(col);
        }
        if total == 0 {
            kit::empty_state(col, icons, idlecore_core::crafting::GOLD_INGOT, "Nada à venda agora", "Anuncie pergaminhos e equipamentos ao lado. Os preços abaixo ajudam a escolher o valor.");
        } else {
            col.spawn((panel::scroll_area(), kit::scroll_list())).with_children(|col| {
                for o in &gear_offers {
                    col.spawn(row_node()).with_children(|r| {
                        picture(r, &o.piece.base);
                        named(r, &o.piece, format!("{} · por {}", piece_line(&o.piece), o.seller_name));
                        r.spawn(price_pill(&font, o.price));
                        if o.seller == me {
                            r.spawn(button("Cancelar", MarketBtn::CancelGear(o.piece.id), theme::ButtonKind::Danger, here));
                        } else {
                            r.spawn(button("Comprar", MarketBtn::BuyGear(o.piece.id), theme::ButtonKind::Primary, here));
                        }
                    });
                }
                for o in &offers {
                    col.spawn(row_node()).with_children(|r| {
                        picture(r, &o.item);
                        words(r, crate::net::forge::display_label(&o.item), format!("{} · por {}", scroll_subtitle(&o.item), o.seller_name));
                        r.spawn(price_pill(&font, o.price));
                        if o.seller == me {
                            r.spawn(button("Cancelar", MarketBtn::Cancel(o.id), theme::ButtonKind::Danger, here));
                        } else {
                            r.spawn(button("Comprar", MarketBtn::Buy(o.id), theme::ButtonKind::Primary, here));
                        }
                    });
                }
            });
        }
        col.spawn(kit::title("Guia de preços"));
        col.spawn((panel::scroll_area(), kit::scroll_list())).with_children(|col| {
            for g in guide(&view.recipes) {
                col.spawn(row_node()).with_children(|r| {
                    r.spawn(kit::well(34.0)).with_children(|w| kit::icon(w, icons, g.art, 24.0, g.known));
                    words(r, g.name, g.line);
                    r.spawn(price_pill(&font, g.price));
                });
            }
        });
    });
    commands.entity(own).despawn_children().with_children(|col| {
        if !my_gear.is_empty() {
            col.spawn(kit::title(format!("Seus equipamentos · {}", my_gear.len())));
            col.spawn((panel::scroll_area(), kit::scroll_list())).with_children(|col| {
                for (p, price) in &my_gear {
                    col.spawn((Node { flex_shrink: 0.0, row_gap: Val::Px(theme::SPACE_3 - 2.0), ..theme::card_node() }, theme::card_paint())).with_children(|c| {
                        c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|r| {
                            picture(r, &p.base);
                            named(r, p, piece_line(p));
                        });
                        c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_2 + 2.0), ..default() }).with_children(|r| {
                            r.spawn(step_button("-", MarketBtn::GearPrice(p.id, gm::step(*price, false))));
                            r.spawn(price_pill(&font, *price));
                            r.spawn(step_button("+", MarketBtn::GearPrice(p.id, gm::step(*price, true))));
                            r.spawn((theme::text(format!("Você recebe {}", sm::seller_gets(*price, themes.market_fee_pct())), theme::FONT_CAPTION, panel::MUTED_TEXT), Node { flex_grow: 1.0, ..default() }));
                            r.spawn(button("Anunciar", MarketBtn::ListGear(p.id, *price), theme::ButtonKind::Primary, here));
                        });
                    });
                }
            });
        }
        col.spawn(kit::title(if mine.is_empty() { "Seus pergaminhos".to_string() } else { format!("Seus pergaminhos · {}", mine.len()) }));
        if mine.is_empty() {
            col.spawn(theme::text("Você ainda não tem nenhum. Há quatro jeitos de conseguir:", theme::FONT_LABEL, panel::BODY_TEXT));
        }
        let ways = [
                ("Bone", "Derrote monstros".to_string(), format!("{}% de chance em cada um da região certa.", bp::MOB_SCROLL_PCT)),
                ("Iron Sword", "Procure elites".to_string(), format!("{}% de chance em cada elite.", bp::ELITE_SCROLL_PCT)),
                (crate::food_art::ARCANE_ICON, "Vença chefes de mundo".to_string(), "Só eles soltam os pergaminhos mais raros.".to_string()),
                (crate::food_art::SCROLL_ICON, "Copie uma receita sua".to_string(), crate::settings::hint("Em Receitas [G], quanto melhor a receita, mais materiais custa.")),
            ];
        col.spawn((panel::scroll_area(), kit::scroll_list())).with_children(|col| {
            for (item, n, price) in &mine {
                col.spawn((Node { flex_shrink: 0.0, row_gap: Val::Px(theme::SPACE_3 - 2.0), ..theme::card_node() }, theme::card_paint())).with_children(|c| {
                    c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|r| {
                        picture(r, item);
                        words(r, format!("{} ×{n}", crate::net::forge::display_label(item)), scroll_subtitle(item));
                    });
                    c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_2 + 2.0), ..default() }).with_children(|r| {
                        r.spawn(step_button("-", MarketBtn::Price(item.clone(), false)));
                        r.spawn(price_pill(&font, *price));
                        r.spawn(step_button("+", MarketBtn::Price(item.clone(), true)));
                        r.spawn((theme::text(format!("Você recebe {}", sm::seller_gets(*price, themes.market_fee_pct())), theme::FONT_CAPTION, panel::MUTED_TEXT), Node { flex_grow: 1.0, ..default() }));
                        r.spawn(button("Anunciar", MarketBtn::List(item.clone()), theme::ButtonKind::Primary, here));
                    });
                });
            }
            if mine.len() <= FEW_SCROLLS {
                if !mine.is_empty() {
                    col.spawn(kit::title("Como conseguir mais"));
                }
                for (item, head, line) in ways {
                    col.spawn((Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_4), flex_grow: 1.0, flex_shrink: 0.0, max_height: Val::Px(110.0), ..theme::card_node() }, theme::card_paint())).with_children(|r| {
                        r.spawn(kit::well(38.0)).with_children(|w| kit::icon(w, icons, item, 26.0, true));
                        words(r, head, line);
                    });
                }
            }
        });
    });
}

#[allow(clippy::type_complexity)]
fn market_buttons(
    q: Query<(&Interaction, &MarketBtn, &theme::ThemedButton), Changed<Interaction>>,
    mut net: ResMut<Net>,
    mut prices: ResMut<AskPrices>,
) {
    for (i, btn, look) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        if !look.enabled {
            crate::audio::emit(crate::audio::Cue::UiError, 0.3);
            net.push(crate::net::plugin::NetEvent::Notice(sm::TOO_FAR.to_string()));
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
            MarketBtn::BuyGear(id) => crate::net::hud::send_reducer(&mut net, |r| r.market_buy_gear_then(id, crate::net::hud::reducer_report("market_buy", tx.clone(), 0))),
            MarketBtn::CancelGear(id) => crate::net::hud::send_reducer(&mut net, |r| r.market_cancel_gear_then(id, crate::net::hud::reducer_report("market_cancel", tx.clone(), 0))),
            MarketBtn::GearPrice(id, price) => {
                prices.0.insert(gear_key(id), price);
            }
            MarketBtn::ListGear(id, price) => crate::net::hud::send_reducer(&mut net, |r| r.market_list_gear_then(id, price, crate::net::hud::reducer_report("market_list", tx.clone(), 0))),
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
    fn gear_for_sale_shows_its_portuguese_name_and_only_real_stats() {
        let p = Piece { base: "Iron Sword".into(), name: "Iron Sword of the Fox".into(), level: 12, stats: [8, 0, 0, 3], plus: 2, ..default() };
        assert!(piece_name(&p).contains("Espada de ferro da Raposa") && piece_name(&p).contains("+2"));
        assert_eq!(piece_line(&p), "Nv 12 · +8 dano · +3% crítico");
    }

    #[test]
    fn ask_price_defaults_to_suggestion_and_remembers_edits() {
        let item = bp::scroll_item("rope");
        let mut m = HashMap::new();
        assert_eq!(ask_price(&m, &item), sm::suggested_price(&item));
        m.insert(item.clone(), 77);
        assert_eq!(ask_price(&m, &item), 77);
    }

    #[test]
    fn the_price_guide_hides_names_you_do_not_know() {
        let list = guide(&["rope".to_string()].into());
        assert!(list[0].known && list[1..].iter().all(|g| !g.known && g.name.contains("a descobrir")));
        let all = crate::net::forge::blueprints().iter().filter(|b| sm::tradeable(&bp::scroll_item(b.id))).count();
        assert_eq!(list.iter().map(|g| g.count).sum::<usize>(), all);
        assert!(list.iter().all(|g| g.price >= sm::MIN_PRICE && !g.line.is_empty()));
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
