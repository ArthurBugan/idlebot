use super::*;
use idlecore_core::dig::{self, Spot};

#[derive(Component)]
pub struct DigSpotMark(Spot);

fn dug(net: &crate::net::plugin::Net) -> Option<HashMap<(i32, i32), u64>> {
    use crate::net::gen::DigLogTableAccess;
    let guard = net.conn.lock().unwrap();
    Some(guard.as_ref()?.db.dig_log().iter().map(|d| ((d.cell_x, d.cell_y), d.epoch)).collect())
}

fn open_spots(net: &crate::net::plugin::Net, at: Vec2) -> Vec<Spot> {
    let Some(dug) = dug(net) else { return Vec::new() };
    let (sx, sy) = world_pos_to_slot(at.x, at.y);
    let epoch = dig::epoch(now_unix_secs());
    still_there(dig::spots_around(sx, sy, epoch), &dug, epoch)
}

fn still_there(spots: impl Iterator<Item = Spot>, dug: &HashMap<(i32, i32), u64>, epoch: u64) -> Vec<Spot> {
    spots.filter(|s| dug.get(&s.cell) != Some(&epoch)).collect()
}

pub fn dig_spot_near(net: &crate::net::plugin::Net, at: Vec2) -> Option<Spot> {
    open_spots(net, at)
        .into_iter()
        .map(|s| (Vec2::from(slot_center(s.slot.0, s.slot.1)).distance(at), s))
        .filter(|(d, _)| f64::from(*d) <= dig::REACH - 0.3)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, s)| s)
}

pub fn show_dig_spots(
    mut commands: Commands,
    net: Res<crate::net::plugin::Net>,
    player: Res<PlayerTransform>,
    atlas: Res<crate::slice::SlicedAtlas>,
    time: Res<Time>,
    mut wait: Local<f32>,
    mut marks: Query<(Entity, &DigSpotMark, &mut Transform)>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 0.4;
    let (Some(soil), Some(gleam)) = (atlas.items.get(atlas::DIG_SPOT), atlas.items.get(atlas::G_SPARKLE)) else { return };
    let mut spots = open_spots(&net, player.translation.truncate());
    for (e, mark, mut xf) in &mut marks {
        match spots.iter().position(|s| *s == mark.0) {
            Some(i) => {
                spots.swap_remove(i);
                let (x, y) = slot_center(mark.0.slot.0, mark.0.slot.1);
                if xf.translation.truncate() != Vec2::new(x, y) {
                    xf.translation = Vec3::new(x, y, prop_depth(y) - 0.5);
                }
            }
            None => commands.entity(e).despawn(),
        }
    }
    for s in spots {
        let (x, y) = slot_center(s.slot.0, s.slot.1);
        commands
            .spawn((
                Name::new("dig-spot"),
                DigSpotMark(s),
                Sprite { image: soil.clone(), custom_size: Some(Vec2::splat(2.6)), ..default() },
                Transform::from_xyz(x, y, prop_depth(y) - 0.5),
            ))
            .with_child((
                DigGleam,
                Sprite { image: gleam.clone(), custom_size: Some(Vec2::splat(1.2)), color: Color::srgb(1.3, 1.15, 0.6), ..default() },
                Transform::from_xyz(0.3, 0.6, 0.1),
            ));
    }
}

#[derive(Component)]
pub struct DigGleam;

pub fn pulse_dig_spots(time: Res<Time>, mut gleams: Query<&mut Transform, With<DigGleam>>) {
    let s = 0.75 + 0.35 * (time.elapsed_secs() * 3.0).sin();
    for mut xf in &mut gleams {
        xf.scale = Vec3::splat(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dug_spot_disappears_until_the_next_period() {
        let s = Spot { cell: (1, 2), slot: (50, 100) };
        let dug = HashMap::from([((1, 2), 7)]);
        assert!(still_there([s].into_iter(), &dug, 7).is_empty());
        assert_eq!(still_there([s].into_iter(), &dug, 8), [s]);
        assert_eq!(still_there([s].into_iter(), &HashMap::new(), 7), [s]);
    }
}
