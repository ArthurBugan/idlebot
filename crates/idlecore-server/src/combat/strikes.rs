use super::*;

pub(super) fn apply_player_damage_ms(
    ctx: &ReducerContext,
    target: &Player,
    dmg: u32,
    attacker_mob: u64,
    attacker_hex: (i32, i32),
    detail: &str,
    now_ms_val: u64,
) -> bool {
    if target.dodge_until_ms > now_ms_val {
        emit_player_event(
            ctx,
            CE_PLAYER_DODGE,
            target.hex_id,
            0,
            attacker_mob,
            detail,
            now_ms_val / 1000,
        );
        return false;
    }
    let dmg = dmg.saturating_sub(player_defense(ctx, &target.address)).max(1);
    emit_player_event(
        ctx,
        CE_PLAYER_HURT,
        target.hex_id,
        0,
        attacker_mob,
        &idlecore_core::combat_event::strike_detail(detail, false, dmg, None),
        now_ms_val / 1000,
    );
    let cur = hp_of(target);
    let mut s = target.clone();
    if cur > dmg {
        s.player_hp = cur - dmg;
        s.hostile_until = now_ms_val / 1000 + combat::MOB_AGGRO_SECS;
        let (kq, kr) = (
            (target.hex_q - attacker_hex.0).signum(),
            (target.hex_r - attacker_hex.1).signum(),
        );
        if (kq, kr) != (0, 0) {
            let (nq, nr) = (target.hex_q + kq, target.hex_r + kr);
            let land = ctx
                .db
                .hex_tile()
                .hex_id()
                .find(tile_id_of(nq, nr))
                .is_some_and(|t| t.terrain != "Water");
            let walled = hex_walled(ctx, nq, nr);
            if land && !walled {
                s.hex_q = nq;
                s.hex_r = nr;
                s.hex_id = tile_id_of(nq, nr);
                let (kx, ky) = tile_center(nq, nr);
                s.position_x = kx;
                s.position_y = ky;
            }
        }
    } else {
        s.player_hp = 0;
        s.death_until = now_ms_val / 1000 + combat::DEATH_RESPAWN_SECS;
        s.dash_until = 0;
        s.dodge_until_ms = 0;
        s.hostile_until = 0;
        tracing::info!("PLAYER-DIED {} at ({},{})", target.address, target.hex_q, target.hex_r);
        crate::loot::drop_on_death(ctx, &target.address, target.position_x, target.position_y, crate::types::now_secs(ctx));
    }
    ctx.db.player().address().update(s);
    true
}

pub(super) fn roamer_strike(ctx: &ReducerContext, mob_row: &Mob, kind: &cfg::MobKind, now: u64) -> bool {
    if mob_row.next_strike_at == 0 || mob_row.next_strike_at < now {
        let period = u64::from(kind.strike_period_secs.max(1));
        if let Some(mut fresh) = ctx.db.mob().mob_id().find(mob_row.mob_id) {
            fresh.next_strike_at = now + period + (mob_row.mob_id % period);
            ctx.db.mob().mob_id().update(fresh);
        }
        return false;
    }
    match beat_phase(now, mob_row.next_strike_at) {
        BeatPhase::Wind => {
            if let Some(p) = hunted_player(ctx, &mob_row.aggro_target, now) {
                let dist = tile_distance(mob_row.hex_q, mob_row.hex_r, p.hex_q, p.hex_r);
                if dist <= kind.range_hexes {
                    emit_player_event(
                        ctx,
                        CE_MOB_WIND,
                        p.hex_id,
                        0,
                        mob_row.mob_id,
                        kind.name,
                        now,
                    );
                    if let Some(mut fresh) = ctx.db.mob().mob_id().find(mob_row.mob_id) {
                        fresh.beat_count = fresh.beat_count.wrapping_add(1);
                        ctx.db.mob().mob_id().update(fresh);
                    }
                    return true;
                }
            }
            false
        }
        BeatPhase::Strike => {
            let enraged = mob_row.kind == "Big Slime" && boss_enraged(mob_row.hp, kind.hp);
            let period_secs = if enraged {
                kind.strike_period_secs.min(2)
            } else {
                kind.strike_period_secs
            };
            let period = u64::from(period_secs.max(1));
            let base = now + period;
            if let Some(mut fresh) = ctx.db.mob().mob_id().find(mob_row.mob_id) {
                fresh.next_strike_at = base;
                fresh.beat_count = fresh.beat_count.wrapping_add(1);
                ctx.db.mob().mob_id().update(fresh);
            }
            let Some(player_row) = hunted_player(ctx, &mob_row.aggro_target, now) else {
                return false;
            };
            let dist = tile_distance(mob_row.hex_q, mob_row.hex_r, player_row.hex_q, player_row.hex_r);
            if dist > kind.range_hexes {
                return false;
            }
            let mut burst = cfg::strike_burst(kind.dps);
            if mob_row.kind == "Big Slime" {
                burst *= boss_slam_mult(enraged);
            }
            let landed = apply_player_damage(
                ctx,
                &player_row,
                burst,
                mob_row.mob_id,
                (mob_row.hex_q, mob_row.hex_r),
                kind.name,
                now,
            );

            if landed {
                emit_player_event(
                    ctx,
                    if kind.splash {
                        crate::types::CE_BOMB
                    } else if kind.range_hexes > 1 {
                        crate::types::CE_SHOT
                    } else {
                        crate::types::CE_MELEE
                    },
                    player_row.hex_id,
                    0,
                    mob_row.mob_id,
                    kind.name,
                    now,
                );
                archetype_tail(ctx, mob_row, kind, &player_row, burst, now);
                if mob_row.kind == "Big Slime" {
                    boss_summon_beat(ctx, mob_row, now);
                }
            }
            landed
        }
        BeatPhase::Quiet => false,
    }
}

