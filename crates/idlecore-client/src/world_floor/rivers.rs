use crate::assets::pixel_image;
use super::*;
use idlecore_core::bridges::{self, Bridge};
use idlecore_core::falls::{self, Fall};
use idlecore_core::slots::SLOTS_PER_TILE;

const BRIDGE_ART: &str = "models/cf/Bridge.png";
const FALL_ART: [&str; 2] = ["models/cf/Waterfall_0.png", "models/cf/Waterfall_1.png"];
const UNIT: f32 = SLOT_SIZE / 25.0;
const TILE_PX: usize = 25 * SLOTS_PER_TILE as usize;
const REACH: f32 = 330.0;
const DECK_Z: f32 = -38_900.0;
const FALL_Z: f32 = -38_950.0;
const FALL_FRAMES: usize = 6;
const FALL_FRAME_SECS: f32 = 0.12;
const FALL_CELL: usize = 64;
const BANK_PX: usize = 14;
const RAIL_ROWS: (usize, usize) = (4, 17);
const DECK_ROW: usize = 24;
const FRONT_ROWS: (usize, usize) = (35, 55);
const CLIFF_ROW: usize = 15;
const POST_X: usize = 20;
const POST_STEP: usize = 16;
const POST_WIDE: usize = 5;

#[derive(Clone)]
pub struct Px {
    pub w: usize,
    pub h: usize,
    pub data: Vec<u8>,
}

impl Px {
    pub fn new(w: usize, h: usize) -> Px {
        Px { w, h, data: vec![0; w * h * 4] }
    }

    fn read(img: &Image) -> Option<Px> {
        Some(Px { w: img.width() as usize, h: img.height() as usize, data: img.data.clone()? })
    }

    pub fn get(&self, x: usize, y: usize) -> [u8; 4] {
        let i = (y * self.w + x) * 4;
        [self.data[i], self.data[i + 1], self.data[i + 2], self.data[i + 3]]
    }

    fn set(&mut self, x: usize, y: usize, c: [u8; 4]) {
        let i = (y * self.w + x) * 4;
        self.data[i..i + 4].copy_from_slice(&c);
    }
}

fn plank_x(x: usize, w: usize) -> usize {
    if x + POST_WIDE >= w { POST_X + (x + POST_WIDE - w) } else { POST_X + x % POST_STEP }
}

pub fn bridge_parts(art: &Px, look: usize, w: usize) -> (Px, Px) {
    let top = look * 64;
    let front = FRONT_ROWS.1 - FRONT_ROWS.0;
    let back = RAIL_ROWS.1 - RAIL_ROWS.0;
    let (mut deck, mut rail) = (Px::new(w, TILE_PX), Px::new(w, front));
    for x in 0..w {
        let from = plank_x(x, w);
        for y in 0..TILE_PX {
            let row = if y < back { RAIL_ROWS.0 + y } else { DECK_ROW };
            let col = if y < back { from } else { POST_X + x % POST_STEP };
            deck.set(x, y, art.get(col, top + row));
        }
        for y in 0..front {
            rail.set(x, y, art.get(from, top + FRONT_ROWS.0 + y));
        }
    }
    (deck, rail)
}

fn calm(c: [u8; 4]) -> [u8; 4] {
    let blue = c[2] > c[0].saturating_add(60) && c[1] < 200;
    if !blue {
        return c;
    }
    let to = if c[1] > 120 { [66.0, 134.0, 186.0] } else { [40.0, 96.0, 148.0] };
    let mix = |i: usize| (c[i] as f32 * 0.3 + to[i] * 0.7) as u8;
    [mix(0), mix(1), mix(2), c[3]]
}

pub fn fall_strip(art: &Px, lush: bool, wide: usize) -> Px {
    let w = wide * TILE_PX + BANK_PX * 2;
    let top = if lush { FALL_CELL } else { 0 };
    let mid = FALL_CELL - BANK_PX * 2 - 8;
    let mut out = Px::new(w * FALL_FRAMES, FALL_CELL);
    for f in 0..FALL_FRAMES {
        for x in 0..w {
            let from = if x < BANK_PX + 4 {
                x
            } else if x + BANK_PX + 4 >= w {
                FALL_CELL + x - w
            } else {
                BANK_PX + 4 + (x - BANK_PX - 4) % mid
            };
            for y in 0..FALL_CELL {
                let bank = x < BANK_PX || x + BANK_PX >= w;
                if !(bank && y < CLIFF_ROW) {
                    out.set(f * w + x, y, calm(art.get(f * FALL_CELL + from, top + y)));
                }
            }
        }
    }
    out
}

