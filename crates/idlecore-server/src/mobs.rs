use spacetimedb::{ReducerContext, Table};
use std::collections::{HashMap, HashSet};
use idlecore_core::defense_config as cfg;
use idlecore_core::grid::TileCoord;

use crate::capital::destroy_capital;
use crate::combat::{kill_or_wound};
use crate::types::{
    capital, combat_event, defense_structure, tile_center, hex_coords_of, tile_distance,
    tile_id_of, hex_tile, mob, now_secs, player, raid_wave, territory, Capital, DefenseStructure, Mob,
    RaidWave, CE_BOMB, CE_CAPITAL_HIT, CE_MELEE, CE_SHOT, CE_SPLASH, CE_STRUCT_FELL, CE_TRAP,
};

const MOB_TICK_AUDIT: &str = "mob_tick";
const RAID_TICK_AUDIT: &str = "raid_tick";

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

fn border_hexes(ctx: &ReducerContext, capital: &Capital) -> Vec<(i32, i32)> {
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

const MIN_MARCH_HEXES: i32 = 3;

fn walk_out(ctx: &ReducerContext, capital: &Capital, mut q: i32, mut r: i32) -> (i32, i32) {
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

fn spawn_wave(ctx: &ReducerContext, capital: &Capital, now: u64) -> bool {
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

fn close_wave(ctx: &ReducerContext, mut wave: RaidWave, now: u64, outcome: &str) {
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

const SLOT_CENTER_X: i32 = -1;
const SLOT_CENTER_Y: i32 = -1;

pub(crate) fn emit_tower_event(
    ctx: &ReducerContext,
    tower: &crate::types::DefenseStructure,
    target_hex_id: u64,
    now: u64,
    shot_dmg: u32,
) {
    let wave_id = ctx
        .db
        .raid_wave()
        .wave_by_capital()
        .filter(tower.capital_id)
        .find(|w| w.ended_at.is_none())
        .map(|w| w.wave_id)
        .unwrap_or(0);
    ctx.db.combat_event().insert(crate::types::CombatEvent {
        event_id: 0,
        capital_id: tower.capital_id,
        wave_id,
        tick_at: now,
        kind: CE_SHOT.to_string(),
        attacker_mob: 0,
        target_hex_id,
        target_slot_x: SLOT_CENTER_X,
        target_slot_y: SLOT_CENTER_Y,
        detail: format!("tower|{shot_dmg}"),
    });
}

fn attack_kind_tag(kind: &cfg::MobKind, target_is_wall: bool) -> &'static str {
    let _ = target_is_wall;
    if kind.splash {
        CE_BOMB
    } else if kind.range_hexes > 1 {
        CE_SHOT
    } else {
        CE_MELEE
    }
}

fn emit_event(
    ctx: &ReducerContext,
    capital_id: u64,
    wave_id: u64,
    now: u64,
    kind: &str,
    attacker_mob: u64,
    target_hex_id: u64,
    target_slot: (i32, i32),
    detail: &str,
) {
    ctx.db.combat_event().insert(crate::types::CombatEvent {
        event_id: 0,
        capital_id,
        wave_id,
        tick_at: now,
        kind: kind.to_string(),
        attacker_mob,
        target_hex_id,
        target_slot_x: target_slot.0,
        target_slot_y: target_slot.1,
        detail: detail.to_string(),
    });
}

const ENCIRCLE_RING: [(i32, i32); 8] = [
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

pub fn tick(ctx: &ReducerContext) {
    crate::combat::tick(ctx);
    let now = now_secs(ctx);
    let towers_all: Vec<DefenseStructure> = ctx.db.defense_structure().iter().collect();
    let traps_burn: Vec<DefenseStructure> = towers_all
        .iter()
        .filter(|s| {
            cfg::defense_kind(&s.kind)
                .is_some_and(|k| k.burn_secs > 0 && k.dps > 0)
        })
        .cloned()
        .collect();
    let traps_step: Vec<(u64, i32, i32, u32, u32, &'static str)> = towers_all
        .iter()
        .filter(|s| {
            cfg::defense_kind(&s.kind).is_some_and(|k| k.trap_dmg > 0 || k.pin_secs > 0)
        })
        .map(|s| {
            let (q, r) = hex_coords_of(s.hex_id);
            let k = cfg::defense_kind(&s.kind).unwrap();
            (
                s.structure_id,
                q,
                r,
                k.trap_dmg,
                k.pin_secs,
                k.name,
            )
        })
        .collect();

    let mut mob_damage: HashMap<u64, u32> = HashMap::new();
    let mut damage_credit: HashMap<u64, String> = HashMap::new();
    let active_mobs: Vec<Mob> = ctx.db.mob().iter().filter(|m| crate::types::mob_is_active(m, now)).collect();
    for tower in towers_all.iter() {
        if cfg::defense_kind(&tower.kind).is_none_or(|k| k.dps == 0 || k.burn_secs > 0) {
            continue;
        }
        let kind = cfg::defense_kind(&tower.kind).unwrap();
        if kind.range_hexes == 0 {
            continue;
        }
        let (tq, tr) = hex_coords_of(tower.hex_id);
        let target = active_mobs
            .iter()
            .filter(|m| m.hp > mob_damage.get(&m.mob_id).copied().unwrap_or(0))
            .filter(|m| tile_distance(m.hex_q, m.hex_r, tq, tr) <= kind.range_hexes as i32)
            .min_by_key(|m| (tile_distance(m.hex_q, m.hex_r, tq, tr), m.mob_id));
        if let Some(target) = target {
            *mob_damage.entry(target.mob_id).or_insert(0) += cfg::structure_dps(kind, tower.level);
            damage_credit
                .entry(target.mob_id)
                .or_insert_with(|| tower.owner.clone());
            crate::mobs::emit_tower_event(
                ctx,
                tower,
                target.hex_id,
                now,
                cfg::structure_dps(kind, tower.level),
            );
        }
    }
    for trap in traps_burn.iter() {
        let kind = cfg::defense_kind(&trap.kind).unwrap();
        let (tq, tr) = hex_coords_of(trap.hex_id);
        let dps = cfg::structure_dps(kind, trap.level);
        for m in active_mobs.iter().filter(|m| tile_distance(m.hex_q, m.hex_r, tq, tr) <= kind.range_hexes as i32) {
            *mob_damage.entry(m.mob_id).or_insert(0) += dps;
            damage_credit
                .entry(m.mob_id)
                .or_insert_with(|| trap.owner.clone());
            emit_event(
                ctx,
                trap.capital_id,
                0,
                now,
                CE_TRAP,
                0,
                trap.hex_id,
                (SLOT_CENTER_X, SLOT_CENTER_Y),
                &format!("fire|{dps}"),
            );
        }
        if trap.hp > 1 {
            let mut row = trap.clone();
            row.hp -= 1;
            ctx.db.defense_structure().structure_id().update(row);
        } else {
            ctx.db.defense_structure().structure_id().delete(trap.structure_id);
            emit_event(
                ctx,
                trap.capital_id,
                0,
                now,
                CE_STRUCT_FELL,
                0,
                trap.hex_id,
                (trap.slot_x, trap.slot_y),
                &trap.kind,
            );
        }
    }

    let capitals: HashMap<u64, Capital> = ctx
        .db
        .capital()
        .iter()
        .map(|c| (c.capital_id, c))
        .collect();
    let mob_rows: Vec<Mob> = ctx.db.mob().iter().collect();
    for mob in mob_rows.iter() {
        let dmg = mob_damage.get(&mob.mob_id).copied().unwrap_or(0);
        if dmg == 0 {
            continue;
        }
        kill_or_wound(ctx, mob, dmg, &capitals, damage_credit.get(&mob.mob_id).map(|s| s.as_str()));
    }

    let mut struct_damage: HashMap<u64, u32> = HashMap::new();
    let mut capital_damage: HashMap<u64, u32> = HashMap::new();
    let tower_hexes: HashMap<u64, (i32, i32, bool)> = towers_all
        .iter()
        .filter(|s| {
            cfg::defense_kind(&s.kind)
                .is_some_and(|k| !cfg::is_trap(k))
        })
        .map(|s| {
            let (q, r) = hex_coords_of(s.hex_id);
            (
                s.structure_id,
                (q, r, cfg::defense_kind(&s.kind).map(|k| k.is_wall).unwrap_or(false)),
            )
        })
        .collect();

    let blocked: std::collections::HashSet<(i32, i32)> = tower_hexes
        .values()
        .filter(|(_, _, w)| *w)
        .map(|(hq, hr, _)| (*hq, *hr))
        .chain(
            capitals.values().map(|c| {
                let (q, r) = hex_coords_of(c.hex_id);
                (q, r)
            }),
        )
        .chain(
            ctx
                .db
                .player()
                .iter()
                .filter(|p| p.status == "online" && crate::combat::is_alive(p, now))
                .map(|p| (p.hex_q, p.hex_r)),
        )
        .collect();
    let frost_spots: Vec<(i32, i32, u32)> = towers_all
        .iter()
        .filter(|s| {
            cfg::defense_kind(&s.kind)
                .is_some_and(|k| k.slow_radius > 0)
        })
        .map(|s| {
            let (q, r) = hex_coords_of(s.hex_id);
            (
                q,
                r,
                cfg::defense_kind(&s.kind).map(|k| k.slow_radius).unwrap_or(0),
            )
        })
        .collect();

    let mut rings: HashMap<u64, u32> = HashMap::new();
    {
        let mut counts: HashMap<(u64, bool), u32> = HashMap::new();
        for mob in mob_rows
            .iter()
            .filter(|m| !mob_damage.contains_key(&m.mob_id))
            .filter(|m| !(m.capital_id == 0 || m.aggro_until_secs > now))
        {
            let Some(kind) = cfg::mob_kind(&mob.kind) else { continue };
            if kind.range_hexes != 1 {
                continue;
            }
            let Some(capital) = capitals.get(&mob.capital_id) else { continue };
            if capital.destroyed {
                continue;
            }
            let (cq, cr) = hex_coords_of(capital.hex_id);
            let nearby: Vec<(u64, i32)> = tower_hexes
                .iter()
                .map(|(sid, (hq, hr, _))| (*sid, tile_distance(mob.hex_q, mob.hex_r, *hq, *hr)))
                .collect();
            let (target_structure, attacking_capital) =
                engagement_target(&nearby, tile_distance(mob.hex_q, mob.hex_r, cq, cr), 1);
            if target_structure.is_none() && !attacking_capital {
                continue;
            }
            let key = (target_structure.unwrap_or(0), attacking_capital);
            let rank = counts.get(&key).copied().unwrap_or(0);
            counts.insert(key, rank + 1);
            rings.insert(mob.mob_id, rank);
        }
    }

    let path_nodes: HashMap<u64, Vec<(i32, i32)>> = capitals
        .values()
        .map(|c| {
            (
                c.capital_id,
                c.path_hexes.iter().map(|&h| hex_coords_of(h)).collect(),
            )
        })
        .collect();

    for mob in mob_rows.iter() {
        if mob_damage.contains_key(&mob.mob_id) {
            continue;
        }
        if !crate::types::mob_is_active(mob, now) {
            continue;
        }
        if mob.capital_id == 0 {
            continue;
        }
        let Some(kind) = cfg::mob_kind(&mob.kind) else {
            ctx.db.mob().mob_id().delete(mob.mob_id);
            continue;
        };
        let Some(capital) = capitals.get(&mob.capital_id) else {
            ctx.db.mob().mob_id().delete(mob.mob_id);
            continue;
        };
        if capital.destroyed {
            ctx.db.mob().mob_id().delete(mob.mob_id);
            continue;
        }
        if let Some((pq, pr)) = crate::combat::hunting_player_hex(ctx, mob, now) {
            let struck = crate::combat::raider_strike(ctx, mob, now);
            if !struck && kind.step_interval_secs > 0 {
                let frozen = frost_spots.iter().any(|(hx, hr, radius)| {
                    tile_distance(mob.hex_q, mob.hex_r, *hx, *hr) <= *radius as i32
                });
                let interval = if frozen {
                    kind.step_interval_secs * 2
                } else {
                    kind.step_interval_secs
                };
                match march(ctx, mob, interval, pq, pr, &blocked, &traps_step) {
                    MarchOutcome::Stepped => {}
                    MarchOutcome::WalledIn(_) => {
                    }
                    MarchOutcome::Trapped {
                        structure_id,
                        hex_id,
                        trap_dmg,
                        pin_secs,
                        trap_kind,
                    } => {
                        let owner = towers_all
                            .iter()
                            .find(|s| s.structure_id == structure_id)
                            .map(|s| s.owner.clone());
                        if let Some(t) = ctx.db.defense_structure().structure_id().find(structure_id) {
                            ctx.db.defense_structure().structure_id().delete(t.structure_id);
                        }
                        emit_event(
                            ctx,
                            capital.capital_id,
                            mob.wave_id,
                            now,
                            CE_TRAP,
                            mob.mob_id,
                            hex_id,
                            (SLOT_CENTER_X, SLOT_CENTER_Y),
                            trap_kind,
                        );
                        if trap_dmg > 0 {
                            let mut fallen = mob.clone();
                            fallen.hex_id = hex_id;
                            kill_or_wound(ctx, &fallen, trap_dmg, &capitals, owner.as_deref());
                            continue;
                        }
                        if pin_secs > 0 {
                            if let Some(mut fresh) = ctx.db.mob().mob_id().find(mob.mob_id) {
                                fresh.pinned_until_secs = now + u64::from(pin_secs);
                                ctx.db.mob().mob_id().update(fresh);
                            }
                        }
                    }
                }
            }
            continue;
        }
        let (cq, cr) = hex_coords_of(capital.hex_id);
        let capital_dist = tile_distance(mob.hex_q, mob.hex_r, cq, cr);

        let nearby: Vec<(u64, i32)> = tower_hexes
            .iter()
            .map(|(sid, (hq, hr, _))| (*sid, tile_distance(mob.hex_q, mob.hex_r, *hq, *hr)))
            .collect();
        let (target_structure, attacking_capital) =
            engagement_target(&nearby, capital_dist, kind.range_hexes);

        let event = |kind_tag: &str, detail: &str, tgt: (u64, (i32, i32))| {
            emit_event(
                ctx,
                capital.capital_id,
                mob.wave_id,
                now,
                kind_tag,
                mob.mob_id,
                tgt.0,
                tgt.1,
                detail,
            );
        };

        if let Some(sid) = target_structure {
            let is_wall = tower_hexes.get(&sid).is_some_and(|(_, _, w)| *w);
            let dmg = engagement_dps(kind, is_wall);
            *struct_damage.entry(sid).or_insert(0) += dmg;
            let (tq, tr) = tower_hexes
                .get(&sid)
                .map(|&(hq, hr, _)| (hq, hr))
                .unwrap_or((mob.hex_q, mob.hex_r));
            event(
                attack_kind_tag(kind, is_wall),
                kind.name,
                (tile_id_of(tq, tr), (SLOT_CENTER_X, SLOT_CENTER_Y)),
            );
            if kind.splash {
                let splash = (kind.dps / 2).max(1);
                for other in splash_targets(sid, &nearby) {
                    *struct_damage.entry(other).or_insert(0) += splash;
                    let (sq2, sr2) = tower_hexes
                        .get(&other)
                        .map(|&(hq, hr, _)| (hq, hr))
                        .unwrap_or((mob.hex_q, mob.hex_r));
                    event(
                        CE_SPLASH,
                        kind.name,
                        (tile_id_of(sq2, sr2), (SLOT_CENTER_X, SLOT_CENTER_Y)),
                    );
                }
            }
        } else if attacking_capital {
            *capital_damage.entry(capital.capital_id).or_insert(0) += kind.dps;
            event(
                attack_kind_tag(kind, false),
                kind.name,
                (capital.hex_id, (SLOT_CENTER_X, SLOT_CENTER_Y)),
            );
        } else if kind.step_interval_secs > 0 {
            if mob.pinned_until_secs > now {
                continue;
            }
            let interval = if frost_spots.iter().any(|(hx, hr, radius)| {
                tile_distance(mob.hex_q, mob.hex_r, *hx, *hr) <= *radius as i32
            }) {
                kind.step_interval_secs * 2
            } else {
                kind.step_interval_secs
            };
            let path_slice = path_nodes
                .get(&capital.capital_id)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let (lane_mob, mq, mr) = if path_slice.is_empty() {
                (mob.clone(), cq, cr)
            } else {
                let (idx, (tq, tr)) =
                    raid_lane_target(mob.hex_q, mob.hex_r, path_slice, mob.path_idx);
                let mut m2 = mob.clone();
                m2.path_idx = idx as u32;
                (m2, tq, tr)
            };
            match march(ctx, &lane_mob, interval, mq, mr, &blocked, &traps_step) {
                MarchOutcome::Stepped => {}
                MarchOutcome::WalledIn(Some(sid)) => {
                    *struct_damage.entry(sid).or_insert(0) += engagement_dps(kind, true);
                    event(
                        CE_MELEE,
                        kind.name,
                        (mob.hex_id, (SLOT_CENTER_X, SLOT_CENTER_Y)),
                    );
                }
                MarchOutcome::WalledIn(None) => {}
                MarchOutcome::Trapped {
                    structure_id,
                    hex_id,
                    trap_dmg,
                    pin_secs,
                    trap_kind,
                } => {
                    if let Some(t) = ctx.db.defense_structure().structure_id().find(structure_id) {
                        ctx.db.defense_structure().structure_id().delete(t.structure_id);
                    }
                    event(
                        CE_TRAP,
                        trap_kind,
                        (hex_id, (SLOT_CENTER_X, SLOT_CENTER_Y)),
                    );
                    if trap_dmg > 0 {
                        let mut fallen = mob.clone();
                        fallen.hex_id = hex_id;
                        kill_or_wound(ctx, &fallen, trap_dmg, &capitals, None);
                        continue;
                    }
                    if pin_secs > 0 {
                        if let Some(mut fresh) = ctx.db.mob().mob_id().find(mob.mob_id) {
                            fresh.pinned_until_secs = now + pin_secs as u64;
                            ctx.db.mob().mob_id().update(fresh);
                        }
                    }
                }
            }
        }
        if let Some(rank) = rings.get(&mob.mob_id).copied() {
            let (tq, tr) = if attacking_capital {
                (cq, cr)
            } else if let Some(sid) = target_structure {
                tower_hexes
                    .get(&sid)
                    .map(|&(hq, hr, _)| (hq, hr))
                    .unwrap_or((mob.hex_q, mob.hex_r))
            } else {
                (mob.hex_q, mob.hex_r)
            };
            let (spotx, spoty) = encircle_spot(rank);
            let (sq, sr) = (tq + spotx, tr + spoty);
            if (mob.hex_q, mob.hex_r) != (sq, sr)
                && tile_distance(mob.hex_q, mob.hex_r, sq, sr) <= 1
                && kind.step_interval_secs > 0
            {
                let mut row = mob.clone();
                row.hex_id = tile_id_of(sq, sr);
                row.hex_q = sq;
                row.hex_r = sr;
                let (mx, my) = tile_center(sq, sr);
                row.position_x = mx;
                row.position_y = my;
                ctx.db.mob().mob_id().update(row);
            }
        }
    }

    let struct_hits = struct_damage.len();
    let capital_hits = capital_damage.len();
    for (sid, dmg) in struct_damage {
        if let Some(mut s) = ctx.db.defense_structure().structure_id().find(sid) {
            if s.hp > dmg {
                s.hp -= dmg;
                ctx.db.defense_structure().structure_id().update(s);
            } else {
                let kind = cfg::defense_kind(&s.kind);
                if s.kind == cfg::ITEM_STORAGE_CHEST {
                    crate::buildings::refund_chest(ctx, sid, &s.owner);
                }
                ctx.db.defense_structure().structure_id().delete(sid);
                if let Some(kind) = kind {
                    if !cfg::is_trap(kind)
                        && capitals.get(&s.capital_id).is_some_and(|c| !c.destroyed)
                    {
                        let level = crate::buildings::half_level(s.level);
                        let mut reborn = s.clone();
                        reborn.level = level;
                        reborn.total_xp = 0;
                        reborn.hp = cfg::structure_max_hp(kind, level);
                        ctx.db.defense_structure().insert(reborn);
                    }
                }
                tracing::info!("STRUCTURE-FELL structure#{sid}");
                emit_event(
                    ctx,
                    s.capital_id,
                    0,
                    now,
                    CE_STRUCT_FELL,
                    0,
                    s.hex_id,
                    (s.slot_x, s.slot_y),
                    &s.kind,
                );
            }
        }
    }
    for (cid, dmg) in capital_damage {
        if let Some(caprow) = capitals.get(&cid).cloned() {
            if caprow.hp > dmg {
                let mut s = caprow.clone();

                s.hp -= dmg;

                ctx.db.capital().capital_id().update(s);
                emit_event(
                    ctx,
                    cid,
                    0,
                    now,
                    CE_CAPITAL_HIT,
                    0,
                    caprow.hex_id,
                    (SLOT_CENTER_X, SLOT_CENTER_Y),
                    "hit",
                );
            } else {
                destroy_capital(ctx, caprow.clone(), now);
            }
        }
    }

    let waves_with_mobs: std::collections::HashSet<u64> =
        ctx.db.mob().iter().filter(|m| m.wave_id != 0).map(|m| m.wave_id).collect();
    let cleared: Vec<RaidWave> = ctx
        .db
        .raid_wave()
        .iter()
        .filter(|w| w.ended_at.is_none())
        .filter(|w| !waves_with_mobs.contains(&w.wave_id))
        .collect();
    for wave in cleared {
        let cid = wave.capital_id;
        let outcome = match capitals.get(&cid) {
            Some(c) if !c.destroyed => "cleared",
            _ => "capital_destroyed",
        };
        close_wave(ctx, wave, now, outcome);
        if outcome == "cleared" {
            for s in ctx.db.defense_structure().structure_by_capital().filter(cid) {
                let Some(kind) = cfg::defense_kind(&s.kind) else { continue };
                let mut row = s.clone();
                row.hp = cfg::structure_max_hp(kind, row.level);
                ctx.db.defense_structure().structure_id().update(row);
            }
        }
    }

    crate::scheduler::audit(
        ctx,
        MOB_TICK_AUDIT,
        format!(
            "tower_shots={} struct_hits={} capital_hits={} at {now}",
            mob_damage.len(),
            struct_hits,
            capital_hits
        ),
    );
}

enum MarchOutcome {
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

fn march(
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

#[cfg(test)]
mod tests {
    use super::*;

    const NO_STRUCTS: [(u64, i32); 0] = [];

    #[test]
    fn mobs_melee_the_nearest_structure_before_the_capital() {
        let nearby = [(7u64, 1)];
        let (target, capital) = engagement_target(&nearby, 1, 1);
        assert_eq!(target, Some(7));
        assert!(!capital);
    }

    #[test]
    fn mobs_only_melee_structures_within_one_hex() {
        let nearby = [(7u64, 2)];
        let (target, capital) = engagement_target(&nearby, 3, 1);
        assert_eq!(target, None);
        assert!(!capital, "capital 3 hexes away is not reachable");
    }

    #[test]
    fn archers_hit_structures_their_measly_melee_kind_would_miss() {
        let nearby = [(7u64, 2)];
        assert_eq!(engagement_target(&nearby, 3, 1).0, None);
        let archer = cfg::mob_kind("Archer Goblin").unwrap();
        let (target, _) = engagement_target(&nearby, 3, archer.range_hexes);
        assert_eq!(target, Some(7), "ranged mobs open fire without closing");
        let far = [(7u64, 4)];
        assert_eq!(engagement_target(&far, 9, archer.range_hexes).0, None);
    }

    #[test]
    fn mobs_hit_the_capital_when_adjacent_and_unobstructed() {
        let (target, capital) = engagement_target(&NO_STRUCTS, 1, 1);
        assert_eq!(target, None);
        assert!(capital);
        let (_, capital0) = engagement_target(&NO_STRUCTS, 0, 1);
        assert!(capital0);
        let (t, c) = engagement_target(&NO_STRUCTS, 4, 1);
        assert_eq!(t, None);
        assert!(!c);
        let (_, capital_far) = engagement_target(&NO_STRUCTS, 2, 3);
        assert!(!capital_far, "archers never snipe the capital at range");
    }

    #[test]
    fn ties_pick_the_deterministic_structure() {
        let nearby = [(99u64, 1), (42u64, 1)];
        let (target, _) = engagement_target(&nearby, 1, 1);
        assert_eq!(target, Some(42));
        let near2 = [(1u64, 0), (2u64, 1)];
        let (target2, _) = engagement_target(&near2, 1, 1);
        assert_eq!(target2, Some(1));
    }

    #[test]
    fn sapper_bonus_only_applies_to_walls() {
        let spear = cfg::mob_kind("Spear Goblin").unwrap();
        assert_eq!(engagement_dps(spear, true), spear.dps + spear.wall_dps);
        assert_eq!(engagement_dps(spear, false), spear.dps, "towers pay full");
        let slime = cfg::mob_kind("Slime").unwrap();
        assert_eq!(engagement_dps(slime, true), slime.dps);
    }

    #[test]
    fn splash_hits_every_other_adjacent_structure() {
        let bomb = cfg::mob_kind("Bomb Goblin").unwrap();
        let nearby = [(42u64, 0), (7u64, 1), (99u64, 1), (100u64, 2)];
        let target = engagement_target(&nearby, 3, bomb.range_hexes).0.unwrap();
        assert_eq!(target, 42);
        assert_eq!(splash_targets(target, &nearby), vec![7, 99], "42 excluded, 100 out of reach");
        assert_eq!(splash_targets(42, &[(42u64, 0)]), Vec::<u64>::new());
    }

    #[test]
    fn march_steps_strictly_toward_the_capital() {
        let mut q = 5;
        let mut r = 0;
        let dist0 = tile_distance(q, r, 0, 0);
        for _ in 0..dist0 {
            let before = tile_distance(q, r, 0, 0);
            let (nq, nr) = step_toward_hex(q, r, 0, 0);
            assert!(
                tile_distance(nq, nr, 0, 0) < before,
                "step ({q},{r}) -> ({nq},{nr}) must close the gap"
            );
            q = nq;
            r = nr;
        }
        assert_eq!((q, r), (0, 0), "march reaches the capital");
        let (mq, mr) = step_toward_hex(-3, 4, 0, 0);
        assert!(tile_distance(mq, mr, 0, 0) < tile_distance(-3, 4, 0, 0));
    }

    #[test]
    fn march_steps_around_walls_and_report_walled_in() {
        use std::collections::HashSet;
        let mut blocked = HashSet::new();
        blocked.insert((4, 0));
        let mut q = 5;
        let mut r = 0;
        for _ in 0..5 {
            let before = tile_distance(q, r, 0, 0);
            let next = step_toward_hex_avoiding(q, r, 0, 0, &blocked);
            let (nq, nr) = next.expect("an open strictly-closing tile exists");
            assert!(tile_distance(nq, nr, 0, 0) < before);
            assert!(
                !blocked.contains(&(nq, nr)),
                "march never steps onto a wall"
            );
            q = nq;
            r = nr;
        }
        assert_eq!((q, r), (0, 0));
        let mut wallring = HashSet::new();
        for dq in -1..=1 {
            for dr in -1..=1 {
                if (dq, dr) != (0, 0) {
                    wallring.insert((dq, dr));
                }
            }
        }
        assert_eq!(step_toward_hex_avoiding(0, 0, 0, 5, &wallring), None);
        let walls = [(42u64, 1, 0), (7u64, 1, 0), (99u64, 3, 0)];
        assert_eq!(nearest_wall_target(&walls, (0, 0), (0, 5), 1), Some(7));
        assert_eq!(
            nearest_wall_target(&walls, (0, 0), (0, 5), 2),
            Some(7),
            "3 out is beyond chew range even when nearest overall"
        );
        assert_eq!(nearest_wall_target(&walls, (0, 0), (0, 5), 0), None);
    }

    #[test]
    fn encircle_ring_spots_are_deterministic_by_rank() {
        assert_eq!(encircle_spot(0), (-1, -1));
        assert_eq!(encircle_spot(1), (1, -1));
        assert_eq!(encircle_spot(7), (0, 1));
        assert_eq!(encircle_spot(8), (-1, -1), "wraps");
        assert_eq!(encircle_spot(16), (-1, -1), "wraps plurally");
        for rank in 0..16u32 {
            let (dx, dy) = encircle_spot(rank);
            assert_eq!(dx.abs().max(dy.abs()), 1, "spot {rank} is ring-adjacent");
        }
    }

    fn capital_at(grace_until: u64, last_raid_at: u64) -> Capital {
        Capital {
            capital_id: 1,
            owner: "addr-A".to_string(),
            hex_id: 0,
            hp: 100,
            level: 1,
            total_xp: 0,
            grace_until,
            placed_at: 0,
            last_raid_at,
            destroyed: false,
            spawn_q: i32::MIN,
            spawn_r: i32::MIN,
            path_hexes: Vec::new(),
        }
    }

    #[test]
    fn wave_grace_suppresses_spawns() {
        let cap = capital_at(5_000, 0);
        assert!(!wave_eligible(4_999, cap.grace_until, cap.last_raid_at, false));
        assert!(wave_eligible(5_000, cap.grace_until, cap.last_raid_at, false));
    }

    #[test]
    fn path_target_walks_the_line_node_by_node() {
        let (sq, sr, cq, cr) = (0, 0, 6, 2);
        let line = idlecore_core::grid::hex_line(sq, sr, cq, cr);
        assert_eq!(raid_lane_target(sq, sr, &line, 1), (1, line[1]));
        let mid = line[3];
        assert_eq!(raid_lane_target(mid.0, mid.1, &line, 4), (4, line[4]));
        let near = line[line.len() - 2];
        assert_eq!(raid_lane_target(near.0, near.1, &line, (line.len() - 1) as u32), (line.len() - 1, (cq, cr)));
        assert_eq!(raid_lane_target(cq, cr, &line, (line.len() - 1) as u32), (line.len() - 1, (cq, cr)));
    }

    #[test]
    fn lane_reentry_never_skips_past_the_claim() {
        let line = idlecore_core::grid::hex_line(0, 0, 6, 0);
        let (cq, cr) = (6, 0);
        let (idx, target) = raid_lane_target(5, -1, &line, 2);
        assert!(idx <= 2, "off-trace re-entry may not claim beyond {idx}");
        assert!(target != (cq, cr) || idx <= 2);
        let (idx, target) = raid_lane_target(2, -1, &line, 3);
        let (d, i) = line[..=3]
            .iter()
            .enumerate()
            .map(|(i, &(nq, nr))| (tile_distance(2, -1, nq, nr), i))
            .min()
            .unwrap();
        assert_eq!(idx, i);
        assert_eq!(target, line[i]);
        assert_eq!(d, tile_distance(2, -1, target.0, target.1));
    }

    #[test]
    fn off_trace_claim_walks_back_instead_of_forward() {
        let line = idlecore_core::grid::hex_line(0, 0, 6, 0);
        let (idx, target) = raid_lane_target(9, 9, &line, 3);
        assert!(idx <= 3, "target index {idx} never beyond the claim");
        assert_eq!(target, line[idx]);
        let (idx, target) = raid_lane_target(4, -1, &line, 3);
        assert_eq!(idx, 3);
        assert_eq!(target, line[3]);
    }

    #[test]
    fn legacy_capital_without_spawn_keeps_free_march() {
        assert_eq!(raid_lane_target(2, 3, &[], 0), (0, (2, 3)));
    }

    #[test]
    fn landing_past_the_claim_re_treads_the_bend() {
        let line = idlecore_core::grid::hex_line(0, 0, 6, 0);
        assert_eq!(raid_lane_target(line[2].0, line[2].1, &line, 1), (1, line[1]));
        let (idx, target) = raid_lane_target(line[3].0, line[3].1, &line, 1);
        assert_eq!(idx, 1, "claim never jumps past a shove");
        assert_eq!(target, line[2]);
        assert_eq!(raid_lane_target(line[1].0, line[1].1, &line, 1), (2, line[2]));
    }

    #[test]
    fn knockback_never_lets_a_raider_skip_a_bend() {
        for seed in 1..25u64 {
            let mut s = seed * 9_317;
            let mut rand = move || {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                s
            };
            let path = crate::capital::generate_raid_path(8, 4, 0, 0, |_, _| true, &mut rand);
            let cap = *path.last().unwrap();
            let blocked: std::collections::HashSet<(i32, i32)> =
                [(cap.0, cap.1)].into_iter().collect();
            let mut mob = path[0];
            let mut claim: u32 = 1;
            let mut steps = 0;
            while steps < 300 {
                if steps == 6 {
                    let side = [(0, -1), (-1, 0), (1, 0), (0, 1), (-1, -1), (1, 1)]
                        [((rand() >> 4) % 6) as usize];
                    mob = (mob.0 + side.0, mob.1 + side.1);
                }
                let (mq, mr) = mob;
                let old_claim = claim;
                let (idx, (tq, tr)) = raid_lane_target(mq, mr, &path, claim);
                claim = idx as u32;
                assert!(
                    idx as u32 <= old_claim + 1,
                    "seed {seed}: claim jumped from a shove (idx {idx} > old {old_claim})"
                );
                if (tq, tr) == (mq, mr) {
                    break;
                }
                let Some(next) = step_toward_hex_avoiding(mq, mr, tq, tr, &blocked) else {
                    break;
                };
                mob = next;
                steps += 1;
            }
            let d = tile_distance(mob.0, mob.1, cap.0, cap.1);
            assert!(
                d <= 1,
                "seed {seed}: knocked raider ended {d} hexes from its capital (path {path:?})"
            );
        }
    }

    #[test]
    fn path_target_at_the_capital_stays_put() {
        let line = idlecore_core::grid::hex_line(0, 0, 4, 2);
        assert_eq!(raid_lane_target(4, 2, &line, (line.len() - 1) as u32), (line.len() - 1, (4, 2)));
    }

    #[test]
    fn stamped_trace_marches_arrive_at_the_capital_ring() {
        for seed in 1..25u64 {
            let mut s = seed * 3_771;
            let mut rand = move || {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                s
            };
            let path = crate::capital::generate_raid_path(8, 4, 0, 0, |_, _| true, &mut rand);
            let cap = *path.last().unwrap();
            let blocked: std::collections::HashSet<(i32, i32)> =
                [(cap.0, cap.1)].into_iter().collect();
            let mut mob = path[0];
            let mut claim: u32 = 1;
            let mut steps = 0;
            let on_trace = true;
            while steps < 200 {
                let (mq, mr) = mob;
                let (idx, (tq, tr)) = raid_lane_target(mq, mr, &path, claim);
                claim = idx as u32;
                if (tq, tr) == (mq, mr) {
                    break;
                }
                let Some(next) = step_toward_hex_avoiding(mq, mr, tq, tr, &blocked) else {
                    break;
                };
                assert!(
                    path.contains(&next),
                    "seed {seed}: mob left the trace at {next:?} (target {tq},{tr}) path {path:?}"
                );
                mob = next;
                steps += 1;
                if mob == cap {
                    break;
                }
            }
            let d = tile_distance(mob.0, mob.1, cap.0, cap.1);
            assert!(
                d <= 1,
                "seed {seed}: mob ended {d} hexes from its capital, never touching it (path {path:?})"
            );
            assert!(steps > 0, "seed {seed}: mob never moved");
            let _ = on_trace;
        }
    }

    #[test]
    fn single_wave_is_an_invariant() {
        let cap = capital_at(0, 0);
        assert!(!wave_eligible(999_999, cap.grace_until, cap.last_raid_at, true));
        assert!(wave_eligible(cfg::WAVE_REATTACK_SECS, cap.grace_until, 0, false));
    }

    #[test]
    fn wave_reattack_window_counts_from_last_raid() {
        let cap = capital_at(0, cfg::WAVE_REATTACK_SECS);
        assert!(!wave_eligible(
            2 * cfg::WAVE_REATTACK_SECS - 1,
            cap.grace_until,
            cap.last_raid_at,
            false
        ));
        assert!(wave_eligible(
            2 * cfg::WAVE_REATTACK_SECS,
            cap.grace_until,
            cap.last_raid_at,
            false
        ));
        assert!(wave_eligible(
            cfg::WAVE_REATTACK_SECS.max(60),
            cap.grace_until,
            capital_at(60, 0).last_raid_at,
            false
        ));
    }

    #[test]
    fn frontier_tiles_skip_water_unowned_unmaterialized_and_duplicates() {
        use std::collections::HashSet;
        let owned: HashSet<u64> = [tile_id_of(0, 0), tile_id_of(1, 0)]
            .into_iter()
            .collect();
        let terrain = |id: u64| -> Option<bool> {
            let c = TileCoord::from_id(id);
            if (c.x, c.y) == (0, 1) {
                return Some(true);
            }
            if (c.x, c.y) == (1, 1) {
                return None;
            }
            Some(false)
        };
        let borders = frontier_tiles(&owned, terrain);
        let frontier_expected = vec![
            (-1, -1), (-1, 0), (-1, 1), (0, -1), (1, -1), (2, -1), (2, 0), (2, 1),
        ];
        assert_eq!(
            borders,
            frontier_expected,
            "sorted, water and unmaterialized skipped, shared frontier deduped"
        );
        for &(q, r) in &borders {
            assert!(!owned.contains(&tile_id_of(q, r)), "border ({q},{r}) must be unowned");
            let is_adjacent = TileCoord::new(q, r)
                .neighbors()
                .iter()
                .any(|&(nq, nr)| owned.contains(&tile_id_of(nq, nr)));
            assert!(is_adjacent, "border ({q},{r}) not adjacent to owned land");
        }
    }

    #[test]
    fn pick_border_points_strides_two_ends() {
        assert_eq!(pick_border_points(&[(3, 4)]), vec![(3, 4)]);
        assert_eq!(pick_border_points(&[(0, 2), (2, 0)]), vec![(0, 2), (2, 0)]);
        let five: Vec<(i32, i32)> = (0..5).map(|i| (i, 0)).collect();
        assert_eq!(pick_border_points(&five), vec![(0, 0), (3, 0)]);
        assert_eq!(pick_border_points(&[]), Vec::<(i32, i32)>::new());
    }
}
