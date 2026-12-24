use bevy::prelude::*;
use bevy::sprite::Anchor;
use std::collections::HashMap;
use std::f32::consts::TAU;
use crate::player::{ClientPlayer, Player, PlayerOrientation, PLAYER_SIZE};
use crate::plugins::player::BASE_SPEED;

mod frames;
mod action;
mod animate;
mod remote;
pub mod portrait;
#[cfg(test)]
mod asset_paths;
use frames::*;
pub use action::*;
pub use animate::*;
pub use remote::*;
#[cfg(test)]
pub use asset_paths::*;

pub const CHARACTERS: &[&str] = &idlecore_core::social::HEROES;

pub const DIRECTIONS: usize = 8;
pub const PLAYER_FOOT_ANCHOR: bevy::sprite::Anchor = bevy::sprite::Anchor(Vec2::new(0.0, -0.5 + 6.0 / 32.0));
pub const IDLE_FRAMES: usize = 4;
pub const WALK_FRAMES: usize = 6;
pub const RUN_FRAMES: usize = 8;
pub const ATTACK_FRAME_TIME: f32 = 0.07;

pub const FRAME_W: u32 = 32;
pub const FRAME_H: u32 = 32;

pub const ACTION_SHEETS: usize = 11;
pub const SWIM_SHEET: usize = 10;
pub const SWIM_FRAMES: usize = 4;
pub const SWIM_ANCHOR: bevy::sprite::Anchor = bevy::sprite::Anchor(Vec2::new(0.0, -0.5 + 12.0 / 32.0));
pub const SHEETS_PER_CHARACTER: usize = 13 + ACTION_SHEETS;
pub const BIG_FRAME: u32 = 64;
pub const BIG_FOOT_ANCHOR: bevy::sprite::Anchor = bevy::sprite::Anchor(Vec2::new(0.0, -0.5 + 22.0 / 64.0));

fn action_paths(name: &str) -> [String; ACTION_SHEETS] {
    let base = format!("models/Character/Character/Pre-made/{name}/");
    let (watering, hurt, dead, heal, learn, pickup, wait, caught, missed) = match name {
        "Josh" => ("Watering", "Damage", "Dead", "Magic/Healer", "Magic/Magic_Water", "Pick_Up_Itens/Pick_Up_Itens", "Fishing/Wait_Idle", "Fishing/Captured_Fish", "Fishing/Captured_No_Fish"),
        "Lyria" => ("watering", "damage", "dead", "Magic/healer", "Magic/water", "Pick_up_itens/Pick_up", "Fishing/idle_wait", "Fishing/Captured_fish", "Fishing/Captured_no_fish"),
        "Manu" => ("Watering", "Damage", "Dead", "Magic/Healer", "Magic/Water", "Pick_Up_Itens/Pick_Up", "Fishing/Wait_Idle", "Fishing/Captured_Fish", "Fishing/Captured_no_Fish"),
        "Tori" => ("Watering", "Damage", "Dead", "Magic/Healer", "Magic/Water", "Pick_Up_Itens/pick_up", "Fishing/Wait_Idle", "Fishing/Captured_Fish", "Fishing/Captured_no_Fish"),
        _ => ("Watering", "Damage", "Dead", "Magic/Healer", "Magic/Water", "Pick_Up_itens/pick_up", "Fishing/Wait_Idle", "Fishing/Captured_Fish", "Fishing/Captured_no_Fish"),
    };
    let swim = if name == "Lyria" { "Swim/swim" } else { "Swim/Swim" };
    [watering, pickup, heal, learn, hurt, dead, "Fishing/Casting", wait, caught, missed, swim].map(|f| format!("{base}{f}.png"))
}

fn sheet_paths(name: &str) -> [String; 13] {
    let base = format!("models/Character/Character/Pre-made/{name}/");
    let (idle, run) = match name {
        "Lyria" => ("horse/horse_idle", "horse/horse_run"),
        "Josh" => ("Horse/Horse_Idle", "Horse/Horse_Run"),
        "Manu" => ("Horse/Horse_Idle", "Horse/Horse_Run"),
        _ => ("Horse/Horse_idle", "Horse/Horse_run"),
    };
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
        format!("{base}{idle}.png"),
        format!("{base}{run}.png"),
    ]
}

pub const TINY_FIGURE_HEIGHT: f32 = PLAYER_SIZE;

const WALK_FRAME_TIME: f32 = 0.12;
const SPRINT_FRAME_TIME: f32 = 0.08;
const IDLE_FRAME_TIME: f32 = 0.16;
const BREATH_PERIOD: f32 = 1.4;
const BREATH_AMP: f32 = 0.035;
const STROKE_FRAME_TIME: f32 = 0.17;
const TREAD_FRAME_TIME: f32 = 0.55;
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

impl IsoCharacter {
    pub fn all(&self) -> impl Iterator<Item = &Handle<Image>> {
        [
            &self.idle, &self.walk, &self.run, &self.sword, &self.bow, &self.axe, &self.sickle,
            &self.pickaxe, &self.hoe, &self.shovel, &self.fists, &self.horse_idle, &self.horse_run,
        ]
        .into_iter()
        .chain(self.actions.iter())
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
    pub actions: [Vec<Handle<Image>>; ACTION_SHEETS],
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
    Watering,
    PickUp,
    Heal,
    Learn,
    Hurt,
    Dead,
    Cast,
    FishWait,
    Caught,
    Missed,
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
    pub swim_time: f32,
    pub swim_frame: usize,
    pub attack: Option<AttackAnim>,
    pub attack_time: f32,
    pub attack_span: f32,
    pub pose: Option<AttackAnim>,
    pub pose_time: f32,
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

pub fn swim_step(time: f32, frame: usize, dt: f32, speed: f32) -> (f32, usize) {
    let (each, count) = if speed <= MOVE_EPS { (TREAD_FRAME_TIME, 2) } else if speed > BASE_SPEED { (STROKE_FRAME_TIME * 0.6, SWIM_FRAMES) } else { (STROKE_FRAME_TIME, SWIM_FRAMES) };
    let t = time + dt;
    if t >= each { (0.0, (frame + 1) % count) } else { (t, frame % count) }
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
            portrait::animate.after(setup_skins),
            apply_skin_to_sprite,
            crate::armor_look::bake_player_armor.after(setup_skins),
            animate_player_sprite.after(apply_skin_to_sprite).after(crate::armor_look::bake_player_armor),
            crate::armor_look::bake_remote_armor.after(setup_skins),
            animate_remote_skins.after(crate::armor_look::bake_remote_armor),
        ));
    }
}
