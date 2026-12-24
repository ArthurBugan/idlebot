use super::*;

#[test]
fn only_physical_gathers_cost_stamina() {
    use idlecore_core::stamina::Use;
    assert_eq!(effort_of(OBJ_GRASS), Some(Use::Gather));
    assert_eq!(effort_of(OBJ_LOG), Some(Use::Gather));
    assert_eq!(effort_of(OBJ_ROCK), Some(Use::Mine));
    assert_eq!(effort_of(OBJ_TREE), Some(Use::Chop));
    assert_eq!(effort_of("Campfire"), None);
    assert_eq!(effort_of("Furnace"), None);
}

#[test]
fn natural_spawns_never_include_trees_and_respect_biomes() {
    for slot in 0..MAX_OBJECTS_PER_HEX {
        for seed in 0..64u64 {
            let h = obj_hash(seed, slot);
            for (terrain, allowed) in [
                (TerrainType::Water, false),
                (TerrainType::City, false),
                (TerrainType::Polluted, false),
                (TerrainType::Mountain, true),
                (TerrainType::Grass, true),
                (TerrainType::Desert, true),
                (TerrainType::Tundra, true),
                (TerrainType::Forest, true),
            ] {
                if let Some(kind) = natural_spawn(terrain, slot, h) {
                    assert_ne!(kind, OBJ_TREE, "{terrain:?} must never auto-spawn trees");
                    assert!(allowed, "unexpected spawn on {terrain:?}");
                }
            }
        }
    }
}

#[test]
fn logs_spawn_only_in_forested_terrains() {
    for slot in 0..MAX_OBJECTS_PER_HEX {
        for seed in 0..256u64 {
            let h = obj_hash(seed, slot);
            for terrain in [
                TerrainType::Grass,
                TerrainType::Grassland,
                TerrainType::Desert,
                TerrainType::Tundra,
                TerrainType::Mountain,
                TerrainType::Water,
                TerrainType::City,
                TerrainType::Polluted,
            ] {
                assert_ne!(
                    natural_spawn(terrain, slot, h),
                    Some(OBJ_LOG),
                    "log spawned on non-forested {terrain:?}"
                );
            }
            let forested = [
                TerrainType::Forest,
                TerrainType::Taiga,
                TerrainType::TropicalRainforest,
            ];
            let any = forested
                .iter()
                .any(|t| natural_spawn(*t, slot, h) == Some(OBJ_LOG));
            if slot > 2 {
                assert!(!any, "log spawned outside the grass/log slot band");
            }
        }
    }
    let mut grass = 0;
    let mut logs = 0;
    for slot in 0..=2u8 {
        for seed in 0..256u64 {
            match natural_spawn(TerrainType::Forest, slot, obj_hash(seed, slot)) {
                Some(k) if k == OBJ_GRASS => grass += 1,
                Some(k) if k == OBJ_LOG => logs += 1,
                _ => {}
            }
        }
    }
    assert!(grass > 10 && logs > 5, "forest band barren: grass {grass}, logs {logs}");
}

#[test]
fn growth_gate_blocks_only_before_maturity() {
    assert_eq!(growth_block("Grass", 1000, 999).as_deref(), Some("Grass still growing (1s left)"));
    assert_eq!(growth_block("Grass", 1000, 1000), None, "mature at exact time");
    assert_eq!(growth_block("Grass", 0, 0), None);
    assert!(growth_block("Tree", 600, 1).is_some());
    assert_eq!(growth_block("Tree", 600, 600), None);
}

#[test]
fn cell_taken_matches_only_nearby_offsets() {
    let existing = [(1.0, 2.0), (-3.5, 0.25)];
    assert!(cell_taken(&existing, 1.0, 2.0));
    assert!(cell_taken(&existing, 1.05, 2.0), "snapped rows are exact");
    assert!(!cell_taken(&existing, 1.5, 2.0));
    assert!(!cell_taken(&existing, 0.0, 0.0));
    assert!(!cell_taken(&[], 0.0, 0.0));
}

