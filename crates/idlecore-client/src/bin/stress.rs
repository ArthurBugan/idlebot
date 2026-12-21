use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[path = "../net/gen/mod.rs"]
mod gen;

use gen::gather_object_reducer::gather_object;
use gen::heartbeat_reducer::heartbeat;
use gen::login_reducer::login;
use gen::mob_table::MobTableAccess;
use gen::move_player_reducer::move_player;
use gen::teleport_player_reducer::teleport_player;
use gen::player_strike_reducer::player_strike;
use gen::player_table::PlayerTableAccess;
use gen::world_object_table::WorldObjectTableAccess;
use spacetimedb_sdk::{DbContext, Table, TableWithPrimaryKey};

const GLOBAL_QUERIES: &[&str] = &[
    "SELECT * FROM capital",
    "SELECT * FROM territory",
    "SELECT * FROM raid_wave",
    "SELECT * FROM combat_event",
    "SELECT * FROM chest_item",
    "SELECT * FROM voice_channel",
    "SELECT * FROM party_member",
    "SELECT * FROM party_invitation",
    "SELECT * FROM world_boss",
    "SELECT * FROM boss_hit",
    "SELECT * FROM scroll_listing",
];
const REGION_RADIUS: i32 = 14;
const TIMEOUT: Duration = Duration::from_secs(5);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Subs {
    Full,
    Legacy,
    Light,
    Own,
}

#[derive(Clone, Debug)]
struct Config {
    uri: String,
    db: String,
    steps: Vec<usize>,
    hold: u64,
    move_ms: u64,
    strike_ms: u64,
    heartbeat_s: u64,
    gather_s: u64,
    spread: f64,
    radius: f64,
    pid: Option<u32>,
    module_log: Option<String>,
    out: Option<String>,
    subs: Subs,
    drivers: usize,
    tag: String,
    preload: usize,
    zone: Option<(i32, i32)>,
}

