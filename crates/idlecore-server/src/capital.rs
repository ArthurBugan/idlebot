use spacetimedb::{ReducerContext, Table};
use idlecore_core::defense_config as cfg;
use idlecore_core::defense_config::{ITEM_CAPITAL_CORE, ITEM_STONE, ITEM_WOOD};

use crate::economy::find_player;
use crate::objects::{add_item, count_item, remove_item};
use crate::types::{
    capital, defense_structure, tile_distance, tile_id_of, now_secs, player, raid_wave, territory,
    hex_tile, Capital, DefenseStructure, Territory, ACTION_COOLDOWN_SECS,
};
use crate::world::ensure_hex;

pub const OBJ_CAPITAL: &str = "Capital";

pub const MIN_PATH_HEXES: i32 = 6;
pub const PATH_TARGET_MIN: i32 = 6;
pub const PATH_TARGET_MAX: i32 = 9;
pub const PATH_TARGET_SPAN: i32 = PATH_TARGET_MAX - PATH_TARGET_MIN + 1;
pub const CURVE_MIN: i32 = 2;
pub const CURVE_SPAN: i32 = 4;

pub(crate) fn generate_raid_path(
    target_len: i32,
    sidesteps_left: i32,
    cq: i32,
    cr: i32,
    walkable: impl Fn(i32, i32) -> bool,
    rand: &mut impl FnMut() -> u64,
) -> Vec<(i32, i32)> {
    let dist = |q: i32, r: i32| tile_distance(q, r, cq, cr);
    let mut out: Vec<(i32, i32)> = Vec::new();
    let mut visited = std::collections::HashSet::new();
    let mut budget = sidesteps_left;
    let mut cur = (cq, cr);
    visited.insert(cur);
    out.push(cur);

    #[allow(clippy::while_let_loop)]
    while dist(cur.0, cur.1) < target_len {
        let mut side = Vec::new();
        let mut fwd = Vec::new();
        for nq in cur.0 - 1..=cur.0 + 1 {
            for nr in cur.1 - 1..=cur.1 + 1 {
                let cand = (nq, nr);
                if cand == cur || !visited.insert(cand) || !walkable(nq, nr) {
                    continue;
                }
                let d = dist(nq, nr);
                let cur_d = dist(cur.0, cur.1);
                if d > cur_d {
                    fwd.push(cand);
                } else if d == cur_d {
                    side.push(cand);
                }
            }
        }
        let step = if !side.is_empty() && budget > 0 && rand() & 1 == 0 {
            budget -= 1;
            side[(rand() % side.len() as u64) as usize]
        } else if !fwd.is_empty() {
            fwd[(rand() % fwd.len() as u64) as usize]
        } else if !side.is_empty() {
            budget -= 1;
            side[(rand() % side.len() as u64) as usize]
        } else {
            break;
        };
        cur = step;
        out.push(cur);
    }

    out.reverse();
    out
}

pub(crate) fn stamp_raid_path(
    ctx: &ReducerContext,
    hex_id: u64,
) -> ((i32, i32), Vec<u64>) {
    use spacetimedb::rand::Rng;
    let target = PATH_TARGET_MIN + (ctx.rng().gen_range(0..PATH_TARGET_SPAN as u64) as i32);
    let sidesteps = CURVE_MIN + (ctx.rng().gen_range(0..CURVE_SPAN as u64) as i32);
    let (cq, cr) = crate::types::hex_coords_of(hex_id);
    let mut rand = move || ctx.rng().gen_range(0..1_000_000u64);
    let walkable = |q: i32, r: i32| {
        let id = tile_id_of(q, r);
        ctx.db
            .hex_tile()
            .hex_id()
            .find(id)
            .map(|t| t.terrain != "Water")
            .unwrap_or(true)
            && !is_owned(ctx, id)
    };
    let path = generate_raid_path(target, sidesteps, cq, cr, walkable, &mut rand);
    let (sq, sr) = path[0];
    ((sq, sr), path.iter().map(|&(q, r)| tile_id_of(q, r)).collect())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimError {
    NotAdjacent,
    OutOfRadius,
    Water,
}

impl std::fmt::Display for ClaimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ClaimError::NotAdjacent => write!(f, "Claims must touch your territory"),
            ClaimError::OutOfRadius => write!(f, "That hex is beyond your claim radius — level up the capital"),
            ClaimError::Water => write!(f, "Water cannot be claimed"),
        }
    }
}

