use bevy::prelude::*;
use idlecore_core::tales as tl;
use idlecore_core::crafting as cr;
use idlecore_core::crossing::{self as cx, Stage as SeaStage};
use idlecore_core::folk::{self as fk, Folk};
use idlecore_core::pets as pt;
use idlecore_core::mounts::{self as mt, Mount, MOUNTS};
use idlecore_core::shop::{self as sh, Good};
use spacetimedb_sdk::Table;

use crate::inventory::ItemIcons;
use crate::folk_art::{self, Mood};
use crate::market_ui::{button_with, label, price_pill, row_node};
use crate::net::gen::buy_vehicle_reducer::buy_vehicle;
use crate::net::gen::care_vehicle_reducer::care_vehicle;
use crate::net::gen::accept_tale_reducer::accept_tale;
use crate::net::gen::adopt_pet_reducer::adopt_pet;
use crate::net::gen::finish_tale_reducer::finish_tale;
use crate::net::gen::call_pet_reducer::call_pet;
use crate::net::gen::folk_sell_reducer::folk_sell;
use crate::net::gen::shop_buy_reducer::shop_buy;
use crate::net::gen::PetTableAccess;
use crate::net::gen::PlayerVehicleTableAccess;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};
use crate::ui::theme;
use crate::ui::kit;
use crate::quests::tale::{errand_line, Stage, TaleState};

const BULK: u32 = 5;