fn parse_args(args: &[String]) -> Result<Config, String> {
    let mut c = Config {
        uri: "http://127.0.0.1:3000".to_string(),
        db: "stresstest".to_string(),
        steps: vec![10, 25, 50, 100, 200, 300, 500],
        hold: 50,
        move_ms: 100,
        strike_ms: 600,
        heartbeat_s: 30,
        gather_s: 8,
        spread: 25.0,
        radius: 4.0,
        pid: None,
        module_log: None,
        out: None,
        subs: Subs::Full,
        drivers: 8,
        tag: format!("s{}", std::process::id()),
        preload: 0,
        zone: None,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| format!("missing value for {a}"));
        match a.as_str() {
            "--uri" => c.uri = val()?,
            "--db" => c.db = val()?,
            "--steps" => {
                c.steps = val()?
                    .split(',')
                    .map(|s| s.trim().parse::<usize>().map_err(|e| e.to_string()))
                    .collect::<Result<_, _>>()?
            }
            "--hold" => c.hold = val()?.parse().map_err(|_| "bad --hold")?,
            "--move-ms" => c.move_ms = val()?.parse().map_err(|_| "bad --move-ms")?,
            "--strike-ms" => c.strike_ms = val()?.parse().map_err(|_| "bad --strike-ms")?,
            "--heartbeat-s" => c.heartbeat_s = val()?.parse().map_err(|_| "bad --heartbeat-s")?,
            "--gather-s" => c.gather_s = val()?.parse().map_err(|_| "bad --gather-s")?,
            "--spread" => c.spread = val()?.parse().map_err(|_| "bad --spread")?,
            "--radius" => c.radius = val()?.parse().map_err(|_| "bad --radius")?,
            "--pid" => c.pid = Some(val()?.parse().map_err(|_| "bad --pid")?),
            "--module-log" => c.module_log = Some(val()?),
            "--out" => c.out = Some(val()?),
            "--drivers" => c.drivers = val()?.parse::<usize>().map_err(|_| "bad --drivers")?.max(1),
            "--tag" => c.tag = val()?,
            "--same-zone" => c.zone = Some(idlecore_core::earth::resolve_spawn_tile()),
            "--preload" => c.preload = val()?.parse().map_err(|_| "bad --preload")?,
            "--subs" => {
                c.subs = match val()?.as_str() {
                    "full" => Subs::Full,
                    "legacy" => Subs::Legacy,
                    "light" => Subs::Light,
                    "own" => Subs::Own,
                    other => return Err(format!("unknown --subs {other}")),
                }
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if !is_local_uri(&c.uri) || c.uri.contains("nestfeed") {
        return Err(format!("refusing to load-test non-local uri {}", c.uri));
    }
    Ok(c)
}

fn is_local_uri(uri: &str) -> bool {
    let rest = uri.split("://").nth(1).unwrap_or(uri);
    let host = rest.split(['/', ':']).next().unwrap_or("");
    matches!(host, "127.0.0.1" | "localhost" | "[::1]")
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = ((p / 100.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

fn circle_point(center: (f64, f64), radius: f64, phase: f64) -> (f64, f64) {
    (center.0 + radius * phase.cos(), center.1 + radius * phase.sin())
}

fn spread_offset(index: usize, spread: f64) -> (f64, f64) {
    let golden = std::f64::consts::PI * (3.0 - 5f64.sqrt());
    let a = index as f64 * golden;
    let d = spread * ((index % 97) as f64 / 97.0).sqrt();
    (a.cos() * d, a.sin() * d)
}

fn parse_span_us(message: &str) -> Option<f64> {
    let tail = message.rsplit(": ").next()?;
    let unit_at = tail.find(|c: char| !(c.is_ascii_digit() || c == '.'))?;
    let value: f64 = tail[..unit_at].parse().ok()?;
    let scale = match &tail[unit_at..] {
        "ns" => 0.001,
        "µs" | "us" => 1.0,
        "ms" => 1000.0,
        "s" => 1_000_000.0,
        _ => return None,
    };
    Some(value * scale)
}

fn parse_kv(message: &str, key: &str) -> Option<u64> {
    let needle = format!("{key}=");
    let start = message.find(&needle)? + needle.len();
    message[start..]
        .split(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

fn json_field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\":");
    let start = line.find(&needle)? + needle.len();
    let rest = &line[start..];
    if let Some(s) = rest.strip_prefix('"') {
        let mut end = 0;
        let bytes = s.as_bytes();
        while end < bytes.len() {
            if bytes[end] == b'"' && (end == 0 || bytes[end - 1] != b'\\') {
                break;
            }
            end += 1;
        }
        Some(&s[..end])
    } else {
        rest.split([',', '}']).next()
    }
}

#[derive(Default)]
struct Metrics {
    lat: HashMap<&'static str, Vec<f64>>,
    ok: HashMap<&'static str, u64>,
    rejected: HashMap<&'static str, u64>,
    reject_reasons: HashMap<String, u64>,
    internal: u64,
    send_err: u64,
    row_lag: Vec<f64>,
}

struct Shared {
    metrics: Mutex<Metrics>,
    pending: Mutex<HashMap<u64, (&'static str, Instant)>>,
    next_id: AtomicU64,
    disconnects: AtomicU64,
    timeouts: AtomicU64,
}

impl Shared {
    fn begin(&self, kind: &'static str) -> u64 {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        self.pending.lock().unwrap().insert(id, (kind, Instant::now()));
        id
    }

    fn finish(&self, id: u64, outcome: Result<Result<(), String>, String>) {
        let Some((kind, sent)) = self.pending.lock().unwrap().remove(&id) else { return };
        let ms = sent.elapsed().as_secs_f64() * 1000.0;
        let mut m = self.metrics.lock().unwrap();
        match outcome {
            Ok(Ok(())) => {
                *m.ok.entry(kind).or_default() += 1;
                m.lat.entry(kind).or_default().push(ms);
            }
            Ok(Err(reason)) => {
                *m.rejected.entry(kind).or_default() += 1;
                m.lat.entry(kind).or_default().push(ms);
                let short: String = reason.chars().take(40).collect();
                *m.reject_reasons.entry(format!("{kind}: {short}")).or_default() += 1;
            }
            Err(_) => m.internal += 1,
        }
    }

    fn send_failed(&self, id: u64) {
        self.pending.lock().unwrap().remove(&id);
        self.metrics.lock().unwrap().send_err += 1;
    }

    fn sweep_timeouts(&self) -> u64 {
        let mut p = self.pending.lock().unwrap();
        let before = p.len();
        p.retain(|_, (_, t)| t.elapsed() < TIMEOUT);
        let n = (before - p.len()) as u64;
        self.timeouts.fetch_add(n, Ordering::Relaxed);
        n
    }
}

fn completion(
    shared: &Arc<Shared>,
    id: u64,
) -> impl FnOnce(&gen::ReducerEventContext, Result<Result<(), String>, spacetimedb_sdk::__codegen::InternalError>) + Send + 'static
{
    let shared = shared.clone();
    move |_ctx, res| shared.finish(id, res.map_err(|e| e.to_string()))
}

struct Bot {
    index: usize,
    conn: gen::DbConnection,
    center: (f64, f64),
    phase: f64,
    pending_moves: Arc<Mutex<VecDeque<(f64, f64, Instant)>>>,
    observer: bool,
    next_move: Instant,
    next_strike: Instant,
    next_heartbeat: Instant,
    next_gather: Instant,
    alive: Arc<AtomicBool>,
}

fn global_queries(subs: Subs, address: &str) -> Vec<String> {
    let own = format!("SELECT * FROM player WHERE address = '{address}'");
    match subs {
        Subs::Full => GLOBAL_QUERIES.iter().map(|q| q.to_string()).chain(std::iter::once(own)).collect(),
        Subs::Legacy => std::iter::once("SELECT * FROM player".to_string())
            .chain(GLOBAL_QUERIES.iter().map(|q| q.to_string()))
            .collect(),
        Subs::Light => vec!["SELECT * FROM player".to_string()],
        Subs::Own => vec![own],
    }
}

fn full_region_queries(subs: Subs, address: &str, q: i32, r: i32) -> Vec<String> {
    let mut v = region_queries(address, q, r);
    if subs == Subs::Legacy {
        v.retain(|q| !q.contains("FROM player_stamina") && !q.contains("FROM skill_loadout"));
    }
    if subs == Subs::Full {
        v.push(format!(
            "SELECT * FROM player WHERE hex_q >= {} AND hex_q <= {} AND hex_r >= {} AND hex_r <= {}",
            q - REGION_RADIUS,
            q + REGION_RADIUS,
            r - REGION_RADIUS,
            r + REGION_RADIUS
        ));
    }
    v
}

fn region_queries(address: &str, q: i32, r: i32) -> Vec<String> {
    let (q0, q1, r0, r1) = (q - REGION_RADIUS, q + REGION_RADIUS, r - REGION_RADIUS, r + REGION_RADIUS);
    let hex = |table: &str| format!("SELECT * FROM {table} WHERE hex_q >= {q0} AND hex_q <= {q1} AND hex_r >= {r0} AND hex_r <= {r1}");
    let (cx, cy) = idlecore_core::grid::tile_center_global(q, r);
    let reach = (REGION_RADIUS as f64 + 1.0) * idlecore_core::world_gen::WorldGenConfig::TILE_SIZE as f64 * 1.2;
    let rect = |table: &str, xs: &str, ys: &str| {
        format!(
            "SELECT * FROM {table} WHERE {xs} >= {} AND {xs} <= {} AND {ys} >= {} AND {ys} <= {}",
            cx - reach,
            cx + reach,
            cy - reach,
            cy + reach
        )
    };
    let per = idlecore_core::slots::SLOTS_PER_TILE;
    let mut v = vec![
        hex("mob"),
        hex("world_object"),
        hex("ground_deco"),
        hex("defense_structure"),
        hex("hex_tile"),
        format!(
            "SELECT * FROM scenery_stump WHERE slot_x >= {} AND slot_x <= {} AND slot_y >= {} AND slot_y <= {}",
            q0 * per,
            (q1 + 1) * per - 1,
            r0 * per,
            (r1 + 1) * per - 1
        ),
        rect("fishing_cast", "x", "y"),
        rect("ground_item", "position_x", "position_y"),
        rect("mob_blast", "x", "y"),
    ];
    for (table, col) in [
        ("player_item", "player"),
        ("gear", "owner"),
        ("gear_upgrade", "owner"),
        ("item_known", "player"),
        ("recipe_known", "player"),
        ("player_vehicle", "player"),
        ("player_cosmetic", "player"),
        ("idle_gain", "player"),
        ("respawn_point", "player"),
        ("weapon_mastery", "player"),
        ("profession_xp", "player"),
        ("player_stamina", "player"),
        ("skill_loadout", "player"),
    ] {
        v.push(format!("SELECT * FROM {table} WHERE {col} = '{address}'"));
    }
    v
}

fn wait_for(timeout: Duration, cond: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if cond() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

fn spawn_bot(cfg: &Config, address: String, index: usize, shared: &Arc<Shared>, observer: bool) -> Result<Bot, String> {
    let subs = if observer { Subs::Own } else { cfg.subs };
    let alive = Arc::new(AtomicBool::new(true));
    let conn = {
        let alive = alive.clone();
        let shared = shared.clone();
        gen::DbConnection::builder()
            .with_uri(cfg.uri.as_str())
            .with_database_name(cfg.db.as_str())
            .on_disconnect(move |_ctx, _a, _b| {
                if alive.swap(false, Ordering::Relaxed) {
                    shared.disconnects.fetch_add(1, Ordering::Relaxed);
                }
            })
            .build()
            .map_err(|e| format!("connect: {e}"))?
    };
    conn.run_threaded();
    if !wait_for(CONNECT_TIMEOUT, || conn.is_active()) {
        return Err("handshake timeout".to_string());
    }
    let global_ready = Arc::new(AtomicBool::new(false));
    {
        let ready = global_ready.clone();
        let queries = global_queries(subs, &address);
        conn.subscription_builder()
            .on_applied(move |_ctx| ready.store(true, Ordering::Relaxed))
            .subscribe(queries);
    }
    if !wait_for(CONNECT_TIMEOUT, || global_ready.load(Ordering::Relaxed)) {
        return Err("global subscription timeout".to_string());
    }
    let logged = Arc::new(AtomicBool::new(false));
    {
        let logged = logged.clone();
        conn.reducers()
            .login_then(address.clone(), move |_ctx, _res| logged.store(true, Ordering::Relaxed))
            .map_err(|e| format!("login send: {e}"))?;
    }
    if !wait_for(CONNECT_TIMEOUT, || {
        logged.load(Ordering::Relaxed) && conn.db.player().address().find(&address).is_some()
    }) {
        return Err("login/player row timeout".to_string());
    }
    let mut me = conn.db.player().address().find(&address).ok_or("player row vanished")?;
    if let Some((tq, tr)) = cfg.zone.filter(|z| *z != (me.hex_q, me.hex_r)) {
        let done = Arc::new(AtomicBool::new(false));
        {
            let done = done.clone();
            conn.reducers()
                .teleport_player_then(tq, tr, move |_ctx, _res| done.store(true, Ordering::Relaxed))
                .map_err(|e| format!("teleport send: {e}"))?;
        }
        if !wait_for(CONNECT_TIMEOUT, || {
            done.load(Ordering::Relaxed)
                && conn.db.player().address().find(&address).is_some_and(|p| (p.hex_q, p.hex_r) == (tq, tr))
        }) {
            return Err("teleport to shared zone failed".to_string());
        }
        me = conn.db.player().address().find(&address).ok_or("player row vanished")?;
    }
    let region_ready = Arc::new(AtomicBool::new(false));
    {
        let ready = region_ready.clone();
        let queries = if matches!(subs, Subs::Full | Subs::Legacy) {
            full_region_queries(subs, &address, me.hex_q, me.hex_r)
        } else {
            vec![format!(
                "SELECT * FROM mob WHERE hex_q >= {} AND hex_q <= {} AND hex_r >= {} AND hex_r <= {}",
                me.hex_q - REGION_RADIUS,
                me.hex_q + REGION_RADIUS,
                me.hex_r - REGION_RADIUS,
                me.hex_r + REGION_RADIUS
            )]
        };
        conn.subscription_builder()
            .on_applied(move |_ctx| ready.store(true, Ordering::Relaxed))
            .subscribe(queries);
    }
    if !wait_for(CONNECT_TIMEOUT, || region_ready.load(Ordering::Relaxed)) {
        return Err("region subscription timeout".to_string());
    }
    let pending_moves: Arc<Mutex<VecDeque<(f64, f64, Instant)>>> = Arc::new(Mutex::new(VecDeque::new()));
    {
        let pending = pending_moves.clone();
        let shared = shared.clone();
        let mine = address.clone();
        conn.db.player().on_update(move |_ctx, _old, new| {
            if new.address != mine {
                return;
            }
            let mut q = pending.lock().unwrap();
            if let Some(pos) = q
                .iter()
                .position(|(x, y, _)| (x - new.position_x).abs() < 1e-3 && (y - new.position_y).abs() < 1e-3)
            {
                let sent = q[pos].2;
                q.drain(..=pos);
                drop(q);
                if !observer {
                    shared.metrics.lock().unwrap().row_lag.push(sent.elapsed().as_secs_f64() * 1000.0);
                }
            }
        });
    }
    let offset = spread_offset(index, cfg.spread);
    let now = Instant::now();
    let jitter = |period_ms: u64| Duration::from_millis((index as u64 * 7919) % period_ms.max(1));
    Ok(Bot {
        index,
        center: (me.position_x + offset.0, me.position_y + offset.1),
        phase: index as f64,
        conn,
        pending_moves,
        observer,
        next_move: now + jitter(cfg.move_ms),
        next_strike: now + jitter(cfg.strike_ms),
        next_heartbeat: now + jitter(cfg.heartbeat_s * 1000),
        next_gather: now + jitter(cfg.gather_s * 1000),
        alive,
    })
}

fn nearest_mob_angle(bot: &Bot, at: (f64, f64)) -> f32 {
    bot.conn
        .db
        .mob()
        .iter()
        .map(|m| (m.position_x - at.0, m.position_y - at.1))
        .min_by(|a, b| (a.0 * a.0 + a.1 * a.1).total_cmp(&(b.0 * b.0 + b.1 * b.1)))
        .map(|(dx, dy)| dy.atan2(dx) as f32)
        .unwrap_or((bot.index as f32 * 0.7) % std::f32::consts::TAU)
}

fn nearest_object(bot: &Bot, at: (f64, f64)) -> Option<u64> {
    bot.conn
        .db
        .world_object()
        .iter()
        .map(|o| {
            let (cx, cy) = idlecore_core::grid::tile_center_global(o.hex_q, o.hex_r);
            let dx = cx + o.offset_x as f64 - at.0;
            let dy = cy + o.offset_y as f64 - at.1;
            (o.object_id, dx * dx + dy * dy)
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

fn drive(bot: &mut Bot, cfg: &Config, shared: &Arc<Shared>, now: Instant) {
    if !bot.alive.load(Ordering::Relaxed) {
        return;
    }
    let speed = 6.0;
    let omega = speed / cfg.radius.max(0.5);
    if now >= bot.next_move {
        let dt = cfg.move_ms as f64 / 1000.0;
        let prev = circle_point(bot.center, cfg.radius, bot.phase);
        bot.phase += omega * dt;
        let (x, y) = circle_point(bot.center, cfg.radius, bot.phase);
        let (dx, dy) = (x - prev.0, y - prev.1);
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        {
            let mut q = bot.pending_moves.lock().unwrap();
            q.push_back((x, y, now));
            while q.len() > 64 {
                q.pop_front();
            }
        }
        let id = shared.begin(if bot.observer { "observer_move" } else { "move_player" });
        if bot
            .conn
            .reducers()
            .move_player_then((dx / len) as f32, (dy / len) as f32, speed as f32, dt as f32, x, y, completion(shared, id))
            .is_err()
        {
            shared.send_failed(id);
        }
        bot.next_move += Duration::from_millis(cfg.move_ms);
        if bot.next_move < now {
            bot.next_move = now + Duration::from_millis(cfg.move_ms);
        }
    }
    if bot.observer {
        return;
    }
    if now >= bot.next_strike {
        let at = circle_point(bot.center, cfg.radius, bot.phase);
        let angle = nearest_mob_angle(bot, at);
        let id = shared.begin("player_strike");
        if bot.conn.reducers().player_strike_then(angle, completion(shared, id)).is_err() {
            shared.send_failed(id);
        }
        bot.next_strike = now + Duration::from_millis(cfg.strike_ms);
    }
    if now >= bot.next_heartbeat {
        let id = shared.begin("heartbeat");
        if bot.conn.reducers().heartbeat_then(completion(shared, id)).is_err() {
            shared.send_failed(id);
        }
        bot.next_heartbeat = now + Duration::from_secs(cfg.heartbeat_s);
    }
    if now >= bot.next_gather {
        let at = circle_point(bot.center, cfg.radius, bot.phase);
        if let Some(obj) = nearest_object(bot, at) {
            let id = shared.begin("gather_object");
            if bot.conn.reducers().gather_object_then(obj, completion(shared, id)).is_err() {
                shared.send_failed(id);
            }
        }
        bot.next_gather = now + Duration::from_secs(cfg.gather_s);
    }
}

fn driver_loop(rx: mpsc::Receiver<Bot>, cfg: Config, shared: Arc<Shared>, stop: Arc<AtomicBool>) {
    let mut bots: Vec<Bot> = Vec::new();
    while !stop.load(Ordering::Relaxed) {
        while let Ok(b) = rx.try_recv() {
            bots.push(b);
        }
        let now = Instant::now();
        for b in bots.iter_mut() {
            drive(b, &cfg, &shared, now);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    for b in bots {
        let _ = b.conn.disconnect();
    }
}

#[derive(Default, Clone, Copy)]
struct ProcSample {
    cpu: f64,
    rss_mb: f64,
}

fn sample_proc(pid: u32) -> Option<ProcSample> {
    let out = std::process::Command::new("ps")
        .args(["-o", "%cpu=,rss=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut it = text.split_whitespace();
    let cpu: f64 = it.next()?.replace(',', ".").parse().ok()?;
    let rss: f64 = it.next()?.parse().ok()?;
    Some(ProcSample { cpu, rss_mb: rss / 1024.0 })
}

#[derive(Default)]
struct LogStats {
    combat_us: Vec<f64>,
    mob_tick_us: Vec<f64>,
    gaps_us: Vec<f64>,
    mobs_last: u64,
    online_last: u64,
    warnings: u64,
}

fn read_log_window(path: &str, from_us: u64, to_us: u64) -> LogStats {
    let mut s = LogStats::default();
    let Ok(f) = std::fs::File::open(path) else { return s };
    for line in std::io::BufReader::new(f).lines().map_while(Result::ok) {
        let Some(ts) = json_field(&line, "ts").and_then(|t| t.trim().parse::<u64>().ok()) else { continue };
        if ts < from_us || ts > to_us {
            continue;
        }
        let msg = json_field(&line, "message").unwrap_or("");
        let level = json_field(&line, "level").unwrap_or("");
        if level == "Warn" || level == "Error" || level == "Panic" {
            s.warnings += 1;
        }
        if msg.contains("\\\"stress_combat_tick\\\"") {
            if let Some(v) = parse_span_us(msg) {
                s.combat_us.push(v);
            }
        } else if msg.contains("\\\"stress_mob_tick\\\"") {
            if let Some(v) = parse_span_us(msg) {
                s.mob_tick_us.push(v);
            }
        } else if msg.starts_with("STRESS combat_tick") {
            if let Some(g) = parse_kv(msg, "gap_us").filter(|g| *g > 0) {
                s.gaps_us.push(g as f64);
            }
            s.mobs_last = parse_kv(msg, "mobs").unwrap_or(s.mobs_last);
            s.online_last = parse_kv(msg, "online").unwrap_or(s.online_last);
        }
    }
    for v in [&mut s.combat_us, &mut s.mob_tick_us, &mut s.gaps_us] {
        v.sort_by(|a, b| a.total_cmp(b));
    }
    s
}

fn unix_us() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_micros() as u64).unwrap_or(0)
}

fn sorted(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(|a, b| a.total_cmp(b));
    v
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cfg = match parse_args(&args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("stress: {e}");
            std::process::exit(2);
        }
    };
    println!("stress: uri={} db={} steps={:?} hold={}s tag={} zone={:?} subs={:?}", cfg.uri, cfg.db, cfg.steps, cfg.hold, cfg.tag, cfg.zone, cfg.subs);
    let shared = Arc::new(Shared {
        metrics: Mutex::new(Metrics::default()),
        pending: Mutex::new(HashMap::new()),
        next_id: AtomicU64::new(0),
        disconnects: AtomicU64::new(0),
        timeouts: AtomicU64::new(0),
    });
    let stop = Arc::new(AtomicBool::new(false));
    let mut senders = Vec::new();
    let mut drivers = Vec::new();
    for _ in 0..cfg.drivers {
        let (tx, rx) = mpsc::channel::<Bot>();
        senders.push(tx);
        let (c, s, st) = (cfg.clone(), shared.clone(), stop.clone());
        drivers.push(std::thread::spawn(move || driver_loop(rx, c, s, st)));
    }
    let mut out = cfg.out.as_ref().map(|p| std::fs::File::create(p).expect("open --out"));
    if cfg.preload > 0 {
        let t = Instant::now();
        let failed = Arc::new(AtomicU64::new(0));
        for chunk in (0..cfg.preload).collect::<Vec<_>>().chunks(32) {
            let handles: Vec<_> = chunk
                .iter()
                .map(|&i| {
                    let (c, s, f) = (cfg.clone(), shared.clone(), failed.clone());
                    std::thread::spawn(move || match spawn_bot(&c, format!("stress-{}-pre-{i}", c.tag), i, &s, true) {
                        Ok(bot) => {
                            bot.alive.store(false, Ordering::Relaxed);
                            let _ = bot.conn.disconnect();
                        }
                        Err(_) => {
                            f.fetch_add(1, Ordering::Relaxed);
                        }
                    })
                })
                .collect();
            for h in handles {
                let _ = h.join();
            }
        }
        println!(
            "stress: preloaded {} offline accounts in {:.1}s ({} failed)",
            cfg.preload,
            t.elapsed().as_secs_f64(),
            failed.load(Ordering::Relaxed)
        );
        std::thread::sleep(Duration::from_secs(3));
    }
    match spawn_bot(&cfg, format!("stress-{}-observer", cfg.tag), 0, &shared, true) {
        Ok(bot) => {
            let _ = senders[0].send(bot);
        }
        Err(e) => println!("stress: observer failed to connect: {e}"),
    }
    let mut spawned = 0usize;
    let mut connect_failures = 0usize;
    for &target in &cfg.steps {
        let t_connect = Instant::now();
        let want = target.saturating_sub(spawned);
        let (btx, brx) = mpsc::channel::<Result<Bot, String>>();
        let batch = 32usize;
        let mut started = 0;
        while started < want {
            let n = batch.min(want - started);
            let handles: Vec<_> = (0..n)
                .map(|k| {
                    let (c, s, tx) = (cfg.clone(), shared.clone(), btx.clone());
                    let index = spawned + started + k;
                    std::thread::spawn(move || {
                        let _ = tx.send(spawn_bot(&c, format!("stress-{}-{index}", c.tag), index, &s, false));
                    })
                })
                .collect();
            for h in handles {
                let _ = h.join();
            }
            started += n;
        }
        drop(btx);
        let mut step_fail = 0;
        let mut errors: HashMap<String, usize> = HashMap::new();
        for r in brx {
            match r {
                Ok(bot) => {
                    let slot = bot.index % senders.len();
                    let _ = senders[slot].send(bot);
                }
                Err(e) => {
                    step_fail += 1;
                    *errors.entry(e).or_default() += 1;
                }
            }
        }
        connect_failures += step_fail;
        spawned += want;
        let connect_s = t_connect.elapsed().as_secs_f64();
        println!(
            "step {target}: spawned {want} in {connect_s:.1}s ({step_fail} failed {errors:?}); holding {}s",
            cfg.hold
        );
        std::thread::sleep(Duration::from_secs(3));
        shared.sweep_timeouts();
        shared.timeouts.store(0, Ordering::Relaxed);
        let disc_before = shared.disconnects.load(Ordering::Relaxed);
        *shared.metrics.lock().unwrap() = Metrics::default();
        let from_us = unix_us();
        let hold_start = Instant::now();
        let mut server_samples: Vec<ProcSample> = Vec::new();
        let mut self_samples: Vec<ProcSample> = Vec::new();
        while hold_start.elapsed() < Duration::from_secs(cfg.hold) {
            std::thread::sleep(Duration::from_secs(2));
            if let Some(pid) = cfg.pid {
                if let Some(s) = sample_proc(pid) {
                    server_samples.push(s);
                }
            }
            if let Some(s) = sample_proc(std::process::id()) {
                self_samples.push(s);
            }
            shared.sweep_timeouts();
        }
        let to_us = unix_us();
        let hold_s = hold_start.elapsed().as_secs_f64();
        let m = std::mem::take(&mut *shared.metrics.lock().unwrap());
        let timeouts = shared.timeouts.load(Ordering::Relaxed);
        let disconnects = shared.disconnects.load(Ordering::Relaxed) - disc_before;
        let logs = cfg.module_log.as_deref().map(|p| read_log_window(p, from_us, to_us)).unwrap_or_default();
        let avg = |v: &[ProcSample], f: fn(&ProcSample) -> f64| {
            if v.is_empty() { 0.0 } else { v.iter().map(f).sum::<f64>() / v.len() as f64 }
        };
        let maxf = |v: &[ProcSample], f: fn(&ProcSample) -> f64| v.iter().map(f).fold(0.0, f64::max);
        let mut row = format!(
            "{{\"players\":{target},\"from_us\":{from_us},\"to_us\":{to_us},\"subs\":\"{:?}\",\"connected\":{},\"connect_s\":{connect_s:.1},\"connect_failed\":{step_fail},\"hold_s\":{hold_s:.1},\"timeouts\":{timeouts},\"disconnects\":{disconnects},\"internal_errors\":{},\"send_errors\":{}",
            cfg.subs,
            spawned - connect_failures,
            m.internal,
            m.send_err
        );
        let mut total_ok = 0u64;
        let mut total_rej = 0u64;
        for kind in ["move_player", "player_strike", "heartbeat", "gather_object", "observer_move"] {
            let lat = sorted(m.lat.get(kind).cloned().unwrap_or_default());
            let ok = m.ok.get(kind).copied().unwrap_or(0);
            let rej = m.rejected.get(kind).copied().unwrap_or(0);
            total_ok += ok;
            total_rej += rej;
            row += &format!(
                ",\"{kind}\":{{\"n\":{},\"per_s\":{:.0},\"ok\":{ok},\"rejected\":{rej},\"p50\":{:.1},\"p95\":{:.1},\"p99\":{:.1},\"max\":{:.1}}}",
                lat.len(),
                lat.len() as f64 / hold_s,
                percentile(&lat, 50.0),
                percentile(&lat, 95.0),
                percentile(&lat, 99.0),
                lat.last().copied().unwrap_or(0.0)
            );
        }
        let lag = sorted(m.row_lag);
        row += &format!(
            ",\"row_lag\":{{\"n\":{},\"p50\":{:.1},\"p95\":{:.1},\"p99\":{:.1}}}",
            lag.len(),
            percentile(&lag, 50.0),
            percentile(&lag, 95.0),
            percentile(&lag, 99.0)
        );
        row += &format!(
            ",\"server_cpu_avg\":{:.0},\"server_cpu_max\":{:.0},\"server_rss_mb\":{:.0},\"client_cpu_avg\":{:.0},\"client_rss_mb\":{:.0}",
            avg(&server_samples, |s| s.cpu),
            maxf(&server_samples, |s| s.cpu),
            maxf(&server_samples, |s| s.rss_mb),
            avg(&self_samples, |s| s.cpu),
            maxf(&self_samples, |s| s.rss_mb)
        );
        let late = logs.gaps_us.iter().filter(|g| **g > 375_000.0).count();
        row += &format!(
            ",\"combat_tick_us\":{{\"n\":{},\"p50\":{:.0},\"p95\":{:.0},\"max\":{:.0}}},\"mob_tick_us\":{{\"p50\":{:.0},\"p95\":{:.0},\"max\":{:.0}}},\"tick_gap_ms\":{{\"p50\":{:.0},\"p95\":{:.0},\"max\":{:.0},\"late\":{late}}},\"mobs\":{},\"online\":{},\"log_warnings\":{}",
            logs.combat_us.len(),
            percentile(&logs.combat_us, 50.0),
            percentile(&logs.combat_us, 95.0),
            logs.combat_us.last().copied().unwrap_or(0.0),
            percentile(&logs.mob_tick_us, 50.0),
            percentile(&logs.mob_tick_us, 95.0),
            logs.mob_tick_us.last().copied().unwrap_or(0.0),
            percentile(&logs.gaps_us, 50.0) / 1000.0,
            percentile(&logs.gaps_us, 95.0) / 1000.0,
            logs.gaps_us.last().copied().unwrap_or(0.0) / 1000.0,
            logs.mobs_last,
            logs.online_last,
            logs.warnings
        );
        let mut reasons: Vec<(String, u64)> = m.reject_reasons.into_iter().collect();
        reasons.sort_by(|a, b| b.1.cmp(&a.1));
        let reasons: Vec<String> = reasons
            .iter()
            .take(5)
            .map(|(k, v)| format!("\"{}\":{v}", k.replace('"', "'")))
            .collect();
        row += &format!(",\"reject_reasons\":{{{}}}}}", reasons.join(","));
        println!("{row}");
        if let Some(f) = out.as_mut() {
            let _ = writeln!(f, "{row}");
            let _ = f.flush();
        }
        let attempted = total_ok + total_rej + m.internal + m.send_err + timeouts;
        let hard_errors = m.internal + m.send_err + timeouts;
        let broken = attempted > 0 && hard_errors as f64 / attempted as f64 > 0.2
            || step_fail * 2 > want.max(1)
            || percentile(&sorted(m.lat.get("move_player").cloned().unwrap_or_default()), 95.0) > 5000.0;
        if broken {
            println!("stress: step {target} is clearly broken, stopping the ramp");
            break;
        }
    }
    stop.store(true, Ordering::Relaxed);
    for d in drivers {
        let _ = d.join();
    }
    println!("stress: done");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentile_uses_nearest_rank() {
        let v: Vec<f64> = (1..=100).map(|x| x as f64).collect();
        assert_eq!(percentile(&v, 50.0), 50.0);
        assert_eq!(percentile(&v, 95.0), 95.0);
        assert_eq!(percentile(&v, 99.0), 99.0);
        assert_eq!(percentile(&v, 100.0), 100.0);
        assert_eq!(percentile(&[7.0], 99.0), 7.0);
        assert_eq!(percentile(&[], 50.0), 0.0);
        assert_eq!(percentile(&[1.0, 2.0, 3.0], 0.0), 1.0);
    }

    #[test]
    fn circle_point_stays_on_the_radius() {
        let c = (100.0, -50.0);
        for i in 0..32 {
            let (x, y) = circle_point(c, 4.0, i as f64 * 0.3);
            let d = ((x - c.0).powi(2) + (y - c.1).powi(2)).sqrt();
            assert!((d - 4.0).abs() < 1e-9);
        }
        assert_eq!(circle_point(c, 4.0, 0.0), (104.0, -50.0));
    }

    #[test]
    fn circle_steps_respect_server_speed_cap() {
        let (radius, speed, dt) = (4.0, 6.0, 0.1);
        let omega = speed / radius;
        let a = circle_point((0.0, 0.0), radius, 1.0);
        let b = circle_point((0.0, 0.0), radius, 1.0 + omega * dt);
        let step = ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
        assert!(step <= 10.0 * dt);
    }

    #[test]
    fn spread_offsets_stay_inside_the_disk() {
        for i in 0..500 {
            let (x, y) = spread_offset(i, 25.0);
            assert!((x * x + y * y).sqrt() <= 25.0 + 1e-9);
        }
        assert_ne!(spread_offset(1, 25.0), spread_offset(2, 25.0));
    }

    #[test]
    fn parses_timing_spans_in_any_unit() {
        assert_eq!(parse_span_us("Timing span \\\"stress_combat_tick\\\": 23.5µs"), Some(23.5));
        assert_eq!(parse_span_us("Timing span \\\"x\\\": 1.5ms"), Some(1500.0));
        assert_eq!(parse_span_us("Timing span \\\"x\\\": 2s"), Some(2_000_000.0));
        assert_eq!(parse_span_us("Timing span \\\"x\\\": 500ns"), Some(0.5));
        assert_eq!(parse_span_us("no timing here"), None);
    }

    #[test]
    fn parses_probe_fields() {
        let msg = "STRESS combat_tick gap_us=250624 mobs=12 online=40";
        assert_eq!(parse_kv(msg, "gap_us"), Some(250624));
        assert_eq!(parse_kv(msg, "mobs"), Some(12));
        assert_eq!(parse_kv(msg, "online"), Some(40));
        assert_eq!(parse_kv(msg, "missing"), None);
    }

    #[test]
    fn reads_json_log_fields() {
        let line = r#"{"level":"Info","ts":1797815872670099,"function":"combat_tick","message":"Timing span \"stress_combat_tick\": 22.667µs"}"#;
        assert_eq!(json_field(line, "ts"), Some("1797815872670099"));
        assert_eq!(json_field(line, "level"), Some("Info"));
        assert_eq!(json_field(line, "message"), Some(r#"Timing span \"stress_combat_tick\": 22.667µs"#));
    }

    #[test]
    fn refuses_remote_servers() {
        assert!(is_local_uri("http://127.0.0.1:3000"));
        assert!(is_local_uri("http://localhost:3000"));
        assert!(!is_local_uri("https://db.nestfeed.app"));
        assert!(!is_local_uri("https://maincloud.spacetimedb.com"));
        let args: Vec<String> = ["--uri", "https://db.nestfeed.app"].iter().map(|s| s.to_string()).collect();
        assert!(parse_args(&args).is_err());
        let args: Vec<String> = ["--steps", "5,10", "--hold", "3"].iter().map(|s| s.to_string()).collect();
        let c = parse_args(&args).unwrap();
        assert_eq!(c.steps, vec![5, 10]);
        assert_eq!(c.hold, 3);
        assert_eq!(c.subs, Subs::Full);
        let args: Vec<String> = ["--subs", "own"].iter().map(|s| s.to_string()).collect();
        assert_eq!(parse_args(&args).unwrap().subs, Subs::Own);
        let args: Vec<String> = ["--subs", "legacy"].iter().map(|s| s.to_string()).collect();
        assert_eq!(parse_args(&args).unwrap().subs, Subs::Legacy);
        assert_eq!(parse_args(&args).unwrap().zone, None);
        let args: Vec<String> = ["--same-zone"].iter().map(|s| s.to_string()).collect();
        assert_eq!(parse_args(&args).unwrap().zone, Some(idlecore_core::earth::resolve_spawn_tile()));
        let args: Vec<String> = ["--subs", "nope"].iter().map(|s| s.to_string()).collect();
        assert!(parse_args(&args).is_err());
    }

    #[test]
    fn full_mirrors_region_bounded_players_and_legacy_keeps_global() {
        let full = global_queries(Subs::Full, "bot-1");
        assert!(!full.iter().any(|q| q == "SELECT * FROM player"));
        assert!(full.iter().any(|q| q == "SELECT * FROM player WHERE address = 'bot-1'"));
        let legacy = global_queries(Subs::Legacy, "bot-1");
        assert!(legacy.iter().any(|q| q == "SELECT * FROM player"));
        let region = full_region_queries(Subs::Full, "bot-1", 0, 0);
        assert!(region.iter().any(|q| q == "SELECT * FROM player WHERE hex_q >= -14 AND hex_q <= 14 AND hex_r >= -14 AND hex_r <= 14"));
        let legacy_region = full_region_queries(Subs::Legacy, "bot-1", 0, 0);
        assert!(!legacy_region.iter().any(|q| q.contains("FROM player WHERE hex_q")));
        assert!(!legacy_region.iter().any(|q| q.contains("FROM player_stamina") || q.contains("FROM skill_loadout")));
        assert!(region.iter().any(|q| q.contains("FROM player_stamina")));
    }
}
