mod gen;
mod protocol;

use anyhow::anyhow;
use futures_util::{SinkExt, StreamExt};
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::protocol::Message;
use tokio_tungstenite::WebSocketStream;

use spacetimedb_sdk::__codegen::{TableLike, TableWithPrimaryKey, WithDelete, WithInsert};
use spacetimedb_sdk::DbContext;
use crate::gen::*;
use crate::protocol::{ClientMsg, PlayerSnapshot, RawRow, ServerMsg};

const DEFAULT_SERVER_URI: &str = "https://db.nestfeed.app";
const DEFAULT_MODULE_NAME: &str = "nestfeed";
const DEFAULT_WS_ADDR: &str = "127.0.0.1:9400";

fn server_uri() -> String {
    std::env::var("SPACETIMEDB_URI").unwrap_or_else(|_| DEFAULT_SERVER_URI.into())
}
fn module_name() -> String {
    std::env::var("SPACETIMEDB_MODULE").unwrap_or_else(|_| DEFAULT_MODULE_NAME.into())
}
fn ws_addr() -> String {
    std::env::var("BRIDGE_WS_ADDR").unwrap_or_else(|_| DEFAULT_WS_ADDR.into())
}

type ConnSlot = Arc<Mutex<DbConnection>>;

type IdentitySlot = Arc<Mutex<Option<String>>>;
type ConnErrorSlot = Arc<Mutex<Option<String>>>;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = tracing_subscriber::fmt().init();

    let identity = Arc::new(Mutex::new(None::<String>));
    let conn_err = Arc::new(Mutex::new(None::<String>));

    let (broadcast_tx, broadcast_rx) = tokio::sync::broadcast::channel::<ServerMsg>(1024);
    let conn = {
        let id = identity.clone();
        let err = conn_err.clone();
        let bcast = broadcast_tx.clone();
        let bcast_conn = bcast.clone();
        let builder = DbConnection::builder()
            .with_uri(server_uri())
            .with_database_name(module_name())
            .on_connect(move |_ctx, ident, _token| {
                tracing::info!("SpacetimeDB connected as {}", ident);
                *id.lock().unwrap() = Some(ident.to_string());
                let _ = bcast_conn.send(ServerMsg::Connected { identity: ident.to_string() });
            })
            .on_connect_error(move |_ctx, e, _next| {
                let msg = e.to_string();
                tracing::error!("SpacetimeDB connect error: {msg}");
                *err.lock().unwrap() = Some(msg);
            });
        let conn = builder.build().map_err(|e| anyhow!("{e:?}"))?;

        conn.db.player().on_insert({
            let bcast = bcast.clone();
            move |_ctx, row| {
                let snap = PlayerSnapshot::from_player(row);
                let _ = bcast.send(ServerMsg::Row {
                    table: "player".into(),
                    op: "insert".into(),
                    data: Some(snap),
                });
            }
        });
        conn.db.player().on_update({
            let bcast = bcast.clone();
            move |_ctx, _old, new| {
                let snap = PlayerSnapshot::from_player(new);
                let _ = bcast.send(ServerMsg::Row {
                    table: "player".into(),
                    op: "update".into(),
                    data: Some(snap),
                });
            }
        });
        conn.db.player().on_delete({
            let bcast = bcast.clone();
            move |_ctx, row| {
                let snap = PlayerSnapshot::from_player(row);
                let _ = bcast.send(ServerMsg::Row {
                    table: "player".into(),
                    op: "delete".into(),
                    data: Some(snap),
                });
            }
        });

        macro_rules! raw_table {
            ($table:ident, $name:literal) => {{
                let bcast_ins = bcast.clone();
                conn.db.$table().on_insert(move |_ctx, row| {
                    let _ = bcast_ins.send(ServerMsg::RawRow {
                        table: $name.into(),
                        op: "insert".into(),
                        data: Some(RawRow::from_sats(row)),
                    });
                });
                let bcast_upd = bcast.clone();
                conn.db.$table().on_update(move |_ctx, _old, new| {
                    let _ = bcast_upd.send(ServerMsg::RawRow {
                        table: $name.into(),
                        op: "update".into(),
                        data: Some(RawRow::from_sats(new)),
                    });
                });
                let bcast_del = bcast.clone();
                conn.db.$table().on_delete(move |_ctx, row| {
                    let _ = bcast_del.send(ServerMsg::RawRow {
                        table: $name.into(),
                        op: "delete".into(),
                        data: Some(RawRow::from_sats(row)),
                    });
                });
            }};
        }
        raw_table!(hex_tile, "hex_tile");
        raw_table!(mob, "mob");
        raw_table!(world_object, "world_object");
        raw_table!(territory, "territory");
        raw_table!(capital, "capital");
        raw_table!(defense_structure, "defense_structure");
        raw_table!(combat_event, "combat_event");

        conn.subscription_builder()
            .on_error(|_ctx, err| {
                tracing::error!("SpacetimeDB subscription error: {err}");
            })
            .on_applied(|_ctx| {
                tracing::info!("SpacetimeDB subscription applied");
            })
            .subscribe_to_all_tables();

        conn
    };

    tracing::info!("SpacetimeDB connection established (pumping on background thread)");
    let pump = conn.run_threaded();
    tracing::info!("WS bridge listening on {}", ws_addr());

    let conn_slot: ConnSlot = Arc::new(Mutex::new(conn));
    let identity_slot = identity;
    let conn_err_slot = conn_err;

    tokio::spawn(cache_count_logger(conn_slot.clone()));

    run_ws_server(&conn_slot, &broadcast_rx, &identity_slot, &conn_err_slot, &ws_addr()).await?;
    if let Err(e) = pump.join() {
        tracing::error!("pump thread exited with {e:?}");
    }

    Ok(())
}

