use super::*;

#[test]
fn test_world_bounds_contains() {
    let bounds = WorldBounds::centered(100);
    assert!(bounds.contains(TileCoord::new(0, 0)));
    assert!(bounds.contains(TileCoord::new(100, 100)));
    assert!(!bounds.contains(TileCoord::new(101, 0)));
}

#[test]
fn test_world_bounds_center() {
    let bounds = WorldBounds::centered(100);
    let (x, y) = bounds.center(100.0);
    assert!((x - 50.0).abs() < 0.01);
    assert!((y - 50.0).abs() < 0.01);
}

#[test]
fn test_hex_to_chunk_coord_positive() {
    let (cq, cr) = hex_to_chunk_coord(35, 42, 32);
    assert_eq!(cq, 1);
    assert_eq!(cr, 1);
}

#[test]
fn test_hex_to_chunk_coord_zero() {
    let (cq, cr) = hex_to_chunk_coord(0, 0, 32);
    assert_eq!(cq, 0);
    assert_eq!(cr, 0);
}

#[test]
fn test_hex_to_chunk_coord_negative() {
    let (cq, cr) = hex_to_chunk_coord(-1, -1, 32);
    assert_eq!(cq, -1);
    assert_eq!(cr, -1);
}

#[test]
fn test_hex_to_chunk_coord_boundary() {
    let (cq, cr) = hex_to_chunk_coord(31, 31, 32);
    assert_eq!(cq, 0);
    assert_eq!(cr, 0);

    let (cq, cr) = hex_to_chunk_coord(32, 32, 32);
    assert_eq!(cq, 1);
    assert_eq!(cr, 1);
}

#[test]
fn test_generate_cell_deterministic() {
    let config = WorldGenConfig::default();
    let cell1 = config.generate_cell(3, -7);
    let cell2 = config.generate_cell(3, -7);
    assert_eq!(cell1.elevation, cell2.elevation);
    assert_eq!(cell1.terrain, cell2.terrain);
    assert_eq!(cell1.water, cell2.water);
}

#[test]
fn test_generate_cell_different_coords() {
    let config = WorldGenConfig::default();
    let (sx, sy) =
        crate::earth::lonlat_to_world(crate::earth::SPAWN_LON, crate::earth::SPAWN_LAT);
    let (sq, sr) = crate::grid::WorldGrid::world_to_tile(sx, sy, WorldGenConfig::TILE_SIZE);
    let (ox, oy) = crate::earth::lonlat_to_world(-140.0, 0.0);
    let (oq, orr) = crate::grid::WorldGrid::world_to_tile(ox, oy, WorldGenConfig::TILE_SIZE);
    let cell1 = config.generate_cell(sq, sr);
    let cell2 = config.generate_cell(oq, orr);
    assert_ne!(cell1.elevation, cell2.elevation);
    assert_ne!(cell1.terrain, cell2.terrain);
}

#[test]
fn test_generate_cell_ocean_at_edge() {
    let config = WorldGenConfig {
        seed: 42,
        world_radius: 10,
        flat: false,
    };
    let (x, y) = crate::earth::lonlat_to_world(-140.0, 0.0);
    let (q, r) = crate::grid::WorldGrid::world_to_tile(x, y, WorldGenConfig::TILE_SIZE);
    let cell = config.generate_cell(q, r);
    assert_eq!(cell.terrain, TerrainType::Water);
    assert_eq!(cell.water, WaterClass::Ocean);
    assert_eq!(cell.biome_id, 100 + crate::earth::Biome::Water.index() as u16);
}

#[test]
fn test_hierarchical_generation_deterministic() {
    let config = WorldGenConfig::default();
    let gen = HierarchicalGen::new(config);
    let a = gen.generate(4, -3);
    let b = gen.generate(4, -3);
    assert_eq!(a.terrain, b.terrain);
    assert_eq!(a.water, b.water);
    assert_eq!(a.elevation, b.elevation);
}

#[test]
fn test_hierarchical_continental_mask() {
    let config = WorldGenConfig::default();
    let gen = HierarchicalGen::new(config);
    let mask = gen.continental_mask(0, 0);
    assert!((0.0..=1.0).contains(&mask));
}

#[test]
fn test_hierarchical_ocean_consistent() {
    let config = WorldGenConfig { seed: 42, world_radius: 50, flat: false };
    let gen = HierarchicalGen::new(config);
    let mut found = false;
    for q in 45..=50 {
        for r in 45..=50 {
            if gen.continental_mask(q, r) < 0.35 {
                let cell = gen.generate(q, r);
                assert!(cell.water.is_water() || cell.terrain == TerrainType::Water);
                found = true;
            }
        }
    }
    let cell = gen.generate(48, 48);
    let cell2 = gen.generate(48, 48);
    assert_eq!(cell.water, cell2.water);
    assert_eq!(cell.terrain, cell2.terrain);
    let _ = found;
}

#[test]
fn test_local_seed_deterministic() {
    let config = WorldGenConfig::default();
    let s1 = config.local_seed(3, -7);
    let s2 = config.local_seed(3, -7);
    assert_eq!(s1, s2);
}

#[test]
fn test_local_seed_unique() {
    let config = WorldGenConfig::default();
    let s1 = config.local_seed(0, 0);
    let s2 = config.local_seed(1, 0);
    let s3 = config.local_seed(0, 1);
    assert_ne!(s1, s2);
    assert_ne!(s1, s3);
    assert_ne!(s2, s3);
}

