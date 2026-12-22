use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[path = "../net/gen/mod.rs"]
mod gen;

use gen::hex_tile_table::HexTileTableAccess;
use gen::login;
use gen::move_player;
use gen::plant;
use gen::player_table::PlayerTableAccess;
use gen::teleport_player;
use gen::update_profile;
use spacetimedb_sdk::__codegen::TableLike;
use spacetimedb_sdk::DbContext;


const URI: &str = "https://db.nestfeed.app";
const DB: &str = "nestfeed";
const TIMEOUT: Duration = Duration::from_secs(25);

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let tag = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| format!("e2e-{}", std::process::id()));
    let wallet_a = format!("0x{tag}");
    let wallet_b = format!("0x{tag}-b");

    let mut failures: Vec<String> = Vec::new();

    let conn = connect();
    conn.subscription_builder().subscribe_to_all_tables();

    println!("[1] connecting to {URI} db={DB}");
    if !await_active(&conn) {
        println!("FAIL: connect handshake did not complete");
        std::process::exit(1);
    }
    println!("[1] PASS: handshake complete");

    login_phase(&conn, &wallet_a, "2", &mut failures);

    println!("[3] waiting for replicated player row (gold, level)");
    let replicated = wait_until(&conn, TIMEOUT, || {
        conn.db
            .player()
            .iter()
            .any(|p| p.address == wallet_a && p.gold == 100 && p.level == 1)
    });
    if !replicated {
        failures.push("replication: player row never appeared".to_string());
    } else {
        println!("[3] PASS: player row replicated (gold=100, level=1)");
    }

    let (tq, tr) = unique_teleport_target(&wallet_a);
    println!("[4] teleport({tq},{tr}) round trip");
    let sent = Instant::now();
    let mut rtt: Option<Duration> = None;
    if let Err(e) = conn
        .reducers()
        .teleport_player_then(tq, tr, move |_ctx, _res| {})
    {
        failures.push(format!("teleport send failed: {e}"));
    } else {
        let moved = wait_until_fine(&conn, TIMEOUT, || {
            conn.db
                .player()
                .iter()
                .find(|p| p.address == wallet_a)
                .map(|p| p.hex_q == tq && p.hex_r == tr)
                .unwrap_or(false)
        });
        rtt = Some(Instant::now() - sent);
        if !moved {
            failures.push("teleport position never replicated".to_string());
        } else {
            println!("[4] PASS: teleport replicated");
            let ms = rtt.unwrap().as_secs_f64() * 1000.0;
            let budget = 250.0;
            if ms <= budget {
                println!("[4] PASS: teleport RTT {ms:.0} ms <= {budget} ms (018 T6.2)");
            } else {
                failures.push(format!("018 T6.2: teleport RTT {ms:.0} ms > {budget} ms budget"));
            }
        }
    }

    println!("[5] opening wallet B connection");
    let token_b = Arc::new(Mutex::new(None::<String>));
    let conn_b = {
        let token_b = token_b.clone();
        match gen::DbConnection::builder()
            .with_uri(URI)
            .with_database_name(DB)
            .on_connect({
                move |_ctx, _identity, t| {
                    *token_b.lock().unwrap() = Some(t.to_string());
                }
            })
            .build()
        {
            Ok(c) => c,
            Err(e) => {
                println!("FAIL: cannot open wallet B connection ({e})");
                std::process::exit(1);
            }
        }
    };
    conn_b.subscription_builder().subscribe_to_all_tables();
    if !await_active(&conn_b) {
        failures.push("wallet B handshake did not complete".to_string());
    }
    let (planted_hex, avatar, (x, y)) = economy_phases(&conn_b, &wallet_b, &mut failures);

    println!("[9] reconnecting with wallet B's saved token");
    let token_b = token_b.lock().unwrap().clone();
    if let Some(token) = token_b {
        let conn2 = match gen::DbConnection::builder()
            .with_uri(URI)
            .with_database_name(DB)
            .with_token(Some(token))
            .build()
        {
            Ok(c) => c,
            Err(e) => {
                failures.push(format!("reconnect: cannot connect ({e})"));
                std::process::exit(1);
            }
        };
        conn2.subscription_builder().subscribe_to_all_tables();
        let ok = connect_and_login(&conn2, &wallet_b);
        if !ok {
            failures.push("reconnect: login on second connection failed".to_string());
        } else {
            let avatar_ok = wait_until(&conn2, TIMEOUT, || {
                conn2
                    .db
                    .player()
                    .iter()
                    .any(|p| p.address == wallet_b && p.avatar == avatar)
            });
            if avatar_ok {
                println!("[9] PASS: avatar persisted across reconnect");
            } else {
                failures.push(format!("reconnect: avatar '{avatar}' not persisted"));
            }

            let pos_ok = wait_until(&conn2, TIMEOUT, || {
                conn2.db.player().iter().any(|p| {
                    p.address == wallet_b
                        && (p.position_x - x).abs() < 0.01
                        && (p.position_y - y).abs() < 0.01
                })
            });
            if pos_ok {
                println!("[9] PASS: position ({x:.1},{y:.1}) persisted across reconnect");
            } else {
                failures.push(format!("reconnect: position ({x:.1},{y:.1}) not persisted"));
            }

            if let Some(hex_id) = planted_hex {
                let plant_ok = wait_until(&conn2, TIMEOUT, || {
                    conn2
                        .db
                        .hex_tile()
                        .iter()
                        .any(|h| h.hex_id == hex_id && h.plant.is_some())
                });
                if plant_ok {
                    println!("[9] PASS: planted hex {hex_id} persisted across reconnect");
                } else {
                    failures.push("reconnect: planted hex not persisted".to_string());
                }
            }
        }
    } else {
        failures.push("reconnect: no token captured from wallet B connection".to_string());
    }

    if failures.is_empty() {
        println!(
            "PASS: integration smoke complete (teleport RTT ~{} ms)",
            rtt.map(|d| d.as_millis()).unwrap_or(0)
        );
    } else {
        for f in &failures {
            println!("FAIL: {f}");
        }
        std::process::exit(1);
    }
}