async fn run_ws_server(
    conn_slot: &ConnSlot,
    bcast_rx: &tokio::sync::broadcast::Receiver<ServerMsg>,
    identity_slot: &IdentitySlot,
    conn_err_slot: &ConnErrorSlot,
    addr: &str,
) -> anyhow::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    tracing::info!("accepting on {addr}");

    loop {
        let (tcp, _addr) = listener.accept().await?;
        let peer = tcp.peer_addr().map(|a| a.to_string()).unwrap_or("<unknown>".into());
        let ws = match accept_async(tcp).await {
            Ok(ws) => ws,
            Err(e) => {
                tracing::warn!("handshake with {peer} failed: {e}");
                continue;
            }
        };
        tracing::info!("client {peer} connected");
        let conn_slot2 = conn_slot.clone();
        let bcast_rx2 = bcast_rx.resubscribe();
        let identity_slot2 = identity_slot.clone();
        let conn_err_slot2 = conn_err_slot.clone();
        let peer2 = peer.clone();
        let _ = tokio::spawn(async move {
            if let Err(e) = handle_client(ws, conn_slot2, bcast_rx2, identity_slot2, conn_err_slot2).await {
                tracing::debug!("client {peer2} closed: {e:?}");
            }
        });
    }
}

fn reducer_cb(
    name: &'static str,
    tx: tokio::sync::mpsc::UnboundedSender<ServerMsg>,
) -> Box<dyn FnOnce(
    &ReducerEventContext,
    Result<Result<(), String>, spacetimedb_sdk::__codegen::InternalError>,
) + Send + 'static> {
    Box::new(move |_ctx, res| {
        let (ok, message) = match &res {
            Ok(Ok(())) => (true, format!("{name}: ok")),
            Ok(Err(e)) => (false, e.clone()),
            Err(e) => (false, format!("{name}: send error: {e}")),
        };
        let _ = tx.send(ServerMsg::Reducer {
            name: name.into(),
            ok,
            message,
        });
    })
}

