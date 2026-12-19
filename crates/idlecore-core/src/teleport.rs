use crate::economy;
use crate::grid::TileCoord;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub const TELEPORT_RANGE_HEXES: i32 = 8;

pub const TELEPORT_COOLDOWN_SECS: u64 = 60;

pub const TELEPORT_BASE_COST: u64 = 100;

#[derive(Debug, Clone, PartialEq)]
pub enum TeleportError {
    OnCooldown { remaining_secs: u64 },
    InsufficientGold { needed: u64, have: u64 },
    OutOfRange { distance: i32, max_range: i32 },
    InvalidTarget,
}

impl std::fmt::Display for TeleportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OnCooldown { remaining_secs } =>
                write!(f, "Teleport on cooldown, {}s remaining", remaining_secs),
            Self::InsufficientGold { needed, have } =>
                write!(f, "Need {}G, have {}G", needed, have),
            Self::OutOfRange { distance, max_range } =>
                write!(f, "Target {} hexes away, max range is {}", distance, max_range),
            Self::InvalidTarget => write!(f, "Invalid target hex"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TeleportTarget {
    pub hex: TileCoord,
    pub hex_id: u64,
    pub distance: i32,
    pub terrain_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeleportState {
    last_teleport_ts: u64,
}

impl TeleportState {
    pub fn new() -> Self {
        Self { last_teleport_ts: 0 }
    }

    pub fn cooldown_remaining(&self) -> u64 {
        let now = current_unix_ts();
        let elapsed = now.saturating_sub(self.last_teleport_ts);
        if elapsed >= TELEPORT_COOLDOWN_SECS { 0 } else { TELEPORT_COOLDOWN_SECS - elapsed }
    }

    pub fn can_teleport(&self) -> bool {
        self.cooldown_remaining() == 0
    }

    pub fn record_teleport(&mut self) {
        self.last_teleport_ts = current_unix_ts();
    }
}

impl Default for TeleportState {
    fn default() -> Self { Self::new() }
}

pub fn tile_distance(a: &TileCoord, b: &TileCoord) -> i32 {
    a.distance(b)
}

pub fn generate_nearby_hexes(current: &TileCoord, range: i32) -> Vec<TeleportTarget> {
    let mut targets = Vec::new();
    for dq in -range..=range {
        for dr in -range..=range {
            if dq == 0 && dr == 0 { continue; }
            let target = TileCoord::new(current.x + dq, current.y + dr);
            let dist = tile_distance(&current, &target);
            if dist <= range {
                let terrain_label = terrain_label_for(current.x + dq, current.y + dr);
                targets.push(TeleportTarget {
                    hex: target,
                    hex_id: target.to_id(),
                    distance: dist,
                    terrain_label,
                });
            }
        }
    }
    targets
}

fn terrain_label_for(q: i32, r: i32) -> String {
    let q_abs = q.abs();
    let r_abs = r.abs();
    if q_abs > 5 { "Desert".into() }
    else if r_abs > 5 { "City".into() }
    else if q_abs % 3 == 0 && r_abs % 3 == 0 { "Forest".into() }
    else if (q + r) % 5 == 0 { "Polluted".into() }
    else { "Grass".into() }
}

pub fn teleport_cost(level: u32) -> u64 {
    let base = TELEPORT_BASE_COST as f64;
    let scaled = (base * (level as f64).sqrt()) as u64;
    let cap = (level as u64).pow(2);
    scaled.min(cap)
}

pub fn get_teleport_cost_display(level: u32) -> String {
    format!("Teleport: {}G", teleport_cost(level))
}

pub fn format_teleport_cost(gold: u64) -> String {
    format!("{}G", gold)
}

pub fn calc_teleport_cost(_level: u32) -> u64 {
    teleport_cost(1)
}

pub fn get_teleport_options(
    _gs: &economy::LocalGameState,
    _player_hex: u64,
) -> Vec<TeleportTarget> {
    Vec::new()
}

pub fn execute_teleport(
    state: &mut economy::LocalGameState,
    teleport: &mut TeleportState,
    target: &TileCoord,
) -> Result<(TileCoord, u64), TeleportError> {
    if !teleport.can_teleport() {
        return Err(TeleportError::OnCooldown {
            remaining_secs: teleport.cooldown_remaining(),
        });
    }

    let current = TileCoord::from_id(state.current_hex_id);
    let dist = tile_distance(&current, target);
    if dist > TELEPORT_RANGE_HEXES {
        return Err(TeleportError::OutOfRange {
            distance: dist,
            max_range: TELEPORT_RANGE_HEXES,
        });
    }

    let cost = teleport_cost(state.level);
    if state.economy.gold < cost {
        return Err(TeleportError::InsufficientGold {
            needed: cost,
            have: state.economy.gold,
        });
    }

    economy::spend_gold(&mut state.economy, cost);
    state.current_hex_id = target.to_id();
    state.nearby_hexes.clear();

    let (px, py) = target.to_pixel(10.0);
    state.player_address.clone_from(&format!(
        "{}_{}_{}", px as i32, py as i32, target.to_id()
    ));

    teleport.record_teleport();

    Ok((*target, cost))
}

pub fn format_cost(cost: u64) -> String {
    format!("{}G", cost)
}

pub fn cooldown_remaining(state: &TeleportState) -> f32 {
    state.cooldown_remaining() as f32
}

pub fn server_teleport(
    gs: &mut economy::LocalGameState,
    teleport: &mut TeleportState,
    target: &TileCoord,
    _cost: u64,
) -> Result<TeleportEvent, TeleportError> {
    if !teleport.can_teleport() {
        return Err(TeleportError::OnCooldown {
            remaining_secs: teleport.cooldown_remaining(),
        });
    }

    let current = TileCoord::from_id(gs.current_hex_id);
    let dist = tile_distance(&current, target);
    if dist > TELEPORT_RANGE_HEXES {
        return Err(TeleportError::OutOfRange {
            distance: dist,
            max_range: TELEPORT_RANGE_HEXES,
        });
    }

    let actual_cost = teleport_cost(gs.level);
    if gs.economy.gold < actual_cost {
        return Err(TeleportError::InsufficientGold {
            needed: actual_cost,
            have: gs.economy.gold,
        });
    }

    economy::spend_gold(&mut gs.economy, actual_cost);
    gs.current_hex_id = target.to_id();
    gs.nearby_hexes.clear();
    teleport.record_teleport();

    let (px, py) = target.to_pixel(10.0);
    Ok(TeleportEvent {
        target_hex_id: target.to_id(),
        new_position_x: px,
        new_position_y: py,
        cost: actual_cost,
        distance: dist,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeleportEvent {
    pub target_hex_id: u64,
    pub new_position_x: f32,
    pub new_position_y: f32,
    pub cost: u64,
    pub distance: i32,
}

#[derive(Debug, Clone)]
pub struct TeleportAnimation {
    pub start_x: f32,
    pub start_z: f32,
    pub end_x: f32,
    pub end_z: f32,
    pub duration_secs: f32,
    pub progress: f32,
    pub active: bool,
}

impl TeleportAnimation {
    pub fn new(start_x: f32, start_z: f32, end_x: f32, end_z: f32) -> Self {
        Self {
            start_x, start_z, end_x, end_z,
            duration_secs: 0.8,
            progress: 0.0,
            active: true,
        }
    }

    pub fn tick(&mut self, delta: f32) -> bool {
        if !self.active { return false; }
        self.progress += delta / self.duration_secs;
        if self.progress >= 1.0 {
            self.progress = 1.0;
            self.active = false;
            return false;
        }
        true
    }

    pub fn current_x(&self) -> f32 {
        self.start_x + (self.end_x - self.start_x) * self.ease(self.progress)
    }

    pub fn current_z(&self) -> f32 {
        self.start_z + (self.end_z - self.start_z) * self.ease(self.progress)
    }

    fn ease(&self, t: f32) -> f32 {
        (1.0 - f32::cos(std::f32::consts::PI * t)) / 2.0
    }

    pub fn alpha(&self) -> f32 {
        if self.progress < 0.3 {
            1.0 - (self.progress / 0.3)
        } else if self.progress > 0.7 {
            (self.progress - 0.7) / 0.3
        } else {
            0.0
        }
    }
}

fn current_unix_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tile_distance_symmetric() {
        let a = TileCoord::new(3, 1);
        let b = TileCoord::new(1, 3);
        assert_eq!(tile_distance(&a, &b), tile_distance(&b, &a));
    }

    #[test]
    fn test_tile_distance_self_zero() {
        let h = TileCoord::new(5, -3);
        assert_eq!(tile_distance(&h, &h), 0);
    }

    #[test]
    fn test_tile_distance_adjacent() {
        let a = TileCoord::new(0, 0);
        let b = TileCoord::new(1, 0);
        assert_eq!(tile_distance(&a, &b), 1);
    }

    #[test]
    fn test_generate_nearby_hexes_excludes_self() {
        let center = TileCoord::new(0, 0);
        let targets = generate_nearby_hexes(&center, 2);
        for t in &targets {
            assert!(t.distance > 0, "Target at distance 0 should not be included");
        }
        for t in &targets {
            assert_ne!(t.hex, center);
        }
        assert_eq!(targets.len(), 24);
    }

    #[test]
    fn test_generate_nearby_hexes_8_range() {
        let center = TileCoord::new(0, 0);
        let targets = generate_nearby_hexes(&center, 8);
        assert_eq!(targets.len(), 288, "square minus center");
        assert!(targets.iter().all(|t| t.distance <= 8));
    }

    #[test]
    fn test_teleport_cost_scaling() {
        assert_eq!(teleport_cost(1), 1);
        assert_eq!(teleport_cost(4), 16);
        assert_eq!(teleport_cost(9), 81);
        assert_eq!(teleport_cost(100), 1000);
        assert_eq!(teleport_cost(256), 1600);
    }

    #[test]
    fn test_teleport_state_initial_can_teleport() {
        let state = TeleportState::new();
        assert!(state.can_teleport());
    }

    #[test]
    fn test_teleport_state_cooldown() {
        let mut state = TeleportState::new();
        state.record_teleport();
        let _remaining = state.cooldown_remaining();
        let _can = state.can_teleport();
    }

    #[test]
    fn test_execute_teleport_insufficient_gold() {
        let mut gs = economy::LocalGameState::new("0x0");
        gs.level = 1;
        gs.economy.gold = 0;
        let mut teleport = TeleportState::new();
        let target = TileCoord::new(1, 0);

        let result = execute_teleport(&mut gs, &mut teleport, &target);
        assert!(result.is_err());
        match result.unwrap_err() {
            TeleportError::InsufficientGold { needed, have } => {
                assert!(needed > 0);
                assert_eq!(have, 0);
            }
            _ => panic!("Expected InsufficientGold"),
        }
    }

    #[test]
    fn test_execute_teleport_out_of_range() {
        let mut gs = economy::LocalGameState::new("0x0");
        gs.economy.gold = 10_000;
        let mut teleport = TeleportState::new();
        let far = TileCoord::new(100, 100);

        let result = execute_teleport(&mut gs, &mut teleport, &far);
        assert!(result.is_err());
        match result.unwrap_err() {
            TeleportError::OutOfRange { distance, max_range } => {
                assert!(distance > TELEPORT_RANGE_HEXES);
                assert_eq!(max_range, TELEPORT_RANGE_HEXES);
            }
            _ => panic!("Expected OutOfRange"),
        }
    }

    #[test]
    fn test_execute_teleport_success() {
        let mut gs = economy::LocalGameState::new("0x0");
        gs.level = 1;
        gs.economy.gold = 10_000;
        let mut teleport = TeleportState::new();
        let target = TileCoord::new(3, -2);

        let result = execute_teleport(&mut gs, &mut teleport, &target);
        assert!(result.is_ok());
        let (new_hex, cost) = result.unwrap();
        assert_eq!(new_hex, target);
        assert!(cost > 0);
        assert!(gs.economy.gold < 10_000);
    }

    #[test]
    fn test_server_teleport_event() {
        let mut gs = economy::LocalGameState::new("0x0");
        gs.level = 1;
        gs.economy.gold = 10_000;
        let mut teleport = TeleportState::new();
        let target = TileCoord::new(2, 1);

        let result = server_teleport(&mut gs, &mut teleport, &target, 100);
        assert!(result.is_ok());
        let event = result.unwrap();
        assert_eq!(event.target_hex_id, target.to_id());
        assert!(event.cost > 0);
    }

    #[test]
    fn test_teleport_animation_ease() {
        let anim = TeleportAnimation::new(0.0, 0.0, 100.0, 0.0);
        assert!((anim.ease(0.0)).abs() < 0.001);
        assert!((anim.ease(1.0) - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_teleport_animation_interpolation() {
        let mut anim = TeleportAnimation::new(0.0, 0.0, 100.0, 0.0);
        anim.progress = 0.5;
        let x = anim.current_x();
        assert!((x - 50.0).abs() < 1.0);
    }

    #[test]
    fn test_teleport_animation_tick_done() {
        let mut anim = TeleportAnimation::new(0.0, 0.0, 100.0, 0.0);
        anim.tick(10.0);
        assert!(!anim.active);
        assert_eq!(anim.progress, 1.0);
    }

    #[test]
    fn test_teleport_animation_alpha() {
        let anim = TeleportAnimation::new(0.0, 0.0, 100.0, 0.0);
        assert!((anim.alpha() - 1.0).abs() < 0.001);
        let middle = TeleportAnimation::new(0.0, 0.0, 100.0, 0.0);
        assert!(anim.alpha() >= 0.0 && anim.alpha() <= 1.0);
    }

    #[test]
    fn test_hex_id_roundtrip_with_positions() {
        let h = TileCoord::new(5, -3);
        let id = h.to_id();
        let h2 = TileCoord::from_id(id);
        assert_eq!(h, h2);
        let (px, py) = h.to_pixel(10.0);
        assert!((px - 55.0_f32).abs() < 0.01);
        assert!((py - (-25.0_f32)).abs() < 0.01);
    }

    #[test]
    fn test_format_cost() {
        assert_eq!(format_cost(100), "100G");
        assert_eq!(format_cost(0), "0G");
    }

    #[test]
    fn test_teleport_animation_full_cycle() {
        let mut anim = TeleportAnimation::new(0.0, 0.0, 100.0, 50.0);

        assert!(anim.active);
        assert!((anim.current_x() - 0.0).abs() < 0.1);
        assert!((anim.current_z() - 0.0).abs() < 0.1);

        anim.tick(0.4);
        assert!(anim.active);
        let x = anim.current_x();
        let z = anim.current_z();
        assert!(x > 0.0 && x < 100.0);
        assert!(z > 0.0 && z < 50.0);

        anim.tick(0.5);
        assert!(!anim.active);
        assert!((anim.current_x() - 100.0).abs() < 0.1);
        assert!((anim.current_z() - 50.0).abs() < 0.1);
    }

    #[test]
    fn test_teleport_animation_alpha_bounds() {
        let mut anim = TeleportAnimation::new(0.0, 0.0, 100.0, 0.0);

        assert!((anim.alpha() - 1.0).abs() < 0.001);

        anim.tick(0.24);
        let alpha = anim.alpha();
        assert!(alpha >= 0.0 && alpha <= 1.0);

        anim.tick(0.3);
        let alpha = anim.alpha();
        assert!(alpha >= 0.0 && alpha <= 1.0);

        anim.tick(0.3);
        let alpha = anim.alpha();
        assert!(alpha >= 0.0 && alpha <= 1.0);
    }

    #[test]
    fn test_terrain_labels() {
        let targets = generate_nearby_hexes(&TileCoord::new(0, 0), 3);
        let labels: Vec<&str> = targets.iter().map(|t| t.terrain_label.as_str()).collect();
        assert!(labels.contains(&"Grass"));
        assert!(labels.contains(&"Forest"));
    }
}

#[cfg(test)]
mod cost_tests {
    use super::*;

    #[test]
    fn cost_monotonic_and_capped() {
        let mut prev = 0u64;
        for level in 1..=100 {
            let cost = teleport_cost(level);
            assert!(cost >= prev, "cost must not decrease at level {level}");
            prev = cost;
            assert!(cost <= (level as u64).pow(2), "cost capped at level²");
        }
    }

    #[test]
    fn cost_floor_of_sqrt() {
        assert_eq!(teleport_cost(25), 500);
        assert_eq!(teleport_cost(100), 1000);
    }

    #[test]
    fn cost_capped_by_level_squared_at_low_levels() {
        assert_eq!(teleport_cost(1), 1);
        assert_eq!(teleport_cost(4), 16);
    }

    #[test]
    fn cost_bookends() {
        assert_eq!(teleport_cost(100), 1000);
        assert_eq!(teleport_cost(0), 0);
    }
}
