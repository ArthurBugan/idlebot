use spacetimedb::{ReducerContext, Table};
use crate::types::{tile_id_of, hex_tile, deco_hex, HexTile};
use idlecore_core::earth;
use idlecore_core::grid::WorldGrid;

const TILE_W: f32 = idlecore_core::world_gen::WorldGenConfig::TILE_SIZE;

pub const ENSURE_RADIUS: i32 = 3;

pub fn ensure_hex(ctx: &ReducerContext, q: i32, r: i32) -> bool {
    let Some(biome) = biome_for_hex(q, r) else { return false };
    let hex_id = tile_id_of(q, r);
    if ctx.db.hex_tile().hex_id().find(hex_id).is_none() {
        let terrain = biome.terrain();
        ctx.db.hex_tile().insert(HexTile {
            hex_id,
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
        });
    }
    crate::objects::ensure_objects(ctx, hex_id, biome.terrain());
    true
}

pub const DECO_RADIUS: i32 = 6;

pub fn ensure_deco_around(ctx: &ReducerContext, q: i32, r: i32) {
    for dr in -DECO_RADIUS..=DECO_RADIUS {
        for dq in -DECO_RADIUS..=DECO_RADIUS {
            if !(-DECO_RADIUS..=DECO_RADIUS).contains(&(dq + dr)) {
                continue;
            }
            let (hq, hr) = (q + dq, r + dr);
            let hex_id = tile_id_of(hq, hr);
            if ctx.db.deco_hex().hex_id().find(hex_id).is_some() {
                continue;
            }
            let Some(biome) = biome_for_hex(hq, hr) else { continue };
            crate::objects::ensure_deco(ctx, hex_id, hq, hr, biome.terrain());
        }
    }
}

pub fn ensure_tiles_around(ctx: &ReducerContext, q: i32, r: i32) -> usize {
    let mut count = 0usize;
    for dr in -ENSURE_RADIUS..=ENSURE_RADIUS {
        for dq in -(ENSURE_RADIUS + dr)..=(ENSURE_RADIUS + dr) {
            if (-ENSURE_RADIUS..=ENSURE_RADIUS).contains(&(dq + dr))
                && ensure_hex(ctx, q + dq, r + dr)
            {
                count += 1;
            }
        }
    }
    count
}

fn biome_for_hex(q: i32, r: i32) -> Option<idlecore_core::earth::Biome> {
    earth::biome_at_tile(q, r)
}

#[cfg(test)]
mod tests {
    use super::*;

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
