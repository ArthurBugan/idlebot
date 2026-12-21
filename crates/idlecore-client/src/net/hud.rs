use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use crate::player::ClientPlayer;
use spacetimedb_sdk::Table;
use super::gen::*;
use super::plugin::{Net, NetEvent, NetStatus};
use crate::time_ext::Instant;

#[derive(Debug, Clone, Copy, Component)]
enum HudAction {
    Connect,
    Harvest,
    Clean,
    PlantTree,
    ClaimIdle,
    BuyBicycle,
    EquipBicycle,
    Teleport,
    EditName,
    AvatarNext,
    ForceWave,
}

#[derive(Resource, Default)]
pub struct NameEdit {
    pub editing: bool,
    pub buffer: String,
}

const TEXT_COLOR: Color = Color::srgb(0.9, 0.95, 1.0);
const BUTTON_COLOR: Color = Color::srgb(0.15, 0.3, 0.55);
const BUTTON_HOVER_COLOR: Color = Color::srgb(0.22, 0.42, 0.75);
const BUTTON_PRESSED_COLOR: Color = Color::srgb(0.08, 0.18, 0.35);

pub struct NetHudPlugin;

#[derive(Resource)]
pub(crate) struct HudThrottle {
    last: Instant,
}

impl Default for HudThrottle {
    fn default() -> Self {
        Self { last: Instant::now() }
    }
}

const HUD_REFRESH_INTERVAL: std::time::Duration = std::time::Duration::from_millis(200);

impl Plugin for NetHudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NameEdit>()
            .init_resource::<super::plugin::ServerLatency>()
            .init_resource::<HudThrottle>()
            .add_systems(Startup, spawn_hud)
            .add_systems(
                Update,
                (
                    update_hud_text,
                    hud_buttons,
                    hud_button_tint,
                    scroll_log_box,
                    name_input,
                    cycle_character_keyboard,
                ),
            );
    }
}

#[derive(Component)]
pub(super) struct DebugHudRoot;

#[derive(Resource, Default)]
pub(super) struct DebugHudVisible(pub(super) bool);

#[derive(Component)]
struct HudStatusText;

#[derive(Component)]
struct HudStatsText;

#[derive(Component)]
struct HudLogText;

#[derive(Component)]
struct HudLogBox;

#[derive(Default)]
struct LogScroll {
    held_until: f64,
}

#[derive(Component)]
struct HudButton;

