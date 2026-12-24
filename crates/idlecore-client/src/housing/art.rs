use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use idlecore_core::folk as fk;
use idlecore_core::housing::{self as hs, Piece, Role};
use idlecore_core::depths as dp;
use idlecore_core::villages as vl;
use idlecore_core::works as wk;

use crate::folk_art;

pub const PX: i32 = 25;
pub const WALL_PX: i32 = 24;
pub const LOW_PX: i32 = 5;
pub const FENCE_BASE: i32 = 10;
const EAVE: i32 = 4;

pub const N: u8 = 1;
pub const E: u8 = 2;
pub const S: u8 = 4;
pub const W: u8 = 8;

pub const LOW: u8 = 1;
pub const OPEN: u8 = 2;
pub const NORTH_SLOPE: u8 = 4;
pub const RIDGE: u8 = 8;

type Rgb = [u8; 3];

const INK: Rgb = [28, 10, 24];
const WOOD_DARK: Rgb = [74, 33, 35];
const WOOD_MID: Rgb = [138, 54, 37];
const WOOD_LIGHT: Rgb = [174, 73, 36];
const GLASS: Rgb = [46, 175, 199];
const GLASS_SHINE: Rgb = [167, 252, 230];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ArtKey {
    pub id: &'static str,
    pub mask: u8,
    pub flags: u8,
    pub mat: Mat,
    pub frame: u8,
}

impl ArtKey {
    pub fn plain(piece: &Piece) -> Self {
        Self { id: piece.id, mask: 0, flags: 0, mat: Mat::of(piece.id), frame: 0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mat {
    Wood,
    Stone,
    Brick,
    Rock,
    Old,
}

impl Mat {
    pub fn of(id: &str) -> Mat {
        match id {
            "wall_stone" | "window_stone" => Mat::Stone,
            "wall_brick" => Mat::Brick,
            "cave_wall" => Mat::Rock,
            "ruin_wall" => Mat::Old,
            _ => Mat::Wood,
        }
    }
}

#[derive(Clone)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    px: Vec<[u8; 4]>,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Self { w, h, px: vec![[0; 4]; (w * h) as usize] }
    }

    pub fn get(&self, x: i32, y: i32) -> [u8; 4] {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { [0; 4] } else { self.px[(y * self.w + x) as usize] }
    }

    fn put(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = c;
        }
    }

    fn set(&mut self, x: i32, y: i32, c: Rgb) {
        self.put(x, y, [c[0], c[1], c[2], 255]);
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for j in y..y + h {
            for i in x..x + w {
                self.set(i, j, c);
            }
        }
    }

    fn clear(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for j in y..y + h {
            for i in x..x + w {
                self.put(i, j, [0; 4]);
            }
        }
    }

    fn paste(&mut self, src: &Canvas, x: i32, y: i32) {
        for j in 0..src.h {
            for i in 0..src.w {
                let c = src.get(i, j);
                if c[3] > 127 {
                    self.put(x + i, y + j, c);
                }
            }
        }
    }

    pub fn from_rgba(data: &[u8], sw: i32, rect: [i32; 4]) -> Canvas {
        let mut c = Canvas::new(rect[2], rect[3]);
        for y in 0..rect[3] {
            for x in 0..rect[2] {
                let i = (((rect[1] + y) * sw + rect[0] + x) * 4) as usize;
                if let Some(p) = data.get(i..i + 4) {
                    c.put(x, y, [p[0], p[1], p[2], p[3]]);
                }
            }
        }
        c
    }

    pub fn trimmed(&self) -> Canvas {
        let solid: Vec<(i32, i32)> = (0..self.h).flat_map(|y| (0..self.w).map(move |x| (x, y))).filter(|(x, y)| self.get(*x, *y)[3] > 0).collect();
        let (Some(x0), Some(x1)) = (solid.iter().map(|p| p.0).min(), solid.iter().map(|p| p.0).max()) else { return self.clone() };
        let (y0, y1) = (solid.iter().map(|p| p.1).min().unwrap_or(0), solid.iter().map(|p| p.1).max().unwrap_or(0));
        let mut out = Canvas::new(x1 - x0 + 1, y1 - y0 + 1);
        for y in 0..out.h {
            for x in 0..out.w {
                out.put(x, y, self.get(x0 + x, y0 + y));
            }
        }
        out
    }

