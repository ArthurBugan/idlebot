use spacetimedb::{ReducerContext, Table};
use crate::types::{tile_id_of, hex_tile, deco_hex, HexTile};
use idlecore_core::earth;

pub const ENSURE_RADIUS: i32 = 3;
pub const DECO_RADIUS: i32 = 6;

pub fn fresh_tile(q: i32, r: i32) -> Option<HexTile> {
    let biome = biome_for_hex(q, r)?;
    let terrain = biome.terrain();
    Some(HexTile {
        hex_id: tile_id_of(q, r),
        hex_q: q,
        hex_r: r,
        terrain: earth::terrain_name(terrain).to_string(),
        elevation: biome.elevation(),
        eco_rating: earth::eco_rating_for(terrain),
        is_polluted: false,
        plant: None,
        planted_by: None,
        plots: None,
        cleaned_at: None,
        last_interaction: 0,
    })
}

pub fn tile(ctx: &ReducerContext, hex_id: u64) -> Option<HexTile> {
    ctx.db.hex_tile().hex_id().find(hex_id).or_else(|| {
        let (q, r) = crate::types::hex_coords_of(hex_id);
        fresh_tile(q, r)
    })
}

pub fn keep_tile(ctx: &ReducerContext, tile: HexTile) {
    if ctx.db.hex_tile().hex_id().find(tile.hex_id).is_some() {
        ctx.db.hex_tile().hex_id().update(tile);
    } else {
        ctx.db.hex_tile().insert(tile);
    }
}

pub fn ensure_hex(ctx: &ReducerContext, q: i32, r: i32) -> bool {
    let Some(biome) = biome_for_hex(q, r) else { return false };
    crate::objects::ensure_objects(ctx, tile_id_of(q, r), biome.terrain());
    true
}

pub fn patch(q: i32, r: i32, radius: i32) -> impl Iterator<Item = (i32, i32)> {
    (-radius..=radius).flat_map(move |dr| (-radius..=radius).map(move |dq| (q + dq, r + dr)))
}

pub fn ensure_deco_around(ctx: &ReducerContext, q: i32, r: i32) {
    for (hq, hr) in patch(q, r, DECO_RADIUS) {
        let hex_id = tile_id_of(hq, hr);
        if ctx.db.deco_hex().hex_id().find(hex_id).is_some_and(|d| d.regrown) {
            continue;
        }
        let Some(biome) = biome_for_hex(hq, hr) else { continue };
        crate::objects::ensure_deco(ctx, hex_id, hq, hr, biome.terrain());
    }
}

pub fn ensure_tiles_around(ctx: &ReducerContext, q: i32, r: i32) -> usize {
    patch(q, r, ENSURE_RADIUS).filter(|t| ensure_hex(ctx, t.0, t.1)).count()
}

fn biome_for_hex(q: i32, r: i32) -> Option<idlecore_core::earth::Biome> {
    earth::biome_at_tile(q, r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use idlecore_core::grid::WorldGrid;

    #[test]
    fn the_prepared_patch_is_an_even_square() {
        let all: std::collections::HashSet<(i32, i32)> = patch(10, -4, DECO_RADIUS).collect();
        assert_eq!(all.len(), 169);
        for corner in [(16, 2), (4, 2), (16, -10), (4, -10)] {
            assert!(all.contains(&corner));
        }
    }

    #[test]
    fn a_tile_nobody_touched_is_computed_and_ends_at_the_world_edge() {
        let v = idlecore_core::villages::VILLAGES[0].center_tile();
        let t = fresh_tile(v.0, v.1).unwrap();
        assert_eq!((t.hex_id, t.hex_q, t.hex_r), (tile_id_of(v.0, v.1), v.0, v.1));
        assert!(t.plots.is_none() && t.last_interaction == 0 && !t.terrain.is_empty());
        assert!(fresh_tile(9_000_000, 0).is_none());
    }

    #[test]
    fn known_earth_points_resolve_to_expected_terrain_strings() {
        use idlecore_core::terrain::TerrainType;
        let cases = [
            ((13.0f64, 23.0f64), TerrainType::Desert),
            ((-62.0, -3.0), TerrainType::TropicalRainforest),
            ((100.0, 62.0), TerrainType::Taiga),
            ((-140.0, 0.0), TerrainType::Water),
            ((-90.0, 45.0), TerrainType::Forest),
        ];
        for &((lon, lat), want) in &cases {
            let t = earth::regional_terrain_at_lonlat(lon, lat).unwrap();
            assert_eq!(t, want);
            assert_eq!(earth::terrain_name(t), earth::terrain_name(want));
        }
    }

    #[test]
    fn e2e_plant_destination_is_forest_on_the_planet_plane() {
        use idlecore_core::terrain::TerrainType;
        let (x, y) = earth::lonlat_to_world(-90.0, 45.0);
        assert!(matches!(
            earth::terrain_at(x, y),
            Some(TerrainType::Forest) | Some(TerrainType::Grass)
        ));
    }

    #[test]
    fn biome_for_hex_matches_the_streamed_tile_scale() {
        let cell_q = idlecore_core::earth::spawn_tile().0;
        let cell_r = idlecore_core::earth::spawn_tile().1;
        let mut stale_mismatches = 0;
        let mut squashed = false;
        let mut matched = 0;
        for dq in -256i32..=256 {
            for dr in [-3i32, 0, 3] {
                let (q, r) = (cell_q + dq, cell_r + dr);
                let want = Some(earth::terrain_name(
                    idlecore_core::world_gen::WorldGenConfig::default().generate_cell(q, r).terrain,
                ));
                match biome_for_hex(q, r) {
                    Some(b) if Some(earth::terrain_name(b.terrain())) == want => matched += 1,
                    _ => squashed = true,
                }
                let (hx, hy) = WorldGrid::tile_center(q, r, 10.0);
                if earth::biome_at(hx, hy).map(|b| earth::terrain_name(b.terrain())) != want {
                    stale_mismatches += 1;
                }
            }
        }
        assert!(!squashed, "server biome diverged from the streamed cell scale");
        assert!(stale_mismatches > 0, "sampling scale polarity unclear");
        assert!(matched > 1000, "window did not exercise enough tiles");
    }
}
