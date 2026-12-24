use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[path = "../net/gen/mod.rs"]
mod gen;

use gen::login;
use gen::move_player;
use gen::player_table::PlayerTableAccess;
use gen::place_for_test;
use gen::choose_hero;
use spacetimedb_sdk::__codegen::TableLike;
use spacetimedb_sdk::DbContext;


const LOCAL: &str = "http://127.0.0.1:3127";
const DB: &str = "nestfeed";
const TIMEOUT: Duration = Duration::from_secs(25);

fn uri() -> &'static str {
    static URI: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    URI.get_or_init(|| std::env::var("E2E_URI").unwrap_or_else(|_| LOCAL.to_string()))
}

fn is_test_server(uri: &str) -> bool {
    let host = uri.split("://").nth(1).unwrap_or(uri).split(['/', ':']).next().unwrap_or("");
    matches!(host, "127.0.0.1" | "localhost")
}

fn main() {
    if !is_test_server(uri()) {
        println!("FAIL: e2e runs only on a local test server, not {}", uri());
        std::process::exit(1);
    }
    let args: Vec<String> = std::env::args().collect();
    let tag = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| format!("e2e-{}", std::process::id()));
    let hero_a = format!("0x{tag}");
    let hero_b = format!("0x{tag}-b");

    let mut failures: Vec<String> = Vec::new();

    let conn = connect();
    conn.subscription_builder().subscribe_to_all_tables();

    println!("[1] connecting to {} db={DB}", uri());
    if !await_active(&conn) {
        println!("FAIL: connect handshake did not complete");
        std::process::exit(1);
    }
    println!("[1] PASS: handshake complete");

    login_phase(&conn, &hero_a, "2", &mut failures);

    println!("[3] waiting for replicated player row (gold, level)");
    let replicated = wait_until(&conn, TIMEOUT, || {
        conn.db
            .player()
            .iter()
            .any(|p| p.address == hero_a && p.gold == 100 && p.level == 1)
    });
    if !replicated {
        failures.push("replication: player row never appeared".to_string());
    } else {
        println!("[3] PASS: player row replicated (gold=100, level=1)");
    }

    let (tq, tr) = unique_place(&hero_a);
    println!("[4] place({tq},{tr}) round trip");
    let sent = Instant::now();
    let mut rtt: Option<Duration> = None;
    if let Err(e) = conn
        .reducers()
        .place_for_test_then(tq, tr, move |_ctx, _res| {})
    {
        failures.push(format!("placing send failed: {e}"));
    } else {
        let moved = wait_until_fine(&conn, TIMEOUT, || {
            conn.db
                .player()
                .iter()
                .find(|p| p.address == hero_a)
                .map(|p| p.hex_q == tq && p.hex_r == tr)
                .unwrap_or(false)
        });
        rtt = Some(Instant::now() - sent);
        if !moved {
            failures.push("placing position never replicated".to_string());
        } else {
            println!("[4] PASS: placing replicated");
            let ms = rtt.unwrap().as_secs_f64() * 1000.0;
            let budget = 250.0;
            if ms <= budget {
                println!("[4] PASS: placing RTT {ms:.0} ms <= {budget} ms (018 T6.2)");
            } else {
                failures.push(format!("018 T6.2: placing RTT {ms:.0} ms > {budget} ms budget"));
            }
        }
    }

    println!("[5] opening hero B connection");
    let token_b = Arc::new(Mutex::new(None::<String>));
    let conn_b = {
        let token_b = token_b.clone();
        match gen::DbConnection::builder()
            .with_uri(uri())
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
                println!("FAIL: cannot open hero B connection ({e})");
                std::process::exit(1);
            }
        }
    };
    conn_b.subscription_builder().subscribe_to_all_tables();
    if !await_active(&conn_b) {
        failures.push("hero B handshake did not complete".to_string());
    }
    let (avatar, (x, y)) = economy_phases(&conn_b, &hero_b, &mut failures);

    println!("[8] reconnecting with hero B's saved token");
    let token_b = token_b.lock().unwrap().clone();
    if let Some(token) = token_b {
        let conn2 = match gen::DbConnection::builder()
            .with_uri(uri())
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
        let ok = connect_and_login(&conn2, &hero_b);
        if !ok {
            failures.push("reconnect: login on second connection failed".to_string());
        } else {
            let avatar_ok = wait_until(&conn2, TIMEOUT, || {
                conn2
                    .db
                    .player()
                    .iter()
                    .any(|p| p.address == hero_b && p.avatar == avatar)
            });
            if avatar_ok {
                println!("[8] PASS: avatar persisted across reconnect");
            } else {
                failures.push(format!("reconnect: avatar '{avatar}' not persisted"));
            }

            let pos_ok = wait_until(&conn2, TIMEOUT, || {
                conn2.db.player().iter().any(|p| {
                    p.address == hero_b
                        && (p.position_x - x).abs() < 0.01
                        && (p.position_y - y).abs() < 0.01
                })
            });
            if pos_ok {
                println!("[8] PASS: position ({x:.1},{y:.1}) persisted across reconnect");
            } else {
                failures.push(format!("reconnect: position ({x:.1},{y:.1}) not persisted"));
            }
        }
    } else {
        failures.push("reconnect: no token captured from hero B connection".to_string());
    }

    if failures.is_empty() {
        println!(
            "PASS: integration smoke complete (placing RTT ~{} ms)",
            rtt.map(|d| d.as_millis()).unwrap_or(0)
        );
    } else {
        for f in &failures {
            println!("FAIL: {f}");
        }
        std::process::exit(1);
    }
}

