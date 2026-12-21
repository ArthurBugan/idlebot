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
