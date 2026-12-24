use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use idlecore_core::skills::{Kind, Skill};

const SIDE: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Glyph {
    Slash,
    Cross,
    Thrust,
    Dash,
    Whirl,
    Quake,
    Burst,
    Shout,
    Furrow,
    Cloud,
    Fan,
    Rain,
    Hook,
    Flame,
    Leap,
}

const ALL: [Glyph; 14] = [
    Glyph::Slash,
    Glyph::Cross,
    Glyph::Thrust,
    Glyph::Dash,
    Glyph::Whirl,
    Glyph::Quake,
    Glyph::Burst,
    Glyph::Shout,
    Glyph::Furrow,
    Glyph::Cloud,
    Glyph::Fan,
    Glyph::Rain,
    Glyph::Hook,
    Glyph::Flame,
];

pub fn glyph_of(id: &str) -> Glyph {
    match id {
        "investida" | "arado_furioso" => Glyph::Dash,
        "furia" | "furia_do_lenhador" => Glyph::Flame,
        "grito_de_guerra" => Glyph::Shout,
        "rajada_de_socos" | "estilhacar" => Glyph::Burst,
        "punho_sismico" | "terremoto" | "soterrar" => Glyph::Quake,
        "corte_cruzado" => Glyph::Cross,
        "estocada" | "perfurar" | "tiro_perfurante" => Glyph::Thrust,
        "danca_das_laminas" | "redemoinho" | "colheita_sangrenta" => Glyph::Whirl,
        "sulco" => Glyph::Furrow,
        "nuvem_de_terra" => Glyph::Cloud,
        "disparo_triplo" => Glyph::Fan,
        "chuva_de_flechas" => Glyph::Rain,
        "gancho" => Glyph::Hook,
        _ => Glyph::Slash,
    }
}

fn near_line(p: Vec2, a: Vec2, b: Vec2, wide: f32) -> bool {
    let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
    p.distance(a + (b - a) * t) <= wide * (1.0 - 0.6 * (1.0 - t))
}

fn crescent(p: Vec2, center: Vec2, r: f32) -> bool {
    p.distance(center) <= r && p.distance(center + Vec2::new(-3.6, 3.6)) > r - 0.8
}

fn inked(g: Glyph, p: Vec2) -> bool {
    let v = Vec2::new;
    let c = v(11.5, 11.5);
    let (d, a) = (p.distance(c), (p.y - c.y).atan2(p.x - c.x));
    match g {
        Glyph::Slash => crescent(p, v(10.0, 13.0), 10.5),
        Glyph::Cross => crescent(p, v(10.0, 13.0), 10.5) || crescent(v(23.0 - p.x, p.y), v(10.0, 13.0), 10.5),
        Glyph::Thrust => near_line(p, v(2.0, 21.0), v(20.0, 3.0), 2.2) || near_line(p, v(12.0, 3.0), v(21.0, 2.0), 1.5) || near_line(p, v(20.0, 11.0), v(21.0, 2.0), 1.5),
        Glyph::Dash => {
            near_line(p, v(1.0, 5.0), v(14.0, 5.0), 1.3)
                || near_line(p, v(1.0, 18.0), v(14.0, 18.0), 1.3)
                || near_line(p, v(14.0, 3.0), v(22.0, 11.5), 1.8)
                || near_line(p, v(14.0, 20.0), v(22.0, 11.5), 1.8)
        }
        Glyph::Whirl => {
            let turn = (a + std::f32::consts::PI) / std::f32::consts::PI;
            let part = turn.fract();
            part < 0.82 && (d - 9.6).abs() < 0.4 + 1.5 * part
        }
        Glyph::Quake => {
            let low = v(p.x, p.y * 1.9 - 20.0);
            let e = low.distance(v(11.5, 12.0));
            (e - 10.5).abs() < 1.2 || (e - 5.5).abs() < 1.0 || near_line(p, v(8.0, 11.0), v(6.0, 2.0), 1.2) || near_line(p, v(15.0, 11.0), v(17.0, 2.0), 1.2)
        }
        Glyph::Burst => d > 5.0 && d < 11.4 && ((a * 4.0).cos() > 0.55 + d * 0.035),
        Glyph::Shout => {
            let e = p.distance(v(3.0, 11.5));
            let open = (p.y - 11.5).abs() < (p.x - 1.0) * 0.8;
            open && [8.0, 13.0, 18.0].iter().any(|r| (e - r).abs() < 1.1)
        }
        Glyph::Furrow => near_line(p, v(1.0, 17.0), v(17.0, 1.0), 1.7) || near_line(p, v(6.0, 22.0), v(22.0, 6.0), 1.7),
        Glyph::Cloud => [(7.0, 14.0, 5.0), (13.0, 9.0, 5.6), (17.5, 14.5, 4.6), (11.5, 16.0, 4.6)].iter().any(|(x, y, r)| p.distance(v(*x, *y)) < *r),
        Glyph::Fan => [v(20.0, 2.0), v(22.0, 13.0), v(10.0, 1.0)].iter().any(|to| near_line(p, v(2.0, 21.0), *to, 1.7)),
        Glyph::Rain => [(6.0, 1.0), (13.0, 3.0), (20.0, 1.0), (9.0, 12.0), (17.0, 13.0)].iter().any(|(x, y)| near_line(p, v(*x, *y), v(*x - 4.0, *y + 8.0), 1.5)),
        Glyph::Hook => ((d - 8.5).abs() < 1.6 && !(a > -1.2 && a < 0.7)) || near_line(p, v(17.0, 17.5), v(21.0, 12.0), 1.6),
        Glyph::Leap => {
            let e = p.distance(v(10.0, 15.0));
            ((e - 8.0).abs() < 1.5 && p.y < 15.5)
                || near_line(p, v(13.0, 12.0), v(18.5, 18.0), 1.8)
                || near_line(p, v(23.0, 11.0), v(18.5, 18.0), 1.8)
                || near_line(p, v(4.0, 20.5), v(12.0, 20.5), 1.2)
        }
        Glyph::Flame => {
            let w = 8.5 * ((p.y + 1.0) / 17.0).clamp(0.0, 1.0).powf(0.8);
            let tip = (p.y * 0.55).sin() * 1.8;
            let outer = if p.y < 15.0 { (p.x - 11.5 - tip).abs() < w } else { p.distance(v(11.5, 14.5)) < 8.5 };
            outer && p.distance(v(11.5, 16.5)) > 4.0
        }
    }
}