#[derive(Component)]
pub struct Falling(usize);

#[derive(Resource, Default)]
pub struct Rivers {
    bridges: HashMap<(i32, i32), Vec<Entity>>,
    falls: HashMap<(i32, i32), Entity>,
    art: Option<[Handle<Image>; 3]>,
    wait: f32,
    pub roar: f32,
    pub near: Option<Fall>,
}

pub fn bridge_look(b: &Bridge) -> usize {
    slot_hash(b.from, b.row, 0xB1) as usize % 4
}

pub fn roar_at(distance: f64) -> f32 {
    let k = 1.0 - (distance / falls::HEARD_WITHIN).clamp(0.0, 1.0) as f32;
    k * k
}

pub fn draw_rivers(mut commands: Commands, time: Res<Time>, me: Res<PlayerTransform>, assets: Res<AssetServer>, zoom: Res<crate::plugins::camera::CameraZoom>, mut images: ResMut<Assets<Image>>, mut rivers: ResMut<Rivers>) {
    rivers.wait -= time.delta_secs();
    if rivers.wait > 0.0 {
        return;
    }
    rivers.wait = 0.5;
    let art = rivers.art.get_or_insert_with(|| [assets.load(BRIDGE_ART), assets.load(FALL_ART[0]), assets.load(FALL_ART[1])]).clone();
    let here = me.translation.truncate();
    let (gx, gy) = idlecore_core::grid::local_to_global(here.x, here.y);
    let (q, r) = idlecore_core::grid::global_to_tile(gx, gy);
    let shown = zoom.scale >= FLOOR_HIDE_BELOW_ZOOM && !idlecore_core::depths::inside_tile(q, r);
    let heard = falls::nearest(gx, gy, falls::HEARD_WITHIN).filter(|_| shown);
    rivers.roar = heard.map_or(0.0, |h| roar_at(h.1));
    rivers.near = heard.filter(|h| h.1 <= falls::SEEN_WITHIN).map(|h| h.0);
    let (ax, ay) = bridges::area_of(q, r);
    let local = |x: f64, y: f64| crate::floating_origin::server_to_local(x, y);
    let mut keep = std::collections::HashSet::new();
    for area in (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (ax + dx, ay + dy))).filter(|_| shown) {
        if let Some(b) = bridges::in_area(area) {
            let (x0, y0) = idlecore_core::grid::tile_center_global(b.from, b.row);
            let at = local(x0 + f64::from(b.len() - 1) * f64::from(WorldGenConfig::TILE_SIZE) * 0.5, y0);
            if at.distance(here) < REACH {
                keep.insert(area);
                if !rivers.bridges.contains_key(&area) {
                    let Some(px) = images.get(&art[0]).and_then(Px::read) else { continue };
                    let w = b.len() as usize * TILE_PX + 50;
                    let (deck, rail) = bridge_parts(&px, bridge_look(&b), w);
                    let foot = at.y - WorldGenConfig::TILE_SIZE * 0.5;
                    let parts = [(deck, foot, DECK_Z), (rail, foot - 3.0 * UNIT, prop_depth(foot))].map(|(p, y, z)| {
                        let size = Vec2::new(p.w as f32, p.h as f32) * UNIT;
                        let image = images.add(pixel_image(p.w as u32, p.h as u32, p.data));
                        commands.spawn((Name::new("bridge"), Sprite { image, custom_size: Some(size), ..default() }, bevy::sprite::Anchor::BOTTOM_CENTER, Transform::from_xyz(at.x, y, z))).id()
                    });
                    rivers.bridges.insert(area, parts.to_vec());
                }
            }
        }
        if let Some(f) = falls::in_area(area) {
            let c = f.center();
            let at = local(c.0, c.1);
            if at.distance(here) < REACH {
                keep.insert((area.0, area.1 + i32::MAX / 2));
                if !rivers.falls.contains_key(&area) {
                    let warm = matches!(idlecore_core::earth::biome_at_tile(f.q - 1, f.r), Some(idlecore_core::earth::Biome::Grassland | idlecore_core::earth::Biome::Desert));
                    let Some(px) = images.get(&art[1 + usize::from(warm)]).and_then(Px::read) else { continue };
                    let strip = fall_strip(&px, slot_hash(f.q, f.r, 3) % 2 == 0, f.wide as usize);
                    let w = strip.w / FALL_FRAMES;
                    let image = images.add(pixel_image(strip.w as u32, strip.h as u32, strip.data));
                    let sprite = Sprite { image, rect: Some(Rect::new(0.0, 0.0, w as f32, FALL_CELL as f32)), custom_size: Some(Vec2::new(w as f32, FALL_CELL as f32) * UNIT), ..default() };
                    let e = commands.spawn((Name::new("waterfall"), Falling(w), sprite, Transform::from_xyz(at.x, at.y, FALL_Z))).id();
                    rivers.falls.insert(area, e);
                }
            }
        }
    }
    rivers.bridges.retain(|a, parts| {
        let stay = keep.contains(a);
        if !stay {
            parts.iter().for_each(|e| commands.entity(*e).try_despawn());
        }
        stay
    });
    rivers.falls.retain(|a, e| {
        let stay = keep.contains(&(a.0, a.1 + i32::MAX / 2));
        if !stay {
            commands.entity(*e).try_despawn();
        }
        stay
    });
}

