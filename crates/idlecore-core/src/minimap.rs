use crate::grid::TileCoord;
use crate::terrain::TerrainType;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZoomLevel {
    Local,
    Mid,
    Global,
}

impl ZoomLevel {
    pub fn radius(&self) -> i32 {
        match self {
            ZoomLevel::Local => 5,
            ZoomLevel::Mid => 20,
            ZoomLevel::Global => 64,
        }
    }

    pub fn scale(&self) -> f32 {
        match self {
            ZoomLevel::Local => 1.0,
            ZoomLevel::Mid => 0.5,
            ZoomLevel::Global => 0.25,
        }
    }

    pub fn zoom_in(&self) -> Option<ZoomLevel> {
        match self {
            ZoomLevel::Local => Some(ZoomLevel::Mid),
            ZoomLevel::Mid => Some(ZoomLevel::Global),
            ZoomLevel::Global => None,
        }
    }

    pub fn zoom_out(&self) -> Option<ZoomLevel> {
        match self {
            ZoomLevel::Local => None,
            ZoomLevel::Mid => Some(ZoomLevel::Local),
            ZoomLevel::Global => Some(ZoomLevel::Mid),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinimapChunk {
    pub center: TileCoord,
    pub texture: Option<MinimapTexture>,
    pub generated: bool,
    pub dirty: bool,
    pub tiles: Vec<crate::world::WorldTile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinimapTexture {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl MinimapChunk {
    pub fn new(center: TileCoord) -> Self {
        Self {
            center,
            texture: None,
            generated: false,
            dirty: false,
            tiles: Vec::new(),
        }
    }

    pub fn new_with_tiles(center: TileCoord, tiles: Vec<crate::world::WorldTile>) -> Self {
        Self {
            center,
            texture: None,
            generated: false,
            dirty: false,
            tiles,
        }
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn mark_clean(&mut self) {
        self.dirty = false;
        self.generated = true;
    }

    pub fn generate_texture(&mut self) {
        if self.tiles.is_empty() {
            return;
        }

        let min_x = self.tiles.iter().map(|t| t.center_x).fold(f32::INFINITY, f32::min);
        let max_x = self.tiles.iter().map(|t| t.center_x).fold(f32::NEG_INFINITY, f32::max);
        let min_y = self.tiles.iter().map(|t| t.center_y).fold(f32::INFINITY, f32::min);
        let max_y = self.tiles.iter().map(|t| t.center_y).fold(f32::NEG_INFINITY, f32::max);

        let width = (max_x - min_x) as u32 + 1;
        let height = (max_y - min_y) as u32 + 1;

        let size = (width * height * 4) as usize;
        let mut data = vec![0u8; size];

        for tile in &self.tiles {
            let color = tile.terrain.minimap_color();
            let x = (tile.center_x - min_x) as usize;
            let y = (tile.center_y - min_y) as usize;

            if x < width as usize && y < height as usize {
                let idx = (y * width as usize + x) * 4;
                data[idx] = (color[0] * 255.0) as u8;
                data[idx + 1] = (color[1] * 255.0) as u8;
                data[idx + 2] = (color[2] * 255.0) as u8;
                data[idx + 3] = 255;
            }
        }

        self.texture = Some(MinimapTexture { width, height, data });
        self.generated = true;
        self.dirty = false;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectMarker {
    pub hex: TileCoord,
    pub object_type: ObjectType,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectType {
    Player,
    OtherPlayer,
    Vehicle,
    Building,
    Resource,
}

impl ObjectType {
    pub fn color(&self) -> (f32, f32, f32) {
        match self {
            ObjectType::Player => (0.0, 0.0, 1.0),
            ObjectType::OtherPlayer => (0.0, 1.0, 0.0),
            ObjectType::Vehicle => (1.0, 1.0, 0.0),
            ObjectType::Building => (0.5, 0.5, 0.5),
            ObjectType::Resource => (1.0, 0.0, 1.0),
        }
    }
}

pub fn terrain_color(terrain: &TerrainType) -> (f32, f32, f32) {
    let [r, g, b] = terrain.minimap_color();
    (r, g, b)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Minimap {
    pub zoom: ZoomLevel,
    pub center: TileCoord,
    pub viewport_hexes: Vec<TileCoord>,
    pub objects: Vec<ObjectMarker>,
}

impl Minimap {
    pub fn new(center: TileCoord) -> Self {
        let viewport = Self::generate_viewport(&center, ZoomLevel::Local.radius());
        Self {
            zoom: ZoomLevel::Local,
            center,
            viewport_hexes: viewport,
            objects: Vec::new(),
        }
    }

    fn generate_viewport(center: &TileCoord, radius: i32) -> Vec<TileCoord> {
        let mut hexes = Vec::new();
        for dq in -radius..=radius {
            for dr in -radius..=radius {
                let hex = TileCoord::new(center.x + dq, center.y + dr);
                if hex.distance(center) <= radius {
                    hexes.push(hex);
                }
            }
        }
        hexes
    }

    pub fn zoom_in(&mut self) {
        if let Some(new_zoom) = self.zoom.zoom_in() {
            self.zoom = new_zoom;
            self.viewport_hexes = Self::generate_viewport(&self.center, self.zoom.radius());
        }
    }

    pub fn zoom_out(&mut self) {
        if let Some(new_zoom) = self.zoom.zoom_out() {
            self.zoom = new_zoom;
            self.viewport_hexes = Self::generate_viewport(&self.center, self.zoom.radius());
        }
    }

    pub fn add_object(&mut self, marker: ObjectMarker) {
        self.objects.push(marker);
    }

    pub fn remove_object(&mut self, hex: &TileCoord) -> bool {
        let len_before = self.objects.len();
        self.objects.retain(|m| &m.hex != hex);
        self.objects.len() < len_before
    }

    pub fn viewport_objects(&self) -> Vec<&ObjectMarker> {
        self.objects
            .iter()
            .filter(|m| self.viewport_hexes.contains(&m.hex))
            .collect()
    }
}

pub fn hex_to_minimap_pixel(hex: &TileCoord, scale: f32, offset_x: f32, offset_y: f32) -> (f32, f32) {
    let q = hex.x as f32;
    let r = hex.y as f32;
    let sqrt3 = 1.7320508075688772_f32;
    let x = scale * (q * 1.5) + offset_x;
    let y = scale * (r * sqrt3 * 1.5) + offset_y;
    (x, y)
}

pub fn draw_hex_outline(hex: &TileCoord, scale: f32, offset_x: f32, offset_y: f32) -> (f32, f32) {
    hex_to_minimap_pixel(hex, scale, offset_x, offset_y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zoom_level_radii() {
        assert_eq!(ZoomLevel::Local.radius(), 5);
        assert_eq!(ZoomLevel::Mid.radius(), 20);
        assert_eq!(ZoomLevel::Global.radius(), 64);
    }

    #[test]
    fn test_zoom_in_cycle() {
        assert_eq!(ZoomLevel::Local.zoom_in(), Some(ZoomLevel::Mid));
        assert_eq!(ZoomLevel::Mid.zoom_in(), Some(ZoomLevel::Global));
        assert_eq!(ZoomLevel::Global.zoom_in(), None);
    }

    #[test]
    fn test_zoom_out_cycle() {
        assert_eq!(ZoomLevel::Global.zoom_out(), Some(ZoomLevel::Mid));
        assert_eq!(ZoomLevel::Mid.zoom_out(), Some(ZoomLevel::Local));
        assert_eq!(ZoomLevel::Local.zoom_out(), None);
    }

    #[test]
    fn test_minimap_new() {
        let center = TileCoord::new(0, 0);
        let minimap = Minimap::new(center);
        assert_eq!(minimap.zoom, ZoomLevel::Local);
        assert_eq!(minimap.center, center);
        assert!(!minimap.viewport_hexes.is_empty());
    }

    #[test]
    fn test_minimap_zoom_in() {
        let mut minimap = Minimap::new(TileCoord::new(0, 0));
        minimap.zoom_in();
        assert_eq!(minimap.zoom, ZoomLevel::Mid);
    }

    #[test]
    fn test_minimap_zoom_out() {
        let mut minimap = Minimap::new(TileCoord::new(0, 0));
        minimap.zoom_in();
        minimap.zoom_out();
        assert_eq!(minimap.zoom, ZoomLevel::Local);
    }

    #[test]
    fn test_object_marker_colors() {
        assert_eq!(ObjectType::Player.color(), (0.0, 0.0, 1.0));
        assert_eq!(ObjectType::OtherPlayer.color(), (0.0, 1.0, 0.0));
        assert_eq!(ObjectType::Vehicle.color(), (1.0, 1.0, 0.0));
    }

    #[test]
    fn test_terrain_colors() {
        assert_eq!(terrain_color(&TerrainType::Grass), (0.496, 0.792, 0.322));
        assert_eq!(terrain_color(&TerrainType::Water), (0.255, 0.404, 0.882));
    }

    #[test]
    fn test_hex_to_minimap_pixel() {
        let hex = TileCoord::new(1, 0);
        let (x, y) = hex_to_minimap_pixel(&hex, 1.0, 0.0, 0.0);
        assert!((x - 1.5).abs() < 0.001);
        assert!((y - 0.0).abs() < 0.001);
    }

    #[test]
    fn test_minimap_add_remove_object() {
        let mut minimap = Minimap::new(TileCoord::new(0, 0));
        let marker = ObjectMarker {
            hex: TileCoord::new(1, 0),
            object_type: ObjectType::Player,
            label: None,
        };
        minimap.add_object(marker);
        assert_eq!(minimap.objects.len(), 1);
        minimap.remove_object(&TileCoord::new(1, 0));
        assert_eq!(minimap.objects.len(), 0);
    }

    #[test]
    fn test_minimap_viewport_objects() {
        let mut minimap = Minimap::new(TileCoord::new(0, 0));
        minimap.add_object(ObjectMarker { hex: TileCoord::new(1, 0), object_type: ObjectType::Player, label: None });
        minimap.add_object(ObjectMarker { hex: TileCoord::new(100, 100), object_type: ObjectType::Player, label: None });
        let viewport_objs = minimap.viewport_objects();
        assert_eq!(viewport_objs.len(), 1);
    }

    #[test]
    fn test_minimap_chunk_generation() {
        use crate::grid::TileCoord as HC;
        use crate::terrain::TerrainType;
        let center = TileCoord::new(0, 0);
        let mut chunk = MinimapChunk::new(center);
        assert!(!chunk.generated);
        assert!(chunk.texture.is_none());

        let tile = crate::world::WorldTile::new(
            HC::new(0, 0),
            0u64,
            TerrainType::Grass,
            0.5,
            crate::world::Vegetation::None,
        );
        chunk.tiles.push(tile);
        chunk.generate_texture();
        assert!(chunk.generated);
        assert!(chunk.texture.is_some());
        let texture = chunk.texture.unwrap();
        assert!(texture.width > 0);
        assert!(texture.height > 0);
        assert_eq!(texture.data.len(), (texture.width * texture.height * 4) as usize);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisionConfig {
    pub vision_radius: f32,
    pub border_softness: f32,
    pub fog_color: [u8; 4],
}

impl Default for VisionConfig {
    fn default() -> Self {
        Self {
            vision_radius: 1500.0,
            border_softness: 300.0,
            fog_color: [10, 12, 16, 220],
        }
    }
}

impl VisionConfig {
    pub fn render_radius(&self) -> f32 {
        self.vision_radius + self.border_softness
    }

    pub fn is_visible(&self, world_pos: (f32, f32), player_pos: (f32, f32)) -> bool {
        let dx = world_pos.0 - player_pos.0;
        let dy = world_pos.1 - player_pos.1;
        dx * dx + dy * dy <= self.vision_radius * self.vision_radius
    }

    pub fn is_renderable(&self, world_pos: (f32, f32), player_pos: (f32, f32)) -> bool {
        let dx = world_pos.0 - player_pos.0;
        let dy = world_pos.1 - player_pos.1;
        dx * dx + dy * dy <= self.render_radius() * self.render_radius()
    }

    pub fn distance_to_alpha(&self, dist_sq: f32) -> f32 {
        let vision_sq = self.vision_radius * self.vision_radius;
        let render_sq = self.render_radius() * self.render_radius();

        if dist_sq <= vision_sq {
            1.0
        } else if dist_sq <= render_sq {
            let t = (dist_sq - vision_sq) / (render_sq - vision_sq);
            1.0 - t * 0.6
        } else {
            0.0
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RotationMode {
    #[default]
    NorthUp,
    PlayerUp,
}

impl RotationMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::NorthUp => Self::PlayerUp,
            Self::PlayerUp => Self::NorthUp,
        }
    }

    pub fn map_rotation(self, facing_angle: f32) -> f32 {
        match self {
            Self::NorthUp => 0.0,
            Self::PlayerUp => std::f32::consts::FRAC_PI_2 - facing_angle,
        }
    }

    pub fn marker_rotation(self, facing_angle: f32) -> f32 {
        match self {
            Self::NorthUp => std::f32::consts::FRAC_PI_2 - facing_angle,
            Self::PlayerUp => 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinimapWaypoint {
    pub hex: TileCoord,
    pub position: (f32, f32),
    pub label: Option<String>,
}

impl MinimapWaypoint {
    pub fn new(world_pos: (f32, f32)) -> Self {
        use crate::grid::world_pos_to_tile;
        use crate::world::HEX_SIZE;
        let (q, r) = world_pos_to_tile(world_pos.0, world_pos.1, HEX_SIZE);
        let hex = TileCoord::new(q, r);
        Self {
            hex,
            position: world_pos,
            label: None,
        }
    }
}

pub fn world_to_map_pixel(
    world_pos: (f32, f32),
    player_pos: (f32, f32),
    pixel_scale: f32,
    mm_center: f32,
    rotation: f32,
) -> (f32, f32) {
    let dx = (world_pos.0 - player_pos.0) * pixel_scale;
    let dy = (world_pos.1 - player_pos.1) * pixel_scale;

    if rotation.abs() > 1e-6 {
        let cos = rotation.cos();
        let sin = rotation.sin();
        (
            mm_center + dx * cos - dy * sin,
            mm_center - (dx * sin + dy * cos),
        )
    } else {
        (mm_center + dx, mm_center - dy)
    }
}

pub fn map_pixel_to_world(
    pixel: (f32, f32),
    player_pos: (f32, f32),
    pixel_scale: f32,
    mm_center: f32,
    rotation: f32,
) -> (f32, f32) {
    let px = pixel.0 - mm_center;
    let py = mm_center - pixel.1;

    if rotation.abs() > 1e-6 {
        let cos = rotation.cos();
        let sin = rotation.sin();
        let wx = px * cos + py * sin;
        let wy = -px * sin + py * cos;
        (player_pos.0 + wx / pixel_scale, player_pos.1 + wy / pixel_scale)
    } else {
        (
            player_pos.0 + px / pixel_scale,
            player_pos.1 + py / pixel_scale,
        )
    }
}

#[cfg(test)]
mod fov_tests {
    use super::*;

    #[test]
    fn test_vision_config_defaults() {
        let cfg = VisionConfig::default();
        assert_eq!(cfg.vision_radius, 1500.0);
        assert_eq!(cfg.border_softness, 300.0);
        assert_eq!(cfg.render_radius(), 1800.0);
    }

    #[test]
    fn test_is_visible_within_radius() {
        let cfg = VisionConfig::default();
        assert!(cfg.is_visible((0.0, 0.0), (0.0, 0.0)));
        assert!(cfg.is_visible((1000.0, 0.0), (0.0, 0.0)));
        assert!(cfg.is_visible((1500.0, 0.0), (0.0, 0.0)));
    }

    #[test]
    fn test_is_visible_outside_radius() {
        let cfg = VisionConfig::default();
        assert!(!cfg.is_visible((2000.0, 0.0), (0.0, 0.0)));
        assert!(!cfg.is_visible((1800.0, 0.0), (0.0, 0.0)));
    }

    #[test]
    fn test_is_renderable_includes_border() {
        let cfg = VisionConfig::default();
        assert!(cfg.is_renderable((1000.0, 0.0), (0.0, 0.0)));
        assert!(cfg.is_renderable((1600.0, 0.0), (0.0, 0.0)));
        assert!(!cfg.is_renderable((2000.0, 0.0), (0.0, 0.0)));
    }

    #[test]
    fn test_distance_to_alpha_full() {
        let cfg = VisionConfig::default();
        let alpha = cfg.distance_to_alpha(500_000.0);
        assert!((alpha - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_distance_to_alpha_diminished() {
        let cfg = VisionConfig::default();
        let vision_sq = 1500.0 * 1500.0;
        let render_sq = 1800.0 * 1800.0;
        let dist_sq = vision_sq + (render_sq - vision_sq) * 0.5;
        let alpha = cfg.distance_to_alpha(dist_sq);
        assert!(alpha > 0.4 && alpha < 1.0);
    }

    #[test]
    fn test_distance_to_alpha_zero_outside_render() {
        let cfg = VisionConfig::default();
        let alpha = cfg.distance_to_alpha(2000.0 * 2000.0);
        assert!((alpha - 0.0).abs() < 0.001);
    }

    #[test]
    fn test_rotation_mode_toggle() {
        let mode = RotationMode::NorthUp;
        assert_eq!(mode.toggle(), RotationMode::PlayerUp);
        assert_eq!(mode.toggle().toggle(), RotationMode::NorthUp);
    }

    #[test]
    fn test_rotation_mode_map_rotation_north_up() {
        let mode = RotationMode::NorthUp;
        let facing = 0.0;
        assert!((mode.map_rotation(facing) - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_rotation_mode_map_rotation_player_up() {
        let mode = RotationMode::PlayerUp;
        let facing = 0.0;
        let expected = std::f32::consts::FRAC_PI_2;
        let result = mode.map_rotation(facing);
        assert!((result - expected).abs() < 1e-6);
    }

    #[test]
    fn test_rotation_mode_marker_north_up() {
        let mode = RotationMode::NorthUp;
        let facing = 0.0;
        let result = mode.marker_rotation(facing);
        assert!((result - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }

    #[test]
    fn test_rotation_mode_marker_player_up() {
        let mode = RotationMode::PlayerUp;
        let facing = 1.5;
        let result = mode.marker_rotation(facing);
        assert!(result.abs() < 1e-6);
    }

    #[test]
    fn test_world_to_pixel_north_is_up() {
        let (sx, sy) = world_to_map_pixel((0.0, 100.0), (0.0, 0.0), 0.5, 100.0, 0.0);
        assert!((sx - 100.0).abs() < 1e-4);
        assert!(sy < 100.0, "north must render above the player");
    }

    #[test]
    fn test_world_pixel_round_trip_with_and_without_rotation() {
        let player = (12.0, -34.0);
        for rotation in [0.0f32, 1.1f32, -2.4f32] {
            for (wx, wy) in [(0.0, 0.0), (55.0, 77.0), (-120.0, 33.0), (200.0, -400.0)] {
                let (sx, sy) = world_to_map_pixel((wx, wy), player, 0.75, 120.0, rotation);
                let (rx, ry) = map_pixel_to_world((sx, sy), player, 0.75, 120.0, rotation);
                assert!(
                    (rx - wx).abs() < 1e-3 && (ry - wy).abs() < 1e-3,
                    "round trip failed at rotation {rotation}: ({wx},{wy}) -> ({rx},{ry})"
                );
            }
        }
    }

    #[test]
    fn test_rotation_mode_map_rotation_north_up_zero() {
        let mode = RotationMode::NorthUp;
        assert!((mode.map_rotation(0.0) - 0.0).abs() < 1e-6);
        assert!((mode.map_rotation(1.5) - 0.0).abs() < 1e-6);
        assert!((mode.map_rotation(-2.3) - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_world_to_map_pixel_no_rotation() {
        let (px, py) = world_to_map_pixel((100.0, 200.0), (100.0, 200.0), 0.1, 100.0, 0.0);
        assert!((px - 100.0).abs() < 0.01);
        assert!((py - 100.0).abs() < 0.01);
    }

    #[test]
    fn test_world_to_map_pixel_offset() {
        let (px, py) = world_to_map_pixel((1000.0, 0.0), (0.0, 0.0), 0.1, 100.0, 0.0);
        assert!((px - 200.0).abs() < 0.01);
        assert!((py - 100.0).abs() < 0.01);
    }

    #[test]
    fn test_map_pixel_to_world_roundtrip() {
        let player_pos = (500.0, 300.0);
        let world_pos = (1000.0, 700.0);

        let (px, py) = world_to_map_pixel(world_pos, player_pos, 0.1, 100.0, 0.0);
        let (wx, wy) = map_pixel_to_world((px, py), player_pos, 0.1, 100.0, 0.0);

        assert!((wx - world_pos.0).abs() < 0.01);
        assert!((wy - world_pos.1).abs() < 0.01);
    }

    #[test]
    fn test_map_pixel_to_world_roundtrip_with_rotation() {
        let player_pos = (0.0, 0.0);
        let world_pos = (500.0, 200.0);
        let rotation = 0.5;

        let (px, py) = world_to_map_pixel(world_pos, player_pos, 0.1, 100.0, rotation);
        let (wx, wy) = map_pixel_to_world((px, py), player_pos, 0.1, 100.0, rotation);

        assert!((wx - world_pos.0).abs() < 0.01, "x: {} vs {}", wx, world_pos.0);
        assert!((wy - world_pos.1).abs() < 0.01, "y: {} vs {}", wy, world_pos.1);
    }

    #[test]
    fn test_waypoint_creation() {
        let wp = MinimapWaypoint::new((150.0, 300.0));
        assert_eq!(wp.position, (150.0, 300.0));
        assert!(wp.label.is_none());
    }
}

    #[test]
    fn map_pixel_world_roundtrip() {
        let world = (123.5, -45.25);
        let panel = (320.0, 240.0);
        for rot in [0.0, 0.7, -1.2, std::f32::consts::PI] {
            for zoom in [1.0, 2.5, 10.0] {
                let px = world_to_map_pixel(world, panel, zoom, 200.0, rot);
                let back = map_pixel_to_world(px, panel, zoom, 200.0, rot);
                assert!(
                    (back.0 - world.0).abs() < 1e-2 && (back.1 - world.1).abs() < 1e-2,
                    "rot={rot} zoom={zoom} gave {back:?}"
                );
            }
        }
    }