async fn handle_client(
    mut ws: WebSocketStream<tokio::net::TcpStream>,
    conn_slot: ConnSlot,
    bcast_rx: tokio::sync::broadcast::Receiver<ServerMsg>,
    identity_slot: IdentitySlot,
    conn_err_slot: ConnErrorSlot,
) -> anyhow::Result<()> {
    let (client_tx, mut client_rx) = tokio::sync::mpsc::unbounded_channel::<ServerMsg>();

    {
        let conn = conn_slot.lock().unwrap();
        use spacetimedb_sdk::__codegen::TableLike;
        let snap_player = conn.db.player().iter().collect::<Vec<_>>();
        let snap_hex = conn.db.hex_tile().iter().collect::<Vec<_>>();
        let snap_capital = conn.db.capital().iter().collect::<Vec<_>>();
        let snap_territory = conn.db.territory().iter().collect::<Vec<_>>();
        let snap_mob = conn.db.mob().iter().collect::<Vec<_>>();
        let snap_object = conn.db.world_object().iter().collect::<Vec<_>>();
        let snap_defense = conn.db.defense_structure().iter().collect::<Vec<_>>();
        let snap_combat = conn.db.combat_event().iter().collect::<Vec<_>>();
        drop(conn);
        for p in snap_player {
            let _ = client_tx.send(ServerMsg::Row {
                table: "player".into(),
                op: "insert".into(),
                data: Some(PlayerSnapshot::from_player(&p)),
            });
        }
        for h in snap_hex {
            let _ = client_tx.send(ServerMsg::RawRow {
                table: "hex_tile".into(),
                op: "insert".into(),
                data: Some(RawRow::from_sats(&h)),
            });
        }
        for r in snap_capital {
            let _ = client_tx.send(ServerMsg::RawRow {
                table: "capital".into(),
                op: "insert".into(),
                data: Some(RawRow::from_sats(&r)),
            });
        }
        for r in snap_territory {
            let _ = client_tx.send(ServerMsg::RawRow {
                table: "territory".into(),
                op: "insert".into(),
                data: Some(RawRow::from_sats(&r)),
            });
        }
        for r in snap_mob {
            let _ = client_tx.send(ServerMsg::RawRow {
                table: "mob".into(),
                op: "insert".into(),
                data: Some(RawRow::from_sats(&r)),
            });
        }
        for r in snap_object {
            let _ = client_tx.send(ServerMsg::RawRow {
                table: "world_object".into(),
                op: "insert".into(),
                data: Some(RawRow::from_sats(&r)),
            });
        }
        for r in snap_defense {
            let _ = client_tx.send(ServerMsg::RawRow {
                table: "defense_structure".into(),
                op: "insert".into(),
                data: Some(RawRow::from_sats(&r)),
            });
        }
        for r in snap_combat {
            let _ = client_tx.send(ServerMsg::RawRow {
                table: "combat_event".into(),
                op: "insert".into(),
                data: Some(RawRow::from_sats(&r)),
            });
        }
        tracing::info!("queued initial snapshot: {} players, {} hex_tiles", {
            let conn = conn_slot.lock().unwrap();
            conn.db.player().count()
        }, {
            let conn = conn_slot.lock().unwrap();
            conn.db.hex_tile().count()
        });
    }

    let connect = {
        let deadline = tokio::time::Instant::now() + tokio::time::Duration::from_secs(30);
        loop {
            if let Some(id) = identity_slot.lock().unwrap().clone() {
                break ServerMsg::Connected { identity: id };
            }
            if let Some(e) = conn_err_slot.lock().unwrap().clone() {
                break ServerMsg::Error { message: e };
            }
            if tokio::time::Instant::now() >= deadline {
                break ServerMsg::Error {
                    message: "SpacetimeDB connection not established in time".into(),
                };
            }
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }
    };
    send_json(&mut ws, &connect).await?;

    let mut bcast_sub = bcast_rx.resubscribe();

    loop {
        tokio::select! {
            next = ws.next() => {
                match next {
                    None => return Ok(()),
                    Some(item) => match item {
                        Ok(Message::Text(t)) => {
                            let body = t.as_str();
                            match serde_json::from_str::<ClientMsg>(body) {
                                Ok(cmd) => {
                                    if let Err(e) = dispatch(&conn_slot, client_tx.clone(), cmd).await {
                                        tracing::warn!("dispatch error: {e:?}");
                                    }
                                }
                                Err(e) => {
                                    tracing::warn!("bad client msg: {body}: {e}");
                                    let _ = send_json(&mut ws, &ServerMsg::Error { message: e.to_string() }).await;
                                }
                            }
                        }
                        Ok(Message::Ping(_)) => {
                            let _ = ws.send(Message::Pong(vec![])).await;
                        }
                        Ok(Message::Close(_)) => return Ok(()),
                        Ok(_) => {  }
                        Err(e) => {
                            tracing::debug!("ws recv error: {e:?}");
                            return Ok(());
                        }
                    },
                }
            }
            res = client_rx.recv() => {
                match res {
                    Some(msg) => {
                        if send_json(&mut ws, &msg).await.is_err() {
                            return Ok(());
                        }
                    }
                    None => return Ok(()),
                }
            }
            ev = bcast_sub.recv() => {
                match ev {
                    Ok(msg) => {
                        if send_json(&mut ws, &msg).await.is_err() {
                            return Ok(());
                        }
                    }
                    Err(_) => {  }
                }
            }
        }
    }
}