pub fn pour(time: Res<Time>, mut falls: Query<(&Falling, &mut Sprite)>) {
    let f = (time.elapsed_secs() / FALL_FRAME_SECS) as usize % FALL_FRAMES;
    for (w, mut s) in &mut falls {
        let x = (f * w.0) as f32;
        let rect = Some(Rect::new(x, 0.0, x + w.0 as f32, FALL_CELL as f32));
        if s.rect != rect {
            s.rect = rect;
        }
    }
}

#[cfg(test)]
mod river_tests {
    use super::*;

    fn art(path: &str) -> Px {
        let bytes = std::fs::read(format!("{}/assets/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let img = Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::nearest(), bevy::asset::RenderAssetUsages::default()).unwrap();
        Px::read(&img).unwrap()
    }

    #[test]
    fn every_bridge_colour_fills_its_whole_deck() {
        let a = art(BRIDGE_ART);
        for look in 0..4 {
            for tiles in 2..=5 {
                let w = tiles * TILE_PX + 50;
                let (deck, rail) = bridge_parts(&a, look, w);
                assert_eq!((deck.w, deck.h, rail.w), (w, TILE_PX, w));
                assert!((20..TILE_PX).all(|y| (0..w).all(|x| deck.get(x, y)[3] == 255)), "look {look}");
                assert!((0..w).all(|x| rail.get(x, 5)[3] == 255));
            }
        }
    }

    #[test]
    fn falls_keep_banks_on_both_sides_and_water_between() {
        for path in FALL_ART {
            let a = art(path);
            for wide in 1..=2 {
                let s = fall_strip(&a, false, wide);
                let w = s.w / FALL_FRAMES;
                assert_eq!(w, wide * TILE_PX + BANK_PX * 2);
                for f in 0..FALL_FRAMES {
                    let blue = |x: usize| { let c = s.get(f * w + x, 34); c[2] > c[0].saturating_add(60) };
                    assert_eq!(s.get(f * w + 3, 10)[3], 0);
                    assert!(s.get(f * w + 3, 34)[3] == 255 && s.get(f * w + w - 4, 34)[3] == 255);
                    assert!(!blue(3) && !blue(w - 4) && blue(w / 2), "{path} {f}");
                }
            }
        }
    }

    #[test]
    fn the_roar_grows_as_you_come_closer() {
        assert_eq!(roar_at(0.0), 1.0);
        assert!(roar_at(20.0) > roar_at(40.0));
        assert_eq!(roar_at(falls::HEARD_WITHIN + 1.0), 0.0);
    }
}
