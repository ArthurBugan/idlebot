use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::Anchor;
use idlecore_core::daylight::{self as dl, ShadowCast};

const SUN_SHADOW_Z: f32 = 45_000.0;
const SQUASH: f32 = 0.55;
const REFRESH_SECS: f32 = 0.5;
const MIN_ZOOM: f32 = 13.0;

pub struct ShadowsPlugin;

impl Plugin for ShadowsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShadowArt>()
            .add_systems(Startup, init_shadow_art)
            .add_systems(Update, (attach_blob_shadows, hide_blobs_in_water, attach_sun_shadows, update_sun_shadows).chain());
    }
}

#[derive(Component)]
pub struct CastsSunShadow;

#[derive(Component)]
struct SunShadow {
    base_y: f32,
}

#[derive(Component)]
struct BlobShadow;

#[derive(Resource, Default)]
struct ShadowArt {
    blob: Handle<Image>,
}

fn init_shadow_art(mut art: ResMut<ShadowArt>, mut images: ResMut<Assets<Image>>) {
    art.blob = images.add(blob_image(48));
}

pub fn blob_alpha(dx: f32, dy: f32) -> f32 {
    let d = (dx * dx + dy * dy).sqrt();
    let a = (1.0 - d).clamp(0.0, 1.0);
    let edge = (a / 0.35).clamp(0.0, 1.0);
    edge * edge * (3.0 - 2.0 * edge)
}

