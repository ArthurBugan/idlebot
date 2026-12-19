use crate::grid::TileCoord;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RiverNode {
    pub x: f32,
    pub y: f32,
    pub half_width: f32,
    pub flow: f32,
}

impl RiverNode {
    pub fn new(x: f32, y: f32, half_width: f32, flow: f32) -> Self {
        Self { x, y, half_width, flow }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct River {
    pub id: u64,
    pub name: Option<String>,
    pub nodes: Vec<RiverNode>,
    pub terminates_in: WaterTerminus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WaterTerminus {
    Ocean,
    Lake,
    Sea,
    AnotherRiver(u64),
}

impl River {
    pub fn new(id: u64, source: RiverNode) -> Self {
        Self {
            id,
            name: None,
            nodes: vec![source],
            terminates_in: WaterTerminus::Ocean,
        }
    }

    pub fn push(&mut self, node: RiverNode) {
        self.nodes.push(node);
    }

    pub fn length(&self) -> f32 {
        self.nodes
            .windows(2)
            .map(|w| ((w[1].x - w[0].x).powi(2) + (w[1].y - w[0].y).powi(2)).sqrt())
            .sum()
    }

    pub fn distance_to(&self, x: f32, y: f32) -> Option<f32> {
        self.nodes
            .windows(2)
            .map(|w| segment_distance(x, y, w[0].x, w[0].y, w[1].x, w[1].y))
            .reduce(f32::min)
    }

    pub fn covered_hexes(&self, hex_radius: f32, hex_pad: f32) -> Vec<TileCoord> {
        let mut set = std::collections::HashSet::new();
        for node in &self.nodes {
            let (q, r) = crate::grid::world_pos_to_tile(node.x, node.y, hex_radius);
            set.insert(TileCoord::new(q, r));
            if hex_pad > 0.0 {
                for (dq, dr) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, 1), (1, -1)] {
                    set.insert(TileCoord::new(q + dq, r + dr));
                }
            }
        }
        set.into_iter().collect()
    }
}

fn segment_distance(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let dx = bx - ax;
    let dy = by - ay;
    let len_sq = dx * dx + dy * dy;
    let t = if len_sq == 0.0 {
        0.0
    } else {
        (((px - ax) * dx + (py - ay) * dy) / len_sq).clamp(0.0, 1.0)
    };
    let cx = ax + t * dx;
    let cy = ay + t * dy;
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Coastline {
    pub land_border_tiles: Vec<TileCoord>,
    pub water_border_tiles: Vec<TileCoord>,
}

impl Coastline {
    pub fn compute<F>(center_q: i32, center_r: i32, radius: i32, is_water: F) -> Self
    where
        F: Fn(i32, i32) -> bool,
    {
        let neighbors = [
            (-1, 0), (-1, 1), (0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (-1, -1),
        ];
        let mut land_border = Vec::new();
        let mut water_border = Vec::new();

        for dq in -radius..=radius {
            for dr in -radius..=radius {
                let q = center_q + dq;
                let r = center_r + dr;
                let water = is_water(q, r);
                let has_opposite = neighbors.iter().any(|(nq, nr)| {
                    is_water(q + nq, r + nr) != water
                });
                if has_opposite {
                    if water {
                        water_border.push(TileCoord::new(q, r));
                    } else {
                        land_border.push(TileCoord::new(q, r));
                    }
                }
            }
        }

        Self { land_border_tiles: land_border, water_border_tiles: water_border }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChunkWaterMask {
    pub cq: i32,
    pub cr: i32,
    pub has_water: bool,
    pub water_fraction: f32,
    pub coastline: Option<Coastline>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn river_length() {
        let mut river = River::new(1, RiverNode::new(0.0, 0.0, 5.0, 1.0));
        river.push(RiverNode::new(3.0, 4.0, 5.0, 1.0));
        assert!((river.length() - 5.0).abs() < 1e-3);
    }

    #[test]
    fn river_distance_on_segment() {
        let mut river = River::new(1, RiverNode::new(0.0, 0.0, 5.0, 1.0));
        river.push(RiverNode::new(10.0, 0.0, 5.0, 1.0));
        let d = river.distance_to(5.0, 5.0).unwrap();
        assert!((d - 5.0).abs() < 1e-3);
    }

    #[test]
    fn river_covered_hexes() {
        let mut river = River::new(1, RiverNode::new(0.0, 0.0, 5.0, 1.0));
        river.push(RiverNode::new(30.0, 30.0, 5.0, 1.0));
        let hexes = river.covered_hexes(10.0, 1.0);
        assert!(!hexes.is_empty());
        assert!(hexes.contains(&TileCoord::new(0, 0)));
    }

    #[test]
    fn coastline_detects_transition() {
        let mut land = std::collections::HashSet::new();
        land.insert((0, 0));
        let coast = Coastline::compute(0, 0, 2, |q, r| !land.contains(&(q, r)));
        assert!(coast.land_border_tiles.contains(&TileCoord::new(0, 0)));
        assert!(coast.water_border_tiles.contains(&TileCoord::new(0, 1)));
    }
}
