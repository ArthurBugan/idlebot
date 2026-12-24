use super::*;
use bevy::platform::collections::HashSet;

const PX: usize = crate::ground_art::GROUND_PX as usize;
pub const FRAMES: usize = 6;
const FRAME_SECS: f32 = 0.34;
const VARIANTS: u32 = 4;
const CELL: usize = PX + 2;
const SHORE_Z: f32 = -39_000.0;
const DRY: f32 = 3.6;
const DAMP: f32 = 5.0;
const PALE_END: f32 = 13.0;

const AROUND: [(i32, i32); 8] = [(0, 1), (1, 0), (0, -1), (-1, 0), (1, 1), (1, -1), (-1, -1), (-1, 1)];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bank {
    Sand,
    Ice,
    Stone,
}

impl Bank {
    pub fn of(land: TerrainType) -> Bank {
        match land {
            TerrainType::Tundra | TerrainType::Taiga => Bank::Ice,
            TerrainType::Mountain | TerrainType::Polluted | TerrainType::City => Bank::Stone,
            _ => Bank::Sand,
        }
    }

    fn colors(self) -> [[u8; 3]; 3] {
        match self {
            Bank::Sand => [[232, 206, 146], [246, 224, 170], [190, 152, 98]],
            Bank::Ice => [[226, 238, 246], [248, 252, 255], [160, 190, 214]],
            Bank::Stone => [[142, 138, 140], [170, 166, 166], [94, 92, 100]],
        }
    }
}

pub fn land_mask(land: impl Fn(i32, i32) -> bool) -> u8 {
    let mut m = 0;
    for (i, (dx, dy)) in AROUND.iter().enumerate() {
        let hidden = i >= 4 && (land(*dx, 0) || land(0, *dy));
        if land(*dx, *dy) && !hidden {
            m |= 1 << i;
        }
    }
    m
}

fn gap(mask: u8, x: f32, y: f32) -> f32 {
    AROUND
        .iter()
        .enumerate()
        .filter(|(i, _)| mask & (1 << i) != 0)
        .map(|(_, (dx, dy))| {
            let far = |p: f32, d: i32| match d {
                1 => 1.0 - p,
                -1 => p,
                _ => 0.0,
            };
            far(x, *dx).hypot(far(y, *dy))
        })
        .fold(f32::MAX, f32::min)
        * PX as f32
}

pub fn shore_pixels(mask: u8, bank: Bank, variant: u32) -> Vec<u8> {
    use std::f32::consts::{PI, TAU};
    let [sand, light, damp] = bank.colors();
    let mut out = vec![0; CELL * FRAMES * PX * 4];
    for frame in 0..FRAMES {
        let swell = (frame as f32 / FRAMES as f32 * TAU).sin();
        for py in 0..PX {
            for px in 0..PX {
                let (x, y) = ((px as f32 + 0.5) / PX as f32, 1.0 - (py as f32 + 0.5) / PX as f32);
                let inner = (PI * x).sin() * (PI * y).sin();
                let v = variant as f32 * 1.7;
                let ripple = (TAU * x).sin() * 0.55 + (TAU * y).cos() * 0.55 + inner * ((x * 9.0 + v).sin() + (y * 11.0 - v).cos()) * 1.1;
                let d = gap(mask, x, y) + ripple;
                let grain = slot_hash(px as i32, py as i32, 90 + variant) % 9;
                let foam = 7.0 + swell * 1.1;
                let c = if d < DRY {
                    let c = if grain == 0 { light } else if grain == 1 { damp } else { sand };
                    [c[0], c[1], c[2], 255]
                } else if d < DAMP {
                    [damp[0], damp[1], damp[2], 255]
                } else if (foam..foam + 1.2).contains(&d) {
                    [240, 252, 255, 225]
                } else if d < foam {
                    [150, 222, 236, 150]
                } else if d < PALE_END {
                    let k = 1.0 - (d - foam) / (PALE_END - foam);
                    [120, 205, 228, (k * 4.0).ceil() as u8 * 24]
                } else {
                    [0, 0, 0, 0]
                };
                for col in [Some(px + 1), (px == 0).then_some(0), (px == PX - 1).then_some(PX + 1)].into_iter().flatten() {
                    let at = (py * CELL * FRAMES + frame * CELL + col) * 4;
                    out[at..at + 4].copy_from_slice(&c);
                }
            }
        }
    }
    out
}

pub fn pixel_image(w: usize, h: usize, data: Vec<u8>) -> Image {
    Image::new(Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default())
}

#[derive(Component)]
pub struct Shore;

#[derive(Resource, Default)]
pub struct Shores {
    made: HashMap<(u8, Bank, u32), Handle<Image>>,
}