type Tones = ([u8; 3], [u8; 3]);

const DODGE_TONES: Tones = ([214, 238, 255], [84, 150, 226]);

fn tones(kind: Kind) -> Tones {
    match kind {
        Kind::Normal => ([255, 224, 140], [214, 138, 52]),
        Kind::Special => ([224, 196, 255], [138, 84, 224]),
    }
}

fn paint(g: Glyph, (light, dark): Tones) -> Image {
    let on = |x: i32, y: i32| x >= 0 && y >= 0 && x < SIDE as i32 && y < SIDE as i32 && inked(g, Vec2::new(x as f32, y as f32));
    let mut data = Vec::with_capacity(SIDE * SIDE * 4);
    for y in 0..SIDE as i32 {
        for x in 0..SIDE as i32 {
            if on(x, y) {
                let k = y as f32 / SIDE as f32;
                let mix = |i: usize| (light[i] as f32 * (1.0 - k) + dark[i] as f32 * k) as u8;
                data.extend([mix(0), mix(1), mix(2), 255]);
            } else if on(x - 1, y) || on(x + 1, y) || on(x, y - 1) || on(x, y + 1) {
                data.extend([24, 14, 12, 255]);
            } else {
                data.extend([0, 0, 0, 0]);
            }
        }
    }
    let mut img = Image::new(
        Extent3d { width: SIDE as u32, height: SIDE as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::nearest();
    img
}

#[derive(Resource)]
pub struct SkillGlyphs(HashMap<(Glyph, bool), Handle<Image>>, Handle<Image>);

impl FromWorld for SkillGlyphs {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        let mut all = HashMap::new();
        for g in ALL {
            for kind in [Kind::Normal, Kind::Special] {
                all.insert((g, kind == Kind::Special), images.add(paint(g, tones(kind))));
            }
        }
        SkillGlyphs(all, images.add(paint(Glyph::Leap, DODGE_TONES)))
    }
}

impl SkillGlyphs {
    pub fn dodge(&self) -> Handle<Image> {
        self.1.clone()
    }

    pub fn get(&self, skill: &Skill) -> Handle<Image> {
        self.0[&(glyph_of(skill.id), skill.kind == Kind::Special)].clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use idlecore_core::skills::grouped;

    #[test]
    fn skills_of_one_weapon_never_share_a_picture() {
        for (_, skills) in grouped() {
            let looks: std::collections::HashSet<_> = skills.iter().map(|s| (glyph_of(s.id), s.kind == Kind::Special)).collect();
            assert_eq!(looks.len(), skills.len());
        }
    }

    #[test]
    fn every_picture_is_visible_but_not_a_solid_block() {
        for g in ALL.into_iter().chain([Glyph::Leap]) {
            let n = (0..SIDE * SIDE).filter(|i| inked(g, Vec2::new((i % SIDE) as f32, (i / SIDE) as f32))).count();
            assert!((40..420).contains(&n), "{g:?} {n}");
        }
    }
}