pub(super) fn archetype_tail(
    ctx: &ReducerContext,
    mob_row: &Mob,
    kind: &cfg::MobKind,
    player_row: &Player,
    burst: u32,
    now: u64,
) {
    let Some(arch) = cfg::mob_archetype(&mob_row.kind) else { return };
    match arch {
        cfg::MobArchetype::Skirmisher => {
            let cur = tile_distance(mob_row.hex_q, mob_row.hex_r, player_row.hex_q, player_row.hex_r);
            let (kq, kr) = (
                (mob_row.hex_q - player_row.hex_q).signum(),
                (mob_row.hex_r - player_row.hex_r).signum(),
            );
            if (kq, kr) == (0, 0) {
                return;
            }
            let (nq, nr) = (mob_row.hex_q + kq, mob_row.hex_r + kr);
            let land = ctx
                .db
                .hex_tile()
                .hex_id()
                .find(tile_id_of(nq, nr))
                .is_some_and(|t| t.terrain != "Water");
            let walled = hex_walled(ctx, nq, nr);
            if land
                && !walled
                && kind.step_interval_secs > 0
                && tile_distance(nq, nr, player_row.hex_q, player_row.hex_r) > cur
            {
                if let Some(mut fresh) = ctx.db.mob().mob_id().find(mob_row.mob_id) {
                    fresh.hex_q = nq;
                    fresh.hex_r = nr;
                    fresh.hex_id = tile_id_of(nq, nr);
                    let (kx, ky) = tile_center(nq, nr);
                    fresh.position_x = kx;
                    fresh.position_y = ky;
                    ctx.db.mob().mob_id().update(fresh);
                }
            }
        }
        cfg::MobArchetype::Bomber => {
            let splash = (burst / 2).max(1);
            for st in ctx
                .db
                .defense_structure()
                .iter()
                .filter(|s| {
                    cfg::defense_kind(&s.kind)
                        .is_some_and(|k| !cfg::is_trap(k))
                })
                .collect::<Vec<_>>()
            {
                let (sq, sr) = hex_coords_of(st.hex_id);
                if tile_distance(sq, sr, player_row.hex_q, player_row.hex_r) <= 1 && st.hp > 0 {
                    if st.hp > splash {
                        let mut s = st.clone();
                        s.hp -= splash;
                        ctx.db.defense_structure().structure_id().update(s);
                    } else {
                        let kindd = cfg::defense_kind(&st.kind);
                        if st.kind == cfg::ITEM_STORAGE_CHEST {
                            crate::buildings::refund_chest(ctx, st.structure_id, &st.owner);
                        }
                        let s = st.clone();
                        ctx.db.defense_structure()
                            .structure_id()
                            .delete(s.structure_id);
                        if let Some(k) = kindd {
                            if !cfg::is_trap(k) {
                                let mut reborn = s.clone();
                                reborn.level = crate::buildings::half_level(s.level);
                                reborn.total_xp = 0;
                                reborn.hp = cfg::structure_max_hp(k, reborn.level);
                                ctx.db.defense_structure().insert(reborn);
                            }
                        }
                        emit_player_event(
                            ctx,
                            crate::types::CE_STRUCT_FELL,
                            s.hex_id,
                            0,
                            mob_row.mob_id,
                            &s.kind,
                            now,
                        );
                    }
                }
            }
        }
        _ => {}
    }
}

