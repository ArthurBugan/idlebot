use super::hud::{reducer_report, send_reducer};
use idlecore_core::world_object::{OBJ_CAMPFIRE, OBJ_GRASS, OBJ_LOG, OBJ_ROCK, OBJ_TREE};
use idlecore_core::crafting::{AXE, HOE, PICKAXE, SHOVEL, WATERING_CAN};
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

mod callbacks;
mod remote;
mod token;
mod interact;
mod sync;
mod steam;
mod reconnect;
mod version;
use callbacks::*;
pub use remote::*;
pub use token::*;
pub use interact::*;
pub(crate) use sync::*;
pub use steam::LoginMode;
pub use version::told;

pub const SERVER_URI: &str = "https://db.nestfeed.app";
pub const MODULE_NAME: &str = "nestfeed";

static CHOSEN_SERVER: std::sync::RwLock<Option<String>> = std::sync::RwLock::new(None);

pub fn choose_server(uri: String) {
    if let Ok(mut s) = CHOSEN_SERVER.write() {
        *s = Some(uri);
    }
}

pub fn server_uri() -> String {
    CHOSEN_SERVER.read().ok().and_then(|s| s.clone()).or_else(|| std::env::var("IDLEBOT_SERVER").ok()).unwrap_or_else(|| SERVER_URI.to_string())
}

