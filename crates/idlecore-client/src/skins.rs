use bevy::prelude::*;
use bevy::sprite::Anchor;
use std::collections::HashMap;
use std::f32::consts::TAU;
use crate::player::{ClientPlayer, Player, PlayerOrientation, PLAYER_SIZE};
use crate::plugins::player::BASE_SPEED;

pub const CHARACTERS: &[&str] = &["Alex", "Josh", "Lyria", "Manu", "Tori"];

pub const DIRECTIONS: usize = 8;
pub const PLAYER_FOOT_ANCHOR: bevy::sprite::Anchor = bevy::sprite::Anchor(Vec2::new(0.0, -0.5 + 6.0 / 32.0));
pub const IDLE_FRAMES: usize = 4;
pub const WALK_FRAMES: usize = 6;
pub const RUN_FRAMES: usize = 8;
pub const SWORD_FRAMES: usize = 10;
pub const BOW_FRAMES: usize = 7;
pub const AXE_FRAMES: usize = 6;
pub const SICKLE_FRAMES: usize = 6;
pub const PICKAXE_FRAMES: usize = 6;
pub const HOE_FRAMES: usize = 6;
pub const SHOVEL_FRAMES: usize = 5;
pub const FISTS_FRAMES: usize = 5;
pub const ATTACK_FRAME_TIME: f32 = 0.07;

pub const FRAME_W: u32 = 32;
pub const FRAME_H: u32 = 32;

fn sheet_paths(name: &str) -> [String; 13] {
    let base = format!("models/Character/Character/Pre-made/{name}/");
    [
        format!("{base}Idle.png"),
        format!("{base}Walk.png"),
        format!("{base}Run.png"),
        format!("{base}Sword.png"),
        format!("{base}Bow_and_Arrow.png"),
        format!("{base}Axe.png"),
        format!("{base}Sickle.png"),
        format!("{base}Pickaxe.png"),
        format!("{base}Hoe.png"),
        format!("{base}Shovel.png"),
        format!("{base}Throwing_items.png"),
        format!("{base}Horse/Horse_idle.png"),
        format!("{base}Horse/Horse_run.png"),
    ]
}

pub const TINY_FIGURE_HEIGHT: f32 = PLAYER_SIZE;

const WALK_FRAME_TIME: f32 = 0.12;
const SPRINT_FRAME_TIME: f32 = 0.08;
const IDLE_FRAME_TIME: f32 = 0.16;
const BREATH_PERIOD: f32 = 1.4;
const BREATH_AMP: f32 = 0.035;
const HORSE_RUN_FRAME_TIME: f32 = 0.09;
const HORSE_IDLE_FRAME_TIME: f32 = 0.4;
pub const HORSE_FRAME_W: u32 = 32;
pub const HORSE_FRAME_H: u32 = 48;
pub const HORSE_IDLE_FRAMES: usize = 2;
pub const HORSE_RUN_FRAMES: usize = 6;
pub const RUN_SPEED: f32 = BASE_SPEED * 1.6;
const MOVE_EPS: f32 = 0.5;

const ROW_DOWN: u32 = 0;
const ROW_UP: u32 = 1;
const ROW_SIDE: u32 = 2;

const DIR_SELECT: [(u32, bool); DIRECTIONS] = [
    (ROW_SIDE, true),
    (ROW_SIDE, true),
    (ROW_SIDE, true),
    (ROW_DOWN, false),
    (ROW_SIDE, false),
    (ROW_SIDE, false),
    (ROW_SIDE, false),
    (ROW_UP, false),
];

#[cfg(test)]
type Frame = [[Option<[u8; 4]>; FRAME_W as usize]; FRAME_H as usize];

type SizedFrame = Vec<Vec<Option<[u8; 4]>>>;

fn slice_frame_at(
    data: &[u8],
    w: u32,
    h: u32,
    fw: u32,
    fh: u32,
    col: u32,
    row: u32,
    flip: bool,
) -> SizedFrame {
    let mut out = vec![vec![None; fw as usize]; fh as usize];
    for fy in 0..fh {
        for fx in 0..fw {
            let sx = (col * fw + fx) as usize;
            let sy = (row * fh + fy) as usize;
            if sx >= w as usize || sy >= h as usize {
                continue;
            }
            let i = (sy * w as usize + sx) * 4;
            let alpha = data.get(i + 3).copied().unwrap_or(0);
            if alpha == 0 {
                continue;
            }
            let px = [
                data[i],
                data[i + 1],
                data[i + 2],
                alpha,
            ];
            let out_x = if flip {
                (fw - 1 - fx) as usize
            } else {
                fx as usize
            };
            out[fy as usize][out_x] = Some(px);
        }
    }
    out
}

