use bevy::prelude::*;

#[derive(Component)]
pub struct Player;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurrentHex {
    pub x: i32,
    pub y: i32,
}

#[derive(Component)]
pub struct ClientPlayer {
    pub position: Vec3,
    pub velocity: Vec2,
    pub current_hex: Option<CurrentHex>,
    pub gold: u64,
    pub xp: u64,
    pub level: u32,
    pub eco_points: u64,
    pub owned_vehicle: Option<idlecore_core::Vehicle>,
    pub swimming: bool,
    pub avatar: String,
    pub position_restored: bool,
    pub last_action_seen: u64,
    pub action_cd_until_utc: u64,
    pub hp: u32,
    pub weapon: u8,
    pub weapons_owned: u16,
    pub attack_cd_until_utc: u64,
    pub dash_cd_until_utc: u64,
    pub dash_until_utc: u64,
    pub hostile_until_utc: u64,
    pub death_until_utc: u64,
    pub grace_until_utc: u64,
    pub rested_until_utc: u64,
    pub poisoned_until_utc: u64,
    pub move_lock_until_ms: u64,
    pub dodge_until_ms: u64,
    pub attack_cd_until_ms: u64,
    pub dash_burst_secs: f64,
    pub dash_dir: Vec2,
    pub combo_step: u8,
    pub combo_until_ms: u64,
    pub special_cd_until_ms: u64,
    pub dodge_cd_until_ms: u64,
    pub empowered_until_ms: u64,
    pub shove_dir: Vec2,
    pub shove_until: f64,
    pub gear_dmg: u32,
    pub gear_def: u32,
    pub gear_hp: u32,
    pub gear_crit: u32,
}

impl ClientPlayer {
    pub fn weapon_def(&self) -> &'static idlecore_core::player_combat::Weapon {
        idlecore_core::player_combat::weapon(self.weapon).unwrap_or_else(|| {
            &idlecore_core::player_combat::weapons()[0]
        })
    }

    pub fn dashing(&self, unix_now: f64) -> bool {
        self.dash_burst_secs > unix_now
    }
}

#[derive(Resource, Default)]
pub struct PlayerTransform {
    pub translation: Vec3,
}

#[derive(Resource, Default)]
pub struct PlayerOrientation {
    pub facing_angle: f32,
}

pub const PLAYER_SIZE: f32 = 5.5;
