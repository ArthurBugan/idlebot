use std::sync::atomic::{AtomicU64, Ordering};

use bevy::prelude::*;

use crate::net::gen::travel_to_shrine_reducer::travel_to_shrine;
use crate::net::gen::PlayerTableAccess;
use crate::net::plugin::Net;
use crate::player::ClientPlayer;
use crate::time_ext::now_unix_ms;

static HOLD_UNTIL: AtomicU64 = AtomicU64::new(0);
const HOLD_MS: u64 = 1_500;
const JUMP: f64 = 30.0;
const GLOW_FIRST_SECS: f32 = 0.35;

pub fn movement_held() -> bool {
    now_unix_ms() < HOLD_UNTIL.load(Ordering::Relaxed)
}

pub fn hold() {
    HOLD_UNTIL.store(now_unix_ms() + HOLD_MS, Ordering::Relaxed);
}

pub fn hold_for(item: &str) {
    if item == idlecore_core::crafting::RETURN_SCROLL {
        hold();
    }
}

pub fn release() {
    HOLD_UNTIL.store(0, Ordering::Relaxed);
}

pub fn go(net: &mut Net, shrine: u64) {
    hold();
    let tx = net.sender();
    crate::net::hud::send_reducer(net, |r| r.travel_to_shrine_then(shrine, crate::net::hud::reducer_report("shrine", tx, 0)));
}

pub fn jumped(before: (f64, f64), now: (f64, f64), body: (f64, f64), woke: bool) -> bool {
    let far = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1) > JUMP;
    before != now && (woke || far(before, now) && far(body, now))
}

pub fn wait_before_snap(woke: bool) -> f32 {
    if woke { 0.0 } else { GLOW_FIRST_SECS }
}

#[allow(clippy::too_many_arguments)]
pub fn snap_after_jump(time: Res<Time>, mut waiting: Local<Option<f32>>, mut net: ResMut<Net>, me: Res<crate::player::PlayerTransform>, mut last: Local<Option<((f64, f64), u64)>>, mut places: ResMut<super::Places>, mut players: Query<&mut ClientPlayer>) {
    let row = {
        let guard = net.conn.lock().unwrap();
        let (Some(conn), Some(address)) = (guard.as_ref(), net.address.as_ref()) else { return };
        conn.db.player().address().find(address)
    };
    let Some(row) = row else { return };
    let now = (row.position_x, row.position_y);
    let Some((before, dead)) = last.replace((now, row.death_until)) else { return };
    let body = crate::floating_origin::local_to_server(me.translation.truncate());
    let woke = dead > 0 && row.death_until == 0;
    if jumped(before, now, body, woke) {
        hold();
        *waiting = Some(wait_before_snap(woke));
    }
    let Some(left) = waiting.as_mut() else { return };
    *left -= time.delta_secs();
    if *left > 0.0 {
        return;
    }
    *waiting = None;
    HOLD_UNTIL.store(0, Ordering::Relaxed);
    places.arrived = true;
    for mut p in &mut players {
        p.velocity = Vec2::ZERO;
        p.position_restored = false;
    }
    net.mark_players_dirty();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_traveller_sees_the_glow_before_leaving_but_wakes_at_once() {
        assert!(wait_before_snap(false) > 0.0 && wait_before_snap(false) * 1000.0 < HOLD_MS as f32);
        assert_eq!(wait_before_snap(true), 0.0);
    }

    #[test]
    fn only_real_jumps_move_the_body() {
        let far = (5_000.0, 0.0);
        assert!(jumped((0.0, 0.0), far, (1.0, 0.0), false));
        assert!(!jumped((0.0, 0.0), far, far, false));
        assert!(!jumped((0.0, 0.0), (12.0, 0.0), (12.0, 0.0), false));
        assert!(jumped((0.0, 0.0), (12.0, 0.0), (0.0, 0.0), true));
        assert!(!jumped(far, far, (0.0, 0.0), true));
    }
}
