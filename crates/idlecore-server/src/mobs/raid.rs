use super::*;

pub fn raid_lane_target(
    mob_q: i32,
    mob_r: i32,
    path: &[(i32, i32)],
    path_idx: u32,
) -> (usize, (i32, i32)) {
    if path.is_empty() {
        return (0, (mob_q, mob_r));
    }
    let last = path.len().saturating_sub(1);
    let cap = (path_idx as usize).min(last);
    if let Some(j) = path.iter().position(|&n| n == (mob_q, mob_r)) {
        if j > cap {
            return (cap, path[j - 1]);
        }
        let next = (j + 1).min(last);
        return (next, path[next]);
    }
    let mut best: (i32, usize) = (i32::MAX, 0);
    for (i, &(nq, nr)) in path[..=cap].iter().enumerate() {
        let d = tile_distance(mob_q, mob_r, nq, nr);
        if (d, i) < best {
            best = (d, i);
        }
    }
    (best.1, path[best.1])
}

pub(super) fn border_hexes(ctx: &ReducerContext, capital: &Capital) -> Vec<(i32, i32)> {
    let owned: HashSet<u64> = ctx
        .db
        .territory()
        .territory_by_owner()
        .filter(&capital.owner)
        .map(|t| t.hex_id)
        .collect();
    frontier_tiles(&owned, |hex_id| {
        ctx.db
            .hex_tile()
            .hex_id()
            .find(hex_id)
            .map(|t| t.terrain == "Water")
    })
}

pub fn frontier_tiles(
    owned: &HashSet<u64>,
    terrain_of: impl Fn(u64) -> Option<bool>,
) -> Vec<(i32, i32)> {
    let mut borders: Vec<(i32, i32)> = Vec::new();
    let mut seen: HashSet<u64> = HashSet::new();
    for &hex_id in owned {
        let (q, r) = hex_coords_of(hex_id);
        for (nq, nr) in TileCoord::new(q, r).neighbors() {
            let nid = tile_id_of(nq, nr);
            if owned.contains(&nid) || !seen.insert(nid) {
                continue;
            }
            if terrain_of(nid) != Some(false) {
                continue;
            }
            borders.push((nq, nr));
        }
    }
    borders.sort_unstable();
    borders
}

pub(super) const MIN_MARCH_HEXES: i32 = 3;

pub(super) fn walk_out(ctx: &ReducerContext, capital: &Capital, mut q: i32, mut r: i32) -> (i32, i32) {
    let (cq, cr) = hex_coords_of(capital.hex_id);
    for _ in 0..16 {
        if tile_distance(q, r, cq, cr) >= MIN_MARCH_HEXES {
            break;
        }
        let best = TileCoord::new(q, r)
            .neighbors()
            .into_iter()
            .filter(|&(nq, nr)| {
                ctx.db
                    .hex_tile()
                    .hex_id()
                    .find(tile_id_of(nq, nr))
                    .map(|t| t.terrain != "Water")
                    .unwrap_or(true)
            })
            .max_by_key(|&(nq, nr)| tile_distance(nq, nr, cq, cr));
        match best {
            Some((nq, nr)) => {
                q = nq;
                r = nr;
            }
            None => break,
        }
    }
    (q, r)
}

