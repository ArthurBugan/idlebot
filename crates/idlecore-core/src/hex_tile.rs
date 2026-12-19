use crate::terrain::TerrainType;

#[derive(Debug, Clone, Copy)]
pub struct HexTileData {
    pub hex_id: u64,
    pub coord: (i32, i32),
    pub center_x: f32,
    pub center_y: f32,
    pub terrain: TerrainType,
    pub eco_rating: u32,
    pub owned_by: Option<u64>,
    pub has_plant: bool,
    pub has_pollution: bool,
}

impl HexTileData {
    pub fn new(hex_id: u64, coord: (i32, i32), terrain: TerrainType) -> Self {
        let (q, r) = coord;
        let _s = -q - r;
        let hex_radius = 10.0f32;
        let sqrt3 = f32::sqrt(3.0);

        let x = hex_radius * sqrt3 * (q as f32 + r as f32 / 2.0);
        let y = hex_radius * 1.5 * r as f32;

        Self {
            hex_id,
            coord,
            center_x: x,
            center_y: y,
            terrain,
            eco_rating: terrain.eco_rating() as u32,
            owned_by: None,
            has_plant: false,
            has_pollution: false,
        }
    }

    pub fn reset(&mut self) {
        self.owned_by = None;
        self.has_plant = false;
        self.has_pollution = false;
    }

    pub fn set_plant_owner(&mut self, player_id: u64) {
        self.has_plant = true;
        self.owned_by = Some(player_id);
    }

    pub fn clear_plant(&mut self) {
        self.has_plant = false;
        self.owned_by = None;
    }

    pub fn set_polluted(&mut self) {
        self.has_pollution = true;
    }

    pub fn clean_pollution(&mut self) {
        self.has_pollution = false;
    }
}

#[derive(Debug, Clone, Copy)]
pub struct HexTileComponent {
    pub pos: [f32; 3],
    pub terrain: TerrainType,
    pub eco_rating: u32,
}

impl HexTileComponent {
    pub fn from_data(data: &HexTileData) -> Self {
        Self {
            pos: [data.center_x, data.center_y, 0.0],
            terrain: data.terrain,
            eco_rating: data.eco_rating,
        }
    }
}
