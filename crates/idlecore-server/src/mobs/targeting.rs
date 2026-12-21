use super::*;

pub(super) const ENCIRCLE_RING: [(i32, i32); 8] = [
    (-1, -1),
    (1, -1),
    (-1, 1),
    (1, 1),
    (-1, 0),
    (1, 0),
    (0, -1),
    (0, 1),
];

pub fn encircle_spot(rank: u32) -> (i32, i32) {
    ENCIRCLE_RING[(rank % ENCIRCLE_RING.len() as u32) as usize]
}

pub fn step_toward_hex_avoiding(
    q: i32,
    r: i32,
    target_q: i32,
    target_r: i32,
    blocked: &std::collections::HashSet<(i32, i32)>,
) -> Option<(i32, i32)> {
    let cur = tile_distance(q, r, target_q, target_r);
    TileCoord::new(q, r)
        .neighbors()
        .into_iter()
        .filter(|&(nq, nr)| !blocked.contains(&(nq, nr)))
        .filter(|&(nq, nr)| tile_distance(nq, nr, target_q, target_r) < cur)
        .min_by_key(|&(nq, nr)| tile_distance(nq, nr, target_q, target_r))
}

pub fn nearest_wall_target(
    walls: &[(u64, i32, i32)],
    from: (i32, i32),
    target: (i32, i32),
    max_dist: i32,
) -> Option<u64> {
    walls
        .iter()
        .copied()
        .filter(|&(_, wq, wr)| tile_distance(from.0, from.1, wq, wr) <= max_dist)
        .min_by_key(|&(sid, wq, wr)| {
            (
                tile_distance(from.0, from.1, wq, wr),
                tile_distance(wq, wr, target.0, target.1),
                sid,
            )
        })
        .map(|(sid, _, _)| sid)
}

pub fn engagement_target(
    nearby: &[(u64, i32)],
    capital_dist: i32,
    range: i32,
) -> (Option<u64>, bool) {
    if let Some(&(sid, _)) = nearby
        .iter()
        .filter(|(_, d)| *d <= range)
        .min_by_key(|&(id, d)| (d, id))
    {
        return (Some(sid), false);
    }
    if capital_dist <= 1 {
        return (None, true);
    }
    (None, false)
}

pub fn sapper_dps(base: u32, wall_dps: u32, target_is_wall: bool) -> u32 {
    if target_is_wall {
        base + wall_dps
    } else {
        base
    }
}

pub fn splash_targets(
    target: u64,
    nearby: &[(u64, i32)],
) -> Vec<u64> {
    let mut hits: Vec<u64> = nearby
        .iter()
        .filter(|(id, d)| *id != target && *d <= 1)
        .map(|(id, _)| *id)
        .collect();
    hits.sort_unstable();
    hits
}

pub fn engagement_dps(kind: &cfg::MobKind, target_is_wall: bool) -> u32 {
    sapper_dps(kind.dps, kind.wall_dps, target_is_wall)
}

pub(super) enum MarchOutcome {
    Stepped,
    WalledIn(Option<u64>),
    Trapped {
        structure_id: u64,
        hex_id: u64,
        trap_dmg: u32,
        pin_secs: u32,
        trap_kind: &'static str,
    },
}

pub(super) fn march(
    ctx: &ReducerContext,
    mob: &Mob,
    interval: u32,
    target_q: i32,
    target_r: i32,
    blocked: &std::collections::HashSet<(i32, i32)>,
    traps_step: &[(u64, i32, i32, u32, u32, &'static str)],
) -> MarchOutcome {
    let mut row = mob.clone();
    row.step_accum_secs += 1;
    if row.step_accum_secs < interval {
        ctx.db.mob().mob_id().update(row);
        return MarchOutcome::Stepped;
    }
    row.step_accum_secs = 0;
    let next = step_toward_hex_avoiding(mob.hex_q, mob.hex_r, target_q, target_r, blocked);
    if let Some(next) = next {
        let (x, y) = tile_center(next.0, next.1);
        row.hex_q = next.0;
        row.hex_r = next.1;
        row.hex_id = tile_id_of(next.0, next.1);
        row.position_x = x;
        row.position_y = y;
        ctx.db.mob().mob_id().update(row);
        if let Some(trap) = traps_step.iter().find(|(_, q, r, _, _, _)| (q, r) == (&next.0, &next.1)) {
            let &(structure_id, _, _, trap_dmg, pin_secs, trap_kind) = trap;
            return MarchOutcome::Trapped {
                structure_id,
                hex_id: tile_id_of(next.0, next.1),
                trap_dmg,
                pin_secs,
                trap_kind,
            };
        }
        return MarchOutcome::Stepped;
    }
    let walls: Vec<(u64, i32, i32)> = ctx
        .db
        .defense_structure()
        .iter()
        .filter(|s| cfg::defense_kind(&s.kind).is_some_and(|k| k.is_wall))
        .map(|s| {
            let (q, r) = hex_coords_of(s.hex_id);
            (s.structure_id, q, r)
        })
        .collect();
    let chewed = nearest_wall_target(
        &walls,
        (mob.hex_q, mob.hex_r),
        (target_q, target_r),
        1,
    );
    ctx.db.mob().mob_id().update(row);
    MarchOutcome::WalledIn(chewed)
}

pub fn step_toward_hex(q: i32, r: i32, target_q: i32, target_r: i32) -> (i32, i32) {
    TileCoord::new(q, r)
        .neighbors()
        .into_iter()
        .min_by_key(|&(nq, nr)| tile_distance(nq, nr, target_q, target_r))
        .unwrap_or((q, r))
}