pub(super) fn spawn_wave(ctx: &ReducerContext, capital: &Capital, now: u64) -> bool {
    let claimed = ctx
        .db
        .territory()
        .territory_by_owner()
        .filter(&capital.owner)
        .count();
    let size = cfg::wave_size(claimed, capital.level);
    let wave_index = ctx
        .db
        .raid_wave()
        .wave_by_capital()
        .filter(capital.capital_id)
        .count() as u64;
    let mut composition: Vec<&'static str> =
        cfg::wave_pattern(wave_index, size, capital.level)
            .map(|(_, comp)| comp)
            .unwrap_or_else(|| cfg::wave_composition(size, capital.level));
    if cfg::boss_wave(wave_index, capital.level) {
        if composition.is_empty() {
            composition.push("Big Slime");
        } else {
            composition[0] = "Big Slime";
        }
    }
    let (cq0, cr0) = hex_coords_of(capital.hex_id);
    let mut inner_spots: Vec<(i32, i32)> = ctx
        .db
        .territory()
        .territory_by_owner()
        .filter(&capital.owner)
        .map(|t| hex_coords_of(t.hex_id))
        .filter(|&(q, r)| tile_distance(q, r, cq0, cr0) <= 2)
        .collect();
    inner_spots.sort_unstable();
    let mut inner_iter = inner_spots.into_iter();

    let points: Vec<(i32, i32)> = if !capital.path_hexes.is_empty() {
        vec![(capital.spawn_q, capital.spawn_r)]
    } else {
        let borders = border_hexes(ctx, capital);
        if borders.is_empty() {
            return false;
        }
        pick_border_points(&borders)
            .into_iter()
            .map(|(q, r)| walk_out(ctx, capital, q, r))
            .collect()
    };

    let wave = ctx.db.raid_wave().insert(RaidWave {
        wave_id: 0,
        capital_id: capital.capital_id,
        owner: capital.owner.clone(),
        opened_at: now,
        ended_at: None,
        outcome: None,
    });
    for (i, kind_name) in composition.iter().enumerate() {
        let Some(kind) = cfg::mob_kind(kind_name) else { continue };
        let (sq, sr, spawn_at) = if kind.step_interval_secs == 0 {
            let (iq, ir) = inner_iter.next().unwrap_or(points[i % points.len()]);
            (iq, ir, now)
        } else {
            (
                points[i % points.len()].0,
                points[i % points.len()].1,
                now + i as u64,
            )
        };
        let (sx, sy) = tile_center(sq, sr);
        ctx.db.mob().insert(Mob {
            mob_id: 0,
            capital_id: capital.capital_id,
            wave_id: wave.wave_id,
            kind: kind.name.to_string(),
            hex_id: tile_id_of(sq, sr),
            hex_q: sq,
            hex_r: sr,
            position_x: sx,
            position_y: sy,
            hp: kind.hp,
            step_accum_secs: 0,
            pinned_until_secs: 0,
            aggro_target: String::new(),
            aggro_until_secs: 0,
            pack_id: 0,
            born_at_secs: 0,
            spawn_at_secs: spawn_at,
            path_idx: if capital.path_hexes.is_empty() { 0 } else { 1 },
            next_strike_at: 0,
            beat_count: 0,
            next_strike_ms: 0,
            ai_state: 0,
            state_until_ms: 0,
            attack_shape: 0,
            aim_x: 0.0,
            aim_y: 0.0,
            attack_size: 0.0,
            attack_width: 0.0,
            windup_ms: 0,
            goal_x: 0.0,
            goal_y: 0.0,
            elite: false,
            max_hp: 0,
            mob_level: 1,
            affixes: 0,
        });
    }
    let mut cap_row = capital.clone();
    cap_row.last_raid_at = now;
    ctx.db.capital().capital_id().update(cap_row);
    tracing::info!(
        "WAVE-OPEN capital={} size={size} points={points:?}",
        capital.capital_id
    );
    true
}

pub fn debug_force_wave(ctx: &ReducerContext, address: &str) -> Result<(), String> {
    use crate::capital::find_capital;
    use crate::economy::find_player;
    let p = find_player(ctx, address).ok_or_else(|| "Player not found".to_string())?;
    let capital = find_capital(ctx, &p.address)
        .filter(|c| !c.destroyed)
        .ok_or_else(|| "No capital to raid — place it first".to_string())?;
    let now = now_secs(ctx);
    if spawn_wave(ctx, &capital, now) {
        crate::scheduler::audit(
            ctx,
            "debug_force_wave",
            format!("capital={}", capital.capital_id),
        );
        Ok(())
    } else {
        Err("No legal spawn point for the wave (frontier all water?)".to_string())
    }
}

pub(super) fn close_wave(ctx: &ReducerContext, mut wave: RaidWave, now: u64, outcome: &str) {
    wave.ended_at = Some(now);
    wave.outcome = Some(outcome.to_string());
    ctx.db.raid_wave().wave_id().update(wave);
}

pub fn wave_eligible(
    now: u64,
    grace_until: u64,
    last_raid_at: u64,
    has_open_wave: bool,
) -> bool {
    if has_open_wave {
        return false;
    }
    if now < grace_until {
        return false;
    }
    now.saturating_sub(last_raid_at) >= cfg::WAVE_REATTACK_SECS
}

pub fn pick_border_points(borders: &[(i32, i32)]) -> Vec<(i32, i32)> {
    if borders.is_empty() {
        return Vec::new();
    }
    let take = borders.len().min(2).max(1);
    let stride = borders.len().div_ceil(take);
    borders.iter().step_by(stride).take(take).copied().collect()
}

pub fn raid_tick(ctx: &ReducerContext) {
    let now = now_secs(ctx);

    let stale: Vec<RaidWave> = ctx
        .db
        .raid_wave()
        .iter()
        .filter(|w| w.ended_at.is_none() && now.saturating_sub(w.opened_at) >= cfg::WAVE_TIMEOUT_SECS)
        .collect();
    for wave in stale {
        for excess in ctx
            .db
            .mob()
            .mob_by_capital()
            .filter(wave.capital_id)
            .filter(|m| m.wave_id == wave.wave_id)
        {
            ctx.db.mob().mob_id().delete(excess.mob_id);
        }
        close_wave(ctx, wave, now, "timeout");
    }

    let capitals: Vec<Capital> = ctx.db.capital().iter().filter(|c| !c.destroyed).collect();
    for capital in capitals {
        let has_open_wave = ctx
            .db
            .raid_wave()
            .wave_by_capital()
            .filter(capital.capital_id)
            .any(|w| w.ended_at.is_none());
        if wave_eligible(now, capital.grace_until, capital.last_raid_at, has_open_wave) {
            spawn_wave(ctx, &capital, now);
        }
    }
    crate::scheduler::audit(
        ctx,
        RAID_TICK_AUDIT,
        format!("raid sweep done at {now}"),
    );
}
