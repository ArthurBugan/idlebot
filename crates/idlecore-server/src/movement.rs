use idlecore_core::combat_event::{STATUS_ONLINE, STATUS_OFFLINE};
use spacetimedb::ReducerContext;
use idlecore_core::player_combat as combat;
use crate::types::{tile_id_of, now_secs, player, Player};
use crate::player::update_hex;

pub use idlecore_core::player::BASE_SPEED;

pub const ONLINE_WINDOW_SECS: u64 = 90;
const SPEED_TOLERANCE: f32 = 1.2;

fn displacement_cap(speed: f32, elapsed: f32) -> f32 {
    speed * elapsed.max(0.05) * SPEED_TOLERANCE
}

pub fn move_player(
    ctx: &ReducerContext,
    address: &str,
    _dir_x: f32,
    _dir_y: f32,
    intended_speed: f32,
    dt: f32,
    to_x: f64,
    to_y: f64,
) -> Result<(f64, f64, u64, bool), String> {
    let now = now_secs(ctx);
    let p = crate::economy::find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;

    let elapsed = (now.saturating_sub(p.last_seen)).max(1) as f32;
    let _ = dt;

    let _ = p.move_lock_until_ms;

    let multiplier = crate::vehicles::multiplier(&p.vehicle);
    let dash_burst = if p.dash_until > now { combat::DASH_SPEED_MULT as f32 } else { 1.0 };
    let walk = BASE_SPEED * multiplier;
    let now_ms_val = crate::types::now_ms(ctx);
    let sprinting = dash_burst == 1.0
        && idlecore_core::stamina::is_sprinting(intended_speed, walk)
        && crate::stamina::drain_sprint(ctx, &p.address, now_ms_val);
    if !sprinting && dash_burst == 1.0 {
        crate::stamina::mark_walking(ctx, &p.address);
    }
    let max_speed = sprint_cap(walk, sprinting) * dash_burst;
    let speed = intended_speed.clamp(0.0, max_speed);

    let dx = to_x - p.position_x;
    let dy = to_y - p.position_y;
    let want = (dx * dx + dy * dy).sqrt();

    if want <= 1e-4 {
        update_hex(ctx, &p.address, p.hex_q, p.hex_r, p.position_x, p.position_y, now);
        return Ok((p.position_x, p.position_y, p.hex_id, false));
    }

    let distance_allowed = (speed * elapsed).min(displacement_cap(max_speed, elapsed)) as f64;

    let (x, y) = if want <= distance_allowed {
        (to_x, to_y)
    } else {
        let ux = dx / want;
        let uy = dy / want;
        (
            p.position_x + ux * distance_allowed,
            p.position_y + uy * distance_allowed,
        )
    };

    let half_w = idlecore_core::earth::EARTH_HALF_W_UNITS;
    let half_h = idlecore_core::earth::EARTH_HALF_H_UNITS;
    let x = x.clamp(-half_w, half_w);
    let y = y.clamp(-half_h, half_h);

    let (q, r) = tile_at(x, y);
    let corrected = (q, r) != (p.hex_q, p.hex_r);
    if corrected {
        let (cx, cy) = crate::types::tile_center(q, r);
        let my_d2 = (x - cx).powi(2) + (y - cy).powi(2);
        let mut occupant: Option<(f64, u64)> = None;
        for other in crate::player::online_players(ctx) {
            if other.address == p.address {
                continue;
            }
            if is_stale(now, other.last_seen) {
                continue;
            }
            if other.hex_q == q && other.hex_r == r {
                let d2 = (other.position_x - cx).powi(2) + (other.position_y - cy).powi(2);
                let entry = (d2, other.last_login);
                occupant = Some(match occupant {
                    Some(best) if best <= entry => best,
                    _ => entry,
                });
            }
        }
        if let Some((their_d2, their_login)) = occupant {
            if !occupancy_resolution(my_d2, their_d2, p.last_login, their_login) {
                tracing::info!("OCCUPANCY: {} denied hex ({q},{r})", p.address);
                return Err("Hex occupied — closer player wins".to_string());
            }
        }
    }
    update_hex(ctx, &p.address, q, r, x, y, now);

    Ok((x, y, tile_id_of(q, r), corrected))
}

pub fn is_stale(now: u64, last_seen: u64) -> bool {
    now.saturating_sub(last_seen) > ONLINE_WINDOW_SECS
}

pub fn sprint_cap(walk: f32, sprinting: bool) -> f32 {
    if sprinting { walk * idlecore_core::stamina::SPRINT_MULT } else { walk }
}

fn occupancy_resolution(
    my_dist_to_center: f64,
    their_dist_to_center: f64,
    my_connected_at: u64,
    their_connected_at: u64,
) -> bool {
    if their_dist_to_center < my_dist_to_center {
        return false;
    }
    if my_dist_to_center == their_dist_to_center {
        return my_connected_at <= their_connected_at;
    }
    true
}

