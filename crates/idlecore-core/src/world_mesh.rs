use crate::grid::TileCoord;
use crate::world_gen::WorldCell;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum LodLevel {
    Lod0,
    Lod1,
    Lod2,
    Lod3,
}

impl LodLevel {
    pub fn index(self) -> u8 {
        match self {
            LodLevel::Lod0 => 0,
            LodLevel::Lod1 => 1,
            LodLevel::Lod2 => 2,
            LodLevel::Lod3 => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MeshVertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub u: f32,
    pub v: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeshTriangle {
    pub a: u32,
    pub b: u32,
    pub c: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChunkMesh {
    pub vertices: Vec<MeshVertex>,
    pub triangles: Vec<MeshTriangle>,
    pub colors: Vec<[f32; 3]>,
    pub kind: MeshKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MeshKind {
    #[default]
    Terrain,
    Water,
    Coast,
    Road,
    Settlement,
}

impl ChunkMesh {
    pub fn is_empty(&self) -> bool {
        self.vertices.is_empty()
    }
    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }
}

pub fn lod_for_distance(distance_hexes: i32) -> LodLevel {
    if distance_hexes <= 16 {
        LodLevel::Lod0
    } else if distance_hexes <= 64 {
        LodLevel::Lod1
    } else if distance_hexes <= 256 {
        LodLevel::Lod2
    } else {
        LodLevel::Lod3
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct MeshGenOptions {
    pub hex_radius: f32,
    pub elevation_scale: f32,
}

impl Default for MeshGenOptions {
    fn default() -> Self {
        Self {
            hex_radius: 100.0,
            elevation_scale: 20.0,
        }
    }
}

fn hex_corners(cx: f32, cz: f32, hex_radius: f32) -> [(f32, f32); 6] {
    let mut corners = [(0.0, 0.0); 6];
    for i in 0..6 {
        let angle = std::f32::consts::FRAC_PI_6 + std::f32::consts::FRAC_PI_3 * i as f32;
        corners[i] = (
            cx + hex_radius * angle.cos(),
            cz + hex_radius * angle.sin(),
        );
    }
    corners
}

fn hex_to_world(q: i32, r: i32, hex_radius: f32) -> (f32, f32) {
    TileCoord::new(q, r).to_pixel(hex_radius)
}

pub fn generate_chunk_terrain_mesh(
    cells: &[WorldCell],
    options: &MeshGenOptions,
) -> ChunkMesh {
    let hr = options.hex_radius;
    let mut mesh = ChunkMesh { kind: MeshKind::Terrain, ..Default::default() };
    let mut vertex_index: HashMap<(i32, i32, i32), u32> = HashMap::new();

    for cell in cells {
        let (cx, cz) = hex_to_world(cell.x, cell.y, hr);
        let elev = cell.elevation * options.elevation_scale;

        let color = cell.terrain.minimap_color();

        let center_key = (cell.x, cell.y, 0);
        let center_idx = *vertex_index.entry(center_key).or_insert_with(|| {
            let i = mesh.vertices.len() as u32;
            mesh.vertices.push(MeshVertex { x: cx, y: elev, z: cz, u: 0.5, v: 0.5 });
            mesh.colors.push(color);
            i
        });

        let corners = hex_corners(cx, cz, hr);
        let mut corner_indices = [0u32; 6];
        for (i, (cx2, cz2)) in corners.iter().enumerate() {
            let key = (cell.x, cell.y, (i + 1) as i32);
            corner_indices[i] = *vertex_index.entry(key).or_insert_with(|| {
                let idx = mesh.vertices.len() as u32;
                let u = 0.5 + 0.5 * (cx2 - cx) / hr;
                let v = 0.5 + 0.5 * (cz2 - cz) / hr;
                mesh.vertices.push(MeshVertex { x: *cx2, y: elev, z: *cz2, u, v });
                mesh.colors.push(color);
                idx
            });
        }

        for i in 0..6 {
            let next = (i + 1) % 6;
            mesh.triangles.push(MeshTriangle {
                a: center_idx,
                b: corner_indices[next],
                c: corner_indices[i],
            });
        }
    }

    mesh
}

pub fn cell_is_water(cell: &WorldCell) -> bool {
    cell.water.is_water()
}

pub fn generate_chunk_water_mesh(
    cells: &[WorldCell],
    options: &MeshGenOptions,
) -> ChunkMesh {
    let hr = options.hex_radius;
    let sea_level = 0.35 * options.elevation_scale;
    let mut mesh = ChunkMesh { kind: MeshKind::Water, ..Default::default() };
    for cell in cells {
        if !cell_is_water(cell) {
            continue;
        }
        let (cx, cz) = hex_to_world(cell.x, cell.y, hr);
        let center = mesh.vertices.len() as u32;
        mesh.vertices.push(MeshVertex { x: cx, y: sea_level, z: cz, u: 0.5, v: 0.5 });
        mesh.colors.push(cell.terrain.minimap_color());
        let corners = hex_corners(cx, cz, hr);
        let mut corner_indices = [0u32; 6];
        for (i, (cx2, cz2)) in corners.iter().enumerate() {
            corner_indices[i] = mesh.vertices.len() as u32;
            mesh.vertices.push(MeshVertex { x: *cx2, y: sea_level, z: *cz2, u: 0.0, v: 0.0 });
            mesh.colors.push(cell.terrain.minimap_color());
        }
        for i in 0..6 {
            let next = (i + 1) % 6;
            mesh.triangles.push(MeshTriangle {
                a: center,
                b: corner_indices[next],
                c: corner_indices[i],
            });
        }
    }
    mesh
}

pub fn water_fraction(cells: &[WorldCell]) -> f32 {
    if cells.is_empty() {
        return 0.0;
    }
    cells.iter().filter(|c| c.water.is_water()).count() as f32 / cells.len() as f32
}

pub fn estimate_chunk_cell_bytes(chunk_size: i32) -> usize {
    let hexes = chunk_size * chunk_size;
    hexes as usize * std::mem::size_of::<WorldCell>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_gen::WorldGenConfig;

    fn sample_cells() -> Vec<WorldCell> {
        let config = WorldGenConfig::default();
        crate::world_gen::chunk_hexes(0, 0, 4)
            .iter()
            .map(|h| config.generate_cell(h.x, h.y))
            .collect()
    }
    use sample_cells as gen_cells;

    #[test]
    fn lod_levels_ordered() {
        assert!(LodLevel::Lod0 < LodLevel::Lod1);
        assert!(LodLevel::Lod1 < LodLevel::Lod2);
        assert!(LodLevel::Lod2 < LodLevel::Lod3);
        assert_eq!(lod_for_distance(5), LodLevel::Lod0);
        assert_eq!(lod_for_distance(300), LodLevel::Lod3);
    }

    #[test]
    fn terrain_mesh_has_triangles() {
        let cells = gen_cells();
        let mesh = generate_chunk_terrain_mesh(&cells, &MeshGenOptions::default());
        assert_eq!(mesh.kind, MeshKind::Terrain);
        assert!(mesh.triangle_count() > 0);
        assert_eq!(mesh.triangle_count(), cells.len() * 6);
    }

    #[test]
    fn water_mesh_only_contains_water() {
        let cells = gen_cells();
        let mesh = generate_chunk_water_mesh(&cells, &MeshGenOptions::default());
        let water_count = cells.iter().filter(|c| c.water.is_water()).count();
        if water_count > 0 {
            assert!(mesh.is_empty() == false);
            assert!(mesh.vertices.len() == water_count * 7);
        }
    }

    #[test]
    fn water_fraction_valid() {
        let cells = gen_cells();
        let frac = water_fraction(&cells);
        assert!((0.0..=1.0).contains(&frac));
    }
}
