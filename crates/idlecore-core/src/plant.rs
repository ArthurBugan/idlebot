use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
pub enum PlantType {
    Wheat,
    Corn,
    Tree,
    RareHerb,
}

impl std::fmt::Display for PlantType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlantType::Wheat => write!(f, "Wheat"),
            PlantType::Corn => write!(f, "Corn"),
            PlantType::Tree => write!(f, "Tree"),
            PlantType::RareHerb => write!(f, "RareHerb"),
        }
    }
}

pub struct PlantGrowthConfig {
    pub type_name: &'static str,
    pub growth_time_seconds: u64,
    pub xp_reward: u64,
    pub gold_reward: u64,
}

pub const PLANT_CONFIGS: &[PlantGrowthConfig] = &[
    PlantGrowthConfig {
        type_name: "Wheat",
        growth_time_seconds: 3600,
        xp_reward: 5,
        gold_reward: 15,
    },
    PlantGrowthConfig {
        type_name: "Corn",
        growth_time_seconds: 5400,
        xp_reward: 8,
        gold_reward: 25,
    },
    PlantGrowthConfig {
        type_name: "Tree",
        growth_time_seconds: 21600,
        xp_reward: 30,
        gold_reward: 80,
    },
    PlantGrowthConfig {
        type_name: "RareHerb",
        growth_time_seconds: 43200,
        xp_reward: 60,
        gold_reward: 200,
    },
];

impl PlantType {
    pub fn index(&self) -> usize {
        match self {
            PlantType::Wheat => 0,
            PlantType::Corn => 1,
            PlantType::Tree => 2,
            PlantType::RareHerb => 3,
        }
    }

    pub fn config(&self) -> &'static PlantGrowthConfig {
        &PLANT_CONFIGS[self.index()]
    }

    pub fn plant_type_name(&self) -> &'static str {
        self.config().type_name
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Plant {
    pub plant_type: PlantType,
    pub planted_at: u64,
    pub growth_time_seconds: u64,
}

impl Plant {
    pub fn new(plant_type: PlantType) -> Self {
        let config = plant_type.config();
        Self {
            plant_type,
            planted_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("SystemTime after UNIX_EPOCH")
                .as_secs(),
            growth_time_seconds: config.growth_time_seconds,
        }
    }

    pub fn is_mature(&self, now: u64) -> bool {
        now >= self.planted_at + self.growth_time_seconds
    }

    pub fn time_to_maturity(&self, now: u64) -> u64 {
        let target = self.planted_at + self.growth_time_seconds;
        if now >= target { 0 } else { target - now }
    }

    pub fn plant_type_name(&self) -> &'static str {
        self.plant_type.config().type_name
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlantStage {
    Planted,
    Growing,
    Ready,
}

#[derive(Debug, Clone)]
pub struct HexTileState {
    pub hex_id: u64,
    pub terrain: String,
    pub is_polluted: bool,
    pub plant: Option<Plant>,
    pub eco_rating: u32,
}

impl HexTileState {
    pub fn new(hex_id: u64, terrain: String, _owner_address: &str) -> Self {
        let is_polluted = terrain == "Polluted";
        let eco_rating = if terrain == "Forest" || terrain == "Grass" { 50 } else { 20 };
        Self {
            hex_id,
            terrain,
            is_polluted,
            plant: None,
            eco_rating,
        }
    }

    pub fn is_empty(&self) -> bool {
        !self.plant.is_some() && !self.is_polluted
    }

    pub fn plant_seed(&mut self, plant_type: PlantType) {
        self.is_polluted = false;
        self.eco_rating = (self.eco_rating + 10).min(100);
        self.plant = Some(Plant::new(plant_type));
    }

    pub fn is_polluted(&self) -> bool {
        self.is_polluted
    }
}

pub struct PlantTracker {
    pub plant: Plant,
}

impl PlantTracker {
    pub fn new(plant_type: PlantType, _planted_at: u64) -> Self {
        Self {
            plant: Plant::new(plant_type),
        }
    }