fn unique_place(tag: &str) -> (i32, i32) {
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
        .with_uri(uri())
        .with_database_name(DB)
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("SKIP: cannot connect to {} ({e})", uri());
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
    hero: &str,
    failures: &mut Vec<String>,
) -> (String, (f64, f64)) {
    login_phase(conn, hero, "5", failures);
    let replicated = wait_until(conn, TIMEOUT, || {
        conn.db
            .player()
            .iter()
            .any(|p| p.address == hero && p.gold == 100 && p.level == 1)
    });
    if !replicated {
        failures.push("replication: hero B player row never appeared".to_string());
        return (String::new(), (0.0, 0.0));
    }
    println!("[5] PASS: hero B row replicated (gold=100)");

    println!("[6] move_player at speed 5");
    let prev = conn
        .db
        .player()
        .iter()
        .find(|p| p.address == hero)
        .map(|p| (p.position_x, p.position_y))
        .unwrap_or((0.0, 0.0));
    let moved = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].into_iter().any(|(dx, dy): (f32, f32)| {
        let to = (prev.0 + 4.0 * f64::from(dx), prev.1 + 4.0 * f64::from(dy));
        if let Err(e) = conn.reducers().move_player_then(dx, dy, 5.0, 1.0, to.0, to.1, move |_ctx, _res| {}) {
            println!("move_player send failed: {e}");
            return false;
        }
        wait_until(conn, Duration::from_secs(5), || {
            conn.db.player().iter().any(|p| p.address == hero && (p.position_x - prev.0).hypot(p.position_y - prev.1) > 0.5)
        })
    });
    let final_pos = conn
        .db
        .player()
        .iter()
        .find(|p| p.address == hero)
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

    let avatar = "Tori".to_string();
    println!("[7] choose_hero hero={avatar}");
    if let Err(e) =
        conn.reducers()
            .choose_hero_then(avatar.clone(), move |_ctx, _res| {})
    {
        failures.push(format!("choose_hero send failed: {e}"));
    }
    let av_ok = wait_until(conn, TIMEOUT, || {
        conn.db
            .player()
            .iter()
            .any(|p| p.address == hero && p.avatar == avatar)
    });
    if av_ok {
        println!("[7] PASS: avatar replicated as '{avatar}'");
    } else {
        failures.push("avatar change never replicated".to_string());
    }

    let final_pos = conn
        .db
        .player()
        .iter()
        .find(|p| p.address == hero)
        .map(|p| (p.position_x, p.position_y))
        .unwrap_or(prev);
    (avatar, final_pos)
}

fn login_phase(conn: &gen::DbConnection, hero: &str, label: &str, failures: &mut Vec<String>) {
    println!("[{label}] login({hero}) via reducer");
    let reducer_acked = std::sync::Arc::new(AtomicBool::new(false));
    let reducer_ok = std::sync::Arc::new(AtomicBool::new(false));
    let acked = reducer_acked.clone();
    let ok = reducer_ok.clone();
    if let Err(e) = conn
        .reducers()
        .login_then(hero.to_string(), move |_ctx, res| {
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

fn connect_and_login(conn: &gen::DbConnection, hero: &str) -> bool {
    if !await_active(conn) {
        return false;
    }
    let acked = Arc::new(AtomicBool::new(false));
    let ok = Arc::new(AtomicBool::new(false));
    let a = acked.clone();
    let o = ok.clone();
    if conn
        .reducers()
        .login_then(hero.to_string(), move |_ctx, res| {
            a.store(true, Ordering::Relaxed);
            o.store(matches!(res, Ok(Ok(_))), Ordering::Relaxed);
        })
        .is_err()
    {
        return false;
    }
    wait_until(conn, TIMEOUT, || acked.load(Ordering::Relaxed)) && ok.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::is_test_server;

    #[test]
    fn only_a_local_server_is_tested() {
        assert!(is_test_server("http://127.0.0.1:3127") && is_test_server("http://localhost:3000/x"));
        assert!(!is_test_server("https://db.nestfeed.app") && !is_test_server("https://localhost.nestfeed.app"));
    }
}
