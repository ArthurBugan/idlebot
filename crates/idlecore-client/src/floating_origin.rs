use bevy::prelude::*;
use idlecore_core::grid::{global_to_local, local_to_global, set_render_origin, WorldGrid, TILE_SIZE};

use crate::player::{ClientPlayer, PlayerTransform};
use crate::plugins::player::PhysicsBody;

pub const RECENTER_DISTANCE: f32 = 16_384.0;

#[derive(Message, Clone, Copy, Debug)]
pub struct OriginShifted {
    pub delta: Vec2,
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct OriginShiftSet;

pub struct FloatingOriginPlugin;

impl Plugin for FloatingOriginPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<OriginShifted>().add_systems(
            PreUpdate,
            (
                recenter_origin,
                (
                    shift_player_caches,
                    crate::net::plugin::shift_origin_caches,
                    crate::net::td::shift_origin_caches,
                    crate::minimap::shift_origin_caches,
                    crate::world_floor::realign_floor_after_shift,
                ),
            )
                .chain()
                .in_set(OriginShiftSet),
        );
    }
}

pub fn server_to_local(x: f64, y: f64) -> Vec2 {
    let (lx, ly) = global_to_local(x, y);
    Vec2::new(lx, ly)
}

pub fn local_to_server(p: Vec2) -> (f64, f64) {
    local_to_global(p.x, p.y)
}

fn shifted_depth(z: f32, dy: f32) -> f32 {
    if z > 60_000.0 {
        z - dy
    } else if z.abs() < 30_000.0 {
        z - dy * 0.25
    } else {
        z
    }
}

fn recenter_origin(
    body: Query<Entity, With<PhysicsBody>>,
    mut roots: Query<(&mut Transform, Has<Camera>), (Without<ChildOf>, Without<Node>)>,
    mut shifted: MessageWriter<OriginShifted>,
) {
    let Some(player) = body.iter().next() else { return };
    let Ok((t, _)) = roots.get(player) else { return };
    let pos = t.translation.truncate();
    if pos.x.abs() < RECENTER_DISTANCE && pos.y.abs() < RECENTER_DISTANCE {
        return;
    }
    let (tx, ty) = WorldGrid::world_to_tile(pos.x, pos.y, TILE_SIZE);
    let (dx, dy) = set_render_origin(tx, ty);
    let delta = Vec2::new(dx, dy);
    for (mut t, is_camera) in &mut roots {
        if !t.translation.x.is_finite() || t.translation.x.abs() > 1e30 {
            continue;
        }
        t.translation.x += dx;
        t.translation.y += dy;
        if !is_camera {
            t.translation.z = shifted_depth(t.translation.z, dy);
        }
    }
    info!("floating origin > tile ({tx}, {ty}), shift {delta}");
    shifted.write(OriginShifted { delta });
}

fn shift_player_caches(
    mut shifted: MessageReader<OriginShifted>,
    mut player_transform: ResMut<PlayerTransform>,
    mut players: Query<&mut ClientPlayer>,
    mut bursts: ResMut<crate::assets::BurstFx>,
) {
    for OriginShifted { delta } in shifted.read().copied() {
        player_transform.translation += delta.extend(0.0);
        for mut p in &mut players {
            p.position += delta.extend(0.0);
        }
        for at in &mut bursts.pending {
            *at += delta.extend(0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_bands_follow_the_shift() {
        let y = 1200.0;
        let prop = crate::world_floor::prop_depth(y) + 40.0;
        let floor = crate::world_floor::floor_depth(y);
        let dy = -900.0;
        assert!((shifted_depth(prop, dy) - (crate::world_floor::prop_depth(y + dy) + 40.0)).abs() < 1e-2);
        assert!((shifted_depth(floor, dy) - crate::world_floor::floor_depth(y + dy)).abs() < 1e-3);
    }
}
