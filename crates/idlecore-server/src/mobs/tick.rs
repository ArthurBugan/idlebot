use super::*;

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
            crate::player::online_players(ctx)
        .filter(|p| crate::combat::is_alive(p, now))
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