fn frame_to_image_at(f: &SizedFrame, fw: u32, fh: u32) -> Image {
    let mut pixels = vec![0u8; (fw * fh * 4) as usize];
    for y in 0..fh as usize {
        for x in 0..fw as usize {
            if let Some(col) = f[y][x] {
                let i = (y * fw as usize + x) * 4;
                pixels[i..i + 4].copy_from_slice(&col);
            }
        }
    }
    Image::new(
        bevy::render::render_resource::Extent3d {
            width: fw,
            height: fh,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        pixels,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::default(),
    )
}

#[cfg(test)]
fn slice_frame(data: &[u8], w: u32, h: u32, col: u32, row: u32, flip: bool) -> Frame {
    slice_frame_at(data, w, h, FRAME_W, FRAME_H, col, row, flip)
        .iter()
        .map(|row| row.clone().try_into().expect("frame width stays 32"))
        .collect::<Vec<_>>()
        .try_into()
        .expect("frame height stays 32")
}

fn build_action_frames(
    images: &mut Assets<Image>,
    data: &[u8],
    w: u32,
    h: u32,
    cols: u32,
) -> Vec<Handle<Image>> {
    build_action_frames_at(images, data, w, h, FRAME_W, FRAME_H, cols)
}

fn build_action_frames_at(
    images: &mut Assets<Image>,
    data: &[u8],
    w: u32,
    h: u32,
    fw: u32,
    fh: u32,
    cols: u32,
) -> Vec<Handle<Image>> {
    let mut out = Vec::with_capacity(DIRECTIONS * cols as usize);
    for (row, flip) in DIR_SELECT {
        for col in 0..cols {
            let frame = slice_frame_at(data, w, h, fw, fh, col, row, flip);
            out.push(images.add(frame_to_image_at(&frame, fw, fh)));
        }
    }
    out
}

fn build_horse_idle_frames(
    images: &mut Assets<Image>,
    data: &[u8],
    w: u32,
    h: u32,
) -> Vec<Handle<Image>> {
    let group = |row: u32| match row {
        ROW_DOWN => 0u32,
        ROW_UP => 2u32,
        _ => 4u32,
    };
    let mut out = Vec::with_capacity(DIRECTIONS * HORSE_IDLE_FRAMES);
    for (row, flip) in DIR_SELECT {
        let base = group(row);
        for f in 0..HORSE_IDLE_FRAMES as u32 {
            let frame = slice_frame_at(
                data,
                w,
                h,
                HORSE_FRAME_W,
                HORSE_FRAME_H,
                base + f,
                0,
                flip,
            );
            out.push(images.add(frame_to_image_at(&frame, HORSE_FRAME_W, HORSE_FRAME_H)));
        }
    }
    out
}

fn build_horse_run_frames(
    images: &mut Assets<Image>,
    data: &[u8],
    w: u32,
    h: u32,
) -> Vec<Handle<Image>> {
    build_action_frames_at(
        images,
        data,
        w,
        h,
        HORSE_FRAME_W,
        HORSE_FRAME_H,
        HORSE_RUN_FRAMES as u32,
    )
}

impl IsoCharacter {
    pub fn all(&self) -> impl Iterator<Item = &Handle<Image>> {
        [
            &self.idle, &self.walk, &self.run, &self.sword, &self.bow, &self.axe, &self.sickle,
            &self.pickaxe, &self.hoe, &self.shovel, &self.fists, &self.horse_idle, &self.horse_run,
        ]
        .into_iter()
        .flatten()
    }
}

pub struct IsoCharacter {
    pub name: String,
    pub idle: Vec<Handle<Image>>,
    pub walk: Vec<Handle<Image>>,
    pub run: Vec<Handle<Image>>,
    pub sword: Vec<Handle<Image>>,
    pub bow: Vec<Handle<Image>>,
    pub axe: Vec<Handle<Image>>,
    pub sickle: Vec<Handle<Image>>,
    pub pickaxe: Vec<Handle<Image>>,
    pub hoe: Vec<Handle<Image>>,
    pub shovel: Vec<Handle<Image>>,
    pub fists: Vec<Handle<Image>>,
    pub horse_idle: Vec<Handle<Image>>,
    pub horse_run: Vec<Handle<Image>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackAnim {
    Sword,
    Bow,
    Axe,
    Sickle,
    Pickaxe,
    Hoe,
    Shovel,
    Fists,
}

impl AttackAnim {
    pub fn of_weapon(core_anim: idlecore_core::player_combat::WeaponAnim) -> Self {
        use idlecore_core::player_combat::WeaponAnim as W;
        match core_anim {
            W::Sword => AttackAnim::Sword,
            W::Bow => AttackAnim::Bow,
            W::Axe => AttackAnim::Axe,
            W::Sickle => AttackAnim::Sickle,
            W::Pickaxe => AttackAnim::Pickaxe,
            W::Hoe => AttackAnim::Hoe,
            W::Shovel => AttackAnim::Shovel,
            W::Fists => AttackAnim::Fists,
        }
    }

    pub fn frames_of(self, c: &IsoCharacter) -> &Vec<Handle<Image>> {
        match self {
            AttackAnim::Sword => &c.sword,
            AttackAnim::Bow => &c.bow,
            AttackAnim::Axe => &c.axe,
            AttackAnim::Sickle => &c.sickle,
            AttackAnim::Pickaxe => &c.pickaxe,
            AttackAnim::Hoe => &c.hoe,
            AttackAnim::Shovel => &c.shovel,
            AttackAnim::Fists => &c.fists,
        }
    }

    fn frames(self) -> usize {
        match self {
            AttackAnim::Sword => SWORD_FRAMES,
            AttackAnim::Bow => BOW_FRAMES,
            AttackAnim::Axe => AXE_FRAMES,
            AttackAnim::Sickle => SICKLE_FRAMES,
            AttackAnim::Pickaxe => PICKAXE_FRAMES,
            AttackAnim::Hoe => HOE_FRAMES,
            AttackAnim::Shovel => SHOVEL_FRAMES,
            AttackAnim::Fists => FISTS_FRAMES,
        }
    }
}

#[derive(Resource, Default)]
pub struct PlayerSkins {
    pub characters: HashMap<String, IsoCharacter>,
    pub selected: Option<String>,
    pub need_bake: bool,
    pub applied: bool,
    pub anim_time: f32,
    pub idle_frame: usize,
    pub breath_time: f32,
    pub run_frame: usize,
    pub walk_frame: usize,
    pub attack: Option<AttackAnim>,
    pub attack_time: f32,
    pub lunge_pending: bool,
    pub mount: bool,
    pub mount_time: f32,
    pub mount_frame: usize,
    pub mount_run_frame: usize,
    pub buffered_attack: Option<(f32, f64)>,
    pub armored: Option<crate::armor_look::ArmoredCharacter>,
    pub remote_armored: HashMap<(String, u32), crate::armor_look::RemoteArmor>,
}

pub fn mount_sprite_size() -> Vec2 {
    Vec2::new(TINY_FIGURE_HEIGHT, TINY_FIGURE_HEIGHT * HORSE_FRAME_H as f32 / FRAME_H as f32)
}

#[cfg(test)]
fn movement_locked(skins: &PlayerSkins) -> bool {
    skins.attack.is_some()
}

fn step_run_frame(current: usize) -> usize {
    (current + 1) % RUN_FRAMES
}

fn step_walk_frame(current: usize) -> usize {
    (current + 1) % WALK_FRAMES
}

fn step_idle_frame(current: usize) -> usize {
    (current + 1) % IDLE_FRAMES
}

fn direction_index(facing: Facing) -> usize {
    match facing {
        Facing::NorthWest => 0,
        Facing::West => 1,
        Facing::SouthWest => 2,
        Facing::South => 3,
        Facing::SouthEast => 4,
        Facing::East => 5,
        Facing::NorthEast => 6,
        Facing::North => 7,
    }
}

pub struct SkinsPlugin;

impl Plugin for SkinsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerSkins>();
        app.add_systems(Update, (
            setup_skins,
            apply_skin_to_sprite,
            crate::armor_look::bake_player_armor.after(setup_skins),
            animate_player_sprite.after(apply_skin_to_sprite).after(crate::armor_look::bake_player_armor),
            crate::armor_look::bake_remote_armor.after(setup_skins),
            animate_remote_skins.after(crate::armor_look::bake_remote_armor),
        ));
    }
}