    pub fn check_growth(&mut self, now: u64) -> bool {
        let prev_stage = self.plant.plant_type;
        let was_mature = self.plant.is_mature(now);
        if !was_mature {
            self.plant.plant_type = match self.plant.plant_type {
                PlantType::Wheat => PlantType::Wheat,
                PlantType::Corn => PlantType::Corn,
                PlantType::Tree => PlantType::Tree,
                PlantType::RareHerb => PlantType::RareHerb,
            };
            self.plant.plant_type = prev_stage;
        }
        was_mature
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PlantActionResult {
    Success {
        message: String,
        xp: u64,
        gold: i64,
    },
    Failed {
        reason: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn test_plant_new() {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        let plant = Plant::new(PlantType::Wheat);
        assert_eq!(plant.plant_type, PlantType::Wheat);
        assert_eq!(plant.growth_time_seconds, 3600);
        assert!(plant.planted_at <= now);
        assert!(!plant.is_mature(now));
        assert!(plant.is_mature(now + 3600));
    }

    #[test]
    fn test_plant_maturity_past_grow_time() {
        let planted_at = 1000;
        let plant = Plant {
            plant_type: PlantType::Wheat,
            planted_at: 1000,
            growth_time_seconds: 3600,
        };
        assert!(!plant.is_mature(1000));
        assert!(!plant.is_mature(1001));
        assert!(!plant.is_mature(4599));
        assert!(plant.is_mature(4600));
        assert!(plant.is_mature(4601));
    }

    #[test]
    fn test_plant_time_to_maturity() {
        let planted_at = 1000;
        let plant = Plant {
            plant_type: PlantType::Wheat,
            planted_at: 1000,
            growth_time_seconds: 3600,
        };
        assert_eq!(plant.time_to_maturity(1000), 3600);
        assert_eq!(plant.time_to_maturity(1800), 2800);
        assert_eq!(plant.time_to_maturity(3600), 1000);
        assert_eq!(plant.time_to_maturity(4600), 0);
        assert_eq!(plant.time_to_maturity(5000), 0);
    }

    #[test]
    fn test_plant_display() {
        assert_eq!(format!("{}", PlantType::Wheat), "Wheat");
        assert_eq!(format!("{}", PlantType::Corn), "Corn");
        assert_eq!(format!("{}", PlantType::Tree), "Tree");
        assert_eq!(format!("{}", PlantType::RareHerb), "RareHerb");
    }

    #[test]
    fn test_plant_type_index() {
        assert_eq!(PlantType::Wheat.index(), 0);
        assert_eq!(PlantType::Corn.index(), 1);
        assert_eq!(PlantType::Tree.index(), 2);
        assert_eq!(PlantType::RareHerb.index(), 3);
    }

    #[test]
    fn test_plant_type_config() {
        assert_eq!(PlantType::Wheat.config().type_name, "Wheat");
        assert_eq!(PlantType::Wheat.config().growth_time_seconds, 3600);
        assert_eq!(PlantType::Wheat.config().xp_reward, 5);
        assert_eq!(PlantType::Wheat.config().gold_reward, 15);
    }

    #[test]
    fn test_plant_tracker() {
        let tracker = PlantTracker::new(PlantType::Wheat, 1000);
        assert_eq!(tracker.plant.plant_type, PlantType::Wheat);
        assert!(!tracker.plant.is_mature(1500));
    }

    #[test]
    fn test_hex_tile_state() {
        let mut tile = HexTileState::new(0, "Grass".into(), "0x1234");
        assert!(tile.is_empty());
        assert!(!tile.is_polluted());

        tile.plant = Some(Plant::new(PlantType::Wheat));
        assert!(!tile.is_empty());

        tile.plant = None;
        assert!(tile.is_empty());
    }

    #[test]
    fn test_hex_tile_state_polluted() {
        let mut tile = HexTileState::new(1, "Polluted".into(), "0x1234");
        assert!(tile.is_polluted());
        assert!(!tile.is_empty());
    }

    #[test]
    fn test_plant_serialize_deserialize() {
        let plant = Plant::new(PlantType::Wheat);
        let serialized = serde_json::to_string(&plant).unwrap();
        let deserialized: Plant = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized.plant_type, plant.plant_type);
        assert_eq!(deserialized.growth_time_seconds, plant.growth_time_seconds);
    }

    #[test]
    fn test_plant_all_types_grow_time() {
        assert_eq!(PlantType::Wheat.config().growth_time_seconds, 3600);
        assert_eq!(PlantType::Corn.config().growth_time_seconds, 5400);
        assert_eq!(PlantType::Tree.config().growth_time_seconds, 21600);
        assert_eq!(PlantType::RareHerb.config().growth_time_seconds, 43200);
    }
}
