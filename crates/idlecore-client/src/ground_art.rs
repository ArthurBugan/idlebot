use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use idlecore_core::terrain::TerrainType;

pub const GROUND_PX: u32 = 25;
pub const GROUND_VARIANTS: usize = 8;

#[derive(Clone, Copy)]
pub struct GroundPalette {
    pub dark: [u8; 3],
    pub mid: [u8; 3],
    pub light: [u8; 3],
    pub accent: [u8; 3],
    pub detail: Detail,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Detail {
    Tufts,
    Pebbles,
    Drifts,
    Cracks,
}

fn toward(c: [u8; 3], mid: [u8; 3], k: f32) -> [u8; 3] {
    [0, 1, 2].map(|i| (mid[i] as f32 + (c[i] as f32 - mid[i] as f32) * k).round() as u8)
}

pub fn palette(terrain: TerrainType) -> GroundPalette {
    let p = |dark, mid, light, accent, detail| GroundPalette {
        dark: toward(dark, mid, 0.65),
        mid,
        light: toward(light, mid, 0.65),
        accent,
        detail,
    };
    match terrain {
        TerrainType::Grass => p([74, 146, 54], [92, 166, 62], [112, 184, 74], [150, 206, 96], Detail::Tufts),
        TerrainType::Grassland => p([150, 146, 70], [172, 166, 84], [192, 184, 100], [214, 200, 120], Detail::Tufts),
        TerrainType::Forest => p([52, 112, 50], [66, 130, 58], [82, 148, 66], [108, 168, 80], Detail::Tufts),
        TerrainType::TropicalRainforest => p([40, 112, 56], [52, 132, 64], [66, 150, 74], [96, 172, 88], Detail::Tufts),
        TerrainType::Desert => p([196, 164, 104], [214, 184, 122], [228, 202, 142], [168, 138, 94], Detail::Pebbles),
        TerrainType::Tundra => p([196, 210, 230], [222, 232, 244], [240, 246, 252], [176, 192, 214], Detail::Drifts),
        TerrainType::Taiga => p([150, 176, 186], [178, 200, 210], [204, 220, 230], [112, 142, 120], Detail::Drifts),
        TerrainType::Mountain => p([104, 104, 116], [126, 126, 138], [148, 148, 160], [86, 86, 98], Detail::Cracks),
        TerrainType::Polluted => p([92, 100, 68], [112, 120, 80], [130, 138, 94], [80, 88, 60], Detail::Pebbles),
        TerrainType::City => p([120, 120, 126], [138, 138, 144], [156, 156, 162], [104, 104, 110], Detail::Cracks),
        TerrainType::Water => p([30, 84, 140], [38, 98, 156], [52, 116, 172], [70, 136, 186], Detail::Drifts),
    }
}

pub fn path_palette() -> GroundPalette {
    GroundPalette { dark: [136, 100, 66], mid: [158, 120, 80], light: [176, 140, 96], accent: [120, 88, 58], detail: Detail::Pebbles }
}

struct Rng(u32);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    fn below(&mut self, n: u32) -> u32 {
        self.next() % n.max(1)
    }
}

fn cluster_noise(seed: u32) -> [[f32; GROUND_PX as usize]; GROUND_PX as usize] {
    let n = GROUND_PX as usize;
    let mut rng = Rng(seed | 1);
    let cell = 5;
    let w = n / cell;
    let coarse: Vec<f32> = (0..w * w).map(|_| (rng.next() % 1000) as f32 / 1000.0).collect();
    let at = |cx: usize, cy: usize| coarse[(cy % w) * w + (cx % w)];
    let mut out = [[0.0; GROUND_PX as usize]; GROUND_PX as usize];
    for (y, row) in out.iter_mut().enumerate() {
        for (x, v) in row.iter_mut().enumerate() {
            let (fx, fy) = ((x % cell) as f32 / cell as f32, (y % cell) as f32 / cell as f32);
            let (cx, cy) = (x / cell, y / cell);
            let top = at(cx, cy) * (1.0 - fx) + at(cx + 1, cy) * fx;
            let bottom = at(cx, cy + 1) * (1.0 - fx) + at(cx + 1, cy + 1) * fx;
            let smooth = top * (1.0 - fy) + bottom * fy;
            let fine = (rng.next() % 1000) as f32 / 1000.0;
            *v = smooth * 0.8 + fine * 0.2;
        }
    }
    out
}

pub fn ground_pixels(pal: GroundPalette, seed: u32) -> Vec<[u8; 3]> {
    let n = GROUND_PX as usize;
    let noise = cluster_noise(seed.wrapping_mul(0x9E37_79B9) ^ 0xA5A5_1234);
    let mut px = vec![pal.mid; n * n];
    for y in 0..n {
        for x in 0..n {
            let v = noise[y][x];
            px[y * n + x] = if v < 0.2 {
                pal.dark
            } else if v > 0.76 {
                pal.light
            } else {
                pal.mid
            };
        }
    }
    let mut rng = Rng(seed.wrapping_mul(0x85EB_CA6B) | 1);
    let set = |px: &mut Vec<[u8; 3]>, x: i32, y: i32, c: [u8; 3]| {
        let (x, y) = (x.rem_euclid(n as i32) as usize, y.rem_euclid(n as i32) as usize);
        px[y * n + x] = c;
    };
    match pal.detail {
        Detail::Tufts => {
            for _ in 0..(1 + rng.below(4)) {
                let (x, y) = (rng.below(n as u32) as i32, rng.below(n as u32) as i32);
                set(&mut px, x, y, pal.dark);
                set(&mut px, x - 1, y - 1, pal.dark);
                set(&mut px, x + 1, y - 1, pal.dark);
                set(&mut px, x, y - 2, pal.light);
            }
        }
        Detail::Pebbles => {
            for _ in 0..(2 + rng.below(4)) {
                let (x, y) = (rng.below(n as u32) as i32, rng.below(n as u32) as i32);
                set(&mut px, x, y, pal.accent);
                set(&mut px, x + 1, y, pal.dark);
                set(&mut px, x, y - 1, pal.light);
            }
        }
        Detail::Drifts => {
            for _ in 0..(3 + rng.below(3)) {
                let (x, y) = (rng.below(n as u32) as i32, rng.below(n as u32) as i32);
                for dx in 0..3 {
                    set(&mut px, x + dx, y, pal.light);
                    set(&mut px, x + dx, y + 1, pal.dark);
                }
            }
            if rng.below(2) == 0 {
                let (x, y) = (rng.below(n as u32) as i32, rng.below(n as u32) as i32);
                set(&mut px, x, y, pal.accent);
            }
        }
        Detail::Cracks => {
            let (mut x, mut y) = (rng.below(n as u32) as i32, rng.below(n as u32) as i32);
            for _ in 0..8 {
                set(&mut px, x, y, pal.accent);
                x += 1;
                y += rng.below(3) as i32 - 1;
            }
        }
    }
    px
}