pub fn claim_error(
    candidate: (i32, i32),
    candidate_is_water: bool,
    owned: &[(i32, i32)],
    capital: (i32, i32),
    level: u32,
) -> Option<ClaimError> {
    if candidate_is_water {
        return Some(ClaimError::Water);
    }
    let adjacent = owned
        .iter()
        .any(|&o| tile_distance(o.0, o.1, candidate.0, candidate.1) == 1);
    if !adjacent {
        return Some(ClaimError::NotAdjacent);
    }
    let radius = cfg::claim_radius(level);
    let size = idlecore_core::world_gen::WorldGenConfig::TILE_SIZE;
    let _ = size;
    let (dq, dr) = (
        (candidate.0 as i64 - capital.0 as i64).abs(),
        (candidate.1 as i64 - capital.1 as i64).abs(),
    );
    if dq > radius as i64 || dr > radius as i64 {
        return Some(ClaimError::OutOfRadius);
    }
    None
}

pub fn capital_spacing_ok(candidate: (i32, i32), live_capitals: &[(i32, i32)]) -> bool {
    live_capitals
        .iter()
        .all(|&c| tile_distance(c.0, c.1, candidate.0, candidate.1) >= cfg::MIN_CAPITAL_SPACING)
}

pub fn starter_square_tiles(capital: (i32, i32), radius: i32) -> Vec<(i32, i32)> {
    let (cq, cr) = capital;
    let mut tiles = Vec::new();
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let (q, r) = (cq + dx, cr + dy);
            if (q, r) != capital {
                tiles.push((q, r));
            }
        }
    }
    tiles
}

pub fn find_capital(ctx: &ReducerContext, owner: &str) -> Option<Capital> {
    ctx.db.capital().capital_by_owner().filter(owner).next()
}

pub fn find_capital_at(ctx: &ReducerContext, hex_id: u64) -> Option<Capital> {
    ctx.db
        .capital()
        .iter()
        .find(|c| c.hex_id == hex_id && !c.destroyed)
}

pub fn is_owned(ctx: &ReducerContext, hex_id: u64) -> bool {
    ctx.db.territory().hex_id().find(hex_id).is_some()
}

pub fn owner_of(ctx: &ReducerContext, hex_id: u64) -> Option<String> {
    ctx.db
        .territory()
        .hex_id()
        .find(hex_id)
        .map(|t| t.owner)
}

fn touch(ctx: &ReducerContext, address: &str, now: u64) {
    if let Some(mut p) = find_player(ctx, address) {
        p.last_action_at = now;
        ctx.db.player().address().update(p);
    }
}

fn cooldown_left(p: &crate::types::Player, now: u64) -> Result<(), String> {
    if now.saturating_sub(p.last_action_at) < ACTION_COOLDOWN_SECS {
        return Err(format!("Action cooldown ({ACTION_COOLDOWN_SECS}s)"));
    }
    Ok(())
}