fn setup_skins(
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
    mut skins: ResMut<PlayerSkins>,
    mut sources: Local<Option<Vec<Handle<Image>>>>,
) {
    if !skins.characters.is_empty() {
        return;
    }
    let handles: Vec<Handle<Image>> = if let Some(h) = sources.as_ref() {
        h.clone()
    } else {
        let h: Vec<Handle<Image>> = CHARACTERS
            .iter()
            .flat_map(|name| {
                sheet_paths(name).map(|p| asset_server.load::<Image>(&p))
            })
            .collect();
        *sources = Some(h.clone());
        h
    };
    if handles.iter().any(|h| images.get(h).is_none()) {
        return;
    }
    let mut map = HashMap::new();
    for (i, name) in CHARACTERS.iter().enumerate() {
        let h: &Vec<Handle<Image>> = &handles;
        let base = i * 13;
        let sheet = |idx: usize| -> (u32, u32, Vec<u8>) {
            let img = images.get(&h[base + idx]).expect(
                "attack sheet loaded",
            );
            (
                img.width(),
                img.height(),
                img.data.as_deref().unwrap_or(&[]).to_vec(),
            )
        };
        let (iw, ih, idle_data) = sheet(0);
        let (ww, wh, walk_data) = sheet(1);
        let (rw, rh, run_data) = sheet(2);
        let (sw, sh, sword_data) = sheet(3);
        let (bw, bh, bow_data) = sheet(4);
        let (xw, xh, axe_data) = sheet(5);
        let (kw, kh, sickle_data) = sheet(6);
        let (pw, ph, pickaxe_data) = sheet(7);
        let (ow, oh, hoe_data) = sheet(8);
        let (vw, vh, shovel_data) = sheet(9);
        let (fw, fh, fists_data) = sheet(10);
        let (hiw, hih, horse_idle_data) = sheet(11);
        let (hrw, hrh, horse_run_data) = sheet(12);
        let character = IsoCharacter {
            name: name.to_string(),
            idle: build_action_frames(&mut images, &idle_data, iw, ih, iw / FRAME_W),
            walk: build_action_frames(&mut images, &walk_data, ww, wh, ww / FRAME_W),
            run: build_action_frames(&mut images, &run_data, rw, rh, rw / FRAME_W),
            sword: build_action_frames(&mut images, &sword_data, sw, sh, sw / FRAME_W),
            bow: build_action_frames(&mut images, &bow_data, bw, bh, bw / FRAME_W),
            axe: build_action_frames(&mut images, &axe_data, xw, xh, xw / FRAME_W),
            sickle: build_action_frames(&mut images, &sickle_data, kw, kh, kw / FRAME_W),
            pickaxe: build_action_frames(&mut images, &pickaxe_data, pw, ph, pw / FRAME_W),
            hoe: build_action_frames(&mut images, &hoe_data, ow, oh, ow / FRAME_W),
            shovel: build_action_frames(&mut images, &shovel_data, vw, vh, vw / FRAME_W),
            fists: build_action_frames(&mut images, &fists_data, fw, fh, fw / FRAME_W),
            horse_idle: build_horse_idle_frames(&mut images, &horse_idle_data, hiw, hih),
            horse_run: build_horse_run_frames(&mut images, &horse_run_data, hrw, hrh),
        };
        map.insert(name.to_string(), character);
    }
    skins.characters = map;
    skins.selected = Some(CHARACTERS[0].to_string());
    skins.need_bake = true;
    info!("Pre-made skins sliced for {CHARACTERS:?}");
}