#[derive(Component)]
struct ShopList;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
enum ShopBtn {
    Mount(&'static str),
    Care(&'static str),
    Good(&'static str, u32),
    Sell(&'static str, u32),
    Adopt(u8),
    CallPet(bool),
    Go(Tab),
    TakeTale,
    EndTale,
    Sail,
}

#[derive(Component)]
struct Face;

#[derive(Component)]
struct WhoName;

#[derive(Component)]
struct WhoLine;

#[derive(Clone, Debug, PartialEq)]
struct Offer {
    item: &'static str,
    have: u64,
    pays: u64,
    wanted: bool,
}

#[derive(Clone, Copy, PartialEq, Default)]
struct Purse {
    gold: u64,
    level: u32,
    kept: [Option<u32>; MOUNTS.len()],
    pet: Option<(u8, bool)>,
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
            kit::tab_root(),
        ))
        .with_children(|c| {
            c.spawn(Node { column_gap: Val::Px(theme::SPACE_3), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                r.spawn((Face, Node { width: Val::Px(88.0), height: Val::Px(88.0), flex_shrink: 0.0, ..default() }, ImageNode::default()));
                r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_1), flex_grow: 1.0, flex_basis: Val::Px(0.0), ..default() }).with_children(|t| {
                    t.spawn((WhoName, theme::text("", theme::FONT_TITLE, panel::HEAD_TEXT)));
                    t.spawn((
                        Node { padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_2)), align_self: AlignSelf::Start, max_width: Val::Percent(100.0), border_radius: BorderRadius::new(Val::Px(2.0), Val::Px(10.0), Val::Px(10.0), Val::Px(10.0)), ..default() },
                        BackgroundColor(Color::srgb(0.96, 0.87, 0.70)),
                    ))
                    .with_child((WhoLine, label(&panel::ui_font(), String::new(), theme::FONT_BODY, Color::srgb(0.22, 0.12, 0.10))));
                });
            });
            c.spawn((kit::pane_node(1.0), kit::pane_paint())).with_child((
                ShopList,
                panel::scroll_area(),
                Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, align_content: AlignContent::FlexStart, justify_content: JustifyContent::SpaceBetween, ..kit::fill_list() },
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
        cr::BAIT => "Gasta uma por pesca: o peixe raro aparece mais",
        cr::TONIC => "Recupera o fôlego na hora",
        cr::RETURN_SCROLL => "Leva você à última vila que visitou",
        cr::COAL | cr::COPPER_INGOT | cr::IRON_INGOT => "Material de forja",
        idlecore_core::livestock::FEED => "Alimenta galinha, ovelha e vaca",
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
    let about = match idlecore_core::livestock::breed(g.item) {
        Some(b) => format!("Dá {} a cada {} h · coloque perto da sua casa", crate::net::forge::item_label(b.product).to_lowercase(), b.made_secs / 3_600),
        None => about,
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
    let pet = guard.as_ref().zip(net.address.as_ref()).and_then(|(c, a)| c.db.pet().owner().find(a)).map(|p| (p.look, p.out));
    Purse { pet, gold: player.map_or(0, |p| p.gold), level: player.map_or(1, |p| p.level), kept }
}

fn offers(who: Folk, village: u8, now: u64, counts: &std::collections::HashMap<String, u64>) -> Vec<Offer> {
    let known = idlecore_core::fishing::FISH.iter().map(|f| f.name).chain(cr::RECIPES.iter().map(|r| r.name)).chain(idlecore_core::livestock::BREEDS.iter().map(|b| b.product)).chain(idlecore_core::makers::MAKERS.iter().map(|m| m.output).filter(|o| [idlecore_core::makers::HONEY, idlecore_core::makers::CHEESE, idlecore_core::makers::BUTTER, idlecore_core::makers::JELLY, idlecore_core::makers::CLOTH].contains(o)));
    let wanted = who.wanted(village, now);
    let mut all: Vec<Offer> = known
        .filter_map(|item| Some(Offer { item, have: counts.get(item).copied().unwrap_or(0), pays: who.pays(item, village, now)?, wanted: wanted == Some(item) }))
        .filter(|o| o.have > 0 || o.wanted)
        .collect();
    all.sort_by_key(|o| (!o.wanted, std::cmp::Reverse(o.pays)));
    all
}

fn mood_of(who: Folk, chats: usize, sold: bool) -> Mood {
    if sold { Mood::Happy } else if chats % 3 == 2 && who != Folk::Mayor { Mood::Unsure } else { Mood::Calm }
}

fn icon(icons: Option<&ItemIcons>, item: &str) -> impl Bundle {
    let image = icons.and_then(|i| i.by_item.get(item)).cloned();
    let vis = if image.is_some() { Visibility::Inherited } else { Visibility::Hidden };
    (Node { width: Val::Px(26.0), height: Val::Px(26.0), flex_shrink: 0.0, ..default() }, ImageNode { image: image.unwrap_or_default(), ..default() }, vis)
}

fn row(col: &mut ChildSpawnerCommands, icons: Option<&ItemIcons>, item: &str, name: String, line: String, ok: bool, price: Option<u64>, buttons: &[(String, ShopBtn, bool)]) {
    let font = panel::ui_font();
    col.spawn(row_node()).entry::<Node>().and_modify(|mut n| n.width = Val::Percent(49.6)).entity().with_children(|r| {
        r.spawn(kit::well(32.0)).with_children(|w| {
            w.spawn(icon(icons, item));
        });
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
    theme::section_header_in(Node { width: Val::Percent(100.0), margin: UiRect::top(Val::Px(gap)), ..theme::section_header_node() }, text)
}

type Shown = (Purse, bool, (Folk, u8), usize, Vec<Offer>, Option<TaleState>, Option<Crossing>);
type Crossing = (u8, SeaStage, u64);

fn farewell_card(col: &mut ChildSpawnerCommands, who: Folk) {
    col.spawn((
        Node { width: Val::Percent(100.0), margin: UiRect::bottom(Val::Px(theme::SPACE_3)), flex_shrink: 0.0, row_gap: Val::Px(theme::SPACE_2), ..theme::card_node() },
        theme::vgrad(Color::srgba(0.32, 0.24, 0.10, 0.6), Color::srgba(0.18, 0.13, 0.06, 0.6)),
        BorderColor::all(theme::GOLD.with_alpha(0.55)),
    ))
    .with_children(|c| {
        c.spawn(theme::text("Depois de tudo", theme::FONT_TITLE, theme::GOLD_BRIGHT));
        c.spawn(theme::text(tl::farewell(who), theme::FONT_BODY, theme::TEXT_BODY));
    });
}

fn story_card(col: &mut ChildSpawnerCommands, s: &TaleState, who: Folk, level: u32) {
    let (Some(t), Some(stage)) = (s.tale(), s.stage(level)) else { return };
    let (n, of) = t.number();
    col.spawn((
        Node { width: Val::Percent(100.0), margin: UiRect::bottom(Val::Px(theme::SPACE_3)), flex_shrink: 0.0, row_gap: Val::Px(theme::SPACE_2), ..theme::card_node() },
        theme::vgrad(Color::srgba(0.32, 0.24, 0.10, 0.6), Color::srgba(0.18, 0.13, 0.06, 0.6)),
        BorderColor::all(theme::GOLD.with_alpha(0.55)),
    ))
    .with_children(|c| {
        c.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|h| {
            h.spawn((theme::text(t.title, theme::FONT_TITLE, theme::GOLD_BRIGHT), Node { flex_shrink: 1.0, ..default() }));
            h.spawn(theme::text(format!("{} · parte {n} de {of}", t.place), theme::FONT_LABEL, theme::TEXT_MUTED));
        });
        if let Some(bridge) = s.bridge() {
            c.spawn(theme::text(bridge, theme::FONT_LABEL, theme::ARCANE));
        }
        if stage != Stage::TooEarly {
            c.spawn(theme::text(t.ask, theme::FONT_BODY, theme::TEXT_BODY));
        }
        c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_4), ..default() }).with_children(|r| {
            r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: Val::Px(0.0), row_gap: Val::Px(theme::SPACE_1), ..default() }).with_children(|l| {
                let goal = match stage {
                    Stage::TooEarly => format!("A história continua no nível {}", t.min_level()),
                    _ if t.need() > 1 => format!("{} · {}/{}", errand_line(t), if s.accepted { t.have(&s.bag) } else { 0 }, t.need()),
                    _ => errand_line(t),
                };
                l.spawn(theme::text(goal, theme::FONT_LABEL, if stage == Stage::Ready { theme::GOOD } else { theme::TEXT_TITLE }));
                let extra = if t.finale() { " · equipamento raro ou melhor" } else { "" };
                l.spawn(theme::text(format!("Recompensa: {}{extra}", crate::quests::reward_line(&t.reward())), theme::FONT_LABEL, theme::TEXT_GOLD));
            });
            let button = match stage {
                Stage::Offer if who == t.giver => Some(("Aceitar", ShopBtn::TakeTale)),
                Stage::Ready if who == t.ends_at() => Some(("Entregar", ShopBtn::EndTale)),
                _ => None,
            };
            if let Some((text, act)) = button {
                r.spawn(button_with(theme::button_node(), text, act, theme::ButtonKind::Primary, true));
            }
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn rebuild_shop(
    mut commands: Commands,
    state: Res<CommandPanel>,
    net: Res<Net>,
    icons: Option<Res<ItemIcons>>,
    player: Query<&crate::player::ClientPlayer>,
    list: Query<Entity, With<ShopList>>,
    places: Res<crate::places::Places>,
    stock: (Res<crate::inventory::Inventory>, Res<crate::quests::QuestLog>),
    assets: Res<AssetServer>,
    mut face: Query<&mut ImageNode, With<Face>>,
    mut texts: ParamSet<(Query<&mut Text, With<WhoName>>, Query<&mut Text, With<WhoLine>>)>,
    mut shown: Local<Option<Shown>>,
) {
    if !state.is_open(Tab::Shop) {
        *shown = None;
        return;
    }
    let (inventory, log) = stock;
    let purse = read_purse(&net, player.single().ok());
    let (who, village) = places.talk.unwrap_or((Folk::Merchant, 0));
    let offers = offers(who, village, crate::time_ext::now_unix_secs(), &inventory.counts);
    let crossing = log.sea.filter(|_| who == Folk::Fisher).map(|(v, s)| (v, s, inventory.counts.get(cx::FARE_ITEM).copied().unwrap_or(0)));
    let now = (purse, icons.is_some(), (who, village), places.chats, offers.clone(), log.tale, crossing);
    if shown.as_ref() == Some(&now) {
        return;
    }
    let sold = shown.as_ref().is_some_and(|s| s.2 == now.2 && s.0.gold != purse.gold);
    if let Ok(mut f) = face.single_mut() {
        f.image = assets.load(folk_art::portrait(who, village));
        f.rect = Some(folk_art::face(mood_of(who, places.chats, sold)));
    }
    if let Ok(mut t) = texts.p0().single_mut() {
        t.0 = format!("{} · {}", who.name(village), who.title());
    }
    if let Ok(mut t) = texts.p1().single_mut() {
        t.0 = who.lines()[places.chats % 3].to_string();
    }
    *shown = Some(now);
    let Ok(list) = list.single() else { return };
    let icons = icons.as_deref();
    commands.entity(list).despawn_children();
    commands.entity(list).with_children(|col| {
        if log.tale.is_some_and(|s| tl::over(s.step)) {
            farewell_card(col, who);
        }
        if let Some(s) = log.tale.filter(|s| s.part_of(who)) {
            story_card(col, &s, who, purse.level);
        }
        let mut first = true;
        let mut head = |col: &mut ChildSpawnerCommands, title: &'static str| {
            col.spawn(heading(title, first));
            first = false;
        };
        for (text, line, tab) in errands(who) {
            row(col, icons, crate::ui::mobile::picture(*tab), text.to_string(), line.to_string(), true, None, &[("Abrir".to_string(), ShopBtn::Go(*tab), true)]);
        }
        if who == Folk::Fisher {
            head(col, "Travessia");
            let (name, line, button) = crossing_line(crossing);
            row(col, icons, mt::BOAT, name, line, button.as_ref().is_none_or(|b| b.2), None, button.as_slice());
        }
        if !offers.is_empty() {
            head(col, "Compra de você");
        }
        for o in &offers {
            let line = if o.wanted { format!("Pedido do dia: paga o dobro · você tem {}", o.have) } else { format!("Você tem {}", o.have) };
            let all = o.have.min(u64::from(fk::SELL_MAX)) as u32;
            let mut buttons = vec![("Vender".to_string(), ShopBtn::Sell(o.item, 1), o.have > 0)];
            if all > 1 {
                buttons.push((format!("×{all}"), ShopBtn::Sell(o.item, all), true));
            }
            row(col, icons, o.item, crate::net::forge::item_label(o.item).to_string(), line, true, Some(o.pays), &buttons);
        }
        if who == Folk::Merchant {
            head(col, "Montarias");
            for (m, kept) in MOUNTS.iter().zip(purse.kept) {
                let (line, act) = mount_line(m, kept, &purse);
                let ok = act.is_none_or(|a| a.2);
                let buttons: Vec<_> = act.iter().map(|(b, _, on)| (if matches!(b, ShopBtn::Care(_)) { "Cuidar" } else { "Comprar" }.to_string(), *b, *on)).collect();
                row(col, icons, m.name, m.label.to_string(), line, ok, act.map(|a| a.1), &buttons);
            }
        }
        let decor: &[Good] = if who == Folk::Merchant { sh::DECOR } else { &[] };
        for (title, goods) in [("Vende para você", who.goods()), ("Decoração rara", decor)] {
            if goods.is_empty() {
                continue;
            }
            head(col, title);
            for g in goods {
                let (line, ok) = good_line(g, &purse);
                let name = crate::net::forge::item_label(g.item);
                let name = if g.qty > 1 { format!("{name} ×{}", g.qty) } else { name.to_string() };
                let mut buttons = vec![("Comprar".to_string(), ShopBtn::Good(g.item, 1), ok)];
                if sh::decor(g.item).is_none() && idlecore_core::livestock::breed(g.item).is_none() {
                    buttons.push((format!("×{BULK}"), ShopBtn::Good(g.item, BULK), g.refusal(BULK, purse.level, purse.gold).is_none()));
                }
                row(col, icons, g.item, name, line, ok, Some(g.price), &buttons);
            }
        }
        if who == Folk::Farmer {
            head(col, "Bicho de estimação");
            for l in &pt::LOOKS {
                let (line, price, button) = pet_line(l, &purse);
                row(col, icons, &crate::food_art::pet_icon(l.id), format!("{} · {}", l.name, l.label), line, true, price, &[button]);
            }
        }
        if !matches!(who, Folk::Merchant | Folk::Farmer) {
            head(col, "Quem mais mora aqui");
            for f in fk::ALL.into_iter().filter(|f| *f != who) {
                let (item, does) = trade_of(f);
                row(col, icons, item, format!("{} · {}", f.name(village), f.title()), does.to_string(), true, None, &[]);
            }
        }
    });
}

fn crossing_line(c: Option<Crossing>) -> (String, String, Option<(String, ShopBtn, bool)>) {
    let Some((v, stage, ropes)) = c.and_then(|(id, s, n)| Some((idlecore_core::villages::get(id)?, s, n))) else {
        return ("Barco do Pescador".to_string(), "Você já conhece todas as vilas".to_string(), None);
    };
    let paid = stage != SeaStage::Fare;
    let line = if paid { "Passagem já paga · deixa você perto da vila".to_string() } else { format!("Deixa você perto da vila · custa {} cordas (você tem {ropes})", cx::FARE) };
    (format!("Barco para {}", v.name), line, Some(("Embarcar".to_string(), ShopBtn::Sail, paid || ropes >= cx::FARE)))
}

pub fn trade_of(who: Folk) -> (&'static str, &'static str) {
    match who {
        Folk::Merchant => (cr::ROPE, "Montarias, flechas e decoração rara"),
        Folk::Smith => (cr::IRON_INGOT, "Metais e aprimoramento de equipamento"),
        Folk::Fisher => (cr::FISHING_ROD, "Varas e iscas, compra peixes"),
        Folk::Cook => ("Bread", "Compra os pratos que você cozinha"),
        Folk::Witch => (cr::POTION, "Poções e tônicos"),
        Folk::Farmer => (idlecore_core::livestock::EGG, "Sementes, animais e companheiros"),
        Folk::Mayor => (cr::GOLD_INGOT, "A história, missões e obras da vila"),
    }
}

fn errands(who: Folk) -> &'static [(&'static str, &'static str, Tab)] {
    match who {
        Folk::Smith => &[("Aprimorar equipamento", "10% mais barato enquanto você estiver aqui", Tab::Inventory)],
        Folk::Mayor => &[("Missões", "Sua história e as tarefas do dia", Tab::Journal), ("Obras da vila", "Doe materiais e ouro para a vila crescer", Tab::World)],
        _ => &[],
    }
}