    fn into_image(self) -> Image {
        Image::new(
            Extent3d { width: self.w as u32, height: self.h as u32, depth_or_array_layers: 1 },
            TextureDimension::D2,
            self.px.into_iter().flatten().collect(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        )
    }
}

fn mul(c: Rgb, k: f32) -> Rgb {
    c.map(|v| (v as f32 * k).round().clamp(0.0, 255.0) as u8)
}

fn courses(x: i32, y: i32, height: i32, width: i32, body: Rgb, light: Rgb, gap: Rgb) -> Rgb {
    let row = y.div_euclid(height);
    let shift = if row % 2 == 0 { 0 } else { width / 2 };
    let (cx, cy) = ((x + shift).rem_euclid(width), y.rem_euclid(height));
    if cy == height - 1 || cx == width - 1 {
        gap
    } else if cy == 0 {
        light
    } else {
        body
    }
}

fn rock(x: i32, y: i32, body: Rgb, light: Rgb, gap: Rgb) -> Rgb {
    let row = y.div_euclid(8);
    let u = x + row * 5 + [0, 1, 1, 0, -1, -1, 0, 1][y.rem_euclid(8) as usize];
    let (cx, cy) = (u.rem_euclid(PX).rem_euclid(9), y.rem_euclid(8));
    if cy == 7 || cx == 8 {
        gap
    } else if cy < 2 && cx < 6 {
        light
    } else {
        body
    }
}

pub fn wall_face(mat: Mat, x: i32, y: i32) -> Rgb {
    match mat {
        Mat::Wood => courses(x, y, 6, 25, WOOD_MID, WOOD_LIGHT, WOOD_DARK),
        Mat::Stone => courses(x, y, 6, 12, [180, 160, 127], [199, 187, 151], [110, 88, 78]),
        Mat::Rock => rock(x, y, [104, 92, 100], [134, 120, 122], [62, 52, 66]),
        Mat::Old if (x * 11 + y * 17) % 23 == 0 || (x + y * 2) % 37 < 2 => [92, 112, 70],
        Mat::Old => courses(x, y, 6, 12, [148, 136, 118], [172, 160, 138], [88, 76, 74]),
        Mat::Brick => courses(x, y, 4, 8, [171, 82, 62], [196, 104, 78], [104, 48, 48]),
    }
}

fn wall_top(mat: Mat) -> Rgb {
    match mat {
        Mat::Wood => [200, 112, 62],
        Mat::Stone => [214, 204, 172],
        Mat::Brick => [206, 128, 100],
        Mat::Rock => [122, 110, 114],
        Mat::Old => [184, 172, 146],
    }
}

fn wall_block(mat: Mat, mask: u8, height: i32) -> Canvas {
    let mut c = Canvas::new(PX, PX + height);
    let top = wall_top(mat);
    c.rect(0, 0, PX, PX, top);
    for y in 0..PX {
        for x in 0..PX {
            if (x * 7 + y * 13) % 31 == 0 {
                c.set(x, y, mul(top, 0.92));
            }
        }
    }
    let first = WALL_PX - height;
    for y in 0..height {
        for x in 0..PX {
            let v = wall_face(mat, x, y + first);
            c.set(x, PX + y, if y == 0 { mul(v, 0.7) } else if y == height - 1 { INK } else { v });
        }
    }
    if mask & N == 0 {
        c.rect(0, 0, PX, 1, INK);
        c.rect(0, 1, PX, 1, mul(top, 1.15));
    }
    if mask & S == 0 {
        c.rect(0, PX - 1, PX, 1, mul(top, 0.72));
    }
    if mask & W == 0 {
        c.rect(0, 0, 1, PX + height, INK);
    }
    if mask & E == 0 {
        c.rect(PX - 1, 0, 1, PX + height, INK);
    }
    c
}

fn glass_strip(c: &mut Canvas) {
    c.rect(8, 3, 9, 19, INK);
    c.rect(9, 4, 7, 17, WOOD_MID);
    c.rect(10, 5, 5, 15, GLASS);
    c.rect(10, 5, 2, 15, GLASS_SHINE);
}

pub fn side_door(mask: u8) -> bool {
    mask & (E | W) == 0 && mask & (N | S) != 0
}

fn door_block(src: &Sources, k: ArtKey) -> Canvas {
    let low = k.flags & LOW != 0;
    let open = k.flags & OPEN != 0;
    let height = if low { LOW_PX } else { WALL_PX };
    if side_door(k.mask) {
        if open {
            let mut c = Canvas::new(PX, PX);
            c.rect(0, 0, 2, PX, WOOD_DARK);
            c.rect(PX - 2, 0, 2, PX, WOOD_DARK);
            return c;
        }
        let mut c = wall_block(Mat::Wood, k.mask, height);
        c.rect(7, 0, 11, PX, INK);
        c.rect(8, 0, 9, PX, WOOD_MID);
        c.rect(8, 0, 2, PX, WOOD_LIGHT);
        c.rect(12, 18, 2, 3, [150, 160, 190]);
        return c;
    }
    let mut c = wall_block(k.mat, k.mask, height);
    if low {
        if open {
            c.clear(5, 0, 15, PX + height);
        } else {
            c.rect(5, PX, 15, height - 1, WOOD_MID);
            c.rect(5, 4, 15, PX - 8, WOOD_LIGHT);
        }
        return c;
    }
    c.paste(&src.door, 5, PX + WALL_PX - src.door.h);
    if open {
        c.clear(7, PX + 3, 11, WALL_PX - 3);
    }
    c
}

fn fence(mask: u8) -> Canvas {
    let mut c = Canvas::new(PX, 38);
    let y = |up: i32| 37 - up;
    let rail = |c: &mut Canvas, x: i32, w: i32, up: i32| {
        c.rect(x, y(up + 2), w, 3, INK);
        c.rect(x, y(up + 1), w, 1, WOOD_LIGHT);
    };
    let post = |c: &mut Canvas, from: i32, to: i32| {
        c.rect(11, y(to), 3, to - from + 1, INK);
        c.rect(12, y(to), 1, to - from + 1, WOOD_LIGHT);
    };
    if mask & N != 0 {
        post(&mut c, 20, 34);
    }
    for (bit, x, w) in [(W, 0, 12), (E, 12, 13)] {
        if mask & bit != 0 {
            rail(&mut c, x, w, FENCE_BASE + 3);
            rail(&mut c, x, w, FENCE_BASE + 9);
        }
    }
    c.rect(9, y(FENCE_BASE + 15), 7, 16, INK);
    c.rect(10, y(FENCE_BASE + 14), 5, 14, WOOD_MID);
    c.rect(10, y(FENCE_BASE + 14), 5, 2, [200, 112, 62]);
    c.rect(10, y(FENCE_BASE + 12), 1, 12, WOOD_LIGHT);
    if mask & S != 0 {
        post(&mut c, 9, 18);
    }
    c
}

fn rubble(stone: &Canvas) -> Canvas {
    let mut c = Canvas::new(PX, stone.h + FENCE_BASE - 4);
    c.paste(stone, (PX - stone.w) / 2, 0);
    c
}

fn floor(id: &str, mask: u8) -> Canvas {
    let mut c = Canvas::new(PX, PX);
    for y in 0..PX {
        for x in 0..PX {
            let v = match id {
                "floor_stone" => courses(x, y, 12, 13, [158, 150, 150], [174, 167, 165], [120, 110, 116]),
                "cave_floor" if (x * 7 + y * 11) % 29 == 0 => [74, 64, 76],
                "cave_floor" if (x * 13 + y * 5) % 41 == 0 => [112, 100, 106],
                "cave_floor" => [92, 81, 90],
                vl::PATH => dirt(x, y),
                vl::PLAZA => cobble(x, y),
                "ruin_floor" if (x * 5 + y * 9) % 47 < 3 => [116, 134, 82],
                "ruin_floor" => courses(x, y, 12, 13, [152, 142, 124], [168, 158, 138], [116, 106, 92]),
                _ => courses(x, y, 5, 25, [204, 150, 104], [216, 164, 118], [166, 110, 78]),
            };
            c.set(x, y, v);
        }
    }
    if id == vl::PATH || id == vl::PLAZA {
        ragged_edge(&mut c, mask);
    }
    let Some(dye) = rug_dye(id) else { return c };
    c.rect(0, 0, PX, PX, dye);
    let gold = [246, 190, 52];
    for i in 0..PX {
        let edges = [(N, i, 0, i, 2), (S, i, PX - 1, i, PX - 3), (W, 0, i, 2, i), (E, PX - 1, i, PX - 3, i)];
        for (bit, ox, oy, gx, gy) in edges {
            if mask & bit == 0 {
                let cut = |v: i32, near: u8, far: u8| v < 2 && mask & near == 0 || v > PX - 3 && mask & far == 0;
                if !(if bit & (N | S) != 0 { cut(i, W, E) } else { cut(i, N, S) }) {
                    c.set(gx, gy, gold);
                }
                c.set(ox, oy, mul(dye, 0.55));
            }
        }
    }
    if mask & (N | E | S | W) == 0 {
        for i in 0..5 {
            c.rect(12 - i, 8 + i, 1 + 2 * i, 1, gold);
            c.rect(12 - i, 16 - i, 1 + 2 * i, 1, gold);
        }
    }
    c
}

fn grain(x: i32, y: i32) -> i32 {
    idlecore_core::scenery::slot_noise(x, y, 0xC0B1) as i32 & 0xFF
}

fn dirt(x: i32, y: i32) -> Rgb {
    match grain(x / 2, y / 2) {
        0..=8 => [156, 118, 78],
        9..=18 => [204, 166, 116],
        _ if grain(x, y) < 20 => [174, 134, 90],
        _ => [184, 144, 98],
    }
}

fn cobble(x: i32, y: i32) -> Rgb {
    let mut near = [(i32::MAX, 0, 0); 2];
    for row in -1..=5i32 {
        for col in -1..=5i32 {
            let id = grain(col.rem_euclid(5) + 40, row.rem_euclid(5) + 40);
            let (cx, cy) = (col * 5 + 1 + id % 4, row * 5 + 1 + id / 4 % 4);
            let d = (x - cx).pow(2) + (y - cy).pow(2);
            if d < near[0].0 {
                near = [(d, id, cy), near[0]];
            } else if d < near[1].0 {
                near[1] = (d, id, cy);
            }
        }
    }
    if f64::from(near[1].0).sqrt() - f64::from(near[0].0).sqrt() < 1.0 {
        return [142, 130, 118];
    }
    let tone = [[176, 165, 148], [183, 172, 154], [169, 158, 143]][near[0].1 as usize % 3];
    if y < near[0].2 { mul(tone, 1.07) } else { tone }
}

fn ragged_edge(c: &mut Canvas, mask: u8) {
    for i in 0..PX {
        let bite = 1 + (i * 7 % 5 + i * 3 % 4) / 2;
        for d in 0..bite {
            for (bit, x, y) in [(N, i, d), (S, i, PX - 1 - d), (W, d, i), (E, PX - 1 - d, i)] {
                if mask & bit == 0 {
                    c.put(x, y, [0; 4]);
                }
            }
        }
    }
}

fn rug_dye(id: &str) -> Option<Rgb> {
    match id {
        "rug_red" => Some([186, 32, 54]),
        "rug_blue" => Some([40, 104, 200]),
        _ => None,
    }
}

fn cave_roof(mask: u8) -> Canvas {
    let mut c = Canvas::new(PX, PX + EAVE);
    for y in 0..PX {
        for x in 0..PX {
            let v = if (x * 7 + y * 13) % 31 == 0 { [98, 128, 78] } else { rock(x, y, [128, 116, 118], [146, 134, 132], [108, 96, 102]) };
            c.set(x, y, v);
        }
    }
    if mask & S == 0 {
        c.rect(0, PX - 2, PX, 2, [160, 148, 142]);
        c.rect(0, PX, PX, EAVE - 1, [70, 58, 72]);
        c.rect(0, PX + EAVE - 1, PX, 1, INK);
    }
    if mask & N == 0 {
        c.rect(0, 0, PX, 1, INK);
        c.rect(0, 1, PX, 2, [160, 148, 142]);
    }
    let tall = if mask & S == 0 { PX + EAVE } else { PX };
    if mask & W == 0 {
        c.rect(0, 0, 1, tall, INK);
    }
    if mask & E == 0 {
        c.rect(PX - 1, 0, 1, tall, INK);
    }
    c
}

fn roof(id: &str, mask: u8, flags: u8) -> Canvas {
    if id == hs::CAVE_ROOF {
        return cave_roof(mask);
    }
    let mut c = Canvas::new(PX, PX + EAVE);
    let (body, light, gap): (Rgb, Rgb, Rgb) = match id {
        "roof_thatch" => ([214, 170, 88], [236, 198, 116], [170, 122, 60]),
        "roof_slate" => ([98, 108, 138], [124, 136, 166], [64, 70, 98]),
        _ => ([158, 62, 38], [184, 82, 42], [90, 36, 34]),
    };
    let shade = if flags & NORTH_SLOPE != 0 { 0.8 } else { 1.0 };
    for y in 0..PX {
        for x in 0..PX {
            let v = if id == "roof_thatch" {
                if (x * 5 + y * 3) % 11 == 0 { gap } else if (x * 3 + y) % 7 == 0 || y % 8 == 0 { light } else { body }
            } else {
                courses(x, y, 5, 12, body, light, gap)
            };
            c.set(x, y, mul(v, shade));
        }
    }
    if flags & RIDGE != 0 {
        c.rect(0, PX - 5, PX, 5, gap);
        c.rect(0, PX - 4, PX, 3, light);
    }
    if mask & N == 0 {
        c.rect(0, 0, PX, 1, INK);
    }
    if mask & S == 0 {
        c.rect(0, PX - 1, PX, 1, light);
        c.rect(0, PX, PX, EAVE - 1, mul(gap, 0.8));
        c.rect(0, PX + EAVE - 1, PX, 1, INK);
    }
    let tall = if mask & S == 0 { PX + EAVE } else { PX };
    if mask & W == 0 {
        c.rect(0, 0, 1, tall, INK);
        c.rect(1, 0, 2, tall, gap);
    }
    if mask & E == 0 {
        c.rect(PX - 1, 0, 1, tall, INK);
        c.rect(PX - 3, 0, 2, tall, gap);
    }
    c
}

fn potted_plant() -> Canvas {
    let mut c = Canvas::new(17, 26);
    for (cx, cy, r) in [(8, 7, 6), (4, 11, 4), (12, 11, 4)] {
        for y in -r..=r {
            for x in -r..=r {
                let d = x * x + y * y;
                if d <= r * r {
                    let v = if d > (r - 1) * (r - 1) { [22, 66, 44] } else if x + y < -1 { [112, 184, 74] } else { [58, 134, 58] };
                    c.set(cx + x, cy + y, v);
                }
            }
        }
    }
    for (x, y) in [(6, 5), (11, 8), (3, 10), (9, 11)] {
        c.rect(x, y, 2, 2, [250, 128, 150]);
    }
    c.rect(3, 15, 11, 10, INK);
    c.rect(4, 16, 9, 8, [184, 90, 52]);
    c.rect(4, 16, 9, 2, [216, 124, 76]);
    c.rect(4, 25, 9, 1, INK);
    c
}

fn greenhouse() -> Canvas {
    let mut c = Canvas::new(34, 30);
    for y in 0..12 {
        let w = 10 + y * 2;
        c.rect(17 - w / 2, y, w, 1, if y == 0 { INK } else { GLASS });
        c.set(17 - w / 2, y, INK);
        c.set(17 + w / 2 - 1, y, INK);
    }
    c.rect(1, 12, 32, 18, INK);
    c.rect(2, 13, 30, 15, GLASS);
    for x in (3..31).step_by(4) {
        c.rect(x, 20 + x % 3, 3, 8 - x % 3, [58, 134, 58]);
        c.set(x + 1, 19 + x % 3, [250, 128, 150]);
    }
    for x in [2, 11, 21, 31] {
        c.rect(x, 12, 1, 17, WOOD_LIGHT);
    }
    c.rect(2, 27, 30, 2, WOOD_MID);
    for i in 0..6 {
        c.set(8 + i, 9 - i, GLASS_SHINE);
        c.set(6 + i, 18 - i, GLASS_SHINE);
    }
    c
}

fn watch_wall() -> Canvas {
    let mut c = Canvas::new(34, 32);
    for y in 0..32 {
        for x in 0..34 {
            let gap = y < 5 && (x / 5) % 2 == 1;
            let edge = x == 0 || x == 33 || y == 31 || y == 0;
            if !gap {
                c.set(x, y, if edge { INK } else { wall_face(Mat::Stone, x, y) });
            }
        }
    }
    c.rect(11, 9, 12, 14, INK);
    c.rect(12, 10, 10, 10, [44, 92, 176]);
    c.rect(14, 20, 6, 2, [44, 92, 176]);
    c.rect(16, 11, 2, 9, [255, 214, 96]);
    c.rect(13, 14, 8, 2, [255, 214, 96]);
    c
}

fn work_block(src: &Sources, k: ArtKey) -> Option<Canvas> {
    let stage = i32::from(k.frame.min(wk::MAX_STAGE));
    let body = src.furniture.get(if stage == 0 { WORKSITE } else { k.id })?;
    let mut c = Canvas::new(body.w.max(20), body.h + 6);
    c.paste(body, (c.w - body.w) / 2, 0);
    for i in 0..stage {
        let x = c.w / 2 - stage * 3 + i * 6;
        c.rect(x, body.h + 1, 5, 5, INK);
        c.rect(x + 1, body.h + 2, 3, 3, [255, 214, 96]);
    }
    Some(c)
}

pub struct Sources {
    door: Canvas,
    window: Canvas,
    furniture: HashMap<&'static str, Canvas>,
    lamp: Vec<Canvas>,
    fire: Vec<Canvas>,
    folk: HashMap<(&'static str, u8), Vec<Canvas>>,
    crystals: Vec<Canvas>,
}

const DOOR_PNG: &str = "models/Objects/Exterior/Houses/Door,_windows,_and_chimney/Door.png";
const WINDOW_PNG: &str = "models/Objects/Exterior/Houses/Door,_windows,_and_chimney/Door,_windows,_and_chimney.png";
const LAMP_PNG: &str = "models/Objects/Exterior/Mine_and_Dungeon/Fire_light.png";
const CHEST_PNG: &str = "models/Objects/Exterior/chest.png";
const CHEST_OPEN: &str = "old_chest_open";
const WORKSITE: &str = "worksite";
pub const MINERALS_PNG: &str = "models/Objects/Exterior/Mine_and_Dungeon/stone_with_minerals.png";
const BONFIRE_PNG: &str = "models/Objects/Exterior/Mine_and_Dungeon/bonfire.png";
const FIRE_PNG: &str = "models/Objects/Interior/Fireplace.png";

const CROPS: [(&str, &str, [i32; 4]); 38] = [
    ("armchair", "models/Objects/Interior/Sofa_and_armchair.png", [128, 104, 32, 24]),
    ("sofa", "models/Objects/Interior/Sofa_and_armchair.png", [0, 8, 32, 24]),
    ("cat_tower", "models/Objects/Interior/cats_furniture.png", [32, 0, 32, 32]),
    ("phone_booth", "models/Objects/Exterior/Telephone.png", [0, 0, 32, 48]),
    ("moai", "models/Objects/Exterior/Beach/Moai.png", [0, 0, 32, 48]),
    ("fountain", "models/Objects/Exterior/Water_fountain.png", [0, 64, 48, 64]),
    ("clock", "models/Objects/Interior/Part_1_copiar.png", [144, 0, 16, 34]),
    ("piano", "models/Objects/Interior/Others.png", [0, 80, 32, 32]),
    ("mirror", "models/Objects/Interior/Others.png", [0, 0, 16, 32]),
    ("sword_rack", "models/Objects/Interior/Blacksmith.png", [128, 28, 32, 30]),
    ("winter_tree", "models/Objects/Interior/Xmas.png", [32, 48, 32, 48]),
    ("armor_stand", "models/Objects/Interior/Blacksmith.png", [48, 64, 16, 32]),
    ("winged_statue", "models/Objects/Exterior/Stone_Statue.png", [0, 0, 32, 48]),
    ("treasure_shelf", "models/Objects/Interior/Blacksmith.png", [112, 62, 31, 34]),
    ("pillar", "models/Objects/Exterior/Deep_Forest/Stone_Column.png", [0, 0, 32, 64]),
    ("ruin_rubble", "models/Objects/Exterior/Deep_Forest/Broken_Stone_Column.png", [0, 0, 32, 32]),
    (hs::OLD_CHEST, CHEST_PNG, [40, 0, 16, 16]),
    (hs::CHEST, CHEST_PNG, [232, 0, 16, 16]),
    (CHEST_OPEN, CHEST_PNG, [40, 16, 16, 16]),
    ("bed", "models/Objects/Interior/Beds.png", [0, 0, 32, 40]),
    ("table", "models/Objects/Interior/Tables_and_desks.png", [0, 224, 32, 32]),
    ("chair", "models/Objects/Interior/Chairs.png", [128, 8, 16, 26]),
    ("wardrobe", "models/Objects/Interior/Closet.png", [0, 288, 32, 48]),
    ("bookshelf", "models/Objects/Interior/Others.png", [0, 40, 32, 44]),
    ("fireplace", FIRE_PNG, [32, 56, 32, 56]),
    (vl::QUESTS, "models/Objects/Exterior/Notice_Boards.png", [0, 32, 32, 32]),
    (vl::MARKET, "models/Objects/Exterior/Newsstand.png", [0, 0, 32, 48]),
    (vl::WELL, "models/Objects/Exterior/Well.png", [0, 0, 32, 48]),
    (vl::LIGHT, "models/Objects/Exterior/Street_Lamp_2.png", [16, 0, 16, 48]),
    (vl::BARREL, "models/Objects/Exterior/Village_Barrels.png", [0, 0, 32, 32]),
    (vl::SIGN, "models/Objects/Exterior/Village_Signs.png", [0, 0, 32, 32]),
    (vl::SHRINE, "models/Objects/Exterior/Deep_Forest/Root_portal.png", [0, 48, 48, 48]),
    (vl::BENCH, "models/Objects/Work_Benches/Workbench.png", [0, 0, 32, 32]),
    (dp::STAIRS, "models/Objects/Exterior/Deep_Forest/Secret_Entrance.png", [0, 0, 48, 48]),
    (WORKSITE, "models/Objects/Exterior/Construction_area.png", [0, 0, 112, 48]),
    (wk::FORGE_SPOT, "models/Objects/Work_Benches/Furnace.png", [32, 0, 32, 32]),
    (wk::MARKET_SPOT, "models/Objects/Exterior/Popcorn.png", [64, 0, 32, 48]),
    (wk::MONUMENT_SPOT, "models/Objects/Exterior/Mine_and_Dungeon/statue.png", [0, 96, 64, 48]),
];

const FOLK_FRAMES: i32 = folk_art::FRAMES as i32 * 4;

fn folk_sheets() -> impl Iterator<Item = &'static str> {
    fk::ALL.into_iter().flat_map(|f| [folk_art::idle(f, 0), folk_art::idle(f, 1)])
}

pub fn source_of(id: &str) -> Option<(&'static str, [i32; 4])> {
    CROPS.iter().find(|c| c.0 == id).map(|c| (c.1, c.2))
}

pub const LAMP_FRAMES: u8 = 6;

#[derive(Resource, Default)]
pub struct HouseArt {
    sheets: HashMap<&'static str, Handle<Image>>,
    pub sources: Option<Sources>,
    made: HashMap<ArtKey, (Handle<Image>, Vec2)>,
}

impl HouseArt {
    pub fn load(&mut self, assets: &AssetServer) {
        for path in CROPS.iter().map(|c| c.1).chain([DOOR_PNG, WINDOW_PNG, LAMP_PNG, MINERALS_PNG, BONFIRE_PNG]).chain(folk_sheets()) {
            self.sheets.insert(path, assets.load(path));
        }
    }