fn apply_skin_to_sprite(
    mut skins: ResMut<PlayerSkins>,
    mut player_query: Query<(&mut Sprite, &mut Anchor), With<Player>>,
) {
    if !skins.need_bake {
        return;
    }
    let Some(name) = skins.selected.clone() else {
        return;
    };
    let Some(character) = skins.characters.get(&name) else {
        return;
    };
    let start = character.idle[3 * IDLE_FRAMES].clone();
    let Ok((mut sprite, mut anchor)) = player_query.single_mut() else {
        return;
    };
    sprite.image = start;
    sprite.flip_x = false;
    sprite.custom_size = Some(if skins.mount {
        mount_sprite_size()
    } else {
        Vec2::splat(TINY_FIGURE_HEIGHT)
    });
    *anchor = PLAYER_FOOT_ANCHOR;
    skins.anim_time = 0.0;
    skins.idle_frame = 0;
    skins.run_frame = 0;
    skins.walk_frame = 0;
    skins.attack = None;
    skins.attack_time = 0.0;
    skins.need_bake = false;
    skins.applied = true;
    info!("Skin applied to sprite: {name}");
}

fn animate_player_sprite(
    time: Res<Time>,
    orientation: Res<PlayerOrientation>,
    fx: Res<crate::net::td::TdFx>,
    mut skins: ResMut<PlayerSkins>,
    mut player_query: Query<(&mut Sprite, &mut Transform, &ClientPlayer), With<Player>>,
) {
    let Ok((mut sprite, mut transform, player)) = player_query.single_mut() else {
        return;
    };
    if fx.hurt_flash > 0.0 {
        let k = (fx.hurt_flash / 0.45).clamp(0.0, 1.0);
        sprite.color = Color::srgb(1.0, 1.0 - 0.65 * k, 1.0 - 0.65 * k);
    } else if sprite.color != Color::WHITE {
        sprite.color = Color::WHITE;
    }
    let d = direction_index(Facing::from_angle(orientation.facing_angle));
    let speed = player.velocity.length();

    let mounted = matches!(
        player.owned_vehicle,
        Some(idlecore_core::Vehicle::Bicycle)
    );
    if skins.mount != mounted {
        skins.mount = mounted;
        skins.anim_time = 0.0;
        skins.mount_time = 0.0;
        skins.mount_frame = 0;
        skins.mount_run_frame = 0;
        skins.idle_frame = 0;
        skins.run_frame = 0;
        skins.walk_frame = 0;
        sprite.custom_size = Some(if mounted {
            mount_sprite_size()
        } else {
            Vec2::splat(TINY_FIGURE_HEIGHT)
        });
    }

    let Some(name) = skins.selected.clone() else {
        return;
    };
    let armored = skins.armored.as_ref().filter(|a| a.name == name).map(|a| &a.character);
    let Some(character) = armored.or_else(|| skins.characters.get(&name)) else {
        return;
    };

    if skins.mount {
        let run_frames: Vec<Handle<Image>> =
            character.horse_run[d * HORSE_RUN_FRAMES..(d + 1) * HORSE_RUN_FRAMES].to_vec();
        let idle_frames: Vec<Handle<Image>> =
            character.horse_idle[d * HORSE_IDLE_FRAMES..(d + 1) * HORSE_IDLE_FRAMES].to_vec();
        if skins.attack.is_some() {
            let anim = skins.attack.unwrap_or(AttackAnim::Sword);
            let t = skins.attack_time + time.delta_secs();
            if (t / ATTACK_FRAME_TIME) as usize >= anim.frames() {
                skins.attack = None;
                skins.attack_time = 0.0;
            } else {
                skins.attack_time = t;
            }
            let target = idle_frames[0].clone();
            if sprite.image != target {
                sprite.image = target;
            }
            transform.scale = Vec3::ONE;
            transform.rotation = Quat::IDENTITY;
            return;
        }
        if speed > MOVE_EPS {
            let mut t = skins.mount_time + time.delta_secs();
            while t >= HORSE_RUN_FRAME_TIME {
                t -= HORSE_RUN_FRAME_TIME;
                skins.mount_run_frame = (skins.mount_run_frame + 1) % HORSE_RUN_FRAMES;
            }
            skins.mount_time = t;
            let target = run_frames[skins.mount_run_frame].clone();
            if sprite.image != target {
                sprite.image = target;
            }
        } else {
            let mut t = skins.mount_time + time.delta_secs();
            while t >= HORSE_IDLE_FRAME_TIME {
                t -= HORSE_IDLE_FRAME_TIME;
                skins.mount_frame = (skins.mount_frame + 1) % HORSE_IDLE_FRAMES;
            }
            skins.mount_time = t;
            let target = idle_frames[skins.mount_frame].clone();
            if sprite.image != target {
                sprite.image = target;
            }
        }
        transform.scale = Vec3::ONE;
        transform.rotation = Quat::IDENTITY;
        return;
    }

    let idle_frames: Vec<Handle<Image>> =
        character.idle[d * IDLE_FRAMES..(d + 1) * IDLE_FRAMES].to_vec();
    let walk_frames: Vec<Handle<Image>> =
        character.walk[d * WALK_FRAMES..(d + 1) * WALK_FRAMES].to_vec();
    let run_frames: Vec<Handle<Image>> =
        character.run[d * RUN_FRAMES..(d + 1) * RUN_FRAMES].to_vec();

    if skins.attack.is_some() {
        let anim = skins.attack.unwrap_or(AttackAnim::Sword);
        let frame_count = anim.frames();
        let within = {
            let attack = match anim {
                AttackAnim::Sword => &character.sword,
                AttackAnim::Bow => &character.bow,
                AttackAnim::Axe => &character.axe,
                AttackAnim::Sickle => &character.sickle,
                AttackAnim::Pickaxe => &character.pickaxe,
                AttackAnim::Hoe => &character.hoe,
                AttackAnim::Shovel => &character.shovel,
                AttackAnim::Fists => &character.fists,
            };
            attack.len() / DIRECTIONS
        };
        let t = skins.attack_time + time.delta_secs();
        let idx = (t / ATTACK_FRAME_TIME) as usize;
        if idx >= within {
            skins.attack = None;
        } else {
            let base = d * frame_count;
            let idx = idx.min(frame_count - 1);
            let target = {
                let attack = match anim {
                    AttackAnim::Sword => &character.sword,
                    AttackAnim::Bow => &character.bow,
                    AttackAnim::Axe => &character.axe,
                    AttackAnim::Sickle => &character.sickle,
                    AttackAnim::Pickaxe => &character.pickaxe,
                    AttackAnim::Hoe => &character.hoe,
                    AttackAnim::Shovel => &character.shovel,
                    AttackAnim::Fists => &character.fists,
                };
                attack[base + idx].clone()
            };
            skins.attack_time = t;
            if sprite.image != target {
                sprite.image = target;
            }
            transform.scale = Vec3::ONE;
            transform.rotation = Quat::IDENTITY;
            return;
        }
    }

    if speed > MOVE_EPS {
        if speed > RUN_SPEED {
            skins.anim_time += time.delta_secs();
            while skins.anim_time >= SPRINT_FRAME_TIME {
                skins.anim_time -= SPRINT_FRAME_TIME;
                skins.run_frame = step_run_frame(skins.run_frame);
            }
            skins.idle_frame = 0;
            skins.walk_frame = 0;
            let frame = if speed > BASE_SPEED * 3.0 { 3 } else { skins.run_frame };
            let target = run_frames[frame].clone();
            if sprite.image != target {
                sprite.image = target;
            }
        } else {
            skins.anim_time += time.delta_secs();
            while skins.anim_time >= WALK_FRAME_TIME {
                skins.anim_time -= WALK_FRAME_TIME;
                skins.walk_frame = step_walk_frame(skins.walk_frame);
            }
            skins.idle_frame = 0;
            skins.run_frame = 0;
            let target = walk_frames[skins.walk_frame].clone();
            if sprite.image != target {
                sprite.image = target;
            }
        }
    } else {
        skins.anim_time += time.delta_secs();
        while skins.anim_time >= IDLE_FRAME_TIME {
            skins.anim_time -= IDLE_FRAME_TIME;
            skins.idle_frame = step_idle_frame(skins.idle_frame);
        }
        skins.run_frame = 0;
        skins.walk_frame = 0;
        let target = idle_frames[skins.idle_frame].clone();
        if sprite.image != target {
            sprite.image = target;
        }
        skins.breath_time = (skins.breath_time + time.delta_secs()) % BREATH_PERIOD;
        let b = (skins.breath_time / BREATH_PERIOD * TAU).sin();
        transform.scale = Vec3::new(1.0 - BREATH_AMP * 0.5 * b, 1.0 + BREATH_AMP * b, 1.0);
        transform.rotation = Quat::IDENTITY;
        return;
    }
    transform.scale = Vec3::ONE;
    transform.rotation = Quat::IDENTITY;
}