fn spawn_hud(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: bevy::text::FontSource = crate::ui::panel::ui_font().into();
    commands.insert_resource(DebugHudVisible(false));
    let mut root = commands.spawn((
        Name::new("debug-hud"),
        DebugHudRoot,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(20.0),
            bottom: Val::Px(20.0),
            width: Val::Px(240.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(Val::Px(10.0)),
            row_gap: Val::Px(4.0),
            border: UiRect::all(Val::Px(1.5)),
            border_radius: BorderRadius::all(Val::Px(9.0)),
            display: Display::None,
            ..default()
        },
        BackgroundColor(Color::srgba(0.15, 0.10, 0.08, 0.85)),
        BorderColor::all(Color::srgb(0.66, 0.48, 0.28)),
    ));
    root.with_children(|parent| {
        parent.spawn(((
            Text::new("DEBUG (F1 to hide)"),
            TextFont {
                font: font.clone(),
                font_size: FontSize::Px(14.0),
                ..default()
            },
            TextColor(Color::srgb(0.45, 0.82, 1.0)),
            TextShadow {
                color: Color::BLACK,
                offset: Vec2::new(1.0, 1.0),
            },
        ),));
        parent.spawn((
            Text::new("Connecting..."),
            TextFont {
                font: font.clone(),
                font_size: FontSize::Px(13.0),
                ..default()
            },
            TextColor(TEXT_COLOR),
            TextShadow {
                color: Color::BLACK,
                offset: Vec2::new(1.0, 1.0),
            },
            HudStatusText,
        ));
        parent.spawn((
            Text::new(""),
            TextFont {
                font: font.clone(),
                font_size: FontSize::Px(13.0),
                ..default()
            },
            TextColor(TEXT_COLOR),
            TextShadow {
                color: Color::BLACK,
                offset: Vec2::new(1.0, 1.0),
            },
            HudStatsText,
        ));
        for (label, action) in [
            ("Connect & Login", HudAction::Connect),
            ("Harvest (15G)", HudAction::Harvest),
            ("Clean (20G)", HudAction::Clean),
            ("Plant Tree (seed)", HudAction::PlantTree),
            ("Claim Idle Gains", HudAction::ClaimIdle),
            ("Buy Horse (100G)", HudAction::BuyBicycle),
            ("Mount Horse", HudAction::EquipBicycle),
            ("Teleport (hex)", HudAction::Teleport),
            ("Edit Name", HudAction::EditName),
            ("Avatar -> Next", HudAction::AvatarNext),
            ("Force Raid Wave", HudAction::ForceWave),
        ] {
            parent
                .spawn((
                    Name::new(format!("debug-btn-{label}")),
                    Button,
                    Interaction::default(),
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(24.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(5.0)),
                        ..default()
                    },
                    BackgroundColor(BUTTON_COLOR),
                    BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                    action,
                    HudButton,
                ))
                .with_child((
                    Text::new(label),
                    TextFont {
                        font: font.clone(),
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(TEXT_COLOR),
                    TextShadow {
                        color: Color::BLACK,
                        offset: Vec2::new(1.0, 1.0),
                    },
                ));
        }
        parent.spawn((
            Text::new("Histórico"),
            TextFont { font: font.clone(), font_size: FontSize::Px(13.0), ..default() },
            TextColor(Color::srgb(0.45, 0.82, 1.0)),
            Node { align_self: AlignSelf::Start, margin: UiRect::top(Val::Px(4.0)), ..default() },
        ));
        parent
            .spawn((
                HudLogBox,
                crate::plugins::camera::WheelBlocker,
                Interaction::default(),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(150.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(5.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(5.0)),
                    overflow: Overflow { x: OverflowAxis::Clip, y: OverflowAxis::Scroll },
                    ..default()
                },
                ScrollPosition::default(),
                BackgroundColor(Color::srgba(0.0, 0.02, 0.06, 0.7)),
                BorderColor::all(Color::srgba(0.3, 0.55, 0.7, 0.5)),
            ))
            .with_child((
                Text::new(""),
                TextFont { font_size: 12.0.into(), ..default() },
                TextColor(Color::srgba(0.75, 0.82, 0.9, 0.95)),
                HudLogText,
            ));
    });
}

fn hud_button_tint(
    interactions: Query<(&Interaction, &mut BackgroundColor), (With<HudButton>, Changed<Interaction>)>,
) {
    for (interaction, mut bg) in interactions {
        **bg = match interaction {
            Interaction::Pressed => BUTTON_PRESSED_COLOR,
            Interaction::Hovered => BUTTON_HOVER_COLOR,
            Interaction::None => BUTTON_COLOR,
        };
    }
}

