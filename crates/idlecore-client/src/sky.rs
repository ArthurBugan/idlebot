use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use idlecore_core::slots::SLOT_SIZE;
use idlecore_core::weather::{self, Sky};

use crate::floating_origin::local_to_server;
use crate::net::plugin::{Net, NetEvent};
use crate::player::PlayerTransform;
use crate::world_floor::pixel_image;

const SIDE: usize = 96;
const TILE: f32 = SIDE as f32 * SLOT_SIZE / 25.0;
const FADE_SECS: f32 = 5.0;
const ROOF_FADE_SECS: f32 = 0.4;
const NEAR_ZOOM: f32 = 7.0;
const FAR_ZOOM: f32 = 4.0;
const SPLASH_FRAMES: usize = 4;
const SPLASH_SECS: f32 = 0.09;
const SKY_Z: f32 = 300_000.0;

#[derive(Resource, Default)]
pub struct Weather {
    pub sky: Sky,
    pub shown: Sky,
    pub amount: f32,
    roof: f32,
    wait: f32,
    known: bool,
}

impl Weather {
    pub fn strength(&self) -> f32 {
        self.amount * (1.0 - self.roof)
    }

    pub fn rain_volume(&self) -> f32 {
        if self.shown == Sky::Rain { self.amount * (1.0 - self.roof * 0.65) } else { 0.0 }
    }
}

pub fn drift(amount: f32, shown: Sky, sky: Sky, dt: f32) -> (f32, Sky) {
    if shown == sky {
        let to = if sky == Sky::Clear { 0.0 } else { 1.0 };
        return (amount + (to - amount).clamp(-dt / FADE_SECS, dt / FADE_SECS), shown);
    }
    let left = amount - dt / FADE_SECS;
    if left <= 0.0 { (0.0, sky) } else { (left, shown) }
}

pub fn change_line(from: Sky, to: Sky) -> Option<&'static str> {
    match (from, to) {
        (a, b) if a == b => None,
        (_, Sky::Rain) => Some("Começou a chover: a horta se rega sozinha e os peixes mordem mais rápido"),
        (_, Sky::Snow) => Some("Começou a nevar"),
        (Sky::Rain, Sky::Clear) => Some("A chuva passou"),
        (_, Sky::Clear) => Some("A neve parou"),
    }
}

fn read_sky(time: Res<Time>, me: Res<PlayerTransform>, net: Res<Net>, reveal: Res<crate::housing::Reveal>, mut w: ResMut<Weather>) {
    let dt = time.delta_secs();
    w.wait -= dt;
    if w.wait <= 0.0 && net.address.is_some() {
        w.wait = 1.0;
        let (x, y) = local_to_server(me.translation.truncate());
        let (q, r) = idlecore_core::grid::global_to_tile(x, y);
        let now = forced().unwrap_or_else(|| weather::at(q, r, crate::time_ext::now_unix_secs()));
        if w.known {
            if let Some(line) = change_line(w.sky, now) {
                let _ = net.sender().send(NetEvent::Notice(line.to_string()));
            }
        } else {
            (w.known, w.shown, w.amount) = (true, now, if now == Sky::Clear { 0.0 } else { 1.0 });
        }
        w.sky = now;
    }
    (w.amount, w.shown) = drift(w.amount, w.shown, w.sky, dt);
    let under = reveal.room.as_ref().is_some_and(|r| r.sealed);
    let step = dt / ROOF_FADE_SECS;
    w.roof = (w.roof + if under { step } else { -step }).clamp(0.0, 1.0);
}

fn forced() -> Option<Sky> {
    #[cfg(not(target_arch = "wasm32"))]
    return match std::env::var("IDLEBOT_SKY").as_deref() {
        Ok("rain") => Some(Sky::Rain),
        Ok("snow") => Some(Sky::Snow),
        Ok("clear") => Some(Sky::Clear),
        _ => None,
    };
    #[cfg(target_arch = "wasm32")]
    None
}

struct Dice(u32);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 12) as usize % n
    }
}

fn dot(px: &mut [u8], w: usize, x: usize, y: usize, c: [u8; 4]) {
    let i = (y * w + x) * 4;
    px[i..i + 4].copy_from_slice(&c);
}

pub fn rain_pixels(seed: u32, drops: usize) -> Vec<u8> {
    let (mut px, mut d) = (vec![0; SIDE * SIDE * 4], Dice(seed));
    for _ in 0..drops {
        let (x, y, len) = (d.below(SIDE), d.below(SIDE), 6 + d.below(6));
        for i in 0..len {
            let a = 70 + 130 * i / len;
            dot(&mut px, SIDE, (x + SIDE - i / 4) % SIDE, (y + i) % SIDE, [176, 208, 242, a as u8]);
        }
    }
    px
}

pub fn snow_pixels(seed: u32, flakes: usize) -> Vec<u8> {
    let (mut px, mut d) = (vec![0; SIDE * SIDE * 4], Dice(seed));
    for i in 0..flakes {
        let (x, y) = (d.below(SIDE), d.below(SIDE));
        let big = usize::from(i % 3 == 0);
        for (dx, dy) in [(0, 0), (big, 0), (0, big), (big, big)] {
            dot(&mut px, SIDE, (x + dx) % SIDE, (y + dy) % SIDE, [246, 250, 255, 215]);
        }
    }
    px
}