pub fn place_capital(
    ctx: &ReducerContext,
    address: &str,
    hex_id: u64,
) -> Result<(), String> {
    let now = now_secs(ctx);
    let p = find_player(ctx, address).ok_or_else(|| "Player not found".to_string())?;

    let (hq, hr) = crate::types::hex_coords_of(hex_id);
    ensure_hex(ctx, hq, hr);
    let tile = ctx
        .db
        .hex_tile()
        .hex_id()
        .find(hex_id)
        .ok_or_else(|| "Hex not found".to_string())?;
    if tile.terrain == "Water" {
        return Err("A capital cannot stand on water".to_string());
    }
    let slot = find_capital(ctx, &p.address);
    if let Some(existing) = &slot {
        if !existing.destroyed {
            return Err("You already have a capital".to_string());
        }
    }

    let others: Vec<(i32, i32)> = ctx
        .db
        .capital()
        .iter()
        .filter(|c| !c.destroyed && c.owner != p.address)
        .map(|c| crate::types::hex_coords_of(c.hex_id))
        .collect();
    if !capital_spacing_ok((hq, hr), &others) {
        return Err(format!(
            "Capitals need at least {} hexes between each other",
            cfg::MIN_CAPITAL_SPACING
        ));
    }
    if is_owned(ctx, hex_id) {
        return Err("That hex is already claimed".to_string());
    }

    if count_item(ctx, &p.address, ITEM_CAPITAL_CORE) == 0 {
        return Err("You need the Capital Core to found a city".to_string());
    }
    remove_item(ctx, &p.address, ITEM_CAPITAL_CORE, 1);

    let grace = if slot.is_some() {
        cfg::GRACE_REBUILD_SECS
    } else {
        cfg::GRACE_FIRST_RAID_SECS
    };
    let mut capital_id = None;
    match slot {
        Some(mut row) => {
            row.hex_id = hex_id;
            row.hp = cfg::capital_max_hp(1);
            row.level = 1;
            row.total_xp = 0;
            row.grace_until = now + grace;
            row.last_raid_at = 0;
            row.placed_at = now;
            row.destroyed = false;
            let ((sq, sr), path) = stamp_raid_path(ctx, hex_id);
            row.spawn_q = sq;
            row.spawn_r = sr;
            row.path_hexes = path;
            capital_id = Some(row.capital_id);
            ctx.db.capital().capital_id().update(row);
        }
        None => {
            let mut tx = ctx.db.capital().insert(Capital {
                capital_id: 0,
                owner: p.address.clone(),
                hex_id,
                hp: cfg::capital_max_hp(1),
                level: 1,
                total_xp: 0,
                grace_until: now + grace,
                placed_at: now,
                last_raid_at: 0,
                destroyed: false,
                spawn_q: 0,
                spawn_r: 0,
                path_hexes: Vec::new(),
            });
            let ((sq, sr), path) = stamp_raid_path(ctx, hex_id);
            tx.spawn_q = sq;
            tx.spawn_r = sr;
            tx.path_hexes = path;
            ctx.db.capital().capital_id().update(tx.clone());
            capital_id = Some(tx.capital_id);
        }
    }
    for (q, r) in crate::capital::starter_square_tiles((hq, hr), cfg::CAPITAL_STARTER_RADIUS) {
        let tile_id = tile_id_of(q, r);
        if is_owned(ctx, tile_id) {
            continue;
        }
        ensure_hex(ctx, q, r);
        if ctx
            .db
            .hex_tile()
            .hex_id()
            .find(tile_id)
            .map(|t| t.terrain == "Water")
            .unwrap_or(true)
        {
            continue;
        }
        ctx.db.territory().insert(Territory {
            hex_id: tile_id,
            owner: p.address.clone(),
            capital_id: capital_id.unwrap_or(0),
            claimed_at: now,
        });
    }
    touch(ctx, &p.address, now);
    tracing::info!("PLACE-CAPITAL {address} @hex {hex_id}");
    Ok(())
}