pub(crate) fn cycle_skin_dir(skins: &mut PlayerSkins, dir: i32) -> Option<String> {    let cur = skins
        .selected
        .as_deref()
        .and_then(|n| CHARACTERS.iter().position(|c| c == &n));
    let idx = match cur {
        Some(i) => (i as i32 + dir).rem_euclid(CHARACTERS.len() as i32) as usize,
        None => 0,
    };
    let name = CHARACTERS[idx].to_string();
    if skins.selected.as_deref() != Some(name.as_str()) {
        skins.selected = Some(name.clone());
        skins.need_bake = true;
        skins.applied = false;
    }
    Some(name)
}

pub(crate) fn set_skin_by_name(skins: &mut PlayerSkins, name: &str) -> bool {
    if !CHARACTERS.contains(&name) {
        return false;
    }
    if skins.selected.as_deref() != Some(name) {
        skins.selected = Some(name.to_string());
        skins.need_bake = true;
        skins.applied = false;
        return true;
    }
    if !skins.applied {
        skins.need_bake = true;
    }
    false
}

pub fn start_attack(skins: &mut PlayerSkins, anim: AttackAnim) {
    if skins.attack != Some(anim) || skins.attack_time != 0.0 {
        skins.attack = Some(anim);
        skins.attack_time = 0.0;
        skins.lunge_pending = true;
    }
}