pub fn splash_pixels(seed: u32, count: usize) -> Vec<u8> {
    let w = SIDE * SPLASH_FRAMES;
    let (mut px, mut d) = (vec![0; w * SIDE * 4], Dice(seed));
    let c = [206, 228, 250, 190];
    for i in 0..count {
        let (x, y) = (4 + d.below(SIDE - 8), 4 + d.below(SIDE - 8));
        for f in 0..SPLASH_FRAMES {
            let x = f * SIDE + x;
            let marks: &[(i32, i32)] = match (f + i) % SPLASH_FRAMES {
                0 => &[(0, 0)],
                1 => &[(-1, -1), (1, -1), (0, 0)],
                2 => &[(-2, 0), (2, 0), (-1, 1), (0, 1), (1, 1), (-1, -1), (1, -1)],
                _ => &[],
            };
            for (dx, dy) in marks {
                dot(&mut px, w, (x as i32 + dx) as usize, (y as i32 + dy) as usize, c);
            }
        }
    }
    px
}

#[derive(Component, Clone, Copy)]
enum Veil {
    Dim,
    Fall { sky: Sky, speed: Vec2, alpha: f32 },
    Splash(usize),
}

fn repeating(mut img: Image) -> Image {
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, ..ImageSamplerDescriptor::nearest() });
    img
}

fn hang_veils(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut add = |px: Vec<u8>, w: usize| images.add(repeating(pixel_image(w, SIDE, px)));
    let splash = splash_pixels(77, 13);
    let frames: Vec<Handle<Image>> = (0..SPLASH_FRAMES)
        .map(|f| {
            let row = |y: usize| (y * SIDE * SPLASH_FRAMES + f * SIDE) * 4;
            add((0..SIDE).flat_map(|y| splash[row(y)..row(y) + SIDE * 4].to_vec()).collect(), SIDE)
        })
        .collect();
    let mut veils = vec![
        (Veil::Dim, Handle::default()),
        (Veil::Fall { sky: Sky::Rain, speed: Vec2::new(-14.0, -62.0), alpha: 0.75 }, add(rain_pixels(5, 34), SIDE)),
        (Veil::Fall { sky: Sky::Rain, speed: Vec2::new(-10.0, -46.0), alpha: 0.42 }, add(rain_pixels(91, 44), SIDE)),
        (Veil::Fall { sky: Sky::Snow, speed: Vec2::new(2.2, -7.5), alpha: 0.95 }, add(snow_pixels(3, 26), SIDE)),
        (Veil::Fall { sky: Sky::Snow, speed: Vec2::new(-1.4, -4.6), alpha: 0.6 }, add(snow_pixels(47, 34), SIDE)),
    ];
    veils.extend(frames.into_iter().enumerate().map(|(i, h)| (Veil::Splash(i), h)));
    for (i, (veil, image)) in veils.into_iter().enumerate() {
        commands.spawn((Name::new("sky-veil"), veil, Sprite { image, ..default() }, Transform::from_xyz(0.0, 0.0, SKY_Z + i as f32), Visibility::Hidden));
    }
}

pub fn zoom_fade(zoom: f32) -> f32 {
    ((zoom - FAR_ZOOM) / (NEAR_ZOOM - FAR_ZOOM)).clamp(0.0, 1.0)
}

pub fn window_on(cam: Vec2, view: Vec2, scroll: Vec2) -> Rect {
    let px = |u: f32| u / TILE * SIDE as f32;
    let left = (cam.x - view.x * 0.5 - scroll.x).rem_euclid(TILE);
    let top = (-(cam.y + view.y * 0.5) + scroll.y).rem_euclid(TILE);
    Rect::new(px(left), px(top), px(left + view.x), px(top + view.y))
}

fn move_veils(time: Res<Time>, w: Res<Weather>, windows: Query<&Window>, zoom: Res<crate::plugins::camera::CameraZoom>, cam: Query<&Transform, (With<Camera2d>, Without<Veil>)>, mut veils: Query<(&Veil, &mut Sprite, &mut Transform, &mut Visibility)>) {
    let (Ok(window), Some(cam)) = (windows.single(), cam.iter().next()) else { return };
    let strength = w.strength() * zoom_fade(zoom.scale);
    let view = Vec2::new(window.width(), window.height()) / zoom.scale.max(1e-3) * 1.1;
    let at = cam.translation.truncate();
    let frame = (time.elapsed_secs() / SPLASH_SECS) as usize % SPLASH_FRAMES;
    for (veil, mut sprite, mut t, mut vis) in &mut veils {
        let alpha = strength
            * match veil {
                Veil::Dim if w.shown == Sky::Rain => 0.20,
                Veil::Dim => 0.06,
                Veil::Fall { sky, alpha, .. } if *sky == w.shown => *alpha,
                Veil::Splash(f) if w.shown == Sky::Rain && *f == frame => 0.7,
                _ => 0.0,
            };
        vis.set_if_neq(if alpha > 0.01 { Visibility::Visible } else { Visibility::Hidden });
        if alpha <= 0.01 {
            continue;
        }
        (t.translation.x, t.translation.y) = (at.x, at.y);
        t.translation.z = match veil {
            Veil::Splash(_) => 100_500.0,
            Veil::Dim => 199_000.0,
            Veil::Fall { alpha, .. } => 199_100.0 + alpha,
        };
        sprite.custom_size = Some(view);
        sprite.color = if matches!(veil, Veil::Dim) { Color::srgba(0.10, 0.15, 0.27, alpha) } else { Color::srgba(1.0, 1.0, 1.0, alpha) };
        let scroll = if let Veil::Fall { speed, .. } = veil { *speed * (time.elapsed_secs_wrapped()) } else { Vec2::ZERO };
        if !matches!(veil, Veil::Dim) {
            sprite.rect = Some(window_on(at, view, scroll));
        }
    }
}

