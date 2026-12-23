use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use idlecore_core::corruption as co;

use super::Themes;
use crate::lighting::GameLight;

const SIZE: i32 = 24;
const UNITS: f32 = 6.0;

#[derive(Resource)]
pub struct RiftArt(Handle<Image>);

#[derive(Component)]
pub struct RiftSprite {
    at: (f64, f64),
}

#[derive(Component)]
pub struct CorruptionPlate;

pub fn rift_pixel(x: i32, y: i32) -> [u8; 4] {
    let (dx, dy) = (x as f32 + 0.5 - SIZE as f32 / 2.0, (y as f32 + 0.5 - SIZE as f32 / 2.0) * 1.7);
    let d = dx.hypot(dy) / (SIZE as f32 / 2.0);
    let swirl = ((dy.atan2(dx) * 3.0 + d * 9.0).sin() + 1.0) / 2.0;
    match d {
        d if d > 1.0 => [0; 4],
        d if d > 0.86 => [34, 10, 48, 255],
        d if d > 0.66 => if swirl > 0.5 { [216, 120, 255, 255] } else { [150, 52, 210, 255] },
        d if d > 0.34 => if swirl > 0.6 { [112, 34, 168, 255] } else { [66, 16, 104, 255] },
        _ => [18, 4, 32, 255],
    }
}

pub fn paint(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let data = (0..SIZE).flat_map(|y| (0..SIZE).flat_map(move |x| rift_pixel(x, y))).collect();
    let size = Extent3d { width: SIZE as u32, height: SIZE as u32, depth_or_array_layers: 1 };
    commands.insert_resource(RiftArt(images.add(Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default()))));
}

pub fn sync(mut commands: Commands, t: Res<Themes>, art: Res<RiftArt>, mut shown: Local<HashMap<u64, Entity>>) {
    shown.retain(|id, e| {
        let keep = t.rifts.iter().any(|r| r.id == *id);
        if !keep {
            commands.entity(*e).despawn();
        }
        keep
    });
    for r in &t.rifts {
        shown.entry(r.id).or_insert_with(|| {
            let at = crate::floating_origin::server_to_local(r.at.0, r.at.1);
            commands
                .spawn((
                    Name::new("corruption-rift"),
                    RiftSprite { at: r.at },
                    Sprite { image: art.0.clone(), custom_size: Some(Vec2::splat(UNITS)), ..default() },
                    Transform::from_translation(at.extend(crate::world_floor::prop_depth(at.y + UNITS * 0.3))),
                    GameLight { color: [0.75, 0.3, 1.0], radius: 14.0, intensity: 1.0, offset: Vec2::ZERO, flicker: true, day: 0.6 },
                ))
                .id()
        });
    }
}

pub fn pulse(time: Res<Time>, mut rifts: Query<(&RiftSprite, &mut Transform)>) {
    let k = 1.0 + 0.06 * (time.elapsed_secs() * 2.4).sin();
    for (r, mut t) in &mut rifts {
        let at = crate::floating_origin::server_to_local(r.at.0, r.at.1);
        t.translation = at.extend(crate::world_floor::prop_depth(at.y + UNITS * 0.3));
        t.scale = Vec3::new(k, k, 1.0);
    }
}

pub fn plate(t: Res<Themes>, mut plates: Query<(&mut Text, &mut Visibility), With<CorruptionPlate>>) {
    let Ok((mut text, mut vis)) = plates.single_mut() else { return };
    vis.set_if_neq(if t.level > 0 { Visibility::Inherited } else { Visibility::Hidden });
    if t.level > 0 {
        text.set_if_neq(Text(format!("Corrupção {}%", co::percent(t.level))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rift_is_a_dark_hole_with_a_bright_rim_and_clear_corners() {
        assert_eq!(rift_pixel(0, 0)[3], 0);
        let mid = rift_pixel(SIZE / 2, SIZE / 2);
        assert!(mid[3] == 255 && mid[0] < 40);
        assert!((0..SIZE).any(|x| rift_pixel(x, SIZE / 2)[0] > 200));
    }
}
