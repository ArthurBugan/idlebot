use std::collections::HashSet;

use bevy::prelude::*;
use idlecore_core::corruption::{area_of, Area};
use idlecore_core::explored as ex;
use idlecore_core::grid::render_origin;
use spacetimedb_sdk::Table;

use crate::net::gen::{DbConnection, MyExploredTableAccess, SiteVisitTableAccess, VillageLogTableAccess};
use crate::plugins::camera::CameraZoom;
use crate::world_map::SHOW_BELOW_ZOOM;

const MIN_PX: f64 = 28.0;
const MAX_CELLS: usize = 900;
const EDGE: f32 = 0.07;
const RIM_PX: f32 = 4.0;
const GLOW_Z: f32 = -199_900.0;
const FILL: Color = Color::srgba(1.0, 0.82, 0.32, 0.30);
const RIM: Color = Color::srgba(1.0, 0.90, 0.52, 0.85);

#[derive(Resource, Default)]
pub struct Explored {
    pub areas: HashSet<Area>,
    version: u64,
}

impl Explored {
    pub fn set(&mut self, areas: HashSet<Area>) {
        self.areas = areas;
        self.version += 1;
    }
}

pub fn read(conn: &DbConnection, me: &str) -> HashSet<Area> {
    let mut out: HashSet<Area> = conn.db.my_explored().iter().flat_map(|b| ex::areas((b.block_x, b.block_y), b.mask).collect::<Vec<_>>()).collect();
    out.extend(conn.db.site_visit().iter().filter(|v| v.player == me && v.kind != idlecore_core::falls::KIND).map(|v| site_area((v.cell_x, v.cell_y))));
    let villages = conn.db.village_log().player().find(&me.to_string()).map(|l| l.open).unwrap_or_default();
    out.extend(villages.into_iter().filter_map(village_area));
    out
}

fn site_area(cell: (i32, i32)) -> Area {
    let half = idlecore_core::landmarks::CELL_TILES;
    area_of(cell.0 * half + half / 2, cell.1 * half + half / 2)
}

fn village_area(id: u8) -> Option<Area> {
    let t = idlecore_core::villages::get(id)?.center_tile();
    Some(area_of(t.0, t.1))
}

fn cells(areas: &HashSet<Area>, px_per_unit: f64) -> (i32, HashSet<Area>) {
    let mut side = ex::side_for(px_per_unit, MIN_PX);
    loop {
        let out = ex::grouped(areas.iter().copied(), side);
        if out.len() <= MAX_CELLS || side >= 1 << 20 {
            return (side, out);
        }
        side *= 2;
    }
}

fn zoom_step(zoom: f32) -> i32 {
    (zoom.max(1e-9).log2() * 2.0).round() as i32
}

fn rim(size: f32, zoom: f32) -> f32 {
    (size * EDGE).min(RIM_PX / zoom.max(1e-9))
}

#[derive(Component)]
pub struct Glow;

pub fn count_line(areas: usize) -> String {
    match areas {
        0 => String::new(),
        1 => "1 região visitada".to_string(),
        n => format!("{n} regiões visitadas"),
    }
}

pub fn draw_explored(mut commands: Commands, zoom: Res<CameraZoom>, seen: Res<Explored>, glows: Query<Entity, With<Glow>>, mut last: Local<Option<(i32, u64, (i32, i32), i32)>>) {
    if zoom.scale >= SHOW_BELOW_ZOOM {
        if last.take().is_some() {
            glows.iter().for_each(|e| commands.entity(e).despawn());
        }
        return;
    }
    let key = (ex::side_for(f64::from(zoom.scale), MIN_PX), seen.version, render_origin(), zoom_step(zoom.scale));
    if *last == Some(key) {
        return;
    }
    *last = Some(key);
    glows.iter().for_each(|e| commands.entity(e).despawn());
    let (side, cells) = cells(&seen.areas, f64::from(zoom.scale));
    for c in &cells {
        let (at, size) = ex::bounds(*c, side);
        let (at, size) = (crate::floating_origin::server_to_local(at.0, at.1), size as f32);
        commands.spawn((Glow, Sprite { color: FILL, custom_size: Some(Vec2::splat(size)), ..default() }, Transform::from_translation(at.extend(GLOW_Z))));
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            if cells.contains(&(c.0 + dx, c.1 + dy)) {
                continue;
            }
            let out = Vec2::new(dx as f32, dy as f32);
            let thick = rim(size, zoom.scale);
            let bar = if dx != 0 { Vec2::new(thick, size) } else { Vec2::new(size, thick) };
            commands.spawn((Glow, Sprite { color: RIM, custom_size: Some(bar), ..default() }, Transform::from_translation((at + out * (size - thick) * 0.5).extend(GLOW_Z + 1.0))));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visited_places_light_up_at_any_zoom_without_flooding_the_screen() {
        let areas: HashSet<Area> = (0..90).flat_map(|x| (0..90).map(move |y| (x, y))).collect();
        for zoom in [3e-5, 1e-3, 0.02, 1.0, 8.0] {
            let (side, out) = cells(&areas, zoom);
            assert!((1..=MAX_CELLS).contains(&out.len()), "{zoom}: {}", out.len());
            assert!(ex::bounds((0, 0), side).1 * zoom >= MIN_PX);
        }
        assert!(cells(&HashSet::new(), 1.0).1.is_empty());
    }

    #[test]
    fn the_rim_stays_thin_up_close() {
        assert_eq!(rim(1000.0, 1.0), 4.0);
        assert!((rim(1000.0, 0.03) - 70.0).abs() < 1e-3);
        assert_ne!(zoom_step(1.0), zoom_step(2.0));
    }

    #[test]
    fn places_already_found_count_as_visited() {
        for v in &idlecore_core::villages::VILLAGES {
            let near = idlecore_core::landmarks::sites_near(v.origin.0, v.origin.1, 2).next().unwrap();
            let c = idlecore_core::slots::slot_tile(near.origin.0, near.origin.1);
            let (a, b) = (site_area(near.cell), area_of(c.0, c.1));
            assert!((a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1);
            let t = v.center_tile();
            assert_eq!(village_area(v.id), Some(area_of(t.0, t.1)));
        }
        assert_eq!(village_area(99), None);
    }

    #[test]
    fn the_count_reads_naturally() {
        assert_eq!((count_line(0).as_str(), count_line(1).as_str(), count_line(8).as_str()), ("", "1 região visitada", "8 regiões visitadas"));
    }
}