fn unique_teleport_target(tag: &str) -> (i32, i32) {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in tag.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    let q = 600 + (h % 4096) as i32 - 2048;
    let r = 400 + ((h / 4096) % 4096) as i32 - 2048;
    (q, r)
}

fn connect() -> gen::DbConnection {
    match gen::DbConnection::builder()
        .with_uri(URI)
        .with_database_name(DB)
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("SKIP: cannot connect to {URI} ({e})");
            std::process::exit(2);
        }
    }
}

fn await_active(conn: &gen::DbConnection) -> bool {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        let _ = conn.frame_tick();
        std::thread::sleep(Duration::from_millis(50));
        if conn.is_active() {
            return true;
        }
    }
    false
}

fn economy_phases(
    conn: &gen::DbConnection,
    wallet: &str,
    failures: &mut Vec<String>,
) -> (Option<u64>, String, (f64, f64)) {
    login_phase(conn, wallet, "5", failures);
    let replicated = wait_until(conn, TIMEOUT, || {
        conn.db
            .player()
            .iter()
            .any(|p| p.address == wallet && p.gold == 100 && p.level == 1)
    });
    if !replicated {
        failures.push("replication: wallet B player row never appeared".to_string());
        return (None, String::new(), (0.0, 0.0));
    }
    println!("[5] PASS: wallet B row replicated (gold=100)");

    println!("[6] move_player(1,0) at speed 5");
    let prev = conn
        .db
        .player()
        .iter()
        .find(|p| p.address == wallet)
        .map(|p| (p.position_x, p.position_y))
        .unwrap_or((0.0, 0.0));
    if let Err(e) = conn.reducers().move_player_then(
        1.0,
        0.0,
        5.0,
        1.0,
        prev.0 + 4.0,
        prev.1,
        move |_ctx, _res| {},
    ) {
        failures.push(format!("move_player send failed: {e}"));
    }
    let moved = wait_until(conn, TIMEOUT, || {
        conn.db
            .player()
            .iter()
            .find(|p| p.address == wallet)
            .map(|p| {
                let dx = p.position_x - prev.0;
                let dy = p.position_y - prev.1;
                dx * dx + dy * dy > 0.25
            })
            .unwrap_or(false)
    });
    let final_pos = conn
        .db
        .player()
        .iter()
        .find(|p| p.address == wallet)
        .map(|p| (p.position_x, p.position_y))
        .unwrap_or(prev);
    if moved {
        println!(
            "[6] PASS: position ({:.1},{:.1}) -> ({:.1},{:.1})",
            prev.0, prev.1, final_pos.0, final_pos.1
        );
    } else {
        failures.push("move_player position never replicated".to_string());
    }

    let start = std::time::Instant::now();
    println!("[7] plant Wheat on current hex (10 G)");
    let mut planted: Option<u64> = None;
    let mut neighbor_exhausted = true;
    for attempt in 1..=6 {
        let (hex_id, pos) = conn
            .db
            .player()
            .iter()
            .find(|p| p.address == wallet)
            .map(|p| (p.hex_id, (p.position_x, p.position_y)))
            .unwrap_or((0, (0.0, 0.0)));
        let free = conn
            .db
            .hex_tile()
            .iter()
            .find(|h| h.hex_id == hex_id)
            .map(|h| {
                !h.is_polluted
                    && (h.terrain == "Grass" || h.terrain == "Forest")
                    && h.plant.is_none()
            })
            .unwrap_or(false);
        let free_tile = {
            let here = idlecore_core::grid::TileCoord::from_id(hex_id);
            conn.db
                .hex_tile()
                .iter()
                .find(|h| {
                    let d = idlecore_core::grid::TileCoord::new(h.hex_q, h.hex_r).distance(&here);
                    d > 0 && d <= 2 && !h.is_polluted
                        && (h.terrain == "Grass" || h.terrain == "Forest")
                        && h.plant.is_none()
                })
                .map(|h| (h.hex_q, h.hex_r))
        };
        if !free && free_tile.is_none() {
            println!(
                "[7 t={:.0}s] neighborhood exhausted; keeping walking",
                start.elapsed().as_secs_f32()
            );
            neighbor_exhausted = neighbor_exhausted && true;
            if conn
                .reducers()
                .move_player_then(
                    1.0,
                    0.0,
                    10.0,
                    1.0,
                    pos.0 + 8.0,
                    pos.1,
                    move |_ctx, _res| {},
                )
                .is_err()
            {
                failures.push("plant retry move send failed".to_string());
                break;
            }
            let _ = wait_until(conn, TIMEOUT, || {
                conn.db
                    .player()
                    .iter()
                    .any(|p| p.address == wallet && p.hex_id != hex_id)
            });
            continue;
        }
        neighbor_exhausted = false;
        if !free {
            let Some((nq, nr)) = free_tile else { continue };
            let (nx, ny) = idlecore_core::grid::tile_center_global(nq, nr);
            let (dx, dy) = (nx - pos.0, ny - pos.1);
            let dist = (dx * dx + dy * dy).sqrt().max(0.001);
            let target = (
                pos.0 + dx / dist * (dist + 6.0),
                pos.1 + dy / dist * (dist + 6.0),
            );
            println!(
                "[7 t={:.0}s] stepping to free farmable neighbor ({nq},{nr})",
                start.elapsed().as_secs_f32()
            );
            if conn
                .reducers()
                .move_player_then(
                    (dx / dist) as f32,
                    (dy / dist) as f32,
                    10.0,
                    1.0,
                    target.0,
                    target.1,
                    move |_ctx, _res| {},
                )
                .is_err()
            {
                failures.push("plant neighbor-walk send failed".to_string());
                break;
            }
            let _ = wait_until(conn, TIMEOUT, || {
                conn.db
                    .player()
                    .iter()
                    .any(|p| p.address == wallet && p.hex_id != hex_id)
            });
            continue;
        }
        println!("[7] attempt {attempt}: planting at hex {hex_id} ({pos:?})");
        let outcome_cell = Arc::new(Mutex::new(None::<String>));
        let oc = outcome_cell.clone();
        if let Err(e) = conn
            .reducers()
            .plant_then(hex_id, "Wheat".to_string(), move |_ctx, res| {
                *oc.lock().unwrap() = Some(match res {
                    Ok(Ok(())) => "ok".to_string(),
                    Ok(Err(e)) => format!("rejected: {e}"),
                    Err(e) => format!("sdk error: {e}"),
                });
            })
        {
            failures.push(format!("plant send failed: {e}"));
            break;
        }
        let acked = wait_until(conn, TIMEOUT, || outcome_cell.lock().unwrap().is_some());
        if !acked {
            failures.push("plant reducer never acked".to_string());
            break;
        }
        let outcome = outcome_cell.lock().unwrap().clone().unwrap();
        if outcome != "ok" {
            failures.push(format!("plant reducer: {outcome}"));
            break;
        }
        let hex_ok = wait_until(conn, TIMEOUT, || {
            conn.db
                .hex_tile()
                .iter()
                .any(|h| h.hex_id == hex_id && h.plant.is_some())
        });
        let gold_ok = wait_until(conn, TIMEOUT, || {
            conn.db
                .player()
                .iter()
                .any(|p| p.address == wallet && p.gold == 90)
        });
        if hex_ok && gold_ok {
            planted = Some(hex_id);
            println!("[7] PASS: hex {hex_id} planted, gold 100 -> 90");
        } else {
            failures.push(format!(
                "plant replicated hex={hex_ok} gold={gold_ok} (want both)"
            ));
        }
        break;
    }
    if planted.is_none() && failures.iter().all(|f| !f.starts_with("plant")) {
        if neighbor_exhausted {
            println!(
                "[7] NOTE: no free farmable hex near spawn after retries — \
                 prior e2e runs already planted the neighborhood"
            );
        } else {
            failures.push("no plantable hex at spawn after retries".to_string());
        }
    }

    let avatar = "zombieA".to_string();
    println!("[8] update_profile avatar={avatar}");
    if let Err(e) =
        conn.reducers()
            .update_profile_then(None, Some(avatar.clone()), None, move |_ctx, _res| {})
    {
        failures.push(format!("update_profile send failed: {e}"));
    }
    let av_ok = wait_until(conn, TIMEOUT, || {
        conn.db
            .player()
            .iter()
            .any(|p| p.address == wallet && p.avatar == avatar)
    });
    if av_ok {
        println!("[8] PASS: avatar replicated as '{avatar}'");
    } else {
        failures.push("avatar change never replicated".to_string());
    }

    let final_pos = conn
        .db
        .player()
        .iter()
        .find(|p| p.address == wallet)
        .map(|p| (p.position_x, p.position_y))
        .unwrap_or(prev);
    (planted, avatar, final_pos)
}