fn update_hud_text(
    mut throttle: ResMut<HudThrottle>,
    net: Res<Net>,
    minimap_state: Res<crate::minimap::MinimapState>,
    latency: Res<super::plugin::ServerLatency>,
    player: Option<Query<&ClientPlayer>>,
    mut status_q: Query<&mut Text, (With<HudStatusText>, Without<HudStatsText>, Without<HudLogText>)>,
    mut stats_q: Query<&mut Text, (With<HudStatsText>, Without<HudStatusText>, Without<HudLogText>)>,
    mut log_q: Query<&mut Text, (With<HudLogText>, Without<HudStatusText>, Without<HudStatsText>)>,
    name_edit: Res<NameEdit>,
) {
    if throttle.last.elapsed() < HUD_REFRESH_INTERVAL {
        return;
    }
    throttle.last = Instant::now();
    let status = match &net.status {
        NetStatus::Connected => "Connected".to_string(),
        NetStatus::Connecting => "Connecting...".to_string(),
        NetStatus::Error(e) => format!("Error: {e}"),
        NetStatus::Disconnected => "Disconnected".to_string(),
    };
    let mut status_line = status.clone();
    if !net.identity.is_empty() {
        status_line.push_str(&format!("\nidentity {}", short(&net.identity)));
    }
    if name_edit.editing {
        status_line.push_str(&format!("\nname: {}_", name_edit.buffer));
    }
    if let Some(addr) = &net.address {
        let display_name = net
            .conn
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|c| c.db.player().address().find(addr))
            .and_then(|p| p.display_name.clone())
            .filter(|n| !n.is_empty());
        match display_name {
            Some(name) => status_line.push_str(&format!("\n{name}")),
            None if addr.starts_with("0x") && addr.len() > 10 => {
                status_line.push_str(&format!("\nwallet {addr}"))
            }
            None => status_line.push_str(&format!("\n{addr}")),
        }
    }
    let mut online = net.players.values().filter(|p| p.online).count();
    if let Some(addr) = &net.address {
        let self_online = net
            .conn
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|c| c.db.player().address().find(addr))
            .map(|p| idlecore_core::combat_event::PlayerStatus::is_online(&p.status))
            .unwrap_or(false);
        if self_online {
            online += 1;
        }
    }
    status_line.push_str(&format!("\njogadores por perto: {online}"));
    if let Ok(mut t) = status_q.single_mut() {
        t.0 = status_line;
    }

    let mut stats = String::new();
    if let Some(p) = player.as_ref().and_then(|q| q.single().ok()) {
        stats.push_str(&format!(
            "LV {} | XP {} | Gold {} | USDT {} | Eco {} | Vehicle {}",
            p.level,
            p.xp,
            p.gold,
            p.usdt,
            p.eco_points,
            p.owned_vehicle
                .as_ref()
                .map(|v| format!("{v:?}"))
                .unwrap_or_else(|| "None".to_string())
        ));
        if p.level < 100 {
            let need = 100u64 * (p.level as u64) * (p.level as u64);
            stats.push_str(&format!(
                "\nXP {}/{} to Level {}",
                p.xp.min(need),
                need,
                p.level + 1
            ));
        }
        if let (Some(conn), Some(mine)) = (&*net.conn.lock().unwrap(), &net.address) {
            if let Some(g) = conn.db.idle_gain().player().find(mine) {
                if g.pending_gold > 0 || g.pending_xp > 0 {
                    stats.push_str(&format!(
                        "\nIdle pending: +{}G +{}XP",
                        g.pending_gold, g.pending_xp
                    ));
                }
            }
        }
        let (rank, next) = eco_rank(p.eco_points);
        stats.push_str(&format!("\nEco rank: {rank} ({} EP)", p.eco_points));
        if let Some(unlock_at) = next {
            stats.push_str(&format!(" next at {unlock_at}"));
        }
        if let Some(conn) = &*net.conn.lock().unwrap() {
            let hex_id = crate::net::plugin::Net::hex_id_at(p.position.x, p.position.y);
            if let Some(h) = conn.db.hex_tile().hex_id().find(&hex_id) {
                let flag = if h.eco_rating >= 100 { " (Eco-Friendly)" } else { "" };
                stats.push_str(&format!(
                    "\nHex eco: {} {}{}",
                    h.eco_rating,
                    eco_title(h.eco_rating),
                    flag
                ));
                let mats = idlecore_core::earth::materials_for_name(&h.terrain);
                if !mats.is_empty() {
                    let list = mats
                        .iter()
                        .map(|(name, yield_per)| format!("{name}×{yield_per}"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    stats.push_str(&format!("\nHere: {list}"));
                }
            }
            if let Some((city, dist_km)) =
                idlecore_core::earth::nearest_city(p.position.x, p.position.y)
            {
                stats.push_str(&format!("\nNear: {} ({:.0} km)", city.name, dist_km));
            }
        }
        if let Some(conn) = &*net.conn.lock().unwrap() {
            use spacetimedb_sdk::Table;
            if let Some(item) = conn
                .db
                .player_item()
                .iter()
                .find(|i| Some(&i.player) == net.address.as_ref() && i.item == idlecore_core::crafting::SEED)
            {
                stats.push_str(&format!("\nSeeds: {}", item.count));
            }
        }
        if let (Some(conn), Some(mine)) = (&*net.conn.lock().unwrap(), &net.address) {
            let owned: Vec<String> = conn
                .db
                .player_vehicle()
                .iter()
                .filter(|v| v.player == *mine)
                .map(|v| v.vehicle_type.clone())
                .collect();
             if !owned.is_empty() {
                 let display: Vec<&str> = owned
                     .iter()
                     .map(|t| crate::inventory::normalize_item_name(t))
                     .collect();
                 stats.push_str(&format!("\nOwned: {}", display.join(", ")));
             }
        }
        match minimap_state.selected_hex {
            Some((q, r)) => {
                let cost = (100.0 * (p.level as f32).sqrt()) as u64;
                stats.push_str(&format!("\nTeleport -> hex ({q},{r}) cost {cost}G"));
            }
            None => {}
        }
    }
    if let Some(avg) = latency.window.avg_ms() {
        stats.push_str(&format!("\nNet: {:.0} ms avg ({} samples)", avg, latency.window.sample_count()));
    }
    if let Ok(mut t) = stats_q.single_mut() {
        t.0 = stats;
    }

    if let Ok(mut t) = log_q.single_mut() {
        let want = format_log(&net.log, &net.log_times);
        if t.0 != want {
            t.0 = want;
        }
    }
}

fn format_log(lines: &std::collections::VecDeque<String>, times: &std::collections::VecDeque<u64>) -> String {
    let start = times.front().copied().unwrap_or(0);
    lines
        .iter()
        .zip(times.iter())
        .map(|(l, t)| {
            let d = t.saturating_sub(start);
            format!("{:02}:{:02}  {l}", d / 60 % 100, d % 60)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn scroll_log_box(
    time: Res<Time>,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    mut boxes: Query<(&Interaction, &mut ScrollPosition, &ComputedNode), With<HudLogBox>>,
    mut state: Local<LogScroll>,
) {
    let Ok((hover, mut pos, node)) = boxes.single_mut() else {
        wheel.clear();
        return;
    };
    let now = time.elapsed_secs_f64();
    let shown = node.scroll_position.y * node.inverse_scale_factor;
    let mut scrolled = false;
    if *hover != Interaction::None {
        for ev in wheel.read() {
            let step = match ev.unit {
                bevy::input::mouse::MouseScrollUnit::Line => ev.y * 14.0,
                bevy::input::mouse::MouseScrollUnit::Pixel => ev.y,
            };
            if !scrolled {
                pos.y = shown;
                scrolled = true;
            }
            pos.y = (pos.y - step).max(0.0);
            state.held_until = if step > 0.0 { now + 8.0 } else { state.held_until };
        }
    } else {
        wheel.clear();
    }
    if now >= state.held_until {
        pos.y = 1.0e6;
    } else if !scrolled && pos.y > shown {
        pos.y = shown;
    }
}

fn short(s: &str) -> String {
    if s.len() > 10 {
        format!("{}...", &s[..10])
    } else {
        s.to_string()
    }
}

pub(crate) fn reducer_report(name: &'static str, tx: std::sync::mpsc::Sender<NetEvent>, hex: u64) -> impl FnOnce(&super::gen::ReducerEventContext, Result<Result<(), String>, spacetimedb_sdk::__codegen::InternalError>) + Send + 'static {
    crate::skins::queue_action_for(name);
    crate::audio::action_sent(name);
    move |_ctx, res| {
        let (ok, msg) = match &res {
            Ok(Ok(())) => (true, format!("{name} ok (hex {hex})")),
            Ok(Err(e)) => (false, e.clone()),
            Err(e) => (false, format!("send error: {e}")),
        };
        crate::audio::action_done(name, ok);
        let _ = tx.send(NetEvent::ReducerResult { name, ok, msg });
    }
}

fn teleport_report(name: &'static str, tx: std::sync::mpsc::Sender<NetEvent>, q: i32, r: i32) -> impl FnOnce(&super::gen::ReducerEventContext, Result<Result<(), String>, spacetimedb_sdk::__codegen::InternalError>) + Send + 'static {
    move |_ctx, res| {
        let (ok, msg) = match &res {
            Ok(Ok(())) => (true, format!("teleport ok -> hex ({q},{r})")),
            Ok(Err(e)) => (false, e.clone()),
            Err(e) => (false, format!("send error: {e}")),
        };
        if ok {
            let _ = tx.send(NetEvent::Teleported { q, r });
        }
        let _ = tx.send(NetEvent::ReducerResult { name, ok, msg });
    }
}

pub(crate) fn send_reducer(
    net: &mut Net,
    f: impl FnOnce(&RemoteReducers) -> Result<(), spacetimedb_sdk::Error>,
) {
    let result = {
        let conn_guard = net.conn.lock().unwrap();
        let Some(conn) = conn_guard.as_ref() else {
            let _ = net.sender().send(NetEvent::ServerMessage(
                "not connected — click Connect first".to_string(),
            ));
            return;
        };
        f(&conn.reducers)
    };
    let tx = net.sender();
    match result {
        Ok(()) => {
            net.mark_players_dirty();
            net.mark_td_dirty();
        }
        Err(e) => {
            let _ = tx.send(NetEvent::ServerMessage(format!("send failed: {e}")));
        }
    }
}

pub(crate) fn try_send_teleport(
    net: &mut Net,
    minimap_state: &mut crate::minimap::MinimapState,
    latency: &mut super::plugin::ServerLatency,
) -> bool {
    let Some((q, r)) = minimap_state.selected_hex else {
        let _ = net.sender().send(NetEvent::ServerMessage(
            "Teleport: click a hex on the map or minimap first".to_string(),
        ));
        return false;
    };
    let tx = net.sender();
    latency.note_request();
    send_reducer(net, |reducers| {
        reducers.teleport_player_then(q, r, teleport_report("teleport", tx.clone(), q, r))
    });
    minimap_state.selected_hex = None;
    minimap_state.selected_px = None;
    true
}

fn hud_buttons(
    mut net: ResMut<Net>,
    mut minimap_state: ResMut<crate::minimap::MinimapState>,
    mut name_edit: ResMut<NameEdit>,
    mut latency: ResMut<super::plugin::ServerLatency>,
    mut skins: ResMut<crate::skins::PlayerSkins>,
    inventory: Res<crate::inventory::Inventory>,
    action_target: Res<crate::world_floor::ActionTarget>,
    _player: Option<Query<&ClientPlayer>>,
    mut interactions: Query<(&Interaction, &HudAction), Changed<Interaction>>,
) {
    for (interaction, action) in interactions.iter_mut() {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let tx = net.sender();
        let _ = tx.send(NetEvent::ServerMessage(format!("click: {action:?}")));
        match action {
            HudAction::Connect => {
                net.connect();
            }
            _ => {
                if net.conn.lock().unwrap().is_none() {
                    let _ = net.sender().send(NetEvent::ServerMessage(
                        "not connected — click Connect first".to_string(),
                    ));
                    continue;
                }
                match action {
                    HudAction::Harvest => {
                        let hex = idlecore_core::grid::TileCoord::new(action_target.x, action_target.y).to_id();
                        send_reducer(&mut net, |r| r.harvest_then(hex, reducer_report("harvest", tx.clone(), hex)));
                    }
                    HudAction::Clean => {
                        let hex = idlecore_core::grid::TileCoord::new(action_target.x, action_target.y).to_id();
                        send_reducer(&mut net, |r| r.clean_then(hex, reducer_report("clean", tx.clone(), hex)));
                    }
                    HudAction::PlantTree => {
                        let holding_seed = inventory
                            .active_item()
                            .map(String::as_str)
                            == Some(idlecore_core::crafting::SEED);
                        if !holding_seed {
                            let _ = tx.send(NetEvent::ServerMessage(
                                "Select Seeds in your hotbar first [1-9]".to_string(),
                            ));
                            continue;
                        }
                        let hex = idlecore_core::grid::TileCoord::new(action_target.x, action_target.y).to_id();
                        let (slot_x, slot_y) = (action_target.slot_x, action_target.slot_y);
                        send_reducer(&mut net, |r| {
                            r.plant_tree_then(hex, slot_x, slot_y, reducer_report("plant_tree", tx.clone(), hex))
                        });
                    }
                    HudAction::ClaimIdle => {
                        send_reducer(&mut net, |r| r.claim_idle_gains_then(reducer_report("claim_idle_gains", tx.clone(), 0)));
                    }
                    HudAction::BuyBicycle => {
                        send_reducer(&mut net, |r| r.buy_vehicle_then("Horse".to_string(), reducer_report("buy_vehicle", tx.clone(), 0)));
                    }
                    HudAction::EquipBicycle => {
                        let equipped = _player
                            .as_ref()
                            .and_then(|q| q.single().ok())
                            .and_then(|p| p.owned_vehicle.as_ref())
                            .map(|v| v.display_name() == "Horse")
                            .unwrap_or(false);
                        let target = if equipped { "None" } else { "Horse" };
                        send_reducer(&mut net, |r| r.equip_vehicle_then(target.to_string(), reducer_report("equip_vehicle", tx.clone(), 0)));
                    }
                    HudAction::ForceWave => {
                        send_reducer(&mut net, |r| {
                            r.debug_force_wave_then(reducer_report("debug_force_wave", tx.clone(), 0))
                        });
                        net.mark_td_dirty();
                    }
                    HudAction::Teleport => {
                        crate::net::hud::try_send_teleport(&mut net, &mut minimap_state, &mut latency);
                    }
                    HudAction::EditName => {
                        name_edit.editing = !name_edit.editing;
                        if name_edit.editing {
                            name_edit.buffer.clear();
                        }
                    }
                    HudAction::AvatarNext => {
                        if let Some(skin_name) = crate::skins::cycle_skin_dir(&mut skins, 1) {
                            send_reducer(&mut net, |r| r.update_profile_then(
                                None,
                                Some(skin_name),
                                None,
                                reducer_report("update_profile", tx.clone(), 0),
                            ));
                        }
                    }
                    HudAction::Connect => {}
                }
            }
        }
    }
}

fn name_input(
    mut keys: MessageReader<KeyboardInput>,
    mut name_edit: ResMut<NameEdit>,
    net: Res<Net>,
) {
    if !name_edit.editing {
        return;
    }
    for event in keys.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }
        let key = event.key_code;
        match key {
            KeyCode::Enter | KeyCode::NumpadEnter => {
                    let name = name_edit.buffer.trim().to_string();
                    name_edit.editing = false;
                    name_edit.buffer.clear();
                    if name.is_empty() {
                        continue;
                    }
                    if let (Some(conn), Some(tx)) = (&*net.conn.lock().unwrap(), Some(net.sender())) {
                        let _ = tx.send(NetEvent::ServerMessage("submitting name".to_string()));
                        let _ = conn.reducers.update_profile_then(
                            Some(name),
                            None,
                            None,
                            reducer_report("update_profile", tx, 0),
                        );
                    }
                }
                KeyCode::Backspace => {
                    name_edit.buffer.pop();
                }
                KeyCode::Escape => {
                    name_edit.editing = false;
                    name_edit.buffer.clear();
                }
                _ => {
                    if let Some(text) = &event.text {
                        if name_edit.buffer.chars().count() >= 20 {
                            continue;
                        }
                        for ch in text.chars().filter(|c| c.is_alphanumeric()) {
                            name_edit.buffer.push(ch);
                        }
                    }
                }
            }
    }
}

fn eco_title(rating: i32) -> &'static str {
    if rating >= 80 {
        "Lush"
    } else if rating >= 50 {
        "Healthy"
    } else if rating >= 25 {
        "Strained"
    } else {
        "Degraded"
    }
}

fn eco_rank(ep: u64) -> (&'static str, Option<u64>) {
    if ep >= 1000 {
        ("Eco Legend", None)
    } else if ep >= 500 {
        ("Eco Warrior", Some(1000))
    } else if ep >= 100 {
        ("Eco Enthusiast", Some(500))
    } else {
        ("Eco Scout", Some(100))
    }
}

pub(super) fn toggle_debug_hud(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<DebugHudVisible>,
    mut panel: Query<&mut Node, With<DebugHudRoot>>,
) {
    if !keys.just_pressed(KeyCode::F1) && !keys.just_pressed(KeyCode::KeyZ) {
        return;
    }
    state.0 = !state.0;
    let want = if state.0 { Display::Flex } else { Display::None };
    if let Ok(mut node) = panel.single_mut() {
        node.display = want;
    }
}

pub(super) fn cycle_character_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    mut skins: ResMut<crate::skins::PlayerSkins>,
    mut net: ResMut<Net>,
) {
    let dir = if keys.just_pressed(KeyCode::BracketRight) {
        1
    } else if keys.just_pressed(KeyCode::BracketLeft) {
        -1
    } else {
        return;
    };
    if net.conn.lock().unwrap().is_none() {
        return;
    }
    if let Some(skin_name) = crate::skins::cycle_skin_dir(&mut skins, dir) {
        let tx = net.sender();
        send_reducer(&mut net, |r| r.update_profile_then(
            None,
            Some(skin_name),
            None,
            reducer_report("update_profile", tx.clone(), 0),
        ));
    }
}
