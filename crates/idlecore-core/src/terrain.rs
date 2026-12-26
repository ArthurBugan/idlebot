#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize)]
pub enum TerrainType {
    #[default]
    Grass,
    Forest,
    Water,
    City,
    Desert,
    Polluted,
    Tundra,
    Taiga,
    Grassland,
    TropicalRainforest,
    Mountain,
}

impl TerrainType {
    pub fn is_walkable(&self) -> bool {
        *self != TerrainType::Water
    }

    pub fn pace(&self) -> f32 {
        match self {
            TerrainType::Mountain => 0.9,
            TerrainType::TropicalRainforest => 0.92,
            TerrainType::City => 1.08,
            _ => 1.0,
        }
    }
}