#[derive(Debug, Clone)]
pub enum NetEvent {
    Connected {
        identity: String,
    },
    ConnectError(String),
    Disconnected(String),
    StaleToken,
    AuthMode(Option<String>),
    Version(Option<idlecore_core::protocol::Offer>),
    SteamAnswer(Result<String, String>),
    Entered(String),
    SessionOver,
    SignedOut,
    Notice(String),
    ReducerResult {
        name: &'static str,
        ok: bool,
        msg: String,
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

const TOLD: [&str; 16] = ["delete_account", "tale", "farm", "pet", "folk", "say", "befriend", "unfriend", "silence", "rename_hero", "choose_hero", "party_invite", "party_accept", "party_decline", "party_leave", "revive_ally"];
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
    pub auth: Option<Option<String>>,
    pub ticket: Option<String>,
    pub needs_name: bool,
    pub outdated: bool,
    greeted: bool,
    held_mode: Option<Option<String>>,
    pub notice: Option<String>,
    pub notes: Vec<String>,
    auth_retried: bool,
    line: reconnect::Line,
    epoch: std::sync::Arc<std::sync::atomic::AtomicU64>,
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
            auth: None,
            ticket: None,
            needs_name: false,
            outdated: false,
            greeted: false,
            held_mode: None,
            notice: None,
            notes: Vec::new(),
            auth_retried: false,
            line: Default::default(),
            epoch: Default::default(),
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

    pub fn drain(&mut self) {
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
                    self.auth_retried = false;
                    self.line.up();
                    self.log_line("Connected to SpacetimeDB");
                    (self.auth, self.greeted, self.held_mode) = (None, false, None);
                    self.ask_version();
                    self.ask_auth_mode();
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
                    self.hang_up();
                    self.log_line("token rejected (server re-key?) — reconnecting anonymously");
                    self.connect();
                }
                NetEvent::Disconnected(reason) => {
                    self.status = NetStatus::Disconnected;
                    self.hang_up();
                    warn!("disconnected: {reason}");
                    self.log_line(version::why_down(&reason));
                }
                NetEvent::AuthMode(url) => self.mode_arrived(url),
                NetEvent::Version(offer) => self.version(offer),
                NetEvent::SteamAnswer(answer) => self.steam_answer(answer),
                NetEvent::SessionOver => {
                    if self.address.take().is_some() {
                        self.notice = Some("Sua sessão terminou. Entre de novo".to_string());
                    }
                }
                NetEvent::SignedOut => self.signed_out(),
                NetEvent::Notice(text) => self.notes.push(text),
                NetEvent::Entered(address) => {
                    save_last_username(&address);
                    self.address = Some(address);
                }
                NetEvent::ReducerResult { name: "steam", ok, msg } => self.steam_result(ok, told(&msg)),
                NetEvent::ReducerResult { name: "delete_account", ok: true, .. } => self.account_gone(),
                NetEvent::ReducerResult { name, ok, msg } => {
                    let msg = told(&msg);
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
                            self.address = None;
                            self.notice = Some(msg.clone());
                            self.log_line(&format!("login FAILED: {msg}"));
                        }
                        continue;
                    }
                    if matches!(name, "equip_vehicle" | "shrine" | "sail" | "use") && !ok {
                        crate::places::travel::release();
                    }
                    if !ok && TOLD.contains(&name) {
                        self.notes.push(msg.clone());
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
                NetEvent::ServerMessage(msg) => self.log_line(&msg),
            }
        }
    }

    pub fn sign_out(&mut self) {
        let tx = self.tx.clone();
        let sent = self.conn.lock().unwrap().as_ref().is_some_and(|conn| {
            use super::gen::logout_reducer::logout;
            conn.reducers.logout_then(move |_ctx, _res| {
                let _ = tx.send(NetEvent::SignedOut);
            }).is_ok()
        });
        if !sent {
            self.signed_out();
        }
    }

    fn signed_out(&mut self) {
        (self.address, self.pending_name, self.ticket) = (None, None, None);
        (self.needs_name, self.notice, self.auth) = (false, None, None);
        self.players.clear();
        self.notes.clear();
        self.hang_up();
        self.status = NetStatus::Disconnected;
        #[cfg(target_arch = "wasm32")]
        if let Some(w) = web_sys::window() {
            let _ = w.location().reload();
        }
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
        self.notice = None;
        if self.login_mode() == LoginMode::Name {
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
        if !crate::stream::admin::ready() {
            return;
        }
        if self.outdated || !matches!(self.status, NetStatus::Disconnected) {
            return;
        }
        self.status = NetStatus::Connecting;
        let saved = load_saved_token();
        let had_saved = saved.is_some();
        let tx = self.tx.clone();

        let epoch = self.epoch.clone();
        let mine = epoch.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        let current = move || epoch.load(std::sync::atomic::Ordering::Relaxed) == mine;
        let refused = {
            let (tx, current) = (tx.clone(), current.clone());
            move |msg: String| {
                if !current() {
                    return;
                }
                let stale = had_saved && is_auth_error(&msg);
                tx.send(NetEvent::ConnectError(msg)).ok();
                if stale {
                    clear_saved_token();
                    tx.send(NetEvent::StaleToken).ok();
                }
            }
        };

        let builder = DbConnection::builder()
            .with_uri(server_uri())
            .with_database_name(MODULE_NAME)
            .with_token(saved)
            .on_connect({
                let (tx, current) = (tx.clone(), current.clone());
                move |_ctx, identity, token| {
                    save_token(&identity.to_string(), token);
                    if current() {
                        tx.send(NetEvent::Connected { identity: identity.to_string() }).ok();
                    }
                }
            })
            .on_connect_error({
                let refused = refused.clone();
                move |_ctx, err, _next| refused(err.to_string())
            })
            .on_disconnect({
                let (tx, current) = (tx.clone(), current.clone());
                move |_ctx, reason, _next| {
                    if current() {
                        tx.send(NetEvent::Disconnected(format!("{reason:?}"))).ok();
                    }
                }
            });

        let dirty = self.players_dirty.clone();
        let td_dirty = self.td_dirty.clone();
        let conn_slot = self.conn.clone();
        let ready = move |conn: DbConnection| {
            let mut slot = conn_slot.lock().unwrap();
            if !current() {
                let _ = conn.disconnect();
                return;
            }
            register_net_callbacks(&conn, tx, dirty, td_dirty);
            #[cfg(target_arch = "wasm32")]
            conn.run_background_task();
            *slot = Some(conn);
        };
        #[cfg(target_arch = "wasm32")]
        spawn_local(async move {
            match builder.build().await {
                Ok(conn) => ready(conn),
                Err(e) => refused(e.to_string()),
            }
        });
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || match builder.build() {
            Ok(conn) => ready(conn),
            Err(e) => refused(format!("{e:?} {e}")),
        });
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

pub struct NetPlugin;

impl Plugin for NetPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Net::default())
            .init_resource::<PositionSync>()
            .init_resource::<super::fishing::FishingSeen>()
            .add_systems(Update, (super::fishing::update_fishing_visuals, super::fishing::update_player_pose))
            .add_plugins(super::login::LoginPlugin)
            .add_plugins(super::td::TdPlugin)
            .add_systems(Startup, (auto_connect, reconnect::spawn_banner))
            .add_systems(Update, (reconnect::show_banner, version::show_outdated, version::press_reload))
            .add_systems(PreUpdate, (net_frame_tick, net_drain, reconnect::keep_the_line, super::region::region_subscriptions).chain())
            .add_systems(
                Update,
                (
                    animate_remote_markers,
                    sync_remote_players,
                    sync_player_position,
                    interact_key_press,
                    super::hud::toggle_debug_hud,
                ),
            );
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