pub fn tile_at(x: f64, y: f64) -> (i32, i32) {
    idlecore_core::grid::global_to_tile(x, y)
}

pub fn heartbeat(ctx: &ReducerContext, address: &str) -> Result<(), String> {
    let now = now_secs(ctx);
    let mut p = crate::economy::find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;
    p.last_seen = now;
    p.status = STATUS_ONLINE.to_string();
    ctx.db.player().address().update(p);

    let stale: Vec<Player> = crate::player::online_players(ctx)
        .filter(|o| is_stale(now, o.last_seen))
        .collect();
    for mut other in stale {
        other.status = STATUS_OFFLINE.to_string();
        ctx.db.player().address().update(other);
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closer_player_wins() {
        assert!(occupancy_resolution(0.0, 5.0, 100, 100));
        assert!(!occupancy_resolution(5.0, 0.0, 100, 100));
    }

    #[test]
    fn equal_distance_earlier_connection_wins() {
        assert!(occupancy_resolution(2.0, 2.0, 100, 200));
        assert!(!occupancy_resolution(2.0, 2.0, 200, 100));
    }

    #[test]
    fn sprint_cap_doubles_only_with_stamina() {
        assert_eq!(sprint_cap(BASE_SPEED, false), BASE_SPEED);
        assert_eq!(sprint_cap(BASE_SPEED, true), BASE_SPEED * 2.0);
        assert_eq!(sprint_cap(15.0, true), 30.0);
    }

    #[test]
    fn stale_after_online_window() {
        assert!(!is_stale(1_000, 1_000));
        assert!(!is_stale(1_000, 1_000 - ONLINE_WINDOW_SECS));
        assert!(is_stale(1_000, 1_000 - ONLINE_WINDOW_SECS - 1));
        assert!(!is_stale(5, 10));
    }

    #[test]
    fn identical_claim_returns_true() {
        assert!(occupancy_resolution(1.5, 1.5, 100, 100));
    }
}

#[cfg(test)]
mod perf_tests {
    use super::*;

    #[test]
    fn displacement_cap_monotonic() {
        let mut prev = 0.0f32;
        for speed in [1.0, 5.0, 10.0, 30.0] {
            let cap = displacement_cap(speed, 0.1);
            assert!(cap > prev);
            prev = cap;
        }
    }

    #[test]
    fn movement_loop_fits_frame_budget() {
        let start = std::time::Instant::now();
        let mut acc = 0u32;
        for i in 0..100_000u32 {
            let x = (i as f64 % 1000.0) - 500.0;
            let y = (i as f64 / 1000.0) % 500.0 - 250.0;
            let (q, r) = tile_at(x, y);
            acc = acc.wrapping_add(q as u32).wrapping_add(r as u32);
        }
        let elapsed = start.elapsed();
        assert_ne!(acc, 0);
        assert!(
            elapsed.as_millis() < 250,
            "100k movement computations took {elapsed:?}"
        );
    }
}

#[cfg(test)]
mod spawn_location_tests {
    use super::*;
    use crate::types::tile_center;

    #[test]
    fn spawn_then_move_lands_in_expected_hex() {
        assert_eq!(tile_at(0.0, 0.0), (0, 0));
        let (sx, sz) = tile_center(0, 1);
        assert_eq!(tile_at(sx, sz), (0, 1));
        let (sx, sz) = tile_center(1, 0);
        assert_eq!(tile_at(sx, sz), (1, 0));
        let (sx, sz) = tile_center(-2, 3);
        assert_eq!(tile_at(sx, sz), (-2, 3));
    }

    #[test]
    fn long_travel_round_trip_never_drifts() {
        let mut acc = 0u32;
        for i in 0..5_000u32 {
            let tile = (i as i32 % 200 - 100, i as i32 / 200 % 100 - 50);
            let (x, z) = tile_center(tile.0, tile.1);
            let moved = x + (i as f64 % 10.0) - 5.0;
            let (q, r) = tile_at(moved, z);
            let (bx, bz) = tile_center(q, r);
            assert_eq!(tile_at(bx, bz), (q, r), "drift at tile {tile:?}");
            acc = acc.wrapping_add(q as u32).wrapping_add(r as u32);
        }
        assert_ne!(acc, 0);
    }

    #[test]
    fn far_spawn_coordinates_are_valid() {
        for &(q, r) in &[(0, 0), (1_000, -500), (-777, 333), (-1_043_000, 520_000), (1_043_000, -520_000)] {
            let (x, z) = tile_center(q, r);
            assert_eq!(tile_at(x, z), (q, r), "spawn at {q},{r} invalid");
        }
    }
}
