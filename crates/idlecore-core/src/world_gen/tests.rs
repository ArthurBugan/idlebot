use super::*;

#[test]
fn hex_to_chunk_coord_floors_toward_negative() {
    for (q, r, want) in [(35, 42, (1, 1)), (0, 0, (0, 0)), (-1, -1, (-1, -1)), (31, 31, (0, 0)), (32, 32, (1, 1)), (-32, -33, (-1, -2))] {
        assert_eq!(hex_to_chunk_coord(q, r, 32), want, "({q},{r})");
    }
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
    assert_ne!(cell1.terrain, cell2.terrain);
}

#[test]
fn test_generate_cell_ocean_at_edge() {
    let config = WorldGenConfig;
    let (x, y) = crate::earth::lonlat_to_world(-140.0, 0.0);
    let (q, r) = crate::grid::WorldGrid::world_to_tile(x, y, WorldGenConfig::TILE_SIZE);
    let cell = config.generate_cell(q, r);
    assert_eq!(cell.terrain, TerrainType::Water);
    assert_eq!(cell.water, WaterClass::Ocean);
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
fn test_chunk_hexes_offset() {
    assert_eq!(chunk_hexes(0, 0, 8).len(), 64);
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
fn tiles_off_the_raster_are_dry_tundra() {
    let (ew, eh) = crate::earth::world_tile_extent();
    let deep = crate::depths::first_row() + 40;
    for (q, r) in [(0, eh + 3), (0, -eh - 3), (1200, deep), (-9000, deep - 40), (ew + 5, 3_000), (-ew - 5, -3_000)] {
        assert!(crate::earth::biome_at_tile(q, r).is_none(), "({q},{r})");
        let cell = WorldGenConfig.generate_cell(q, r);
        assert_eq!((cell.x, cell.y, cell.terrain, cell.water), (q, r, TerrainType::Tundra, WaterClass::None), "({q},{r})");
    }
}