pub const LUNGE_IMPULSE: f32 = 6.0;

pub fn consume_lunge(skins: &mut PlayerSkins) -> bool {
    if skins.lunge_pending {
        skins.lunge_pending = false;
        return true;
    }
    false
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Facing {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

impl Facing {
    fn from_angle(angle: f32) -> Self {
        let a = angle.rem_euclid(TAU);
        let octant = ((a + std::f32::consts::FRAC_PI_8) / std::f32::consts::FRAC_PI_4) as usize % 8;
        [Facing::East, Facing::NorthEast, Facing::North, Facing::NorthWest,
         Facing::West, Facing::SouthWest, Facing::South, Facing::SouthEast][octant]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, PI};

    fn synthetic_sheet(cols: u32) -> (Vec<u8>, u32, u32) {
        let w = cols * FRAME_W;
        let h = 3 * FRAME_H;
        let mut data = vec![0u8; (w * h * 4) as usize];
        for row in 0..3u32 {
            for col in 0..cols {
                let tag = (row * 100 + col) as u8;
                for fy in 0..FRAME_H {
                    for fx in 0..FRAME_W {
                        let sx = col * FRAME_W + fx;
                        let sy = row * FRAME_H + fy;
                        let i = ((sy * w + sx) * 4) as usize;
                        data[i] = tag;
                        data[i + 1] = tag;
                        data[i + 2] = tag;
                        data[i + 3] = 255;
                    }
                }
            }
        }
        (data, w, h)
    }

    fn tag_of(f: &Frame) -> u8 {
        for y in 0..FRAME_H as usize {
            for x in 0..FRAME_W as usize {
                if let Some(c) = f[y][x] {
                    return c[0];
                }
            }
        }
        0
    }

    #[test]
    fn facing_from_angle_maps_eight_ways() {
        assert_eq!(Facing::from_angle(0.0), Facing::East);
        assert_eq!(Facing::from_angle(FRAC_PI_8 + 0.01), Facing::NorthEast);
        assert_eq!(Facing::from_angle(FRAC_PI_2), Facing::North);
        assert_eq!(Facing::from_angle(3.0 * FRAC_PI_8 + 0.01), Facing::North);
        assert_eq!(Facing::from_angle(5.0 * FRAC_PI_8 + 0.01), Facing::NorthWest);
        assert_eq!(Facing::from_angle(7.0 * FRAC_PI_8 + 0.01), Facing::West);
        assert_eq!(Facing::from_angle(PI), Facing::West);
        assert_eq!(Facing::from_angle(-PI + 0.01), Facing::West);
        assert_eq!(Facing::from_angle(9.0 * FRAC_PI_8 + 0.01), Facing::SouthWest);
        assert_eq!(Facing::from_angle(13.0 * FRAC_PI_8 - 0.01), Facing::South);
        assert_eq!(Facing::from_angle(-FRAC_PI_2), Facing::South);
        assert_eq!(Facing::from_angle(15.0 * FRAC_PI_8 - 0.01), Facing::SouthEast);
        assert_eq!(Facing::from_angle(-FRAC_PI_4), Facing::SouthEast);
        assert_eq!(Facing::from_angle(-FRAC_PI_8), Facing::East);
        assert_eq!(Facing::from_angle(TAU - 0.1), Facing::East);
        assert_eq!(Facing::from_angle(-TAU), Facing::East);
    }

    #[test]
    fn direction_index_matches_sheet_numbering() {
        assert_eq!(direction_index(Facing::NorthWest), 0);
        assert_eq!(direction_index(Facing::West), 1);
        assert_eq!(direction_index(Facing::SouthWest), 2);
        assert_eq!(direction_index(Facing::South), 3);
        assert_eq!(direction_index(Facing::SouthEast), 4);
        assert_eq!(direction_index(Facing::East), 5);
        assert_eq!(direction_index(Facing::NorthEast), 6);
        assert_eq!(direction_index(Facing::North), 7);
    }

    #[test]
    fn run_frame_wraps_at_eight() {
        assert_eq!(step_run_frame(0), 1);
        assert_eq!(step_run_frame(7), 0);
    }

    #[test]
    fn movement_locks_while_a_swing_plays() {
        let mut skins = PlayerSkins::default();
        assert!(!movement_locked(&skins));
        skins.attack = Some(AttackAnim::Sword);
        assert!(movement_locked(&skins));
        skins.attack = None;
        assert!(!movement_locked(&skins));
    }

    #[test]
    fn mount_frame_is_taller_not_wider_than_the_character() {
        let size = mount_sprite_size();
        assert_eq!(size.x, TINY_FIGURE_HEIGHT);
        assert_eq!(size.y, TINY_FIGURE_HEIGHT * 1.5);
    }

    #[test]
    fn idle_frame_wraps_at_four() {
        assert_eq!(step_idle_frame(0), 1);
        assert_eq!(step_idle_frame(3), 0);
    }

    #[test]
    fn slice_reads_the_right_row_and_column() {
        let (data, w, h) = synthetic_sheet(4);
        let f = slice_frame(&data, w, h, 3, ROW_SIDE, false);
        assert_eq!(tag_of(&f), 203);
        let f = slice_frame(&data, w, h, 0, ROW_DOWN, false);
        assert_eq!(tag_of(&f), 0);
    }

    #[test]
    fn slice_mirrors_horizontally() {
        let (data, w, h) = synthetic_sheet(4);
        let mut tag_left = vec![0u8; (FRAME_W * FRAME_H * 4) as usize];
        for y in 0..FRAME_H as usize {
            for x in 0..(FRAME_W as usize / 2) {
                let i = (y * FRAME_W as usize + x) * 4;
                tag_left[i] = 90;
                tag_left[i + 1] = 90;
                tag_left[i + 2] = 90;
                tag_left[i + 3] = 255;
            }
        }
        let plain = slice_frame(&tag_left, FRAME_W, FRAME_H, 0, 0, false);
        let mir = slice_frame(&tag_left, FRAME_W, FRAME_H, 0, 0, true);
        assert!(plain[0][0].is_some());
        assert!(plain[0][FRAME_W as usize - 1].is_none());
        assert!(mir[0][0].is_none());
        assert!(mir[0][FRAME_W as usize - 1].is_some());
    }

    #[test]
    fn direction_picks_the_correct_view_row() {
        let (data, w, h) = synthetic_sheet(6);
        let e = slice_frame(&data, w, h, 0, ROW_SIDE, false);
        let w_ = slice_frame(&data, w, h, 0, ROW_SIDE, true);
        for y in 0..FRAME_H as usize {
            for x in 0..FRAME_W as usize {
                assert_eq!(e[y][x], w_[y][FRAME_W as usize - 1 - x]);
            }
        }
    }
}

#[derive(Component)]
pub struct RemoteSkin {
    pub character: String,
    pub facing: f32,
    pub frame: usize,
    pub time: f32,
    pub last: Vec2,
    pub moving: f32,
    pub applied: bool,
    pub look: u32,
    pub attack: Option<(AttackAnim, f32)>,
    pub attack_mark: u64,
    pub dead: bool,
}

impl RemoteSkin {
    pub fn for_player(address: &str, avatar: &str) -> Self {
        let character = CHARACTERS
            .iter()
            .find(|c| avatar.to_lowercase().contains(&c.to_lowercase()))
            .map(|c| c.to_string())
            .unwrap_or_else(|| {
                let h = address.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
                CHARACTERS[h as usize % CHARACTERS.len()].to_string()
            });
        Self { character, facing: -std::f32::consts::FRAC_PI_2, frame: 0, time: 0.0, last: Vec2::NAN, moving: 0.0, applied: false, look: 0, attack: None, attack_mark: 0, dead: false }
    }
}

pub fn animate_remote_skins(
    time: Res<Time>,
    skins: Res<PlayerSkins>,
    mut q: Query<(&mut Transform, &mut Sprite, &mut Anchor, &mut RemoteSkin)>,
) {
    let dt = time.delta_secs();
    for (mut t, mut sprite, mut anchor, mut rs) in &mut q {
        let Some(ch) = skins.characters.get(&rs.character) else { continue };
        if !rs.applied {
            sprite.custom_size = Some(Vec2::splat(TINY_FIGURE_HEIGHT));
            sprite.color = Color::WHITE;
            *anchor = PLAYER_FOOT_ANCHOR;
            rs.applied = true;
        }
        let pos = t.translation.truncate();
        let step = if rs.last.is_nan() { Vec2::ZERO } else { pos - rs.last };
        rs.last = pos;
        if step.length() > 0.001 {
            rs.facing = step.y.atan2(step.x);
            rs.moving = 0.15;
        } else {
            rs.moving = (rs.moving - dt).max(0.0);
        }
        let d = direction_index(Facing::from_angle(rs.facing));
        let dead_tint = Color::srgba(0.55, 0.55, 0.6, 0.55);
        if rs.dead {
            if sprite.color != dead_tint {
                sprite.color = dead_tint;
            }
            t.rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
            continue;
        }
        if sprite.color == dead_tint {
            sprite.color = Color::WHITE;
            t.rotation = Quat::IDENTITY;
        }
        if let Some((anim, at)) = rs.attack {
            let frames = anim.frames_of(ch);
            let per_dir = frames.len() / DIRECTIONS;
            let at = at + dt;
            let idx = (at / ATTACK_FRAME_TIME) as usize;
            if per_dir == 0 || idx >= per_dir {
                rs.attack = None;
            } else {
                rs.attack = Some((anim, at));
                if let Some(h) = frames.get(d * per_dir + idx) {
                    if sprite.image != *h {
                        sprite.image = h.clone();
                    }
                }
                continue;
            }
        }
        rs.time += dt;
        let armored = skins.remote_armored.get(&(rs.character.clone(), rs.look)).filter(|_| rs.look != 0);
        let (frames, count, ft) = if rs.moving > 0.0 {
            (armored.map(|a| &a.walk).unwrap_or(&ch.walk), WALK_FRAMES, WALK_FRAME_TIME)
        } else {
            (armored.map(|a| &a.idle).unwrap_or(&ch.idle), IDLE_FRAMES, IDLE_FRAME_TIME)
        };
        if rs.time >= ft {
            rs.time = 0.0;
            rs.frame = (rs.frame + 1) % count;
        }
        let f = rs.frame % count;
        if let Some(h) = frames.get(d * count + f) {
            if sprite.image != *h {
                sprite.image = h.clone();
            }
        }
    }
}