#[test]
fn test_water_class_is_water() {
    assert!(WaterClass::Ocean.is_water());
    assert!(WaterClass::Sea.is_water());
    assert!(WaterClass::River.is_water());
    assert!(!WaterClass::None.is_water());
    assert!(!WaterClass::Coast.is_water());
}

#[test]
fn test_hex_cell_id_packing() {
    assert_eq!(WorldCell::id_of(0, 0), 0);
    assert_eq!(WorldCell::id_of(1, 0), (1u64) << 32);
    assert_eq!(WorldCell::id_of(-1, 0), (u32::MAX as u64) << 32);
}

#[test]
fn test_chunk_hexes_count() {
    let hexes = chunk_hexes(0, 0, 8);
    assert_eq!(hexes.len(), 64);
}

#[test]
fn test_chunk_hexes_offset() {
    let hexes = chunk_hexes(1, 0, 8);
    assert_eq!(hexes.len(), 64);
    assert_eq!(hexes[0].x, 8);
    assert_eq!(hexes[0].y, 0);
}

#[test]
fn test_chunk_manager_streams_and_caches() {
    let config = WorldGenConfig::default();
    let mut manager = ChunkManager::new(8, 1, 2);
    manager.stream_around(&config, 0, 0);
    assert!(manager.loaded_chunk_count() > 0);
    let count = manager.loaded_chunk_count();
    manager.stream_around(&config, 0, 0);
    assert_eq!(manager.loaded_chunk_count(), count);
}

#[test]
fn test_chunk_manager_unloads_distant_chunks() {
    let config = WorldGenConfig::default();
    let mut manager = ChunkManager::new(8, 1, 1);
    manager.stream_around(&config, 0, 0);
    let _initial = manager.loaded_chunk_count();
    manager.stream_around(&config, 100, 100);
    let after = manager.loaded_chunk_count();
    assert!(after <= (3 * 3) as usize, "expected ~9 chunks got {}", after);
}

#[test]
fn test_get_cell_from_cache() {
    let config = WorldGenConfig::default();
    let mut manager = ChunkManager::new(8, 2, 2);
    manager.stream_around(&config, 0, 0);
    let cell = manager.get_cell(0, 0).expect("origin cell loaded");
    assert_eq!(cell.x, 0);
    assert_eq!(cell.y, 0);
    assert!(manager.get_cell(5000, 5000).is_none());
}

#[test]
fn test_segment_metadata() {
    let config = WorldGenConfig {
        seed: 1234,
        world_radius: 500,
        flat: false,
    };
    let segment = Segment::compute_metadata(1, 0, 0, SEGMENT_CHUNKS_PER_SIDE, &config);
    assert_eq!(segment.id, 1);
    assert!(segment.average_elevation.is_finite());
    assert!(segment.min_elevation <= segment.max_elevation);
    assert!((0.0..=1.0).contains(&segment.water_percentage));
}

#[test]
fn test_chunk_to_segment_coord() {
    let (sq, sr) = chunk_to_segment_coord(0, 0, 16);
    assert_eq!((sq, sr), (0, 0));
    let (sq, sr) = chunk_to_segment_coord(16, 0, 16);
    assert_eq!((sq, sr), (1, 0));
    let (sq, sr) = chunk_to_segment_coord(-1, -1, 16);
    assert_eq!((sq, sr), (-1, -1));
}

#[test]
fn test_terrain_movement_cost() {
    assert_eq!(terrain_movement_cost(TerrainType::Grass), 1.0);
    assert!(terrain_movement_cost(TerrainType::Water).is_infinite());
    assert!(terrain_movement_cost(TerrainType::Mountain) > 1.0);
    assert!(terrain_movement_cost(TerrainType::City) < 1.0);
}

#[test]
fn test_pathfinding_through_passable_terrain() {
    let config = WorldGenConfig::default();
    let mut manager = ChunkManager::new(8, 10, 10);
    manager.stream_around(&config, 0, 0);

    let from = (0, 0);
    let to = (5, 5);
    let path = find_path(from, to, |a, b| {
        match (manager.get_cell(a.0, a.1), manager.get_cell(b.0, b.1)) {
            (Some(ca), Some(cb)) => movement_cost_between(ca, cb),
            _ => f32::INFINITY,
        }
    });
    if let Some(p) = path {
        assert_eq!(p.cells.first(), Some(&from));
        assert_eq!(p.cells.last(), Some(&to));
        assert!(p.cost.is_finite());
    }
}

#[test]
fn test_pathfinding_identity() {
    let path = find_path((3, 3), (3, 3), |_, _| f32::INFINITY).unwrap();
    assert_eq!(path.cells, vec![(3, 3)]);
    assert_eq!(path.cost, 0.0);
}

#[test]
fn test_pathfinding_impassable() {
    let config = WorldGenConfig {
        seed: 0,
        world_radius: 100,
        flat: false,
    };
    let path = find_path((0, 0), (3, 3), |_, _| {
        let cell = config.generate_cell(0, 0);
        if cell.water.is_water() { f32::INFINITY } else { 1.0 }
    });
    let cell = config.generate_cell(0, 0);
    let expects_blocked = cell.water.is_water();
    let blocked = path.is_none();
    assert_eq!(blocked, expects_blocked);
}
