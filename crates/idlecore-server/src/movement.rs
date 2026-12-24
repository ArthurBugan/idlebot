use idlecore_core::notices as nt;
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
        .ok_or_else(|| nt::NO_PLAYER.wire())?;

    if !crate::combat::is_alive(&p, now) {
        return Ok((p.position_x, p.position_y, p.hex_id, false));
    }
    let elapsed = (now.saturating_sub(p.last_seen)).max(1) as f32;
    let _ = dt;

    let multiplier = idlecore_core::pace::best_between(&p.vehicle, (p.position_x, p.position_y), (to_x, to_y));
    let dry = idlecore_core::mounts::water_stops(&p.vehicle);
    let dash_burst = if p.dash_until > now { combat::DASH_SPEED_MULT as f32 } else { 1.0 };
    let walk = BASE_SPEED * multiplier;
    let now_ms_val = crate::types::now_ms(ctx);
    let sprinting = dash_burst == 1.0
        && idlecore_core::stamina::is_sprinting(intended_speed, walk)
        && crate::stamina::drain_sprint(ctx, &p.address, idlecore_core::stamina::in_fight(p.hostile_until, p.attack_cd_until_ms, now_ms_val), now_ms_val);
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

    let from = (p.position_x, p.position_y);
    let (x, y) = way_through(from, kept_in_world(from, (x, y)), |sx, sy| shut(ctx, dry, sx, sy));

    let (q, r) = tile_at(x, y);
    let corrected = (q, r) != (p.hex_q, p.hex_r);
    update_hex(ctx, &p.address, q, r, x, y, now);
    if idlecore_core::mounts::speed_of(&p.vehicle) > 1.0 {
        crate::vehicles::after_move(ctx, &p.address, (x - from.0).hypot(y - from.1));
    }

    Ok((x, y, tile_id_of(q, r), corrected))
}

fn shut(ctx: &ReducerContext, dry: bool, sx: i32, sy: i32) -> bool {
    let (q, r) = idlecore_core::slots::slot_tile(sx, sy);
    (dry && !idlecore_core::earth::is_land_tile(q, r)) || crate::housing::solid_at(ctx, sx, sy).is_some_and(idlecore_core::housing::Piece::blocks_player)
}

const DETOUR_NODES: usize = 80;

pub fn way_through(from: (f64, f64), to: (f64, f64), shut: impl Fn(i32, i32) -> bool) -> (f64, f64) {
    use idlecore_core::housing as hs;
    let end = hs::walk_until_blocked(from, to, &shut);
    if end == to {
        return to;
    }
    let (start, goal) = (hs::slot_at_global(from.0, from.1), hs::slot_at_global(to.0, to.1));
    if shut(start.0, start.1) && !shut(goal.0, goal.1) {
        return to;
    }
    if shut(goal.0, goal.1) {
        return end;
    }
    if idlecore_core::mob_path::search(start, goal, DETOUR_NODES, &shut).reached { to } else { end }
}

pub fn kept_in_world(from: (f64, f64), to: (f64, f64)) -> (f64, f64) {
    use idlecore_core::depths;
    if let Some(arena) = depths::place_of(from.0, from.1) {
        return if depths::place_of(to.0, to.1) == Some(arena) { to } else { from };
    }
    if depths::place_of(to.0, to.1).is_some() {
        return from;
    }
    let half_w = idlecore_core::earth::EARTH_HALF_W_UNITS;
    let half_h = idlecore_core::earth::EARTH_HALF_H_UNITS;
    (to.0.clamp(-half_w, half_w), to.1.clamp(-half_h, half_h))
}

pub fn is_stale(now: u64, last_seen: u64) -> bool {
    now.saturating_sub(last_seen) > ONLINE_WINDOW_SECS
}

pub fn sprint_cap(walk: f32, sprinting: bool) -> f32 {
    if sprinting { walk * idlecore_core::stamina::SPRINT_MULT } else { walk }
}

pub fn tile_at(x: f64, y: f64) -> (i32, i32) {
    idlecore_core::grid::global_to_tile(x, y)
}

pub fn heartbeat(ctx: &ReducerContext, address: &str) -> Result<(), String> {
    let now = now_secs(ctx);
    let mut p = crate::economy::find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| nt::NO_PLAYER.wire())?;
    crate::player::seen(&mut p, now);
    p.status = STATUS_ONLINE.to_string();
    crate::explored::mark(ctx, &p.address, p.hex_q, p.hex_r);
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
    fn nobody_walks_into_or_out_of_the_depths() {
        use idlecore_core::depths::Arena;
        let a = Arena { place: 4, layout: 0 };
        let b = Arena { place: 5, layout: 0 };
        assert_eq!(kept_in_world(a.entry(0), a.stairs()), a.stairs());
        assert_eq!(kept_in_world(a.entry(0), b.entry(0)), a.entry(0));
        assert_eq!(kept_in_world(a.entry(0), (0.0, 0.0)), a.entry(0));
        assert_eq!(kept_in_world((3.0, 4.0), a.entry(0)), (3.0, 4.0));
        let half = idlecore_core::earth::EARTH_HALF_H_UNITS;
        assert_eq!(kept_in_world((0.0, 0.0), (0.0, half + 50.0)).1, half);
        assert_eq!(kept_in_world((0.0, 0.0), (5.0, 6.0)), (5.0, 6.0));
    }


    fn spot(x: i32, y: i32) -> (f64, f64) {
        idlecore_core::housing::slot_center_global(x, y)
    }

    #[test]
    fn walls_and_water_stop_the_walk() {
        let wall = |x: i32, _y: i32| x == 3;
        assert_eq!(way_through(spot(0, 0), spot(2, 1), wall), spot(2, 1));
        assert!(way_through(spot(0, 0), spot(6, 0), wall).0 < spot(3, 0).0);
        assert!(way_through(spot(0, 0), spot(3, 0), wall).0 < spot(3, 0).0);
    }

    #[test]
    fn corners_are_walked_around_and_nobody_stays_stuck() {
        let pillar = |x: i32, y: i32| (x, y) == (1, 1);
        assert_eq!(way_through(spot(0, 0), spot(2, 2), pillar), spot(2, 2));
        let inside = |x: i32, y: i32| (x, y) == (0, 0);
        assert_eq!(way_through(spot(0, 0), spot(1, 0), inside), spot(1, 0));
    }

    #[test]
    fn a_closed_room_keeps_people_out() {
        let room = |x: i32, y: i32| x.abs().max(y.abs()) == 2;
        let out = way_through(spot(5, 0), spot(0, 0), room);
        assert!(out.0 > spot(2, 0).0);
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