    pub fn prepare(&mut self, images: &Assets<Image>) -> bool {
        if self.sources.is_some() {
            return true;
        }
        let crop = |path: &str, rect: [i32; 4]| -> Option<Canvas> {
            let img = images.get(self.sheets.get(path)?)?;
            Some(Canvas::from_rgba(img.data.as_deref()?, img.width() as i32, rect))
        };
        let built = (|| {
            let mut furniture = HashMap::new();
            for (id, path, rect) in CROPS {
                furniture.insert(id, crop(path, rect)?.trimmed());
            }
            let flame = crop(FIRE_PNG, [56, 140, 10, 13])?.trimmed();
            let hearth = furniture.get_mut("fireplace")?;
            hearth.paste(&flame, hearth.w / 2 - flame.w - 1, 29);
            hearth.paste(&flame, hearth.w / 2 + 1, 28);
            furniture.insert("plant", potted_plant());
            furniture.insert(wk::GREENHOUSE_SPOT, greenhouse());
            furniture.insert(wk::WALL_SPOT, watch_wall());
            let lamp = (1..=LAMP_FRAMES as i32).map(|i| crop(LAMP_PNG, [i * 16, 8, 16, 38])).collect::<Option<Vec<_>>>()?;
            let fire = (0..LAMP_FRAMES as i32).map(|i| crop(BONFIRE_PNG, [i * 16, 0, 16, 32])).collect::<Option<Vec<_>>>()?;
            let mut folk = HashMap::new();
            for f in fk::ALL {
                for v in 0..2 {
                    let frames = (0..FOLK_FRAMES).map(|i| crop(folk_art::idle(f, v), [i * folk_art::CELL[0], 0, folk_art::CELL[0], folk_art::CELL[1]])).collect::<Option<Vec<_>>>()?;
                    folk.insert((f.spot(), v), frames);
                }
            }
            let crystals = super::sites::RELIC_COLUMN.iter().map(|r| Some(crop(MINERALS_PNG, [r.1 * 16, 48, 16, 16])?.trimmed())).collect::<Option<Vec<_>>>()?;
            Some(Sources { crystals, fire, folk, door: crop(DOOR_PNG, [17, 3, 15, 23])?, window: crop(WINDOW_PNG, [48, 112, 16, 16])?.trimmed(), furniture, lamp })
        })();
        self.sources = built;
        self.sources.is_some()
    }

