use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::tasks::{futures::check_ready, AsyncComputeTaskPool, Task};
use idlecore_core::earth::{self, Biome, EARTH_HALF_H_UNITS, EARTH_HALF_W_UNITS};
use idlecore_core::grid::{global_to_local, local_to_global};
use std::collections::HashMap;

use crate::plugins::camera::CameraZoom;

const TILE_TEX: u32 = 256;
const MAX_LEVEL: u8 = 15;
pub const SHOW_BELOW_ZOOM: f32 = 9.0;
const MAX_TASKS: usize = 6;
const CACHE_LIMIT: usize = 384;
const FALLBACK_LEVELS: u8 = 3;
const MAP_BASE_Z: f32 = -200_000.0;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
struct TileKey {
    level: u8,
    x: i32,
    y: i32,
}

impl TileKey {
    fn span_deg(self) -> f64 {
        180.0 / (1u64 << self.level) as f64
    }

    fn origin_deg(self) -> (f64, f64) {
        let span = self.span_deg();
        (-180.0 + self.x as f64 * span, 90.0 - self.y as f64 * span)
    }
}

#[derive(Component)]
struct WorldMapTile(TileKey);

struct CachedTile {
    entity: Entity,
    last_used: u64,
}

#[derive(Resource, Default)]
struct WorldMapCache {
    tiles: HashMap<TileKey, CachedTile>,
    pending: HashMap<TileKey, Task<Vec<u8>>>,
    frame: u64,
}

pub struct WorldMapPlugin;

impl Plugin for WorldMapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldMapCache>()
            .add_systems(Update, update_world_map);
    }
}

fn deg_per_unit() -> f64 {
    180.0 / EARTH_HALF_W_UNITS
}

fn level_for_zoom(zoom: f32) -> u8 {
    let texel_deg_wanted = deg_per_unit() / zoom.max(1e-9) as f64;
    let level = ((180.0 / TILE_TEX as f64) / texel_deg_wanted).log2().ceil();
    level.clamp(0.0, MAX_LEVEL as f64) as u8
}

fn tile_range(level: u8, lon: (f64, f64), lat: (f64, f64)) -> (std::ops::RangeInclusive<i32>, std::ops::RangeInclusive<i32>) {
    let n = 1i64 << level;
    let span = 180.0 / n as f64;
    let clamp_x = |v: f64| ((v + 180.0) / span).floor().clamp(0.0, (2 * n - 1) as f64) as i32;
    let clamp_y = |v: f64| ((90.0 - v) / span).floor().clamp(0.0, (n - 1) as f64) as i32;
    (clamp_x(lon.0)..=clamp_x(lon.1), clamp_y(lat.1)..=clamp_y(lat.0))
}

fn render_tile(key: TileKey) -> Vec<u8> {
    let span = key.span_deg();
    let (lon0, lat0) = key.origin_deg();
    let texel = span / TILE_TEX as f64;
    let detail_m = texel * 111_320.0;
    let mut out = Vec::with_capacity((TILE_TEX * TILE_TEX * 4) as usize);
    for j in 0..TILE_TEX {
        let lat = lat0 - (j as f64 + 0.5) * texel;
        for i in 0..TILE_TEX {
            let lon = lon0 + (i as f64 + 0.5) * texel;
            let biome = earth::biome_at_lonlat_detail(lon, lat, detail_m).unwrap_or(Biome::Water);
            let [r, g, b] = biome.map_color();
            out.extend_from_slice(&[r, g, b, 255]);
        }
    }
    out
}

fn tile_rect(key: TileKey) -> (Vec2, Vec2) {
    let span = key.span_deg();
    let (lon0, lat0) = key.origin_deg();
    let gx = (lon0 + span * 0.5) / 180.0 * EARTH_HALF_W_UNITS;
    let gy = (lat0 - span * 0.5) / 90.0 * EARTH_HALF_H_UNITS;
    let (lx, ly) = global_to_local(gx, gy);
    let size = Vec2::new(
        (span / 180.0 * EARTH_HALF_W_UNITS) as f32,
        (span / 90.0 * EARTH_HALF_H_UNITS) as f32,
    );
    (Vec2::new(lx, ly), size)
}