async fn send_json(ws: &mut WebSocketStream<tokio::net::TcpStream>, msg: &ServerMsg) -> anyhow::Result<()> {
    let s = serde_json::to_string(msg).map_err(|e| anyhow!("{e:?}"))?;
    ws.send(Message::Text(s.into()))
        .await
        .map_err(|e| anyhow!("{e:?}"))
}

async fn dispatch(
    conn_slot: &ConnSlot,
    tx: tokio::sync::mpsc::UnboundedSender<ServerMsg>,
    cmd: ClientMsg,
) -> anyhow::Result<()> {
    let result: spacetimedb_sdk::Result<()> = {
        let conn = conn_slot.lock().unwrap();
        let reducers = &conn.reducers;
        match cmd {
            ClientMsg::Connect => Ok(()),
            ClientMsg::Login { name } => {
                reducers.login_then(name, reducer_cb("login", tx.clone()))
            }
            ClientMsg::UpdateProfile { display_name, avatar, bio } => {
                reducers.update_profile_then(display_name, avatar, bio, reducer_cb("update_profile", tx.clone()))
            }
            ClientMsg::Move { dir_x, dir_y, intended_speed, dt, to_x, to_y } => {
                reducers.move_player_then(dir_x, dir_y, intended_speed, dt, to_x, to_y, reducer_cb("move_player", tx.clone()))
            }
            ClientMsg::Heartbeat => {
                reducers.heartbeat_then(reducer_cb("heartbeat", tx.clone()))
            }
            ClientMsg::Plant { hex_id, plant_type } => {
                reducers.plant_then(hex_id, plant_type, reducer_cb("plant", tx.clone()))
            }
            ClientMsg::Harvest { hex_id } => {
                reducers.harvest_then(hex_id, reducer_cb("harvest", tx.clone()))
            }
            ClientMsg::Clean { hex_id } => {
                reducers.clean_then(hex_id, reducer_cb("clean", tx.clone()))
            }
            ClientMsg::ClaimIdle => {
                reducers.claim_idle_gains_then(reducer_cb("claim_idle", tx.clone()))
            }
            ClientMsg::Gather { object_id } => {
                reducers.gather_object_then(object_id, reducer_cb("gather", tx.clone()))
            }
            ClientMsg::Attack { direction } => {
                reducers.player_attack_then(direction, reducer_cb("attack", tx.clone()))
            }
            ClientMsg::Teleport { q, r } => {
                let tx2 = tx.clone();
                let tq = q;
                let tr = r;
                reducers.teleport_player_then(q, r, move |_ctx, res| {
                    let (ok, message) = match &res {
                        Ok(Ok(())) => (true, format!("teleport ok -> hex ({tq},{tr})")),
                        Ok(Err(e)) => (false, e.clone()),
                        Err(e) => (false, format!("teleport send error: {e}")),
                    };
                    if ok {
                        let _ = tx2.send(ServerMsg::Teleport { q: tq, r: tr });
                    }
                    let _ = tx2.send(ServerMsg::Reducer { name: "teleport".into(), ok, message });
                })
            }
        }
    };
    result.map_err(|e| anyhow!("{e:?}"))
}

async fn cache_count_logger(conn_slot: ConnSlot) {
    let mut i = 0usize;
    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
        i += 1;
        let counts = {
            let conn = conn_slot.lock().unwrap();
            format!(
                "player={} hex_tile={} capital={} territory={} combat_event={}",
                conn.db.player().count(),
                conn.db.hex_tile().count(),
                conn.db.capital().count(),
                conn.db.territory().count(),
                conn.db.combat_event().count(),
            )
        };
        tracing::info!("cache[{i}]: {counts}");
    }
}
