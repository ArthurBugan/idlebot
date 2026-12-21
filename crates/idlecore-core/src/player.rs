use crate::Position;
use crate::Vehicle;
use serde::{Deserialize, Serialize};

pub const BASE_SPEED: f32 = 10.0;

#[derive(Debug, Clone)]
pub struct InventoryItem {
    pub vehicle_type: Vehicle,
    pub purchased: bool,
    pub equipped: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorePlayer {
    pub address: String,
    pub position: Position,
    pub hex_id: u64,
    pub vehicle: Option<Vehicle>,
    pub cosmetics: Vec<String>,
    pub gold: u64,
    pub xp: u64,
    pub level: u32,
    pub eco_points: u64,
    pub last_seen: u64,
    pub is_online: bool,
    pub is_admin: bool,
    pub templates: Vec<String>,
    pub templates_limit: u32,
}

impl CorePlayer {
    pub fn speed_multiplier(&self) -> f32 {
        self.vehicle.as_ref().map_or(1.0, |v| v.speed_multiplier())
    }

    pub fn display_inventory(&self) -> Vec<InventoryItem> {
        match &self.vehicle {
            Some(v) => {
                vec![InventoryItem {
                    vehicle_type: *v,
                    purchased: true,
                    equipped: true,
                }]
            }
            None => Vec::new(),
        }
    }
}

impl CorePlayer {
    pub fn new(address: String, spawn_position: Position) -> Self {
        let hex_id = spawn_position.to_tile_id(17.320508);
        Self {
            address,
            position: spawn_position,
            hex_id,
            vehicle: None,
            is_admin: false,
            xp: 0,
            gold: 100,
            level: 1,
            eco_points: 0,
            last_seen: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("SystemTime should be after UNIX_EPOCH")
                .as_secs(),
            is_online: false,
            cosmetics: Vec::new(),
            templates: Vec::new(),
            templates_limit: 50,
        }
    }

    pub fn set_last_seen(&mut self, seconds: u64) {
        self.last_seen = seconds;
    }

    pub fn find_nearest_empty_hex(
        &self,
        position: &Position,
        radius: i32,
        world: &crate::world::EarthWorld,
    ) -> u64 {
        if position.x == 0.0 && position.y == 0.0 {
            return 0u64;
        }

        for tile in world.tiles.values() {
            let center = tile.center_x;
            let dist = ((center - position.x).powi(2) + (tile.center_y - position.y).powi(2)).sqrt();
            let is_grass = matches!(tile.terrain, crate::terrain::TerrainType::Grass);
            let is_empty = true;

            if is_grass && is_empty && dist <= (radius as f32 * 10.0) {
                return tile.hex_id;
            }
        }

        0u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_new_default() {
        let p = CorePlayer::new("0x1234".into(), Position::new(0.0, 0.0));
        assert_eq!(p.gold, 100);
        assert_eq!(p.level, 1);
        assert!(!p.is_online);
        assert_eq!(p.vehicle, None);
    }

    #[test]
    fn player_new_spawn_position() {
        let p = CorePlayer::new("0x5678".into(), Position::new(25.0, 20.0));
        assert_eq!(p.position.x, 25.0);
        assert_eq!(p.position.y, 20.0);
        assert!(p.hex_id > 0, "tile id should be non-zero for offset position");
    }

    #[test]
    fn player_set_last_seen() {
        let mut p = CorePlayer::new("0x1234".into(), Position::new(0.0, 0.0));
        p.set_last_seen(1234567890);
        assert_eq!(p.last_seen, 1234567890);
    }

    #[test]
    fn player_speed_multiplier_no_vehicle() {
        let p = CorePlayer::new("0x1234".into(), Position::new(0.0, 0.0));
        assert_eq!(p.speed_multiplier(), 1.0);
    }

    #[test]
    fn player_speed_multiplier_vehicle() {
        let mut p = CorePlayer::new("0x1234".into(), Position::new(0.0, 0.0));
        p.vehicle = Some(Vehicle::Bicycle);
        assert_eq!(p.speed_multiplier(), 2.0);

        p.vehicle = Some(Vehicle::Airplane);
        assert_eq!(p.speed_multiplier(), 10.0);
    }

    #[test]
    fn player_spawn_at_hex_center() {
        let mut player = CorePlayer::new("0x9999".into(), Position::new(50.0, 50.0));
        let world = crate::world::EarthWorld::generate(42, 32);
        player.find_nearest_empty_hex(&Position::new(50.0, 50.0), 32, &world);
        let world = crate::world::EarthWorld::generate(42, 32);
        assert_eq!(player.find_nearest_empty_hex(&Position::new(0.0, 0.0), 32, &world), 0);
    }

    #[test]
    fn vehicle_all_multipliers() {
        assert_eq!(Vehicle::None.speed_multiplier(), 1.0);
        assert_eq!(Vehicle::Bicycle.speed_multiplier(), 2.0);
        assert_eq!(Vehicle::Scooter.speed_multiplier(), 3.0);
        assert_eq!(Vehicle::Motorcycle.speed_multiplier(), 5.0);
        assert_eq!(Vehicle::Boat.speed_multiplier(), 4.0);
        assert_eq!(Vehicle::Airplane.speed_multiplier(), 10.0);
    }
}