fn update_world_map(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<WorldMapCache>,
    zoom: Res<CameraZoom>,
    windows: Query<&Window>,
    camera: Query<&Transform, With<crate::plugins::camera::MainCam>>,
    mut tiles: Query<(&WorldMapTile, &mut Visibility, &mut Transform), Without<crate::plugins::camera::MainCam>>,
) {
    cache.frame += 1;
    let frame = cache.frame;

    let done: Vec<(TileKey, Vec<u8>)> = cache
        .pending
        .iter_mut()
        .filter_map(|(k, task)| check_ready(task).map(|px| (*k, px)))
        .collect();
    for (key, pixels) in done {
        cache.pending.remove(&key);
        let image = images.add(Image::new(
            Extent3d { width: TILE_TEX, height: TILE_TEX, depth_or_array_layers: 1 },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        ));
        let (center, size) = tile_rect(key);
        let entity = commands
            .spawn((
                Name::new("world-map-tile"),
                WorldMapTile(key),
                Sprite {
                    image,
                    custom_size: Some(size * 1.002),
                    ..default()
                },
                Transform::from_xyz(center.x, center.y, MAP_BASE_Z + key.level as f32),
                Visibility::Hidden,
            ))
            .id();
        cache.tiles.insert(key, CachedTile { entity, last_used: frame });
    }

    let px_per_unit = zoom.scale;
    let (Ok(window), Ok(cam)) = (windows.single(), camera.single()) else { return };

    if px_per_unit >= SHOW_BELOW_ZOOM {
        for (_, mut vis, _) in &mut tiles {
            if *vis != Visibility::Hidden {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
        return;
    }

    let (gx, gy) = local_to_global(cam.translation.x, cam.translation.y);
    let half_w = window.width() as f64 * 0.75 / px_per_unit as f64;
    let half_h = window.height() as f64 * 0.75 / px_per_unit as f64;
    let lon = (
        ((gx - half_w) / EARTH_HALF_W_UNITS * 180.0).max(-180.0),
        ((gx + half_w) / EARTH_HALF_W_UNITS * 180.0).min(180.0),
    );
    let lat = (
        ((gy - half_h) / EARTH_HALF_H_UNITS * 90.0).max(-90.0),
        ((gy + half_h) / EARTH_HALF_H_UNITS * 90.0).min(90.0),
    );
    let target = level_for_zoom(px_per_unit);
    let lowest = target.saturating_sub(FALLBACK_LEVELS);

    let mut wanted: Vec<TileKey> = vec![TileKey { level: 0, x: 0, y: 0 }, TileKey { level: 0, x: 1, y: 0 }];
    for level in [lowest, target] {
        let (xs, ys) = tile_range(level, lon, lat);
        for y in ys {
            for x in xs.clone() {
                wanted.push(TileKey { level, x, y });
            }
        }
    }
    let pool = AsyncComputeTaskPool::get();
    for key in wanted {
        if cache.pending.len() >= MAX_TASKS {
            break;
        }
        if cache.tiles.contains_key(&key) || cache.pending.contains_key(&key) {
            continue;
        }
        cache.pending.insert(key, pool.spawn(async move { render_tile(key) }));
    }

    let in_view = |key: TileKey| {
        let (xs, ys) = tile_range(key.level, lon, lat);
        xs.contains(&key.x) && ys.contains(&key.y)
    };
    for (tile, mut vis, mut transform) in &mut tiles {
        let key = tile.0;
        let show = (key.level == 0 || (lowest..=target).contains(&key.level)) && in_view(key);
        let next = if show { Visibility::Visible } else { Visibility::Hidden };
        if *vis != next {
            *vis = next;
        }
        if show {
            if let Some(c) = cache.tiles.get_mut(&key) {
                c.last_used = frame;
            }
            let (center, _) = tile_rect(key);
            if transform.translation.truncate() != center {
                transform.translation.x = center.x;
                transform.translation.y = center.y;
            }
        }
    }

    if cache.tiles.len() > CACHE_LIMIT {
        let mut by_age: Vec<(TileKey, u64)> = cache
            .tiles
            .iter()
            .filter(|(k, _)| k.level > 0)
            .map(|(k, c)| (*k, c.last_used))
            .collect();
        by_age.sort_by_key(|(_, used)| *used);
        let excess = cache.tiles.len() - CACHE_LIMIT;
        for (key, _) in by_age.into_iter().take(excess) {
            if let Some(c) = cache.tiles.remove(&key) {
                commands.entity(c.entity).despawn();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_track_zoom() {
        assert!(level_for_zoom(4.4e-5) <= 2);
        assert_eq!(level_for_zoom(8.0), MAX_LEVEL);
        let mut last = 0;
        for i in 0..40 {
            let z = 4e-5 * 1.5f32.powi(i);
            let l = level_for_zoom(z);
            assert!(l >= last);
            last = l;
        }
    }

    #[test]
    fn tile_range_covers_globe_at_level_zero() {
        let (xs, ys) = tile_range(0, (-180.0, 180.0), (-90.0, 90.0));
        assert_eq!((xs, ys), (0..=1, 0..=0));
    }

    #[test]
    fn rendered_tile_has_land_and_sea() {
        let px = render_tile(TileKey { level: 0, x: 0, y: 0 });
        assert_eq!(px.len(), (TILE_TEX * TILE_TEX * 4) as usize);
        let water = Biome::Water.map_color();
        let n_water = px.chunks(4).filter(|c| c[..3] == water).count();
        assert!(n_water > 1000 && n_water < (TILE_TEX * TILE_TEX) as usize - 1000);
    }
}
