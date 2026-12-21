#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Subs {
    Full,
    Legacy,
    Light,
    Own,
}

#[derive(Clone, Debug)]
pub(super) struct Config {
    pub(super) uri: String,
    pub(super) db: String,
    pub(super) steps: Vec<usize>,
    pub(super) hold: u64,
    pub(super) move_ms: u64,
    pub(super) strike_ms: u64,
    pub(super) heartbeat_s: u64,
    pub(super) gather_s: u64,
    pub(super) spread: f64,
    pub(super) radius: f64,
    pub(super) pid: Option<u32>,
    pub(super) module_log: Option<String>,
    pub(super) out: Option<String>,
    pub(super) subs: Subs,
    pub(super) drivers: usize,
    pub(super) tag: String,
    pub(super) preload: usize,
    pub(super) zone: Option<(i32, i32)>,
}

pub(super) fn parse_args(args: &[String]) -> Result<Config, String> {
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

pub(super) fn is_local_uri(uri: &str) -> bool {
    let rest = uri.split("://").nth(1).unwrap_or(uri);
    let host = rest.split(['/', ':']).next().unwrap_or("");
    matches!(host, "127.0.0.1" | "localhost" | "[::1]")
}

pub(super) fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = ((p / 100.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

pub(super) fn circle_point(center: (f64, f64), radius: f64, phase: f64) -> (f64, f64) {
    (center.0 + radius * phase.cos(), center.1 + radius * phase.sin())
}

pub(super) fn spread_offset(index: usize, spread: f64) -> (f64, f64) {
    let golden = std::f64::consts::PI * (3.0 - 5f64.sqrt());
    let a = index as f64 * golden;
    let d = spread * ((index % 97) as f64 / 97.0).sqrt();
    (a.cos() * d, a.sin() * d)
}

pub(super) fn parse_span_us(message: &str) -> Option<f64> {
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

pub(super) fn parse_kv(message: &str, key: &str) -> Option<u64> {
    let needle = format!("{key}=");
    let start = message.find(&needle)? + needle.len();
    message[start..]
        .split(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

pub(super) fn json_field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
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