pub(crate) fn blob_image(n: u32) -> Image {
    let mut px = vec![0u8; (n * n * 4) as usize];
    let c = n as f32 / 2.0;
    for y in 0..n {
        for x in 0..n {
            let a = blob_alpha((x as f32 + 0.5 - c) / c, (y as f32 + 0.5 - c) / c);
            px[((y * n + x) * 4 + 3) as usize] = (a * 255.0) as u8;
        }
    }
    Image::new(
        Extent3d { width: n, height: n, depth_or_array_layers: 1 },
        TextureDimension::D2,
        px,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

#[derive(Component)]
struct Blob;

fn hide_blobs_in_water(bodies: Query<&Transform, With<BlobShadow>>, mut blobs: Query<(&ChildOf, &mut Visibility), With<Blob>>) {
    for (of, mut vis) in &mut blobs {
        let Ok(at) = bodies.get(of.parent()) else { continue };
        vis.set_if_neq(if crate::mounts::afloat(at.translation.truncate()) { Visibility::Hidden } else { Visibility::Inherited });
    }
}

fn attach_blob_shadows(
    mut commands: Commands,
    art: Res<ShadowArt>,
    bodies: Query<Entity, (Or<(Added<crate::player::Player>, Added<crate::skins::RemoteSkin>)>, Without<BlobShadow>)>,
) {
    for e in &bodies {
        let shadow = commands
            .spawn((
                Name::new("blob-shadow"),
                Blob,
                Sprite {
                    image: art.blob.clone(),
                    color: Color::srgba(0.0, 0.0, 0.0, 0.34),
                    custom_size: Some(Vec2::new(3.0, 1.05)),
                    ..default()
                },
                Transform::from_xyz(0.0, 0.12, -0.3),
            ))
            .id();
        commands.queue(move |world: &mut World| wear_shadow(world, e, shadow));
    }
}

fn wear_shadow(world: &mut World, body: Entity, shadow: Entity) {
    match world.get_entity_mut(body) {
        Ok(mut body) => {
            body.insert(BlobShadow).add_child(shadow);
        }
        Err(_) => {
            world.despawn(shadow);
        }
    }
}

pub fn shadows_shown(cast: ShadowCast, zoom: f32) -> bool {
    cast.alpha > 0.01 && zoom >= MIN_ZOOM
}

pub fn base_offset(anchor: Vec2, height: f32) -> f32 {
    (-0.5 - anchor.y) * height
}

pub fn sun_shadow_transform(base_y: f32, parent_z: f32, cast: ShadowCast) -> Transform {
    Transform::from_xyz(0.0, base_y, SUN_SHADOW_Z - parent_z)
        .with_rotation(Quat::from_rotation_z(cast.lean))
        .with_scale(Vec3::new(1.0, -(cast.length * SQUASH), 1.0))
}

fn add_shadow_child(world: &mut World, parent: Entity, shadow: impl Bundle) {
    if let Ok(mut parent) = world.get_entity_mut(parent) {
        parent.with_child(shadow);
    }
}

fn attach_sun_shadows(
    mut commands: Commands,
    clock: Res<crate::lighting::DayClock>,
    casters: Query<(Entity, &Sprite, Option<&Anchor>, &Transform), Added<CastsSunShadow>>,
) {
    let cast = dl::shadow_cast(clock.phase);
    for (e, sprite, anchor, xf) in &casters {
        let height = sprite.custom_size.map_or(1.0, |s| s.y);
        let base_y = base_offset(anchor.map_or(Vec2::ZERO, |a| a.as_vec()), height);
        let shadow = (
                Name::new("sun-shadow"),
                SunShadow { base_y },
                Sprite {
                    image: sprite.image.clone(),
                    color: Color::srgba(0.02, 0.03, 0.08, cast.alpha),
                    custom_size: sprite.custom_size,
                    flip_x: sprite.flip_x,
                    ..default()
                },
                Anchor::BOTTOM_CENTER,
                sun_shadow_transform(base_y, xf.translation.z, cast),
                if cast.alpha > 0.01 { Visibility::Inherited } else { Visibility::Hidden },
            );
        commands.queue(move |world: &mut World| add_shadow_child(world, e, shadow));
    }
}

fn update_sun_shadows(
    time: Res<Time>,
    clock: Res<crate::lighting::DayClock>,
    zoom: Res<crate::plugins::camera::CameraZoom>,
    mut next: Local<f32>,
    parents: Query<(&Sprite, &Transform, Ref<Sprite>), (With<CastsSunShadow>, Without<SunShadow>)>,
    mut shadows: Query<(&SunShadow, &ChildOf, &mut Sprite, &mut Transform, &mut Visibility), Without<CastsSunShadow>>,
) {
    let refresh = time.elapsed_secs() >= *next;
    if refresh {
        *next = time.elapsed_secs() + REFRESH_SECS;
    }
    let cast = dl::shadow_cast(clock.phase);
    let on = shadows_shown(cast, zoom.scale);
    for (shadow, child_of, mut sprite, mut xf, mut vis) in &mut shadows {
        let Ok((parent_sprite, parent_xf, changed)) = parents.get(child_of.parent()) else { continue };
        if changed.is_changed() && (sprite.image != parent_sprite.image || sprite.flip_x != parent_sprite.flip_x) {
            sprite.image = parent_sprite.image.clone();
            sprite.flip_x = parent_sprite.flip_x;
            sprite.custom_size = parent_sprite.custom_size;
        }
        if !refresh {
            continue;
        }
        let want = if on { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
        if on {
            *xf = sun_shadow_transform(shadow.base_y, parent_xf.translation.z, cast);
            sprite.color = Color::srgba(0.02, 0.03, 0.08, cast.alpha);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_that_just_left_takes_no_shadow_and_leaves_none_behind() {
        let mut w = World::new();
        let (here, gone) = (w.spawn_empty().id(), w.spawn_empty().id());
        let (a, b) = (w.spawn(Blob).id(), w.spawn(Blob).id());
        w.despawn(gone);
        wear_shadow(&mut w, here, a);
        wear_shadow(&mut w, gone, b);
        assert!(w.get::<BlobShadow>(here).is_some() && w.get::<ChildOf>(a).is_some_and(|c| c.parent() == here));
        assert!(w.get_entity(b).is_err());
    }

    #[test]
    fn shadows_skip_props_that_are_already_gone() {
        let mut world = World::new();
        let (kept, gone) = (world.spawn_empty().id(), world.spawn_empty().id());
        world.despawn(gone);
        add_shadow_child(&mut world, kept, Name::new("shadow"));
        add_shadow_child(&mut world, gone, Name::new("shadow"));
        assert_eq!(world.get::<Children>(kept).map(|c| c.len()), Some(1));
        assert_eq!(world.query::<&Name>().iter(&world).count(), 1);
    }

    #[test]
    fn blob_is_opaque_in_the_middle_and_clear_past_the_rim() {
        assert!((blob_alpha(0.0, 0.0) - 1.0).abs() < 1e-5);
        assert_eq!(blob_alpha(1.0, 0.0), 0.0);
        assert_eq!(blob_alpha(0.8, 0.8), 0.0);
        assert!(blob_alpha(0.5, 0.0) > blob_alpha(0.8, 0.0));
    }

    #[test]
    fn sun_shadows_hide_at_night_and_when_zoomed_out() {
        let noon = dl::shadow_cast(0.5);
        let ground = crate::plugins::camera::CameraZoom::default().scale;
        assert!(shadows_shown(noon, ground));
        assert!(!shadows_shown(noon, MIN_ZOOM * 0.5));
        assert!(!shadows_shown(dl::shadow_cast(0.0), ground));
    }

    #[test]
    fn shadow_sits_on_the_sprite_foot_line() {
        assert_eq!(base_offset(Anchor::BOTTOM_CENTER.as_vec(), 4.0), 0.0);
        assert_eq!(base_offset(Anchor::CENTER.as_vec(), 4.0), -2.0);
    }

    #[test]
    fn shadow_lies_below_props_and_leans_away_from_the_sun() {
        let morning = dl::shadow_cast(0.27);
        let xf = sun_shadow_transform(-1.0, 130_000.0, morning);
        assert!(xf.translation.z + 130_000.0 < 50_000.0);
        assert!(xf.translation.z + 130_000.0 > crate::world_floor::FLOOR_TILE_Z + 1_000.0);
        let tip = xf.rotation * Vec3::new(0.0, xf.scale.y, 0.0);
        assert!(tip.x < 0.0 && tip.y < 0.0, "morning sun in the east throws shadows west: {tip}");
        let evening = sun_shadow_transform(0.0, 130_000.0, dl::shadow_cast(0.75));
        let tip_e = evening.rotation * Vec3::new(0.0, evening.scale.y, 0.0);
        assert!(tip_e.x > 0.0);
        let noon = sun_shadow_transform(0.0, 0.0, dl::shadow_cast(0.51));
        assert!(noon.scale.y.abs() < evening.scale.y.abs());
    }
}