    pub fn get(&mut self, key: ArtKey, images: &mut Assets<Image>) -> Option<(Handle<Image>, Vec2)> {
        if let Some(a) = self.made.get(&key) {
            return Some(a.clone());
        }
        let canvas = draw(self.sources.as_ref()?, key)?;
        let size = Vec2::new(canvas.w as f32, canvas.h as f32);
        let wide = if [vl::SHRINE, vl::MARKET, vl::WELL, vl::QUESTS, dp::STAIRS, "fountain"].contains(&key.id) || fk::Folk::of_spot(key.id).is_some() || wk::Work::of_spot(key.id).is_some() { 1.5 } else { 1.0 };
        let fit = if hs::get(key.id)?.role == Role::Furniture { (wide * PX as f32 / size.x).min(1.0) } else { 1.0 };
        let made = (images.add(canvas.into_image()), size * fit);
        self.made.insert(key, made.clone());
        Some(made)
    }
}

pub fn draw(src: &Sources, k: ArtKey) -> Option<Canvas> {
    let height = if k.flags & LOW != 0 { LOW_PX } else { WALL_PX };
    Some(match hs::get(k.id)?.role {
        Role::Wall => wall_block(k.mat, k.mask, height),
        Role::Window => {
            let mut c = wall_block(k.mat, k.mask, height);
            if k.mask & S != 0 {
                glass_strip(&mut c);
            } else if height == WALL_PX {
                c.paste(&src.window, (PX - src.window.w) / 2, PX + 4);
            }
            c
        }
        Role::Door => door_block(src, k),
        Role::Fence if k.id == "ruin_rubble" => rubble(src.furniture.get(k.id)?),
        Role::Fence => fence(k.mask),
        Role::Floor => floor(k.id, k.mask),
        Role::Roof => roof(k.id, k.mask, k.flags),
        Role::Furniture if k.id == hs::LAMP => src.lamp.get(k.frame as usize)?.clone(),
        Role::Furniture if k.id == vl::FIRE => src.fire.get(k.frame as usize)?.clone(),
        Role::Furniture if fk::Folk::of_spot(k.id).is_some() => src.folk.get(&(k.id, k.mask % 2))?.get((i32::from(k.frame) % FOLK_FRAMES) as usize)?.clone(),
        Role::Furniture if k.id == hs::CRYSTAL => src.crystals.get(k.frame as usize)?.clone(),
        Role::Furniture if k.id == hs::OLD_CHEST && k.flags & OPEN != 0 => src.furniture.get(CHEST_OPEN)?.clone(),
        Role::Furniture if wk::Work::of_spot(k.id).is_some() => work_block(src, k)?,
        Role::Furniture => src.furniture.get(k.id)?.clone(),
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn sources() -> Sources {
        let mut art = HouseArt::default();
        let mut images = Assets::<Image>::default();
        let paths: Vec<&'static str> = CROPS.iter().map(|c| c.1).chain([DOOR_PNG, WINDOW_PNG, LAMP_PNG, MINERALS_PNG, BONFIRE_PNG]).chain(folk_sheets()).collect();
        for path in paths {
            let bytes = std::fs::read(format!("{}/assets/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
            let img = Image::from_buffer(
                &bytes,
                bevy::image::ImageType::Extension("png"),
                bevy::image::CompressedImageFormats::NONE,
                true,
                bevy::image::ImageSampler::nearest(),
                RenderAssetUsages::default(),
            )
            .unwrap();
            art.sheets.insert(path, images.add(img));
        }
        assert!(art.prepare(&images));
        art.sources.unwrap()
    }

    #[test]
    fn every_piece_has_art_in_every_state() {
        let src = sources();
        for p in hs::PIECES.iter().chain(hs::SITE_PIECES).chain(vl::PIECES) {
            for mask in 0..16 {
                for flags in 0..16 {
                    let c = draw(&src, ArtKey { mask, flags, ..ArtKey::plain(p) }).unwrap_or_else(|| panic!("{}", p.id));
                    assert!(c.px.iter().any(|v| v[3] > 0), "{} is blank", p.id);
                }
            }
        }
        assert_eq!(src.lamp.len(), LAMP_FRAMES as usize);
        for w in wk::ALL {
            let k = ArtKey::plain(hs::get(w.spot()).unwrap());
            let looks: Vec<Vec<[u8; 4]>> = (0..=wk::MAX_STAGE).map(|frame| draw(&src, ArtKey { frame, ..k }).unwrap().px).collect();
            assert!((1..looks.len()).all(|i| looks[i] != looks[i - 1]), "{} looks the same as it grows", w.name());
        }
    }

    #[test]
    fn low_walls_are_shorter_and_open_doors_can_be_seen_through() {
        let src = sources();
        let wall = ArtKey::plain(hs::get("wall_wood").unwrap());
        assert_eq!(draw(&src, wall).unwrap().h, PX + WALL_PX);
        assert_eq!(draw(&src, ArtKey { flags: LOW, ..wall }).unwrap().h, PX + LOW_PX);
        let door = ArtKey { mask: E | W, ..ArtKey::plain(hs::get("door_wood").unwrap()) };
        let mid = (12, PX + 14);
        assert_eq!(draw(&src, door).unwrap().get(mid.0, mid.1)[3], 255);
        assert_eq!(draw(&src, ArtKey { flags: OPEN, ..door }).unwrap().get(mid.0, mid.1)[3], 0);
    }

    #[test]
    fn walls_joined_side_by_side_have_no_seam() {
        let src = sources();
        let k = ArtKey { mask: E | W, ..ArtKey::plain(hs::get("wall_stone").unwrap()) };
        assert_ne!(draw(&src, k).unwrap().get(0, 10)[..3], INK);
        assert_eq!(draw(&src, ArtKey { mask: 0, ..k }).unwrap().get(0, 10)[..3], INK);
    }

    #[test]
    fn trimming_keeps_only_the_painted_box() {
        let mut c = Canvas::new(10, 10);
        c.rect(3, 4, 2, 5, INK);
        let t = c.trimmed();
        assert_eq!((t.w, t.h), (2, 5));
    }
}