pub fn claim_land(ctx: &ReducerContext, address: &str, hex_id: u64) -> Result<(), String> {
    let now = now_secs(ctx);
    let p = find_player(ctx, address).ok_or_else(|| "Player not found".to_string())?;
    cooldown_left(&p, now)?;

    let cap = find_capital(ctx, &p.address)
        .filter(|c| !c.destroyed)
        .ok_or_else(|| "Place your capital first".to_string())?;

    let (hq, hr) = crate::types::hex_coords_of(hex_id);
    ensure_hex(ctx, hq, hr);
    let tile = ctx
        .db
        .hex_tile()
        .hex_id()
        .find(hex_id)
        .ok_or_else(|| "Hex not found".to_string())?;

    let owned: Vec<(i32, i32)> = ctx
        .db
        .territory()
        .territory_by_owner()
        .filter(&p.address)
        .map(|t| crate::types::hex_coords_of(t.hex_id))
        .collect();
    if owned.iter().any(|&o| tile_id_of(o.0, o.1) == hex_id) {
        return Err("You already own that hex".to_string());
    }
    let (cq, cr) = crate::types::hex_coords_of(cap.hex_id);
    if let Some(err) = claim_error((hq, hr), tile.terrain == "Water", &owned, (cq, cr), cap.level) {
        return Err(err.to_string());
    }

    for (item, qty, label) in [
        (ITEM_WOOD, cfg::CLAIM_WOOD_COST, "wood"),
        (ITEM_STONE, cfg::CLAIM_STONE_COST, "stone"),
    ] {
        if count_item(ctx, &p.address, item) < qty {
            return Err(format!("Claiming needs {qty} {label} per hex"));
        }
    }
    remove_item(ctx, &p.address, ITEM_WOOD, cfg::CLAIM_WOOD_COST);
    remove_item(ctx, &p.address, ITEM_STONE, cfg::CLAIM_STONE_COST);

    ctx.db.territory().insert(Territory {
        hex_id,
        owner: p.address.clone(),
        capital_id: cap.capital_id,
        claimed_at: now,
    });
    touch(ctx, &p.address, now);
    tracing::info!("CLAIM-LAND {address} @hex {hex_id}");
    Ok(())
}

pub fn destroy_capital(ctx: &ReducerContext, mut cap: Capital, now: u64) {
    cap.destroyed = true;
    cap.hp = 0;
    cap.grace_until = now + cfg::GRACE_REBUILD_SECS;
    ctx.db.capital().capital_id().update(cap.clone());

    let owner = cap.owner.clone();
    let lands: Vec<u64> = ctx
        .db
        .territory()
        .territory_by_owner()
        .filter(&cap.owner)
        .map(|t| t.hex_id)
        .collect();
    for hex_id in lands {
        ctx.db.territory().hex_id().delete(hex_id);
    }
    let structures: Vec<DefenseStructure> = ctx
        .db
        .defense_structure()
        .structure_by_capital()
        .filter(cap.capital_id)
        .collect();
    for s in &structures {
        if s.kind == cfg::ITEM_STORAGE_CHEST {
            crate::buildings::refund_chest(ctx, s.structure_id, &cap.owner);
        }
    }
    for s in structures {
        ctx.db.defense_structure().structure_id().delete(s.structure_id);
    }
    for mut wave in ctx
        .db
        .raid_wave()
        .wave_by_capital()
        .filter(cap.capital_id)
        .filter(|w| w.ended_at.is_none())
    {
        wave.ended_at = Some(now);
        wave.outcome = Some("capital_destroyed".to_string());
        ctx.db.raid_wave().wave_id().update(wave);
    }
    add_item(ctx, &owner, ITEM_CAPITAL_CORE, 1);
    tracing::warn!("CAPITAL-DESTROYED {owner} @hex {}", cap.hex_id);
}

pub fn capital_add_xp(ctx: &ReducerContext, cap: &Capital, xp: u64, _now: u64) {
    let mut row = cap.clone();
    row.total_xp = row.total_xp.saturating_add(xp);
    let new_level = cfg::capital_level_from_xp(row.total_xp);
    if new_level > row.level {
        let old_max = cfg::capital_max_hp(row.level);
        let new_max = cfg::capital_max_hp(new_level);
        row.hp = (row.hp + (new_max - old_max)).min(new_max);
        row.level = new_level;
        tracing::info!("CAPITAL-LEVELUP {} -> L{new_level}", row.owner);
    }
    ctx.db.capital().capital_id().update(row);
}

