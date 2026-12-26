use super::*;

#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct ActionTarget {
    pub x: i32,
    pub y: i32,
    pub slot_x: i32,
    pub slot_y: i32,
}

#[derive(Component)]
pub(crate) struct ActionBoxMarker;

pub(super) fn slot_outline_image(width: u32, height: u32, srgb: [f32; 3], thickness_px: f32) -> Image {
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    let [r, g, b] = srgb.map(|c| (c * 255.0).round() as u8);
    for y in 0..height {
        for x in 0..width {
            let dx = (x as f32 + 0.5).min(width as f32 - x as f32 - 0.5);
            let dy = (y as f32 + 0.5).min(height as f32 - y as f32 - 0.5);
            let edge = dx.min(dy);
            let alpha = (thickness_px - edge + 0.5).clamp(0.0, 1.0);
            let i = ((y * width + x) * 4) as usize;
            pixels[i] = r;
            pixels[i + 1] = g;
            pixels[i + 2] = b;
            pixels[i + 3] = (alpha * 255.0).round() as u8;
        }
    }
    Image::new(
        Extent3d { width, height, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

pub fn spawn_action_box(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let w = (SLOT_SIZE * 12.0).round() as u32;
    let handle = images.add(slot_outline_image(w, w, [1.0, 0.95, 0.5], 2.0));
    commands.spawn((
        Name::new("action-box"),
        ActionBoxMarker,
        Sprite {
            image: handle,
            custom_size: Some(Vec2::splat(SLOT_SIZE * 0.62)),
            ..default()
        },
        Transform::from_xyz(f32::MAX, f32::MAX, 0.0),
        Visibility::Hidden,
    ));
}

#[allow(clippy::type_complexity)]
pub fn update_action_box(
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<crate::plugins::camera::MainCam>>,
    widgets: Query<&Interaction>,
    minimap_state: Res<crate::minimap::MinimapState>,
    player_transform: Res<PlayerTransform>,
    facing: Res<crate::player::PlayerOrientation>,
    mut target: ResMut<ActionTarget>,
    mut box_q: Query<
        (&mut Transform, &mut Sprite, &mut Visibility),
        (With<ActionBoxMarker>, Without<crate::plugins::camera::MainCam>),
    >,
) {
    let Ok((mut transform, mut sprite, mut visibility)) = box_q.single_mut() else { return };
    if crate::stream::on() {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }

    let mut next = world_pos_to_slot(
        player_transform.translation.x,
        player_transform.translation.y,
    );

    if crate::touch::is_touch_device() {
        let ahead = player_transform.translation.truncate() + Vec2::from_angle(facing.facing_angle) * idlecore_core::slots::SLOT_SIZE as f32;
        next = world_pos_to_slot(ahead.x, ahead.y);
    } else if let Ok(window) = windows.single() {
        if let Some(cursor) = window.cursor_position() {
            let over_widget =
                widgets.iter().any(|i| matches!(i, Interaction::Hovered | Interaction::Pressed));
            let over_minimap = crate::minimap::cursor_over_rect(window, cursor, &minimap_state);
            if !over_widget && !over_minimap {
                if let Ok((camera, cam_transform)) = cameras.single() {
                    if let Ok(world) = camera.viewport_to_world_2d(cam_transform, cursor) {
                        next = world_pos_to_slot(world.x, world.y);
                    }
                }
            }
        }
    }
    let (sx, sy) = next;
    let (q, r) = slot_tile(sx, sy);
    target.slot_x = sx;
    target.slot_y = sy;
    target.x = q;
    target.y = r;

    let (cx, cy) = slot_center(sx, sy);
    let new_translation = Vec3::new(cx, cy, crate::world_floor::prop_depth(cy) + 0.4);
    if transform.translation != new_translation {
        transform.translation = new_translation;
    }
    if *visibility != Visibility::Visible {
        visibility.set_if_neq(Visibility::Visible);
    }

    let player_hex = world_pos_to_tile(
        player_transform.translation.x,
        player_transform.translation.y,
        WorldGenConfig::TILE_SIZE,
    );
    let in_range = idlecore_core::grid::WorldGrid::distance(q, r, player_hex.0, player_hex.1) <= 1;
    let tint = if in_range { Color::srgba(0.6, 1.0, 0.5, 0.95) } else { Color::srgba(0.9, 0.9, 0.9, 0.35) };
    if sprite.color != tint {
        sprite.color = tint;
    }
}
