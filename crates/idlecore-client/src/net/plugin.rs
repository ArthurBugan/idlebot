use super::hud::{reducer_report, send_reducer};
use crate::plugins::player::PhysicsBody;
use bevy::prelude::*;
use spacetimedb_sdk::__codegen::{TableLike, TableWithPrimaryKey, WithDelete, WithInsert};
use spacetimedb_sdk::DbContext;
use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{self, Receiver, Sender};

use crate::player::ClientPlayer;
use idlecore_core::grid::{world_pos_to_tile, TileCoord};
use idlecore_core::world_gen::WorldGenConfig;

use super::gen::*;
use crate::time_ext::{Instant, now_unix_secs};

type ConnSlot = std::sync::Arc<std::sync::Mutex<Option<DbConnection>>>;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::spawn_local;

pub const SERVER_URI: &str = "https://db.nestfeed.app";
pub const MODULE_NAME: &str = "nestfeed";

#[derive(Debug, Clone)]
pub enum NetEvent {
    Connected {
        identity: String,
    },
    ConnectError(String),
    Disconnected(String),
    StaleToken,
    ReducerResult {
        name: &'static str,
        ok: bool,
        msg: String,
    },
    Teleported {
        q: i32,
        r: i32,
    },
    ServerMessage(String),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum NetStatus {
    #[default]
    Disconnected,
    Connecting,
    Connected,
    Error(String),
}

#[derive(Debug, Clone, Default)]
pub struct ServerPlayerSnapshot {
    pub x: f32,
    pub y: f32,
    pub online: bool,
}

pub const LOG_HISTORY: usize = 80;

#[derive(Resource)]
pub struct Net {
    pub status: NetStatus,
    pub conn: ConnSlot,
    pub address: Option<String>,
    pub pending_name: Option<String>,
    pub identity: String,
    pub players: HashMap<String, ServerPlayerSnapshot>,
    pub log: VecDeque<String>,
    pub log_times: VecDeque<u64>,
    pub results: Vec<(&'static str, bool)>,
    auth_retried: bool,
    players_dirty: std::sync::Arc<std::sync::atomic::AtomicU64>,
    players_dirty_last: u64,
    pub td_dirty: std::sync::Arc<std::sync::atomic::AtomicU64>,
    td_dirty_last: u64,
    tx: Sender<NetEvent>,
    rx: std::sync::Mutex<Receiver<NetEvent>>,
}

impl Default for Net {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            status: NetStatus::Disconnected,
            conn: std::sync::Arc::new(std::sync::Mutex::new(None)),
            address: None,
            pending_name: None,
            identity: String::new(),
            players: HashMap::new(),
            log: VecDeque::new(),
            log_times: VecDeque::new(),
            results: Vec::new(),
            auth_retried: false,
            players_dirty: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0)),
            players_dirty_last: 0,
            td_dirty: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0)),
            td_dirty_last: 0,
            tx,
            rx: std::sync::Mutex::new(rx),
        }
    }
}

impl Net {
    pub fn push(&self, ev: NetEvent) {
        let _ = self.tx.send(ev);
    }

    pub fn sender(&self) -> Sender<NetEvent> {
        self.tx.clone()
    }

    pub fn drain(&mut self) -> Vec<(i32, i32)> {
        let mut teleports = Vec::new();
        let mut pending = Vec::new();
        {
            let rx = self.rx.get_mut().unwrap();
            while let Ok(ev) = rx.try_recv() {
                pending.push(ev);
            }
        }
        for ev in pending {
            match ev {
                NetEvent::Connected { identity } => {
                    self.identity = identity;
                    self.status = NetStatus::Connected;
                    self.log_line("Connected to SpacetimeDB");
                    match self.pending_name.clone() {
                        Some(name) => self.send_login(&name),
                        None => self.log_line("enter a name to join the world"),
                    }
                }
                NetEvent::ConnectError(msg) => {
                    self.status = NetStatus::Error(msg.clone());
                    self.log_line(&format!("Connect error: {msg}"));
                }
                NetEvent::StaleToken => {
                    if self.auth_retried {
                        self.log_line("stale token, but already retried — giving up");
                        continue;
                    }
                    self.auth_retried = true;
                    self.status = NetStatus::Disconnected;
                    *self.conn.lock().unwrap() = None;
                    self.log_line("token rejected (server re-key?) — reconnecting anonymously");
                    self.connect();
                }
                NetEvent::Disconnected(reason) => {
                    self.status = NetStatus::Disconnected;
                    self.log_line(&format!("Disconnected: {reason}"));
                }
                NetEvent::ReducerResult { name, ok, msg } => {
                    if name == "login" {
                        if ok {
                            if self.address.is_none() {
                                self.address = self.pending_name.clone();
                                if let Some(ref name) = self.address {
                                    save_last_username(name);
                                }
                            }
                            self.pending_name = None;
                            self.log_line(&format!("login: {msg}"));
                        } else {
                            self.pending_name = None;
                            self.log_line(&format!("login FAILED: {msg}"));
                        }
                        continue;
                    }
                    if self.results.len() < 64 {
                        self.results.push((name, ok));
                    }
                    let line = if ok {
                        format!("{name}: {msg}")
                    } else {
                        format!("{name} FAILED: {msg}")
                    };
                    self.log_line(&line);
                }
                NetEvent::Teleported { q, r } => teleports.push((q, r)),
                NetEvent::ServerMessage(msg) => self.log_line(&msg),
            }
        }
        teleports
    }

    fn log_line(&mut self, line: &str) {
        self.log.push_back(line.to_string());
        self.log_times.push_back(now_unix_secs());
        while self.log.len() > LOG_HISTORY {
            self.log.pop_front();
            self.log_times.pop_front();
        }
    }