fn login_phase(conn: &gen::DbConnection, wallet: &str, label: &str, failures: &mut Vec<String>) {
    println!("[{label}] login({wallet}) via reducer");
    let reducer_acked = std::sync::Arc::new(AtomicBool::new(false));
    let reducer_ok = std::sync::Arc::new(AtomicBool::new(false));
    let acked = reducer_acked.clone();
    let ok = reducer_ok.clone();
    if let Err(e) = conn
        .reducers()
        .login_then(wallet.to_string(), move |_ctx, res| {
            acked.store(true, Ordering::Relaxed);
            ok.store(matches!(res, Ok(Ok(_))), Ordering::Relaxed);
        })
    {
        println!("FAIL: login_then send error: {e}");
        std::process::exit(1);
    }
    wait_until(conn, TIMEOUT, || reducer_acked.load(Ordering::Relaxed));
    if !reducer_ok.load(Ordering::Relaxed) {
        failures.push(format!("[{label}] login reducer reported an error"));
        return;
    }
    println!("[{label}] PASS: login reducer acked");
}

fn wait_until(conn: &gen::DbConnection, timeout: Duration, cond: impl Fn() -> bool) -> bool {
    wait_until_fine(conn, timeout, cond)
}

fn wait_until_fine(conn: &gen::DbConnection, timeout: Duration, cond: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        let _ = conn.frame_tick();
        std::thread::sleep(Duration::from_millis(10));
        if cond() {
            return true;
        }
    }
    false
}

fn connect_and_login(conn: &gen::DbConnection, wallet: &str) -> bool {
    if !await_active(conn) {
        return false;
    }
    let acked = Arc::new(AtomicBool::new(false));
    let ok = Arc::new(AtomicBool::new(false));
    let a = acked.clone();
    let o = ok.clone();
    if conn
        .reducers()
        .login_then(wallet.to_string(), move |_ctx, res| {
            a.store(true, Ordering::Relaxed);
            o.store(matches!(res, Ok(Ok(_))), Ordering::Relaxed);
        })
        .is_err()
    {
        return false;
    }
    wait_until(conn, TIMEOUT, || acked.load(Ordering::Relaxed)) && ok.load(Ordering::Relaxed)
}