#[cfg(test)]
mod tests {
    use super::*;
    use idlecore_core::grid::TileCoord;

    fn id(q: i32, r: i32) -> (i32, i32) {
        (TileCoord::new(q, r).x, TileCoord::new(q, r).y)
    }

    #[test]
    fn claim_requires_adjacency_to_owned_hex() {
        let owned = vec![id(0, 0), id(1, 0)];
        assert_eq!(
            claim_error(id(3, 0), false, &owned, id(0, 0), 1),
            Some(ClaimError::NotAdjacent)
        );
        assert_eq!(claim_error(id(1, 1), false, &owned, id(0, 0), 1), None);
        assert_eq!(claim_error(id(2, 0), false, &owned, id(0, 0), 1), None);
        assert_eq!(
            claim_error(id(0, 3), false, &owned, id(0, 0), 1),
            Some(ClaimError::NotAdjacent)
        );
    }

    #[test]
    fn claim_radius_gates_far_hexes() {
        let owned = vec![id(0, 0), id(0, 100)];
        assert_eq!(
            claim_error(id(0, 101), false, &owned, id(0, 0), 1),
            Some(ClaimError::OutOfRadius)
        );
        assert_eq!(
            claim_error(id(0, 101), false, &owned, id(0, 0), 5),
            Some(ClaimError::OutOfRadius),
            "z 1749 wu > cap half-side 1576.2 wu"
        );
        assert_eq!(
            claim_error(id(0, 88), false, &vec![id(0, 0), id(0, 89)], id(0, 0), 1),
            Some(ClaimError::OutOfRadius)
        );
        assert_eq!(claim_error(id(0, 88), false, &vec![id(0, 0), id(0, 89)], id(0, 0), 5), None);
        assert_eq!(
            claim_error(id(0, 82), false, &vec![id(0, 0), id(0, 83)], id(0, 0), 1),
            None
        );
        let row = vec![id(0, 0), id(83, 0)];
        assert_eq!(
            claim_error(id(84, 0), false, &row, id(0, 0), 1),
            Some(ClaimError::OutOfRadius)
        );
        assert_eq!(claim_error(id(84, 0), false, &row, id(0, 0), 5), None);
        assert_eq!(
            claim_error(id(0, 1), true, &owned, id(0, 0), 5),
            Some(ClaimError::Water)
        );
    }

    #[test]
    fn claims_keep_minimum_distance_between_capitals() {
        assert!(capital_spacing_ok(id(50, 0), &[id(0, 0)]));
        assert!(capital_spacing_ok(id(0, 50), &[id(0, 0)]), "axis-aligned");
        assert!(!capital_spacing_ok(id(49, 0), &[id(0, 0)]));
        assert!(capital_spacing_ok(id(0, 0), &[]));
        let live = vec![id(0, 0), id(100, 0)];
        assert!(!capital_spacing_ok(id(25, 0), &live));
        assert!(
            !capital_spacing_ok(id(98, 0), &live),
            "2 tiles from (100,0)"
        );
        assert!(capital_spacing_ok(id(50, 0), &live));
        assert!(!capital_spacing_ok(id(52, 0), &live));
        assert!(capital_spacing_ok(id(150, 0), &live));
    }

    #[test]
    fn claim_cost_is_wood_and_stone() {
        assert_eq!(cfg::CLAIM_WOOD_COST, 5);
        assert_eq!(cfg::CLAIM_STONE_COST, 3);
    }

    #[test]
    fn capital_hex_grants_absolute_ownership_radius() {
        let owned = vec![id(0, 0)];
        assert_eq!(claim_error(id(1, 0), false, &owned, id(0, 0), 1), None);
    }

