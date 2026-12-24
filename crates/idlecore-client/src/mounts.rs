use std::collections::HashMap;

use bevy::prelude::*;
use bevy::sprite::Anchor;
use idlecore_core::{mounts as mt, Vehicle};

use crate::net::gen::equip_vehicle_reducer::equip_vehicle;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::{Net, NetEvent};
use crate::places::travel;
use crate::player::ClientPlayer;
use crate::plugins::player::PhysicsBody;
use crate::skins::RemoteSkin;

const CANOE_PNG: &str = "models/Objects/Exterior/Beach/wood_canoe.png";
const CANOE: UVec2 = UVec2::new(32, 48);
const CANOE_FRAMES: usize = 4;
const CANOE_FPS: f32 = 4.0;
const CANOE_SCALE: f32 = 0.95;

pub const NO_FIGHT: &str = "Não dá para lutar no barco";

pub fn of_name(name: &str) -> Option<Vehicle> {
    match mt::get(name)?.name {
        mt::HORSE => Some(Vehicle::Bicycle),
        _ => Some(Vehicle::Boat),
    }
}

pub fn sailing(v: Option<&Vehicle>) -> bool {
    v == Some(&Vehicle::Boat)
}

pub fn wish(now: Option<&Vehicle>, name: &str) -> &'static str {
    match mt::get(name) {
        Some(m) if now != of_name(m.name).as_ref() => m.name,
        _ => "None",
    }
}

pub fn ride(net: &mut Net, now: Option<&Vehicle>, name: &str) {
    let to = wish(now, name);
    if sailing(now) || to == mt::BOAT {
        travel::hold();
    }
    let tx = net.sender();
    send_reducer(net, |r| r.equip_vehicle_then(to.to_string(), reducer_report("equip_vehicle", tx, 0)));
}

pub fn must_snap(was: Option<&Vehicle>, now: Option<&Vehicle>, afloat: bool) -> bool {
    sailing(was) != sailing(now) && afloat != sailing(now)
}

pub fn afloat(local: Vec2) -> bool {
    let (x, y) = crate::floating_origin::local_to_server(local);
    !idlecore_core::earth::is_land_global(x, y)
}

pub fn on_bridge(local: Vec2) -> bool {
    let (x, y) = crate::floating_origin::local_to_server(local);
    let (q, r) = idlecore_core::grid::global_to_tile(x, y);
    idlecore_core::bridges::at_tile(q, r).is_some()
}

pub fn swims(v: Option<&Vehicle>, local: Vec2) -> bool {
    v.is_none() && afloat(local)
}

pub fn refuses_fight(net: &mut Net, player: &ClientPlayer) -> bool {
    let why = if sailing(player.owned_vehicle.as_ref()) {
        NO_FIGHT
    } else if player.swimming {
        mt::NO_SWIM_FIGHT
    } else {
        return false;
    };
    net.push(NetEvent::Notice(why.to_string()));
    true
}

pub fn heading(facing: f32) -> f32 {
    let quarter = std::f32::consts::FRAC_PI_2;
    (facing / quarter).round() * quarter - quarter
}

#[derive(Component)]
struct Canoe;

pub struct MountsPlugin;

impl Plugin for MountsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, float_canoes);
    }
}

#[allow(clippy::type_complexity)]
fn float_canoes(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<AssetServer>,
    facing: Option<Res<crate::player::PlayerOrientation>>,
    me: Query<(Entity, &Transform, &ClientPlayer), (With<PhysicsBody>, Without<Canoe>)>,
    others: Query<(Entity, &Transform, &RemoteSkin), Without<Canoe>>,
    mut canoes: Query<(&mut Transform, &mut Sprite), With<Canoe>>,
    mut shown: Local<HashMap<Entity, Entity>>,
) {
    let mine = facing.map_or(0.0, |f| f.facing_angle);
    let sailors: Vec<(Entity, Vec3, f32)> = me
        .iter()
        .filter(|(_, _, p)| sailing(p.owned_vehicle.as_ref()))
        .map(|(e, t, _)| (e, t.translation, mine))
        .chain(others.iter().filter(|(_, _, s)| sailing(s.mount.as_ref())).map(|(e, t, s)| (e, t.translation, s.facing)))
        .collect();
    shown.retain(|who, canoe| {
        let keep = sailors.iter().any(|s| s.0 == *who);
        if !keep {
            commands.entity(*canoe).despawn();
        }
        keep
    });
    let frame = (time.elapsed_secs() * CANOE_FPS) as usize % CANOE_FRAMES;
    let rect = Rect::from_corners(Vec2::new((frame as u32 * CANOE.x) as f32, 0.0), Vec2::new(((frame as u32 + 1) * CANOE.x) as f32, CANOE.y as f32));
    for (who, at, angle) in sailors {
        let place = Transform::from_translation(at - Vec3::Z * 0.05).with_rotation(Quat::from_rotation_z(heading(angle)));
        if let Some((mut t, mut s)) = shown.get(&who).and_then(|c| canoes.get_mut(*c).ok()) {
            *t = place;
            if s.rect != Some(rect) {
                s.rect = Some(rect);
            }
            continue;
        }
        if shown.contains_key(&who) {
            continue;
        }
        let size = CANOE.as_vec2() * crate::skins::TINY_FIGURE_HEIGHT / crate::skins::FRAME_H as f32 * CANOE_SCALE;
        let e = commands
            .spawn((Name::new("canoe"), Canoe, Sprite { image: assets.load(CANOE_PNG), rect: Some(rect), custom_size: Some(size), ..default() }, Anchor::CENTER, place))
            .id();
        shown.insert(who, e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_from_the_server_become_mounts() {
        assert_eq!(of_name("Horse"), Some(Vehicle::Bicycle));
        assert_eq!(of_name("Car"), Some(Vehicle::Bicycle));
        assert_eq!(of_name("Boat"), Some(Vehicle::Boat));
        assert!(["None", "", "Scooter", "Airplane", "horse"].iter().all(|n| of_name(n).is_none()));
    }

    #[test]
    fn the_same_mount_again_means_getting_off() {
        assert_eq!(wish(None, "Horse"), "Horse");
        assert_eq!(wish(Some(&Vehicle::Bicycle), "Horse"), "None");
        assert_eq!(wish(Some(&Vehicle::Bicycle), "Boat"), "Boat");
        assert_eq!(wish(Some(&Vehicle::Boat), "Boat"), "None");
    }

    #[test]
    fn only_boarding_and_leaving_by_key_moves_the_body() {
        let boat = Some(&Vehicle::Boat);
        let horse = Some(&Vehicle::Bicycle);
        assert!(must_snap(None, boat, false) && must_snap(boat, None, true));
        assert!(!must_snap(boat, None, false), "rowed ashore");
        assert!(!must_snap(boat, boat, true) && !must_snap(None, horse, false));
    }

    #[test]
    fn the_bow_points_where_the_sailor_looks() {
        let q = std::f32::consts::FRAC_PI_2;
        assert!(heading(q).abs() < 1e-5);
        assert!((heading(0.2) + q).abs() < 1e-5);
        assert!((heading(-q) + 2.0 * q).abs() < 1e-5);
    }
}