fn frame_rect(frame: usize) -> Rect {
    let x = (frame * CELL + 1) as f32;
    Rect::new(x, 0.0, x + PX as f32, PX as f32)
}

impl Shores {
    pub fn edge(&mut self, images: &mut Assets<Image>, slot: (i32, i32), at: Vec2, land: &dyn Fn(i32, i32) -> Option<TerrainType>) -> Option<(Name, Shore, Sprite, Transform)> {
        let mask = land_mask(|dx, dy| land(dx, dy).is_some());
        let near = AROUND.iter().find_map(|(dx, dy)| land(*dx, *dy))?;
        let key = (mask, Bank::of(near), slot_hash(slot.0, slot.1, 0x54) % VARIANTS);
        let image = self.made.entry(key).or_insert_with(|| images.add(pixel_image(CELL * FRAMES, PX, shore_pixels(key.0, key.1, key.2)))).clone();
        Some((
            Name::new("shore"),
            Shore,
            Sprite { image, rect: Some(frame_rect(0)), custom_size: Some(Vec2::splat(SLOT_SIZE)), ..default() },
            Transform::from_xyz(at.x, at.y, SHORE_Z),
        ))
    }
}

pub fn wash_shores(time: Res<Time>, mut last: Local<usize>, mut fresh: Query<&mut Sprite, With<Shore>>) {
    let frame = (time.elapsed_secs() / FRAME_SECS) as usize % FRAMES;
    if frame == *last {
        return;
    }
    *last = frame;
    for mut s in &mut fresh {
        s.rect = Some(frame_rect(frame));
    }
}

pub fn shallow_share(sx: i32, sy: i32, land_tile: impl Fn(i32, i32) -> bool) -> f32 {
    let n = idlecore_core::slots::SLOTS_PER_TILE;
    let (q, r) = slot_tile(sx, sy);
    let (ix, iy) = (sx.rem_euclid(n), sy.rem_euclid(n));
    let seen: HashSet<(i32, i32)> = AROUND.iter().copied().filter(|(dx, dy)| land_tile(q + dx, r + dy)).collect();
    let near = seen
        .iter()
        .map(|(dx, dy)| {
            let far = |i: i32, d: i32| match d {
                1 => (n - i) as f32,
                -1 => (i + 1) as f32,
                _ => 0.0,
            };
            far(ix, *dx).hypot(far(iy, *dy))
        })
        .fold(f32::MAX, f32::min);
    (1.0 - (near - 1.0) / n as f32).clamp(0.0, 1.0)
}

#[cfg(test)]
mod shore_tests {
    use super::*;

    fn alpha(p: &[u8], x: usize, y: usize) -> u8 {
        p[(y * CELL * FRAMES + x + 1) * 4 + 3]
    }

    #[test]
    fn sand_lies_on_the_side_of_the_land() {
        let north = shore_pixels(1, Bank::Sand, 0);
        assert_eq!(alpha(&north, 12, 0), 255);
        assert_eq!(alpha(&north, 12, PX - 1), 0);
        let west = shore_pixels(1 << 3, Bank::Sand, 0);
        assert_eq!(alpha(&west, 0, 12), 255);
        assert_eq!(alpha(&west, PX - 1, 12), 0);
    }

    #[test]
    fn neighbour_slots_meet_without_a_step() {
        for v in 0..VARIANTS {
            let (a, b) = (shore_pixels(1, Bank::Sand, v), shore_pixels(1, Bank::Sand, (v + 1) % VARIANTS));
            let edge = |p: &[u8], x: usize| (0..PX).take_while(|y| alpha(p, x, *y) == 255).count() as i32;
            assert!((edge(&a, PX - 1) - edge(&b, 0)).abs() <= 1);
        }
    }

    #[test]
    fn corners_count_only_when_no_side_covers_them() {
        assert_eq!(land_mask(|dx, dy| (dx, dy) == (1, 1)), 1 << 4);
        assert_eq!(land_mask(|_, dy| dy == 1), 1);
        assert_eq!(land_mask(|_, _| false), 0);
    }

    #[test]
    fn foam_moves_between_frames() {
        let p = shore_pixels(1, Bank::Ice, 1);
        assert!((0..PX).any(|y| alpha(&p, 12, y) != alpha(&p, CELL + 12, y)));
    }

    #[test]
    fn water_gets_paler_toward_the_land() {
        let land = |q: i32, _: i32| q < 0;
        let row: Vec<f32> = (0..5).map(|sx| shallow_share(sx, 1, land)).collect();
        assert_eq!(row[0], 1.0);
        assert!(row.windows(2).all(|w| w[0] >= w[1]) && row[4] == 0.0);
    }
}