fn pet_line(l: &pt::Look, purse: &Purse) -> (String, Option<u64>, (String, ShopBtn, bool)) {
    match purse.pet {
        Some((look, true)) if look == l.id => ("Está com você e busca itens caídos".to_string(), None, ("Descansar".to_string(), ShopBtn::CallPet(false), true)),
        Some((look, false)) if look == l.id => ("Está descansando em casa".to_string(), None, ("Chamar".to_string(), ShopBtn::CallPet(true), true)),
        Some(_) => ("Fica no lugar do seu companheiro atual".to_string(), Some(pt::PRICE), ("Trocar".to_string(), ShopBtn::Adopt(l.id), purse.gold >= pt::PRICE)),
        None => ("Segue você e busca itens caídos".to_string(), Some(pt::PRICE), ("Adotar".to_string(), ShopBtn::Adopt(l.id), purse.gold >= pt::PRICE)),
    }
}

fn shop_buttons(q: Query<(&Interaction, &ShopBtn), Changed<Interaction>>, mut net: ResMut<Net>, mut panel: ResMut<CommandPanel>) {
    for (_, btn) in q.iter().filter(|(i, _)| **i == Interaction::Pressed) {
        let tx = net.sender();
        match *btn {
            ShopBtn::Mount(name) => send_reducer(&mut net, |r| r.buy_vehicle_then(name.to_string(), reducer_report("market_buy", tx, 0))),
            ShopBtn::Care(name) => send_reducer(&mut net, |r| r.care_vehicle_then(name.to_string(), reducer_report("market_buy", tx, 0))),
            ShopBtn::Good(item, lots) => send_reducer(&mut net, |r| r.shop_buy_then(item.to_string(), lots, reducer_report("market_buy", tx, 0))),
            ShopBtn::Sell(item, qty) => send_reducer(&mut net, |r| r.folk_sell_then(item.to_string(), qty, reducer_report("folk", tx, 0))),
            ShopBtn::Adopt(id) => {
                let name = pt::get(id).map_or("Mel", |l| l.name).to_string();
                send_reducer(&mut net, |r| r.adopt_pet_then(id, name, reducer_report("folk", tx, 0)))
            }
            ShopBtn::CallPet(out) => send_reducer(&mut net, |r| r.call_pet_then(out, reducer_report("pet", tx, 0))),
            ShopBtn::TakeTale => send_reducer(&mut net, |r| r.accept_tale_then(reducer_report("tale", tx, 0))),
            ShopBtn::EndTale => send_reducer(&mut net, |r| r.finish_tale_then(reducer_report("tale", tx, 0))),
            ShopBtn::Go(tab) => panel.tab = tab,
            ShopBtn::Sail => {
                panel.close();
                crate::places::voyage::sail(&mut net);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fisher_asks_for_ropes_once_and_stops_when_all_is_known() {
        let on = |stage, ropes| crossing_line(Some((1, stage, ropes))).2.unwrap().2;
        assert!(!on(SeaStage::Fare, 2) && on(SeaStage::Fare, 3) && on(SeaStage::Paid, 0));
        assert!(crossing_line(Some((1, SeaStage::Fare, 2))).0.contains("Pouso da Garça"));
        assert!(crossing_line(None).2.is_none());
    }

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
    fn buyers_show_what_you_carry_and_the_order_of_the_day_first() {
        let counts = std::collections::HashMap::from([("Carp".to_string(), 4), ("Tuna".to_string(), 1), ("Bread".to_string(), 9)]);
        let list = offers(Folk::Fisher, 0, 0, &counts);
        assert!(list[0].wanted && list.iter().filter(|o| o.wanted).count() == 1);
        assert!(list.iter().any(|o| o.item == "Carp" && o.have == 4) && list.iter().all(|o| o.item != "Bread"));
        assert!(offers(Folk::Smith, 0, 0, &counts).is_empty());
    }

    #[test]
    fn a_pet_is_adopted_called_and_swapped() {
        let l = &pt::LOOKS[0];
        let with = |pet| pet_line(l, &Purse { gold: 5_000, level: 1, pet, ..default() }).2 .1;
        assert_eq!(with(None), ShopBtn::Adopt(0));
        assert_eq!((with(Some((0, true))), with(Some((0, false))), with(Some((3, true)))), (ShopBtn::CallPet(false), ShopBtn::CallPet(true), ShopBtn::Adopt(0)));
        assert!(!pet_line(l, &Purse::default()).2 .2);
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
