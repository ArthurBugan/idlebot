use super::*;

pub(super) fn auto_connect(mut net: ResMut<Net>) {
    if let Some(answer) = super::steam::answer_in_page() {
        net.steam_answer(answer);
    }
    net.log_line("auto-connecting...");
    net.connect();
}

#[cfg_attr(target_arch = "wasm32", allow(unused_variables))]
pub(super) fn net_frame_tick(net: Res<Net>) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(conn) = net.conn.lock().unwrap().as_ref() {
        let _ = conn.frame_tick();
    }
}

pub(super) fn net_drain(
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
            idlecore_core::grid::WorldGrid::tile_center_local(q, r);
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
    pub(super) last_send: Instant,
    pub(super) last_pos: Option<Vec2>,
}

impl Default for PositionSync {
    fn default() -> Self {
        Self {
            last_send: Instant::now(),
            last_pos: None,
        }
    }
}

pub(super) const POSITION_SYNC_INTERVAL: f32 = 0.1;
pub(super) const MOVE_HEARTBEAT_SECS: f32 = 0.5;
pub(super) const MOVE_EPSILON: f32 = 0.02;

pub(crate) fn move_due(elapsed: f32, moved: f32) -> bool {
    elapsed >= POSITION_SYNC_INTERVAL && (moved > MOVE_EPSILON || elapsed > MOVE_HEARTBEAT_SECS)
}

pub(super) fn movement_report(prev: Vec2, cur: Vec2, dt: f32) -> Option<(Vec2, f32)> {
    let delta = cur - prev;
    if delta.length() < 0.5 {
        return None;
    }
    let dir = delta / delta.length();
    Some((dir, delta.length() / dt.max(0.001)))
}

pub(super) fn sync_player_position(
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
    if !player.position_restored || crate::places::travel::movement_held() {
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