    pub fn request_login(&mut self, raw: String) {
        let name: String = raw
            .trim()
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '_')
            .take(20)
            .collect::<String>()
            .to_lowercase();
        if name.is_empty() {
            self.log_line("pick a name first (letters, numbers, _)");
            return;
        }
        self.pending_name = Some(name.clone());
        if matches!(self.status, NetStatus::Connected) {
            self.send_login(&name);
        } else {
            self.log_line(&format!("connecting as {name}…"));
        }
    }

    fn send_login(&mut self, name: &str) {
        let guard = self.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let tx = self.tx.clone();
        let name = name.to_string();
        let _ = conn.reducers.login_then(name.clone(), move |_ctx, res| {
            let (ok, msg) = match &res {
                Ok(Ok(())) => (true, format!("welcome, {name}")),
                Ok(Err(e)) => (false, e.clone()),
                Err(e) => (false, format!("send error: {e}")),
            };
            let _ = tx.send(NetEvent::ReducerResult {
                name: "login",
                ok,
                msg,
            });
        });
    }

    pub fn connect(&mut self) {
        if !matches!(self.status, NetStatus::Disconnected) {
            return;
        }
        self.status = NetStatus::Connecting;
        let saved = load_saved_token();
        let had_saved = saved.is_some();
        let tx = self.tx.clone();

        let builder = DbConnection::builder()
            .with_uri(SERVER_URI)
            .with_database_name(MODULE_NAME)
            .with_token(saved)
            .on_connect({
                let tx = tx.clone();
                move |_ctx, identity, token| {
                    save_token(&identity.to_string(), token);
                    tx.send(NetEvent::Connected {
                        identity: identity.to_string(),
                    })
                    .ok();
                }
            })
            .on_connect_error({
                let tx = tx.clone();
                move |_ctx, err, _next| {
                    let msg = err.to_string();
                    tx.send(NetEvent::ConnectError(msg.clone())).ok();
                    if had_saved && is_auth_error(&msg) {
                        clear_saved_token();
                        tx.send(NetEvent::StaleToken).ok();
                    }
                }
            })
            .on_disconnect({
                let tx = tx.clone();
                move |_ctx, reason, _next| {
                    tx.send(NetEvent::Disconnected(format!("{reason:?}"))).ok();
                }
            });

        let dirty = self.players_dirty.clone();
        let td_dirty = self.td_dirty.clone();
        let conn_slot = self.conn.clone();
        #[cfg(target_arch = "wasm32")]
        {
            spawn_local(async move {
                let conn = match builder.build().await {
                    Ok(c) => c,
                    Err(e) => {
                        let msg = e.to_string();
                        let _ = tx.send(NetEvent::ConnectError(msg.clone()));
                        if had_saved && is_auth_error(&msg) {
                            clear_saved_token();
                            let _ = tx.send(NetEvent::StaleToken);
                        }
                        return;
                    }
                };
                register_net_callbacks(&conn, tx.clone(), dirty, td_dirty);
                conn.run_background_task();
                *conn_slot.lock().unwrap() = Some(conn);
            });
            return;
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let conn = match builder.build() {
                Ok(c) => c,
                Err(e) => {
                    let msg = format!("{e:?} {e}");
                    self.log_line(&format!("Connect error: {e}"));
                    if had_saved && is_auth_error(&msg) {
                        clear_saved_token();
                        let _ = self.tx.send(NetEvent::StaleToken);
                        self.status = NetStatus::Disconnected;
                        return;
                    }
                    self.status = NetStatus::Error(e.to_string());
                    return;
                }
            };
            register_net_callbacks(&conn, tx.clone(), dirty, td_dirty);
            *conn_slot.lock().unwrap() = Some(conn);
        }
    }

    pub fn mark_players_dirty(&mut self) {
        self.players_dirty
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn poll_players_dirty(&mut self) -> bool {
        let version = self
            .players_dirty
            .load(std::sync::atomic::Ordering::Relaxed);
        let changed = version != self.players_dirty_last;
        self.players_dirty_last = version;
        changed
    }

    pub fn mark_td_dirty(&mut self) {
        self.td_dirty
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn poll_td_dirty(&mut self) -> bool {
        let version = self.td_dirty.load(std::sync::atomic::Ordering::Relaxed);
        let changed = version != self.td_dirty_last;
        self.td_dirty_last = version;
        changed
    }

    pub fn hex_id_at(x: f32, z: f32) -> u64 {
        let (q, r) = world_pos_to_tile(x, z, WorldGenConfig::TILE_SIZE);
        TileCoord::new(q, r).to_id()
    }
}

fn register_net_callbacks(
    conn: &DbConnection,
    tx: Sender<NetEvent>,
    dirty: std::sync::Arc<std::sync::atomic::AtomicU64>,
    td_dirty: std::sync::Arc<std::sync::atomic::AtomicU64>,
) {
    conn.db.player().on_insert({
        let dirty = dirty.clone();
        move |_ctx, _row| {
            dirty.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    });
    conn.db.player().on_delete({
        let dirty = dirty.clone();
        move |_ctx, _row| {
            dirty.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    });
    conn.db.player().on_update({
        let dirty = dirty.clone();
        move |_ctx, _old, _new| {
            dirty.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    });

    macro_rules! td_bump {
        ($table:ident) => {{
            let dirty = td_dirty.clone();
            conn.db.$table().on_insert(move |_ctx, _row| {
                dirty.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
            let dirty = td_dirty.clone();
            conn.db.$table().on_update(move |_ctx, _old, _new| {
                dirty.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
            let dirty = td_dirty.clone();
            conn.db.$table().on_delete(move |_ctx, _row| {
                dirty.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
        }};
    }
    td_bump!(capital);
    td_bump!(territory);
    td_bump!(defense_structure);
    td_bump!(mob);
    td_bump!(raid_wave);
    td_bump!(combat_event);

    conn.subscription_builder()
        .on_error({
            let tx = tx.clone();
            move |_ctx, err| {
                let _ = tx.send(NetEvent::ConnectError(format!("subscription: {err}")));
            }
        })
        .subscribe(super::region::GLOBAL_QUERIES);
}

#[derive(Component)]
pub struct RemotePlayerMarker(pub String);

#[derive(Component, Clone)]
pub(crate) struct MarkerMove {
    target: Vec3,
    speed: f32,
    last_seen: Instant,
}

pub(crate) fn shift_origin_caches(
    mut shifted: MessageReader<crate::floating_origin::OriginShifted>,
    mut net: ResMut<Net>,
    mut pos_sync: ResMut<PositionSync>,
    mut markers: Query<&mut MarkerMove>,
) {
    for crate::floating_origin::OriginShifted { delta } in shifted.read().copied() {
        if let Some(p) = pos_sync.last_pos.as_mut() {
            *p += delta;
        }
        for snap in net.players.values_mut() {
            snap.x += delta.x;
            snap.y += delta.y;
        }
        for mut m in &mut markers {
            m.target += delta.extend(0.0);
        }
    }
}

const INTERP_MIN_SECS: f32 = 0.05;
const INTERP_MAX_SECS: f32 = 0.25;

pub(crate) fn interp_speed(dist: f32, since_update: f32) -> f32 {
    dist / since_update.clamp(INTERP_MIN_SECS, INTERP_MAX_SECS)
}

fn animate_remote_markers(
    time: Res<Time>,
    mut markers: Query<(&mut Transform, &mut MarkerMove), With<RemotePlayerMarker>>,
) {
    let dt = time.delta_secs();
    for (mut transform, interp) in &mut markers {
        let delta = interp.target - transform.translation;
        let dist = delta.length();
        if dist <= 0.001 {
            continue;
        }
        let step = (interp.speed * dt).min(dist);
        transform.translation += delta / dist * step;
    }
}

pub fn is_auth_error(msg: &str) -> bool {
    let lower = msg.to_lowercase();
    lower.contains("401") || lower.contains("invalidsignature") || lower.contains("invalid token") || lower.contains("unauthorized")
}

#[cfg(not(target_arch = "wasm32"))]
fn identity_token_path() -> std::path::PathBuf {
    let file = match std::env::var("IDLEBOT_PROFILE") {
        Ok(p) if !p.is_empty() => format!(".idlebot_client_identity_{p}"),
        _ => ".idlebot_client_identity".to_string(),
    };
    std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".to_string())).join(file)
}

#[cfg(not(target_arch = "wasm32"))]
fn load_saved_token() -> Option<String> {
    let p = identity_token_path();
    let content = std::fs::read_to_string(&p).ok()?;
    let mut lines = content.lines();
    let _identity = lines.next()?;
    let token = lines.next()?.to_string();
    if token.is_empty() {
        return None;
    }
    Some(token)
}

#[cfg(not(target_arch = "wasm32"))]
fn save_token(identity: &str, token: &str) {
    let user = load_last_username().unwrap_or_default();
    let _ = std::fs::write(identity_token_path(), identity_file(identity, token, &user));
}

pub fn identity_file(identity: &str, token: &str, user: &str) -> String {
    if user.is_empty() {
        format!("{identity}\n{token}\n")
    } else {
        format!("{identity}\n{token}\n{user}\n")
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn clear_saved_token() {
    let _ = std::fs::remove_file(identity_token_path());
}

#[cfg(target_arch = "wasm32")]
pub fn clear_saved_token() {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.remove_item("idlebot_token");
            let _ = storage.remove_item("idlebot_identity");
            let _ = storage.remove_item("idlebot_last_username");
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_last_username() -> Option<String> {
    let p = identity_token_path();
    let content = std::fs::read_to_string(&p).ok()?;
    let mut lines = content.lines();
    lines.next();
    lines.next();
    lines.next().map(|s| s.to_string()).filter(|s| !s.is_empty())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_last_username(username: &str) {
    let p = identity_token_path();
    let content = std::fs::read_to_string(&p).unwrap_or_default();
    let mut lines: Vec<&str> = content.lines().collect();
    while lines.len() < 2 {
        lines.push("");
    }
    if lines.len() >= 3 {
        lines[2] = username;
    } else {
        lines.push(username);
    }
    let _ = std::fs::write(identity_token_path(), lines.join("\n") + "\n");
}

#[cfg(target_arch = "wasm32")]
fn load_saved_token() -> Option<String> {
    let storage = web_sys::window()?.local_storage().ok()??;
    let v = storage.get_item("idlebot_token").ok()??;
    if v.is_empty() {
        None
    } else {
        Some(v)
    }
}

#[cfg(target_arch = "wasm32")]
fn save_token(identity: &str, token: &str) {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item("idlebot_identity", &identity.to_string());
            let _ = storage.set_item("idlebot_token", &token.to_string());
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub fn load_last_username() -> Option<String> {
    web_sys::window()?
        .local_storage()
        .ok()??
        .get_item("idlebot_last_username")
        .ok()?
        .filter(|s| !s.is_empty())
}

#[cfg(target_arch = "wasm32")]
pub fn save_last_username(username: &str) {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item("idlebot_last_username", username);
        }
    }
}

pub struct NetPlugin;

impl Plugin for NetPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Net::default())
            .init_resource::<PositionSync>()
            .init_resource::<super::fishing::FishingSeen>()
            .add_systems(Update, (super::fishing::update_fishing_visuals, super::fishing::update_player_pose))
            .add_plugins(super::login::LoginPlugin)
            .add_plugins(super::td::TdPlugin)
            .add_systems(Startup, auto_connect)
            .add_systems(PreUpdate, (net_frame_tick, net_drain, super::region::region_subscriptions).chain())
            .add_systems(
                Update,
                (
                    animate_remote_markers,
                    send_heartbeat,
                    sync_remote_players,
                    sync_player_position,
                    interact_key_press,
                    super::hud::toggle_debug_hud,
                ),
            );
    }
}

fn send_heartbeat(time: Res<Time>, net: Res<Net>, mut last: Local<f64>) {
    let now = time.elapsed_secs_f64();
    if now - *last < 30.0 {
        return;
    }
    *last = now;
    if let Some(conn) = net.conn.lock().unwrap().as_ref() {
        let _ = conn.reducers().heartbeat_then(|_ctx, _res| {});
    }
}

#[derive(serde::Deserialize)]
struct HexPlant {
    plant_type: String,
    planted_at: u64,
    growth_time: u64,
}

#[derive(serde::Deserialize, Clone)]
struct ClientPlotState {
    tilled: bool,
    kind: Option<String>,
    watered_at: Option<u64>,
    growth_time: u64,
}

impl ClientPlotState {
    fn mature_at(&self, watered_at: u64) -> u64 {
        watered_at.saturating_add(self.growth_time.max(1))
    }
}

fn interact_key_press(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    fishing: Res<super::fishing::FishingSeen>,
    mut net: ResMut<Net>,
    mut panel: ResMut<crate::ui::panel::CommandPanel>,
    player: Option<Query<&ClientPlayer>>,
    target: Res<crate::world_floor::ActionTarget>,
    inventory: Res<crate::inventory::Inventory>,
    td: Res<crate::net::td::TdTerritory>,
    build_mode: Res<crate::net::td::TdBuildMode>,
    mut touch: ResMut<crate::touch::TouchControls>,
) {
    let e_pressed = keyboard.just_pressed(crate::skills_ui::INTERACT_KEY) || touch.interact;
    let touch_used = touch.interact;
    if !e_pressed {
        return;
    }
    if touch_used {
        touch.interact = false;
    }
    if panel.is_open(crate::ui::panel::Tab::Forge) {
        panel.open = false;
        return;
    }
    let hex_id = idlecore_core::grid::TileCoord::new(target.x, target.y).to_id();
    if let Some(me) = player.as_ref().and_then(|q| q.single().ok()) {
        let tx = net.sender();
        let now = now_unix_secs();
        if let Some(mate) = crate::party_hud::revive_target(&net, me.position.truncate()) {
            net.push(NetEvent::ServerMessage(format!("Revivendo {mate}")));
            use crate::net::gen::revive_ally_reducer::revive_ally;
            super::hud::send_reducer(&mut net, |r| r.revive_ally_then(mate, super::hud::reducer_report("revive", tx.clone(), 0)));
            return;
        }

        let (hex_cx, hex_cy) = idlecore_core::grid::WorldGrid::tile_center(
            target.x,
            target.y,
            idlecore_core::world_gen::WorldGenConfig::TILE_SIZE,
        );
        let slot_dx = idlecore_core::slots::slot_center(target.slot_x, target.slot_y).0 - hex_cx;
        let slot_dy = idlecore_core::slots::slot_center(target.slot_x, target.slot_y).1 - hex_cy;
        let nodes: Vec<(f32, u64, String, bool)> = {
            let guard = net.conn.lock().unwrap();
            let Some(conn) = guard.as_ref() else {
                net.push(NetEvent::ServerMessage("[T] not connected".to_string()));
                return;
            };
            let mut nodes = Vec::new();
            for obj in conn.db.world_object().iter().filter(|o| o.hex_id == hex_id) {
                let dx = obj.offset_x - slot_dx;
                let dy = obj.offset_y - slot_dy;
                let dist2 = dx * dx + dy * dy;
                let mature = obj.mature_at == 0 || now >= obj.mature_at;
                let kind = match &obj.kind[..] {
                    k @ ("Grass" | "Rock" | "Tree" | "Log" | "CraftBench" | "Furnace" | "Anvil" | "CookingPot" | "Campfire") => k,
                    _ => continue,
                };
                nodes.push((dist2, obj.object_id, kind.to_string(), mature));
            }
            nodes
        };
        let half_slot = idlecore_core::slots::SLOT_SIZE * 0.5;
        let nearest = |kind: &str| -> Option<(u64, bool)> {
            nodes
                .iter()
                .filter(|(_, _, k, _)| k == kind)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, id, _, m)| (*id, *m))
        };

        let held = inventory.active_item().cloned();
        if let Some(item) = held.as_deref().filter(|i| idlecore_core::crafting::heal_of(i).is_some()) {
            let item = item.to_string();
            let cue = crate::audio::use_cue(&item);
            super::hud::send_reducer(&mut net, |r| {
                crate::audio::expect_ok("use", cue);
                r.use_item_then(item.clone(), super::hud::reducer_report("use", tx.clone(), hex_id))
            });
            return;
        }
        if let Some(scroll) = held.as_deref().filter(|h| idlecore_core::blueprints::scroll_of(h).is_some()) {
            let item = scroll.to_string();
            super::hud::send_reducer(&mut net, |r| {
                r.read_scroll_then(item.clone(), super::hud::reducer_report("read_scroll", tx.clone(), hex_id))
            });
            return;
        }
        if held.as_deref() == Some(idlecore_core::crafting::FISHING_ROD) {
            let mine = Vec2::new(me.position.x, me.position.y);
            let prefer = Vec2::from(idlecore_core::slots::slot_center(target.slot_x, target.slot_y));
            match super::fishing::rod_action(&net, &fishing, mine, prefer, time.elapsed_secs_f64()) {
                super::fishing::RodAction::Reel(bit) => {
                    crate::skins::queue_action(if bit { crate::skins::AttackAnim::Caught } else { crate::skins::AttackAnim::Missed });
                    super::hud::send_reducer(&mut net, |r| {
                        r.fish_reel_then(super::hud::reducer_report("fish", tx.clone(), hex_id))
                    })
                }
                super::fishing::RodAction::Cast(x, y) => super::hud::send_reducer(&mut net, |r| {
                    r.fish_cast_then(x, y, super::hud::reducer_report("cast", tx.clone(), hex_id))
                }),
                super::fishing::RodAction::NoWater => {
                    net.push(NetEvent::ServerMessage("[T] nenhuma água ao alcance para pescar".to_string()))
                }
            }
            return;
        }
        match held.as_deref() {
            Some("Pickaxe") => {
                match nearest("Rock") {
                    Some((object_id, _)) => {
                        crate::audio::watch_object(object_id, crate::audio::Cue::RockBreak);
                        super::hud::send_reducer(&mut net, |r| {
                            r.gather_object_then(
                                object_id,
                                super::hud::reducer_report("mine", tx.clone(), hex_id),
                            )
                        })
                    }
                    None => net.push(NetEvent::ServerMessage("[T] no rock here to mine".to_string())),
                }
                return;
            }
            Some("Axe") => {
                match nearest("Tree") {
                    Some((object_id, true)) => super::hud::send_reducer(&mut net, |r| {
                        r.gather_object_then(
                            object_id,
                            super::hud::reducer_report("harvest_tree", tx.clone(), hex_id),
                        )
                    }),
                    Some((_, false)) => {
                        net.push(NetEvent::ServerMessage("[T] tree still growing".to_string()))
                    }
                    None => match nearest_scenery_tree(&net, Vec2::new(me.position.x, me.position.y)) {
                        Some((sx, sy)) => super::hud::send_reducer(&mut net, |r| {
                            r.chop_scenery_then(sx, sy, super::hud::reducer_report("chop", tx.clone(), hex_id))
                        }),
                        None => net.push(NetEvent::ServerMessage("[T] no tree here to chop".to_string())),
                    },
                }
                return;
            }
            Some("Shovel") => {
                match nearest("Grass") {
                    Some((object_id, true)) => super::hud::send_reducer(&mut net, |r| {
                        r.gather_object_then(
                            object_id,
                            super::hud::reducer_report("gather", tx.clone(), hex_id),
                        )
                    }),
                    Some((_, false)) => {
                        net.push(NetEvent::ServerMessage("[T] grass still growing".to_string()))
                    }
                    None => net.push(NetEvent::ServerMessage("[T] no grass here to dig".to_string())),
                }
                return;
            }
            Some("Hoe") => {
                let cell_free = !nodes.iter().any(|(d, _, _, _)| *d < half_slot * half_slot);
                if cell_free {
                    super::hud::send_reducer(&mut net, |r| {
                        r.till_then(
                            hex_id,
                            target.slot_x,
                            target.slot_y,
                            super::hud::reducer_report("till", tx.clone(), hex_id),
                        )
                    });
                } else {
                    net.push(NetEvent::ServerMessage("[T] clear the plot before tilling".to_string()));
                }
                return;
            }
            Some("WateringCan") => {
                super::hud::send_reducer(&mut net, |r| {
                    r.water_plot_then(
                        hex_id,
                        target.slot_x,
                        target.slot_y,
                        super::hud::reducer_report("water", tx.clone(), hex_id),
                    )
                });
                return;
            }
            _ => {}
        }

        let is_station = |k: &str| k != "Campfire" && idlecore_core::crafting::Station::of_object(k).is_some();
        if nodes.iter().any(|(d, _, k, _)| is_station(k) && *d < half_slot * half_slot) {
            panel.open = true;
            panel.tab = crate::ui::panel::Tab::Forge;
            return;
        }

        let rank = |kind: &str, mature: bool| match (kind, mature) {
            ("Tree", true) => 0,
            ("Tree", false) => 2,
            _ => 1,
        };
        let node = nodes
            .iter()
            .filter(|(d, _, k, _)| !is_station(k) && *d < half_slot * half_slot)
            .min_by(|a, b| {
                let ka = rank(&a.2, a.3);
                let kb = rank(&b.2, b.3);
                ka.cmp(&kb).then(a.0.total_cmp(&b.0))
            })
            .map(|(_, id, kind, mature)| (*id, kind.clone(), *mature));
        if let Some((object_id, kind, mature)) = node {
            if !mature {
                net.push(NetEvent::ServerMessage(format!("[T] {kind} still growing")));
                return;
            }
            let action = match kind.as_str() {
                "Grass" => "gather",
                "Rock" => "mine",
                "Log" => "gather_log",
                "Campfire" => "rest",
                _ => "harvest_tree",
            };
            if action == "mine" {
                crate::audio::watch_object(object_id, crate::audio::Cue::RockBreak);
            }
            super::hud::send_reducer(&mut net, |r| {
                r.gather_object_then(
                    object_id,
                    super::hud::reducer_report(action, tx.clone(), hex_id),
                )
            });
            return;
        }
        let deco = {
            let guard = net.conn.lock().unwrap();
            guard.as_ref().and_then(|conn| {
                use crate::net::gen::GroundDecoTableAccess;
                let mine = Vec2::new(me.position.x, me.position.y);
                conn.db
                    .ground_deco()
                    .iter()
                    .filter(|d| idlecore_core::crafting::deco_yield(&d.kind).is_some())
                    .filter_map(|d| {
                        let c = idlecore_core::grid::TileCoord::from_id(d.hex_id);
                        let (cx, cy) = idlecore_core::grid::tile_center_global(c.x, c.y);
                        let at = crate::floating_origin::server_to_local(cx + d.offset_x as f64, cy + d.offset_y as f64);
                        let dist = at.distance(mine);
                        (dist <= 2.3).then_some((dist, d.deco_id))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|(_, id)| id)
            })
        };
        if let Some(deco_id) = deco {
            super::hud::send_reducer(&mut net, |r| {
                r.gather_deco_then(deco_id, super::hud::reducer_report("forage", tx.clone(), hex_id))
            });
            return;
        }
        if let Some((sx, sy)) = nearest_scenery_tree(&net, Vec2::new(me.position.x, me.position.y)) {
            super::hud::send_reducer(&mut net, |r| {
                r.chop_scenery_then(sx, sy, super::hud::reducer_report("chop", tx.clone(), hex_id))
            });
            return;
        }
        let hex_opt = {
            let guard = net.conn.lock().unwrap();
            let Some(conn) = guard.as_ref() else {
                net.push(NetEvent::ServerMessage("[T] not connected".to_string()));
                return;
            };
            conn.db.hex_tile().hex_id().find(&hex_id)
        };
        let Some(hex) = hex_opt else {
            net.push(NetEvent::ServerMessage(format!(
                "[T] hex {hex_id} not found"
            )));
            return;
        };
        let slot_key = format!("{}:{}", target.slot_x, target.slot_y);
        let plots: std::collections::HashMap<String, ClientPlotState> = hex
            .plots
            .as_deref()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default();
        if let Some(plot) = plots.get(&slot_key) {
            if let Some(kind) = &plot.kind {
                if let Some(wa) = plot.watered_at {
                    if now >= plot.mature_at(wa) {
                        super::hud::send_reducer(&mut net, |r| {
                            r.harvest_plot_then(
                                hex_id,
                                target.slot_x,
                                target.slot_y,
                                super::hud::reducer_report("harvest", tx.clone(), hex_id),
                            )
                        });
                        return;
                    }
                    net.push(NetEvent::ServerMessage(format!(
                        "[T] {kind} still growing ({}s left)",
                        plot.mature_at(wa).saturating_sub(now)
                    )));
                    return;
                }
                if held.as_deref() != Some("WateringCan") {
                    net.push(NetEvent::ServerMessage(format!(
                        "[T] {kind} needs water before it can grow"
                    )));
                    return;
                }
            }
        }

        if let Some(plant_json) = &hex.plant {
            match serde_json::from_str::<HexPlant>(plant_json) {
                Ok(plant) => {
                    if now >= plant.planted_at + plant.growth_time {
                        super::hud::send_reducer(&mut net, |r| {
                            r.harvest_then(
                                hex_id,
                                super::hud::reducer_report("harvest", tx.clone(), hex_id),
                            )
                        });
                    } else {
                        net.push(NetEvent::ServerMessage(format!(
                            "[T] {} still growing ({}s left)",
                            plant.plant_type,
                            plant.planted_at + plant.growth_time - now
                        )));
                    }
                }
                Err(_) => net.push(NetEvent::ServerMessage("[T] corrupt plant data".to_string())),
            }
            return;
        }
        if hex.is_polluted {
            super::hud::send_reducer(&mut net, |r| {
                r.clean_then(
                    hex_id,
                    super::hud::reducer_report("clean", tx.clone(), hex_id),
                )
            });
            return;
        }
        let (slot_x, slot_y) = (target.slot_x, target.slot_y);
        let building = build_mode.kind.filter(|k| crate::net::td::BUILDABLES.contains(k));
        let claim_target_coord = idlecore_core::grid::TileCoord::new(target.x, target.y);
        let claim_adjacent_owned = net.address.as_deref().is_some_and(|address| {
            td.owners
                .iter()
                .any(|(&h, owner)| {
                    owner == address
                        && idlecore_core::grid::TileCoord::from_id(h)
                            .distance(&claim_target_coord)
                            == 1
                })
        });
        let claim_prepared = inventory
            .counts
            .get(idlecore_core::defense_config::ITEM_WOOD)
            .copied()
            .unwrap_or(0) >= idlecore_core::defense_config::CLAIM_WOOD_COST
            && inventory
                .counts
                .get(idlecore_core::defense_config::ITEM_STONE)
                .copied()
                .unwrap_or(0) >= idlecore_core::defense_config::CLAIM_STONE_COST;
        match held.as_deref() {
            _ if building.is_some() => {
                let kind = building.unwrap().to_string();
                super::hud::send_reducer(&mut net, {
                    let tx = tx.clone();
                    move |r| {
                        r.build_defense_then(
                            hex_id,
                            slot_x,
                            slot_y,
                            kind.clone(),
                            super::hud::reducer_report("build_defense", tx, hex_id),
                        )
                    }
                });
            }
            None if claim_prepared
                && claim_adjacent_owned
                && building.is_none()
                && td.owners.get(&hex_id).is_none() =>
            {
                super::hud::send_reducer(&mut net, {
                    let tx = tx.clone();
                    move |r| {
                        r.claim_land_then(
                            hex_id,
                            super::hud::reducer_report("claim_land", tx, hex_id),
                        )
                    }
                });
            }
            Some("CapitalCore") => super::hud::send_reducer(&mut net, {
                let tx = tx.clone();
                move |r| {
                    r.place_capital_then(
                        hex_id,
                        super::hud::reducer_report("place_capital", tx, hex_id),
                    )
                }
            }),
            Some("ArrowTower") | Some("Ballista") | Some("BoneBarricade") => {
                let kind = held.clone().unwrap_or_default();
                super::hud::send_reducer(&mut net, {
                    let tx = tx.clone();
                    move |r| {
                        r.build_defense_then(
                            hex_id,
                            slot_x,
                            slot_y,
                            kind.clone(),
                            super::hud::reducer_report("build_defense", tx, hex_id),
                        )
                    }
                });
            }
            Some(seed) if seed == idlecore_core::crafting::SEED || idlecore_core::farming::crop_of_seed(seed).is_some() => {
                let tilled = plots.get(&slot_key).map(|p| p.tilled).unwrap_or(false);
                let seed = seed.to_string();
                if tilled {
                    super::hud::send_reducer(&mut net, |r| {
                        r.plant_plot_then(
                            hex_id,
                            slot_x,
                            slot_y,
                            Some(seed.clone()),
                            super::hud::reducer_report("plant", tx.clone(), hex_id),
                        )
                    });
                } else {
                    net.push(NetEvent::ServerMessage(
                        "[T] till the soil with a Hoe before planting".to_string(),
                    ));
                }
            }
            Some("Fiber") => super::hud::send_reducer(&mut net, |r| {
                r.plant_grass_then(
                    hex_id,
                    slot_x,
                    slot_y,
                    super::hud::reducer_report("plant_grass", tx.clone(), hex_id),
                )
            }),
            Some(item) if idlecore_core::crafting::Station::of_item(item).is_some() => {
                let item = item.to_string();
                super::hud::send_reducer(&mut net, |r| {
                    r.place_station_then(
                        hex_id,
                        slot_x,
                        slot_y,
                        item.clone(),
                        super::hud::reducer_report("place_station", tx.clone(), hex_id),
                    )
                });
            }
            _ => {
                net.push(NetEvent::ServerMessage(format!(
                    "[T] nothing to interact with on {}",
                    hex.terrain
                )));
            }
        }
    }
}

fn auto_connect(mut net: ResMut<Net>) {
    net.log_line("auto-connecting...");
    net.connect();
}

#[cfg_attr(target_arch = "wasm32", allow(unused_variables))]
fn net_frame_tick(net: Res<Net>) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(conn) = net.conn.lock().unwrap().as_ref() {
        let _ = conn.frame_tick();
    }
}

fn net_drain(
    mut net: ResMut<Net>,
    mut burst: ResMut<crate::assets::BurstFx>,
    mut latency: ResMut<ServerLatency>,
    mut player_transform: ResMut<crate::player::PlayerTransform>,
    mut bodies: Query<
        (&mut Transform, &mut crate::player::ClientPlayer),
        With<crate::plugins::player::PhysicsBody>,
    >,
) {
    let teleports = net.drain();
    if teleports.is_empty() {
        return;
    }
    let Ok((mut transform, mut player)) = bodies.single_mut() else {
        return;
    };
    for (q, r) in teleports {
        let (wx, wy) =
            idlecore_core::grid::WorldGrid::tile_center(q, r, WorldGenConfig::TILE_SIZE);
        transform.translation = Vec3::new(wx, wy, crate::world_floor::prop_depth(wy) + 0.5);
        player.position = Vec3::new(wx, wy, 0.0);
        player.current_hex = Some(crate::player::CurrentHex { x: q, y: r });
        player_transform.translation = transform.translation;
        burst.request(Vec3::new(wx, wy, 0.0));
        latency.resolve();
    }
}

#[derive(Resource)]
pub(crate) struct PositionSync {
    last_send: Instant,
    last_pos: Option<Vec2>,
}

impl Default for PositionSync {
    fn default() -> Self {
        Self {
            last_send: Instant::now(),
            last_pos: None,
        }
    }
}

const POSITION_SYNC_INTERVAL: f32 = 0.1;
const MOVE_HEARTBEAT_SECS: f32 = 0.5;
const MOVE_EPSILON: f32 = 0.02;

pub(crate) fn move_due(elapsed: f32, moved: f32) -> bool {
    elapsed >= POSITION_SYNC_INTERVAL && (moved > MOVE_EPSILON || elapsed > MOVE_HEARTBEAT_SECS)
}

fn movement_report(prev: Vec2, cur: Vec2, dt: f32) -> Option<(Vec2, f32)> {
    let delta = cur - prev;
    if delta.length() < 0.5 {
        return None;
    }
    let dir = delta / delta.length();
    Some((dir, delta.length() / dt.max(0.001)))
}

fn sync_player_position(
    mut net: ResMut<Net>,
    mut state: ResMut<PositionSync>,
    bodies: Query<(&Transform, &ClientPlayer), (With<PhysicsBody>, Without<RemotePlayerMarker>)>,
) {
    let Ok((body, player)) = bodies.single() else {
        return;
    };
    if net.conn.lock().unwrap().is_none() || net.address.is_none() {
        return;
    }
    if !player.position_restored {
        return;
    }
    let elapsed = state.last_send.elapsed().as_secs_f32();
    if elapsed < POSITION_SYNC_INTERVAL {
        return;
    }
    let dt = elapsed.max(0.001);

    let pos = Vec2::new(body.translation.x, body.translation.y);
    let Some(prev) = state.last_pos else {
        state.last_pos = Some(pos);
        return;
    };
    if !move_due(elapsed, (pos - prev).length()) {
        return;
    }
    let (dir, speed) = movement_report(prev, pos, dt).unwrap_or_else(|| {
        let delta = pos - prev;
        let len = delta.length();
        let dir = if len > 1e-6 { delta / len } else { Vec2::X };
        (dir, len / dt)
    });
    state.last_pos = Some(pos);
    let hex_id = Net::hex_id_at(pos.x, pos.y);
    let (to_x, to_y) = crate::floating_origin::local_to_server(pos);
    state.last_send = Instant::now();
    let tx = net.sender();
    send_reducer(&mut net, |r| {
        r.move_player_then(
            dir.x,
            dir.y,
            speed,
            dt,
            to_x,
            to_y,
            reducer_report("move", tx.clone(), hex_id),
        )
    });
}

fn sync_remote_players(
    mut net: ResMut<Net>,
    mut player: Query<&mut ClientPlayer>,
    mut bodies: Query<&mut Transform, (With<PhysicsBody>, Without<RemotePlayerMarker>)>,
    mut skins: ResMut<crate::skins::PlayerSkins>,
    mut player_transform: ResMut<crate::player::PlayerTransform>,
    mut pos_sync: ResMut<PositionSync>,
    mut commands: Commands,
    mut markers: Query<(
        Entity,
        &RemotePlayerMarker,
        &mut Transform,
        Option<&mut MarkerMove>,
        Option<&mut crate::skins::RemoteSkin>,
    )>,
) {
    let Some(mine) = net.address.clone() else {
        return;
    };

    if !net.poll_players_dirty() && !net.players.is_empty() {
        return;
    }
    let own_hex: Option<(i32, i32)> = player
        .single()
        .ok()
        .and_then(|p| p.current_hex.map(|h| (h.x, h.y)))
        .or_else(|| {
            player.single().ok().map(|p| {
                idlecore_core::grid::world_pos_to_tile(
                    p.position.x,
                    p.position.y,
                    WorldGenConfig::TILE_SIZE,
                )
            })
        });
    let in_view = |row_hex_id: u64| -> bool {
        let Some((q, r)) = own_hex else { return true };
        let rc = idlecore_core::grid::TileCoord::from_id(row_hex_id);
        axial_tile_distance((q, r), (rc.x, rc.y)) <= 3
    };

    let rows: Vec<Player> = {
        let conn_guard = net.conn.lock().unwrap();
        let Some(conn) = conn_guard.as_ref() else {
            return;
        };
        conn.db.player().iter().collect()
    };
    let tx = net.sender();
    let mut known: std::collections::HashSet<String> = std::collections::HashSet::new();
    for row in &rows {
        if row.address.eq_ignore_ascii_case(mine.as_str()) {
            if let Ok(mut p) = player.single_mut() {
                let old_level = p.level;
                if row.last_action_at > p.last_action_seen {
                    p.last_action_seen = row.last_action_at;
                    p.action_cd_until_utc = row.last_action_at
                        + idlecore_core::actions::ACTION_COOLDOWN_SECS;
                }
                p.gold = row.gold;
                p.usdt = row.usdt;
                p.xp = row.total_xp;
                p.level = row.level;                p.eco_points = row.eco_points as u64;
                p.hp = row.player_hp;
                p.weapon = row.weapon;
                p.weapons_owned = row.weapons_owned;
                p.attack_cd_until_utc = row.attack_cd_until;
                p.dash_cd_until_utc = row.dash_cd_until;
                p.dash_until_utc = row.dash_until;
                p.hostile_until_utc = row.hostile_until;
                p.death_until_utc = row.death_until;
                p.grace_until_utc = row.grace_until;
                p.rested_until_utc = row.rested_until;
                p.poisoned_until_utc = row.poisoned_until;
                p.move_lock_until_ms = row.move_lock_until_ms;
                p.dodge_until_ms = row.dodge_until_ms;
                p.attack_cd_until_ms = p.attack_cd_until_ms.max(row.attack_cd_until_ms);
                if row.combo_until_ms >= p.combo_until_ms {
                    p.combo_step = row.combo_step;
                    p.combo_until_ms = row.combo_until_ms;
                }
                p.special_cd_until_ms = p.special_cd_until_ms.max(row.special_cd_until_ms);
                p.dodge_cd_until_ms = p.dodge_cd_until_ms.max(row.dodge_cd_until_ms);
                p.gear_dmg = row.gear_dmg;
                p.gear_def = row.gear_def;
                p.gear_hp = row.gear_hp;
                p.gear_crit = row.gear_crit;
                p.owned_vehicle = vehicle_from_str(&row.vehicle);
                p.avatar = row.avatar.clone();
                crate::skins::set_skin_by_name(&mut skins, &row.avatar);
                if !p.position_restored {
                    let local = crate::floating_origin::server_to_local(
                        row.position_x,
                        row.position_y,
                    );
                    if let Ok(mut t) = bodies.single_mut() {
                        t.translation = Vec3::new(
                            local.x,
                            local.y,
                            crate::world_floor::prop_depth(local.y) + 0.5,
                        );
                    }
                    p.position = local.extend(0.0);
                    p.current_hex = Some(crate::player::CurrentHex {
                        x: row.hex_q,
                        y: row.hex_r,
                    });
                    player_transform.translation = p.position;
                    p.position_restored = true;
                    pos_sync.last_send = Instant::now();
                    pos_sync.last_pos = Some(local);
                    let _ = tx.send(NetEvent::ServerMessage(format!(
                        "session restored: position ({:.0},{:.0}) hex ({},{})",
                        row.position_x, row.position_y, row.hex_q, row.hex_r
                    )));
                }
                if row.level > old_level {
                    let _ = tx.send(NetEvent::ServerMessage(format!(
                        "LEVEL UP! Now level {}",
                        row.level
                    )));
                }
            }
            continue;
        }
        if !in_view(row.hex_id) || row.status != "online" {
            known.insert(row.address.clone());
            continue;
        }
        known.insert(row.address.clone());
        let local = crate::floating_origin::server_to_local(row.position_x, row.position_y);
        net.players.insert(
            row.address.clone(),
            ServerPlayerSnapshot {
                x: local.x,
                y: local.y,
                online: row.status == "online",
            },
        );
        let pos = Vec3::new(
            local.x,
            local.y,
            crate::world_floor::prop_depth(local.y) + 0.4,
        );
        let mut found = false;
        for (entity, marker, transform, interp_slot, remote_skin) in markers.iter_mut() {
            if marker.0 == row.address {
                if let Some(mut rs) = remote_skin {
                    if rs.look != row.armor_look {
                        rs.look = row.armor_look;
                    }
                    let dead = row.death_until > crate::time_ext::now_unix_secs();
                    if rs.dead != dead {
                        rs.dead = dead;
                    }
                    if row.attack_cd_until_ms > rs.attack_mark {
                        if rs.attack_mark != 0 && !dead {
                            let w = idlecore_core::player_combat::weapon(row.weapon)
                                .unwrap_or(&idlecore_core::player_combat::weapons()[0]);
                            rs.attack = Some((crate::skins::AttackAnim::of_weapon(w.anim), 0.0));
                        }
                        rs.attack_mark = row.attack_cd_until_ms;
                    }
                }
                let now = Instant::now();
                let mut interp = match &interp_slot {
                    Some(i) => (**i).clone(),
                    None => MarkerMove {
                        target: pos,
                        speed: 0.0,
                        last_seen: now,
                    },
                };
                let dist = (pos - transform.translation).length();
                let since = now.saturating_duration_since(interp.last_seen).as_secs_f32();
                interp.speed = interp_speed(dist, since);
                interp.target = pos;
                interp.last_seen = now;
                if let Some(mut slot) = interp_slot {
                    *slot = interp;
                } else {
                    commands.entity(entity).insert(interp);
                }
                found = true;
                break;
            }
        }
        if found {
            continue;
        }
        let name = row.display_name.clone().unwrap_or_else(|| row.address.clone());
        commands
            .spawn((
                RemotePlayerMarker(row.address.clone()),
                MarkerMove {
                    target: pos,
                    speed: 0.0,
                    last_seen: Instant::now(),
                },
                Sprite {
                    color: Color::NONE,
                    custom_size: Some(Vec2::splat(1.0)),
                    ..default()
                },
                bevy::sprite::Anchor::default(),
                crate::skins::RemoteSkin { look: row.armor_look, ..crate::skins::RemoteSkin::for_player(&row.address, &row.avatar) },
                Transform::from_translation(pos),
            ))
            .with_children(|c| {
                c.spawn((
                    Text2d::new(name),
                    TextFont { font_size: bevy::text::FontSize::Px(28.0), ..default() },
                    TextColor(Color::srgb(0.85, 0.95, 1.0)),
                    Transform::from_xyz(0.0, crate::player::PLAYER_SIZE * 0.95, 1.0).with_scale(Vec3::splat(0.045)),
                ));
            });
    }

    net.players.retain(|k, _| known.contains(k));

    for (entity, marker, _, _, _) in markers.iter_mut() {
        if !known.contains(&marker.0) {
            commands.entity(entity).despawn();
        }
    }
}

fn vehicle_from_str(s: &str) -> Option<idlecore_core::Vehicle> {
    match s {
        "Horse" | "Car" | "Bicycle" => Some(idlecore_core::Vehicle::Bicycle),
        "Scooter" => Some(idlecore_core::Vehicle::Scooter),
        "Motorcycle" => Some(idlecore_core::Vehicle::Motorcycle),
        "Boat" => Some(idlecore_core::Vehicle::Boat),
        "Airplane" => Some(idlecore_core::Vehicle::Airplane),
        _ => None,
    }
}

fn axial_tile_distance(a: (i32, i32), b: (i32, i32)) -> i32 {
    let dq = (a.0 - b.0).abs();
    let dr = (a.1 - b.1).abs();
    let ds = (a.0 + a.1 - b.0 - b.1).abs();
    dq.max(dr).max(ds)
}

#[derive(Debug, Clone)]
pub struct LatencyWindow {
    samples: VecDeque<f32>,
    max: usize,
}

impl Default for LatencyWindow {
    fn default() -> Self {
        Self {
            samples: VecDeque::new(),
            max: 60,
        }
    }
}

impl LatencyWindow {
    pub fn push_ms(&mut self, ms: f32) {
        if self.samples.len() == self.max {
            self.samples.pop_front();
        }
        self.samples.push_back(ms);
    }

    pub fn avg_ms(&self) -> Option<f32> {
        if self.samples.is_empty() {
            return None;
        }
        Some(self.samples.iter().sum::<f32>() / self.samples.len() as f32)
    }

    pub fn sample_count(&self) -> usize {
        self.samples.len()
    }

    #[cfg(test)]
    pub fn latest_ms(&self) -> Option<f32> {
        self.samples.back().copied()
    }
}

#[derive(Resource, Default)]
pub struct ServerLatency {
    pub window: LatencyWindow,
    request_sent_at: Option<Instant>,
}

impl ServerLatency {
    pub fn note_request(&mut self) {
        self.request_sent_at = Some(Instant::now());
    }

    pub fn resolve(&mut self) -> Option<f32> {
        let sent = self.request_sent_at.take()?;
        let ms = sent.elapsed().as_secs_f32() * 1000.0;
        self.window.push_ms(ms);
        Some(ms)
    }
}

#[cfg(test)]
mod latency_tests {
    use super::*;

    #[test]
    fn window_averages_and_rolls_off() {
        let mut w = LatencyWindow {
            max: 3,
            ..Default::default()
        };
        w.push_ms(10.0);
        w.push_ms(20.0);
        w.push_ms(30.0);
        assert_eq!(w.sample_count(), 3);
        assert_eq!(w.avg_ms().unwrap(), 20.0);
        assert_eq!(w.latest_ms().unwrap(), 30.0);
        w.push_ms(60.0);
        assert_eq!(w.sample_count(), 3);
        assert_eq!(w.avg_ms().unwrap(), 110.0 / 3.0);
    }

    #[test]
    fn empty_window_has_no_avg() {
        let w = LatencyWindow::default();
        assert_eq!(w.avg_ms(), None);
        assert_eq!(w.latest_ms(), None);
    }

    #[test]
    fn resolve_requires_request() {
        let mut latency = ServerLatency::default();
        assert_eq!(latency.resolve(), None);
        latency.note_request();
        assert!(latency.resolve().is_some());
        assert_eq!(latency.resolve(), None);
        assert_eq!(latency.window.sample_count(), 1);
    }
}

#[cfg(test)]
mod sync_tests {
    use super::*;

    #[test]
    fn move_due_waits_for_interval_and_real_motion() {
        assert!(!move_due(0.06, 5.0));
        assert!(move_due(0.1, 5.0));
        assert!(!move_due(0.2, 0.0));
        assert!(!move_due(0.45, 0.01));
        assert!(move_due(0.51, 0.0));
        assert!(move_due(0.12, 0.03));
    }

    #[test]
    fn interp_speed_covers_gap_within_one_update() {
        assert!((interp_speed(1.0, 0.1) - 10.0).abs() < 1e-4);
        assert!((interp_speed(1.0, 0.01) - 20.0).abs() < 1e-4);
        assert!((interp_speed(1.0, 5.0) - 4.0).abs() < 1e-4);
        assert_eq!(interp_speed(0.0, 0.1), 0.0);
    }

    #[test]
    fn vehicle_from_str_maps_all_vehicles() {
        use idlecore_core::Vehicle;
        assert_eq!(vehicle_from_str("Horse"), Some(Vehicle::Bicycle));
        assert_eq!(vehicle_from_str("Car"), Some(Vehicle::Bicycle));
        assert_eq!(vehicle_from_str("Bicycle"), Some(Vehicle::Bicycle));
        assert_eq!(vehicle_from_str("Scooter"), Some(Vehicle::Scooter));
        assert_eq!(vehicle_from_str("Motorcycle"), Some(Vehicle::Motorcycle));
        assert_eq!(vehicle_from_str("Boat"), Some(Vehicle::Boat));
        assert_eq!(vehicle_from_str("Airplane"), Some(Vehicle::Airplane));
        assert_eq!(vehicle_from_str("None"), None);
        assert_eq!(vehicle_from_str("bicycle"), None);
        assert_eq!(vehicle_from_str(""), None);
    }

    #[test]
    fn axial_tile_distance_matches_cube_math() {
        assert_eq!(axial_tile_distance((0, 0), (3, 0)), 3);
        assert_eq!(axial_tile_distance((0, 0), (2, -2)), 2);
        assert_eq!(axial_tile_distance((5, 3), (5, 3)), 0);
        assert_eq!(
            axial_tile_distance((2, -2), (0, 0)),
            axial_tile_distance((0, 0), (2, -2))
        );
        assert_eq!(axial_tile_distance((0, 0), (1, 0)), 1);
        assert_eq!(axial_tile_distance((0, 0), (1, -1)), 1);
    }

    #[test]
    fn movement_report_reduces_delta() {
        let (dir, speed) = movement_report(Vec2::new(0.0, 0.0), Vec2::new(3.0, 4.0), 1.0).unwrap();
        assert!((dir - Vec2::new(0.6, 0.8)).length() < 1e-5);
        assert!((speed - 5.0).abs() < 1e-5);
    }

    #[test]
    fn movement_report_ignores_jitter() {
        assert!(movement_report(Vec2::new(0.0, 0.0), Vec2::new(0.2, 0.1), 2.0).is_none());
        assert!(movement_report(Vec2::new(1.0, 1.0), Vec2::new(1.0, 1.0), 2.0).is_none());
    }

    #[test]
    fn movement_report_scales_speed_with_dt() {
        let (_, speed) = movement_report(Vec2::ZERO, Vec2::new(6.0, 0.0), 2.0).unwrap();
        assert!((speed - 3.0).abs() < 1e-5);
        let (_, speed) = movement_report(Vec2::ZERO, Vec2::new(6.0, 0.0), 0.5).unwrap();
        assert!((speed - 12.0).abs() < 1e-5);
    }
}

pub fn stump_blocks(net: &Net, sx: i32, sy: i32) -> bool {
    use crate::net::gen::SceneryStumpTableAccess;
    let now = crate::time_ext::now_unix_secs();
    let guard = net.conn.lock().unwrap();
    guard
        .as_ref()
        .and_then(|c| c.db.scenery_stump().key().find(&idlecore_core::scenery::stump_key(sx, sy)))
        .is_some_and(|s| s.regrow_at > now)
}

pub fn scenery_trunk_local(sx: i32, sy: i32, spot: &idlecore_core::scenery::TreeSpot) -> Vec2 {
    let (q, r) = idlecore_core::slots::slot_tile(sx, sy);
    let (cx, cy) = idlecore_core::grid::tile_center_global(q, r);
    let (ox, oy) = idlecore_core::scenery::trunk_offset_in_tile(sx, sy, spot);
    crate::floating_origin::server_to_local(cx + ox as f64, cy + oy as f64)
}

pub(crate) fn scenery_tree_in_swing(net: &Net, me: Vec2, angle: f32) -> Option<(i32, i32)> {
    let facing = Vec2::from_angle(angle);
    let (psx, psy) = idlecore_core::slots::world_pos_to_slot(me.x, me.y);
    let reach = idlecore_core::scenery::CHOP_REACH as f32 - 0.4;
    let mut best: Option<(f32, i32, i32)> = None;
    for sx in psx - 2..=psx + 2 {
        for sy in psy - 2..=psy + 2 {
            let Some(spot) = idlecore_core::scenery::tree_at_slot(sx, sy) else { continue };
            let to = scenery_trunk_local(sx, sy, &spot) - me;
            let d = to.length();
            let ahead = d < 0.8 || to.normalize_or_zero().dot(facing) > 0.2;
            if d <= reach && ahead && best.is_none_or(|b| d < b.0) && !stump_blocks(net, sx, sy) {
                best = Some((d, sx, sy));
            }
        }
    }
    best.map(|(_, sx, sy)| (sx, sy))
}

fn nearest_scenery_tree(net: &Net, me: Vec2) -> Option<(i32, i32)> {
    let (psx, psy) = idlecore_core::slots::world_pos_to_slot(me.x, me.y);
    let reach = idlecore_core::scenery::CHOP_REACH as f32 - 0.4;
    let mut best: Option<(f32, i32, i32)> = None;
    for sx in psx - 2..=psx + 2 {
        for sy in psy - 2..=psy + 2 {
            let Some(spot) = idlecore_core::scenery::tree_at_slot(sx, sy) else { continue };
            let d = scenery_trunk_local(sx, sy, &spot).distance(me);
            if d <= reach && best.is_none_or(|b| d < b.0) && !stump_blocks(net, sx, sy) {
                best = Some((d, sx, sy));
            }
        }
    }
    best.map(|(_, sx, sy)| (sx, sy))
}