pub fn ground_image(pal: GroundPalette, seed: u32) -> Image {
    let data: Vec<u8> = ground_pixels(pal, seed).into_iter().flat_map(|[r, g, b]| [r, g, b, 255]).collect();
    Image::new(
        Extent3d { width: GROUND_PX, height: GROUND_PX, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

pub const WATER_FRAMES: u32 = 6;

pub fn water_pixels(frame: u32) -> Vec<u8> {
    let frame = frame % WATER_FRAMES;
    let n = GROUND_PX as i32;
    let mut px = vec![226u8; (n * n) as usize];
    let mut rng = Rng(0x5EA5_EA51);
    let waves: Vec<(i32, i32, i32)> = (0..7)
        .map(|_| (rng.below(n as u32) as i32, rng.below(n as u32) as i32, 3 + rng.below(4) as i32))
        .collect();
    let phase = frame as f32 / WATER_FRAMES as f32 * std::f32::consts::TAU;
    for y in 0..n {
        for x in 0..n {
            let a = (x as f32 / n as f32 * std::f32::consts::TAU * 2.0 + phase).sin()
                + (y as f32 / n as f32 * std::f32::consts::TAU + phase * 0.5 + x as f32 * 0.1).cos();
            px[(y * n + x) as usize] = if a > 1.4 { 234 } else if a < -1.3 { 214 } else { 224 };
        }
    }
    for (i, (wx, wy, len)) in waves.iter().enumerate() {
        let drift = ((phase + i as f32).sin() * 1.5).round() as i32;
        let life = ((phase + i as f32 * 1.7).sin() + 1.0) * 0.5;
        if life < 0.25 {
            continue;
        }
        let l = ((*len as f32) * life).round() as i32;
        for dx in 0..l {
            let x = (wx + dx + drift).rem_euclid(n);
            let y = (wy + if dx == 0 || dx == l - 1 { 1 } else { 0 }).rem_euclid(n);
            px[(y * n + x) as usize] = 255;
            let below = ((y + 1).rem_euclid(n) * n + x) as usize;
            px[below] = 204;
        }
    }
    px.iter().flat_map(|&v| [v, v, v, 255]).collect()
}

pub fn water_image() -> Image {
    Image::new(
        Extent3d { width: GROUND_PX, height: GROUND_PX, depth_or_array_layers: 1 },
        TextureDimension::D2,
        water_pixels(0),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

#[cfg(test)]
pub fn average(px: &[[u8; 3]]) -> [f32; 3] {
    let n = px.len().max(1) as f32;
    let mut s = [0.0f32; 3];
    for p in px {
        for i in 0..3 {
            s[i] += p[i] as f32;
        }
    }
    [s[0] / n, s[1] / n, s[2] / n]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_differ_in_detail_but_share_average_tone() {
        let pal = palette(TerrainType::Grass);
        let tiles: Vec<_> = (0..GROUND_VARIANTS as u32).map(|v| ground_pixels(pal, v + 1)).collect();
        assert_ne!(tiles[0], tiles[1]);
        let avgs: Vec<_> = tiles.iter().map(|t| average(t)).collect();
        for a in &avgs {
            for i in 0..3 {
                assert!((a[i] - avgs[0][i]).abs() < 8.0, "{a:?} vs {:?}", avgs[0]);
            }
        }
    }

    #[test]
    fn generation_is_deterministic_and_sized() {
        let pal = palette(TerrainType::Desert);
        assert_eq!(ground_pixels(pal, 7), ground_pixels(pal, 7));
        assert_eq!(ground_pixels(pal, 7).len(), (GROUND_PX * GROUND_PX) as usize);
    }

    #[test]
    fn water_animates_and_tiles() {
        let a = water_pixels(0);
        let b = water_pixels(2);
        assert_eq!(a.len(), (GROUND_PX * GROUND_PX * 4) as usize);
        assert!(a != b);
        assert!(a == water_pixels(WATER_FRAMES));
    }

    #[test]
    fn biomes_read_as_distinct_colors() {
        let g = average(&ground_pixels(palette(TerrainType::Grass), 1));
        let d = average(&ground_pixels(palette(TerrainType::Desert), 1));
        let t = average(&ground_pixels(palette(TerrainType::Tundra), 1));
        assert!(g[1] > g[0] && g[1] > g[2]);
        assert!(d[0] > d[2]);
        assert!(t[2] > 200.0);
    }
}