    #[test]
    fn starter_square_covers_radius_excluding_capital() {
        use idlecore_core::defense_config::CAPITAL_STARTER_RADIUS;
        let tiles = starter_square_tiles((0, 0), CAPITAL_STARTER_RADIUS);
        let w = 2 * CAPITAL_STARTER_RADIUS + 1;
        assert_eq!(tiles.len() as i32, w * w - 1);
        assert!(!tiles.contains(&(0, 0)));
        for corner in [
            (-CAPITAL_STARTER_RADIUS, -CAPITAL_STARTER_RADIUS),
            (CAPITAL_STARTER_RADIUS, -CAPITAL_STARTER_RADIUS),
            (-CAPITAL_STARTER_RADIUS, CAPITAL_STARTER_RADIUS),
            (CAPITAL_STARTER_RADIUS, CAPITAL_STARTER_RADIUS),
        ] {
            assert!(tiles.contains(&corner));
        }
        assert!(tiles.iter().all(|(q, r)| {
            q.abs() <= CAPITAL_STARTER_RADIUS && r.abs() <= CAPITAL_STARTER_RADIUS
        }));
        let shifted = starter_square_tiles((7, -3), 2);
        assert!(!shifted.contains(&(7, -3)));
        assert!(shifted.contains(&(9, -5)));
        assert!(!shifted.contains(&(10, -5)));
    }

    fn test_rng(seed: u64) -> impl FnMut() -> u64 {
        let mut s = seed | 1;
        move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        }
    }

    #[test]
    fn path_starts_far_ends_at_the_capital() {
        for seed in 1..40u64 {
            let mut r = test_rng(seed * 7_919);
            let target = crate::capital::PATH_TARGET_MIN + (seed % 4) as i32;
            let path = generate_raid_path(target, 3, 0, 0, |_, _| true, &mut r);
            assert!(path.len() >= 3, "seed {seed}: short path {path:?}");
            assert_eq!(path[path.len() - 1], (0, 0));
            let spawn_dist = tile_distance(path[0].0, path[0].1, 0, 0);
            assert!(
                spawn_dist >= crate::capital::PATH_TARGET_MIN - 1,
                "seed {seed}: spawn at {spawn_dist}, path {path:?}"
            );
            let mut seen = std::collections::HashSet::new();
            for (idx, &(q, r)) in path.iter().enumerate() {
                if let Some(&(pq, pr)) = idx.checked_sub(1).and_then(|i| path.get(i)) {
                    assert_eq!(
                        tile_distance(q, r, pq, pr),
                        1,
                        "seed {seed}: step {pq},{pr} -> {q},{r} in {path:?}"
                    );
                }
                assert!(seen.insert((q, r)), "seed {seed}: revisit {q},{r}");
            }
        }
    }

    #[test]
    fn different_seeds_bend_differently() {
        let traces: Vec<Vec<(i32, i32)>> = (0..8)
            .map(|seed| {
                let mut r = test_rng((seed as u64 + 41) * 12_997);
                generate_raid_path(8, 4, 0, 0, |_, _| true, &mut r)
            })
            .collect();
        let all_same = traces[1..].iter().all(|t| t == &traces[0]);
        assert!(!all_same, "all seeds produced the same trace: {:?}", traces[0]);
    }

    #[test]
    fn sidesteps_bend_the_trace_off_the_straight_line() {
        let mut r = test_rng(5_555_111);
        let path = generate_raid_path(8, 4, 0, 0, |_, _| true, &mut r);
        let straight: Vec<(i32, i32)> =
            idlecore_core::grid::hex_line(path[0].0, path[0].1, 0, 0);
        assert!(
            path.iter().any(|n| !straight.contains(n)),
            "no bends: {path:?} vs line {straight:?}"
        );
    }

    #[test]
    fn water_blocks_the_walk() {
        let mut r = test_rng(2_222);
        let path = generate_raid_path(
            6,
            3,
            0,
            0,
            |q, r| !(q == 1 && r == -1),
            &mut r,
        );
        assert!(!path.contains(&(1, -1)));
        assert_eq!(path[path.len() - 1], (0, 0));
        assert!(path.len() >= 3);
    }
}