#[test]
fn slot_centered_offsets_stay_inside_the_hex() {
    use idlecore_core::slots::{slot_center, slot_tile, world_pos_to_slot};
    use idlecore_core::world_gen::WorldGenConfig;
    for hex_id in [0u64, 12345, u64::from(u32::MAX)] {
        let (hq, hr) = crate::types::hex_coords_of(hex_id);
        let (hx, hy) = idlecore_core::grid::WorldGrid::tile_center(
            hq,
            hr,
            WorldGenConfig::TILE_SIZE,
        );
        let (sq, sr) = world_pos_to_slot(hx, hy);
        let mut owned = 0;
        for sx in sq - 5..=sq + 5 {
            for sy in sr - 5..=sr + 5 {
                if slot_tile(sx, sy) != (hq, hr) {
                    continue;
                }
                owned += 1;
                let (cx, cy) = slot_center(sx, sy);
                let (ox, oy) = (cx - hx, cy - hy);
                assert!(
                    ox * ox + oy * oy <= 10.0_f32 * 10.0 + 1e-3,
                    "owned cell center outside hex {hex_id}"
                );
            }
        }
        assert!(owned >= 8, "hex {hex_id} should own several ground cells");
    }
}

#[test]
fn respawn_delay_is_between_10_and_60_minutes() {
    for hex_id in [0u64, 7, 123_456_789, u64::MAX] {
        for slot in 0..MAX_OBJECTS_PER_HEX {
            let d = respawn_delay(hex_id, slot);
            assert!(
                (crate::types::RESPAWN_MIN_SECS..crate::types::RESPAWN_MAX_SECS).contains(&d),
                "delay {d} out of range for ({hex_id},{slot})"
            );
        }
    }
    assert_eq!(respawn_delay(42, 3), respawn_delay(42, 3));
}

#[test]
fn natural_nodes_keep_distance_from_each_other() {
    use idlecore_core::grid::TileCoord;

    let wins: std::collections::HashSet<u64> = (-40..=40)
        .flat_map(|q| (-40..=40).map(move |r| (q, r)))
        .map(|(q, r)| TileCoord::new(q, r).to_id())
        .filter(|&id| hex_wins_spacing(id))
        .collect();

    let mut winners = 0usize;
    for q in -40..=40 {
        for r in -40..=40 {
            let id = TileCoord::new(q, r).to_id();
            if !wins.contains(&id) {
                continue;
            }
            winners += 1;
            for dq in -SPACING_RADIUS..=SPACING_RADIUS {
                for dr in -SPACING_RADIUS..=SPACING_RADIUS {
                    let dist = dq.abs().max(dr.abs());
                    if dist == 0 || dist > SPACING_RADIUS {
                        continue;
                    }
                    let neighbor = TileCoord::new(q + dq, r + dr).to_id();
                    assert!(
                        !wins.contains(&neighbor),
                        "hexes ({q},{r}) and ({},{}) are {dist} apart but both host nodes",
                        q + dq,
                        r + dr
                    );
                }
            }
        }
    }
    assert!(winners > 20, "spacing gate rejected everything ({winners} winners)");
}

#[test]
fn spacing_gate_is_pure_and_stable() {
    use idlecore_core::grid::TileCoord;

    let ids: Vec<u64> = [(-13, 7), (0, 0), (512, -1024), (i32::MAX, i32::MIN)]
        .iter()
        .map(|&(q, r)| TileCoord::new(q, r).to_id())
        .collect();
    for id in ids {
        assert_eq!(hex_wins_spacing(id), hex_wins_spacing(id));
    }
}

#[test]
fn every_station_comes_back_as_its_own_item() {
    use idlecore_core::crafting::Station;
    for item in [ITEM_WORKBENCH, "Furnace", "Anvil", idlecore_core::crafting::COOKING_POT, "Campfire"] {
        let station = Station::of_item(item).unwrap();
        let kind = ["CraftBench", idlecore_core::world_object::OBJ_CRAFT_BENCH, "Furnace", "Anvil", "CookingPot", "Campfire"]
            .into_iter()
            .find(|k| Station::of_object(k) == Some(station))
            .unwrap();
        assert_eq!(station_item(kind), Some(item));
    }
    assert_eq!(station_item(OBJ_TREE), None);
}

#[test]
fn only_who_placed_a_station_picks_it_up() {
    assert!(owns_station(Some("ana"), "ana"));
    assert!(!owns_station(Some("ana"), "bia"));
    assert!(!owns_station(None, "ana"));
}

#[test]
fn picked_plants_come_back_within_hours() {
    for roll in [0, 1, 9_999, u64::MAX] {
        assert!((DECO_BACK_MIN_SECS..DECO_BACK_MAX_SECS).contains(&deco_back_in(roll)));
    }
}