const ICONS: &str = "models/UI/weather_icons.png";

#[derive(Component)]
pub struct SkyIcon;

pub fn sky_icon(assets: &AssetServer) -> impl Bundle {
    (
        SkyIcon,
        Node { width: Val::Px(16.0), height: Val::Px(16.0), margin: UiRect { left: Val::Auto, right: Val::Px(6.0), ..default() }, display: Display::None, ..default() },
        ImageNode { image: assets.load(ICONS), rect: icon_rect(Sky::Rain), ..default() },
    )
}

pub fn icon_rect(sky: Sky) -> Option<Rect> {
    let cell = match sky {
        Sky::Clear => return None,
        Sky::Rain => Vec2::new(3.0, 0.0),
        Sky::Snow => Vec2::new(3.0, 1.0),
    } * 16.0;
    Some(Rect::from_corners(cell, cell + Vec2::splat(16.0)))
}

fn show_icon(w: Res<Weather>, mut q: Query<(&mut Node, &mut ImageNode), With<SkyIcon>>) {
    for (mut n, mut i) in &mut q {
        let rect = icon_rect(w.sky);
        let want = if rect.is_some() { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
        if rect.is_some() && i.rect != rect {
            i.rect = rect;
        }
    }
}

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Weather>().add_systems(Startup, hang_veils).add_systems(Update, (read_sky, show_icon)).add_systems(PostUpdate, move_veils.before(TransformSystems::Propagate));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rain_leaves_before_snow_arrives() {
        let (mut a, mut s) = (1.0, Sky::Rain);
        for _ in 0..45 {
            (a, s) = drift(a, s, Sky::Snow, 0.1);
            assert_eq!(s, Sky::Rain);
        }
        for _ in 0..70 {
            (a, s) = drift(a, s, Sky::Snow, 0.1);
        }
        assert_eq!((a, s), (1.0, Sky::Snow));
        for _ in 0..70 {
            (a, s) = drift(a, s, Sky::Clear, 0.1);
        }
        assert_eq!((a, s), (0.0, Sky::Clear));
    }

    #[test]
    fn a_change_is_told_once_and_only_when_it_happens() {
        assert_eq!(change_line(Sky::Rain, Sky::Rain), None);
        assert!(change_line(Sky::Clear, Sky::Rain).unwrap().contains("horta"));
        assert!(change_line(Sky::Snow, Sky::Clear).unwrap().contains("neve"));
    }

    #[test]
    fn the_pattern_stays_on_the_ground_while_you_walk() {
        let view = Vec2::new(40.0, 20.0);
        let (a, b) = (window_on(Vec2::ZERO, view, Vec2::ZERO), window_on(Vec2::new(1.0, 0.0), view, Vec2::ZERO));
        let step = (b.min.x - a.min.x).rem_euclid(SIDE as f32);
        assert!((step - SIDE as f32 / TILE).abs() < 0.01);
        assert!((a.size() - b.size()).length() < 0.01);
        let fell = window_on(Vec2::ZERO, view, Vec2::new(0.0, -1.0));
        assert!((a.min.y - fell.min.y).rem_euclid(SIDE as f32) < SIDE as f32 / 2.0);
    }

    #[test]
    fn drops_flakes_and_splashes_are_sparse() {
        let filled = |p: &[u8]| p.chunks(4).filter(|c| c[3] > 0).count() as f32 / (p.len() / 4) as f32;
        for p in [rain_pixels(5, 34), snow_pixels(3, 26), splash_pixels(77, 13)] {
            let f = filled(&p);
            assert!((0.001..0.06).contains(&f), "{f}");
        }
    }

    #[test]
    fn a_roof_silences_part_of_the_rain_and_hides_it() {
        let w = Weather { sky: Sky::Rain, shown: Sky::Rain, amount: 1.0, roof: 1.0, ..default() };
        assert_eq!(w.strength(), 0.0);
        assert!(w.rain_volume() > 0.2 && w.rain_volume() < 0.5);
        assert_eq!((zoom_fade(14.0), zoom_fade(3.0)), (1.0, 0.0));
    }
}