pub(super) fn boss_summon_beat(ctx: &ReducerContext, mob_row: &Mob, now: u64) {
    let beat = beat_count_of(ctx, mob_row.mob_id);
    if beat % 2 != 0 {
        return;
    }
    let live_adds: u32 = ctx
        .db
        .mob()
        .iter()
        .filter(|m| m.wave_id == mob_row.wave_id)
        .filter(|m| m.capital_id == mob_row.capital_id)
        .filter(|m| m.kind == "Slime")
        .filter(|m| m.spawn_at_secs <= now)
        .count() as u32;
    if live_adds >= 2 {
        return;
    }
    for (nq, nr) in TileCoord::new(mob_row.hex_q, mob_row.hex_r).neighbors() {
        let nid = tile_id_of(nq, nr);
        let land = ctx
            .db
            .hex_tile()
            .hex_id()
            .find(nid)
            .is_some_and(|t| t.terrain != "Water");
        let walled = hex_walled(ctx, nq, nr);
        if !land || walled {
            continue;
        }
        let Some(slime) = cfg::mob_kind("Slime") else { return };
        let (sx, sy) = tile_center(nq, nr);
        ctx.db.mob().insert(Mob {
            mob_id: 0,
            capital_id: mob_row.capital_id,
            wave_id: mob_row.wave_id,
            kind: "Slime".to_string(),
            hex_id: nid,
            hex_q: nq,
            hex_r: nr,
            position_x: sx,
            position_y: sy,
            hp: slime.hp,
            step_accum_secs: 0,
            pinned_until_secs: 0,
            aggro_target: mob_row.aggro_target.clone(),
            aggro_until_secs: now + combat::MOB_AGGRO_SECS,
            pack_id: 0,
            born_at_secs: 0,
            spawn_at_secs: now,
            path_idx: mob_row.path_idx,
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
        emit_player_event(
            ctx,
            crate::types::CE_SPLASH,
            nid,
            mob_row.wave_id,
            mob_row.mob_id,
            "summon",
            now,
        );
        return;
    }
}

pub(super) fn beat_count_of(ctx: &ReducerContext, mob_id: u64) -> u32 {
    ctx.db
        .mob()
        .mob_id()
        .find(mob_id)
        .map(|m| m.beat_count)
        .unwrap_or(0)
}

pub(super) fn apply_player_damage(
    ctx: &ReducerContext,
    target: &Player,
    dmg: u32,
    attacker_mob: u64,
    attacker_hex: (i32, i32),
    detail: &str,
    now: u64,
) -> bool {
    if target.dash_until > now {
        emit_player_event(
            ctx,
            CE_PLAYER_DODGE,
            target.hex_id,
            0,
            attacker_mob,
            detail,
            now,
        );
        return false;
    }
    let dmg = dmg.saturating_sub(player_defense(ctx, &target.address)).max(1);
    let cur = hp_of(target);
    emit_player_event(
        ctx,
        CE_PLAYER_HURT,
        target.hex_id,
        0,
        attacker_mob,
        &idlecore_core::combat_event::strike_detail(detail, false, dmg, None),
        now,
    );
    let mut s = target.clone();
    if cur > dmg {
        s.player_hp = cur - dmg;
        s.hostile_until = now + combat::MOB_AGGRO_SECS;
        let (kq, kr) = (
            (target.hex_q - attacker_hex.0).signum(),
            (target.hex_r - attacker_hex.1).signum(),
        );
        if (kq, kr) != (0, 0) {
            let (nq, nr) = (target.hex_q + kq, target.hex_r + kr);
            let land = ctx
                .db
                .hex_tile()
                .hex_id()
                .find(tile_id_of(nq, nr))
                .is_some_and(|t| t.terrain != "Water");
            let walled = hex_walled(ctx, nq, nr);
            if land && !walled {
                s.hex_q = nq;
                s.hex_r = nr;
                s.hex_id = tile_id_of(nq, nr);
                let (kx, ky) = tile_center(nq, nr);
                s.position_x = kx;
                s.position_y = ky;
            }
        }
    } else {
        s.player_hp = 0;
        s.death_until = now + combat::DEATH_RESPAWN_SECS;
        s.dash_until = 0;
        s.hostile_until = 0;
        tracing::info!("PLAYER-DIED {} at ({},{})", target.address, target.hex_q, target.hex_r);
        crate::loot::drop_on_death(ctx, &target.address, target.position_x, target.position_y, crate::types::now_secs(ctx));
    }
    ctx.db.player().address().update(s);
    true
}

pub(super) fn hunted_player(ctx: &ReducerContext, address: &str, now: u64) -> Option<Player> {
    if address.is_empty() {
        return None;
    }
    ctx.db
        .player()
        .address()
        .find(&address.to_string())
        .filter(|p| p.status == STATUS_ONLINE && is_alive(p, now) && p.grace_until <= now)
}
