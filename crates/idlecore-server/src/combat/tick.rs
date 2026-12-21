use super::*;

pub fn tick(ctx: &ReducerContext) {
    let now = now_secs(ctx);
    crate::roam::spawner_pass(ctx, now);
    player_pass(ctx, now);
    crate::party::expire_invites(ctx, now);
    crate::world_boss::tick(ctx, now);
    crate::scroll_market::expire(ctx, now);
}

pub(super) fn blast_pass(ctx: &ReducerContext, now_ms: u64) {
    use crate::types::mob_blast;
    let due: Vec<crate::types::MobBlast> = ctx.db.mob_blast().iter().filter(|b| b.detonate_at_ms <= now_ms).collect();
    for b in due {
        ctx.db.mob_blast().blast_id().delete(b.blast_id);
        let hit: Vec<Player> = crate::player::online_players(ctx)
            .filter(|p| is_alive(p, now_ms / 1000) && p.grace_until <= now_ms / 1000)
            .filter(|p| (p.position_x - b.x).hypot(p.position_y - b.y) <= b.radius as f64 + ac::PLAYER_RADIUS as f64)
            .collect();
        for p in hit {
            crate::roam::hurt_player(ctx, &p, b.dmg, &b.kind, 0, b.mob_level, 0, now_ms);
        }
    }
}

pub fn combat_tick(ctx: &ReducerContext) {
    let now = clock_now(ctx);
    blast_pass(ctx, now);
    mob_strike_pass_ms(ctx, now);
    crate::roam::tick_ms(ctx, now);
    crate::loot::pickup_pass(ctx, now);
    crate::bots::tick(ctx, now);
}

pub(super) fn clock_now(ctx: &ReducerContext) -> u64 {
    now_ms(ctx) / clock::COMBAT_TICK_MS * clock::COMBAT_TICK_MS
}

pub(super) fn mob_strike_pass_ms(ctx: &ReducerContext, now: u64) {
    for m in ctx.db.mob().iter().collect::<Vec<Mob>>() {
        if !crate::types::mob_is_active(&m, now / 1000) {
            continue;
        }
        if m.capital_id == 0 {
            continue;
        }
        let Some(kind) = cfg::mob_kind(&m.kind) else { continue };
        if m.capital_id != 0 && m.aggro_target.is_empty() {
            if m.next_strike_ms != 0 {
                if let Some(mut fresh) = ctx.db.mob().mob_id().find(m.mob_id) {
                    fresh.next_strike_ms = 0;
                    ctx.db.mob().mob_id().update(fresh);
                }
            }
            continue;
        }
        if m.aggro_target.is_empty() || m.aggro_until_secs <= now / 1000 {
            if m.next_strike_ms != 0 {
                if let Some(mut fresh) = ctx.db.mob().mob_id().find(m.mob_id) {
                    fresh.next_strike_ms = 0;
                    ctx.db.mob().mob_id().update(fresh);
                }
            }
            continue;
        }
        match clock::beat_phase(now, m.next_strike_ms) {
            clock::BeatPhase::Quiet => {}
            clock::BeatPhase::Wind => {
                if let Some(p) = hunted_player(ctx, &m.aggro_target, now / 1000) {
                    let dist = tile_distance(m.hex_q, m.hex_r, p.hex_q, p.hex_r);
                    let wind_start = m
                        .next_strike_ms
                        .saturating_sub(clock::WINDUP_MS)
                        .div_ceil(clock::COMBAT_TICK_MS)
                        * clock::COMBAT_TICK_MS;
                    if dist <= kind.range_hexes && now == wind_start {
                        emit_player_event(
                            ctx,
                            CE_MOB_WIND,
                            p.hex_id,
                            0,
                            m.mob_id,
                            kind.name,
                            now / 1000,
                        );
                    }
                }
            }
            clock::BeatPhase::Strike => {
                resolve_strike_ms(ctx, &m, kind, now);
            }
        }
    }
}

pub(super) fn resolve_strike_ms(ctx: &ReducerContext, mob_row: &Mob, kind: &cfg::MobKind, now: u64) {
    let period = clock::period_ms(kind.strike_period_secs);
    if let Some(mut fresh) = ctx.db.mob().mob_id().find(mob_row.mob_id) {
        fresh.next_strike_ms = clock::arm_strike(now, period, mob_row.mob_id);
        fresh.beat_count = fresh.beat_count.wrapping_add(1);
        ctx.db.mob().mob_id().update(fresh);
    }
    let Some(player_row) = hunted_player(ctx, &mob_row.aggro_target, now / 1000) else {
        return;
    };
    let dist = tile_distance(mob_row.hex_q, mob_row.hex_r, player_row.hex_q, player_row.hex_r);
    if dist > kind.range_hexes {
        return;
    }
    let enraged = mob_row.kind == "Big Slime" && boss_enraged(mob_row.hp, kind.hp);
    let mut burst = cfg::strike_burst(kind.dps);
    if mob_row.kind == "Big Slime" {
        burst *= boss_slam_mult(enraged);
    }
    let landed = apply_player_damage_ms(
        ctx,
        &player_row,
        burst,
        mob_row.mob_id,
        (mob_row.hex_q, mob_row.hex_r),
        kind.name,
        now,
    );
    if !landed {
        return;
    }
    if let Some(p) = hunted_player(ctx, &mob_row.aggro_target, now / 1000) {
        let kind_row = if kind.splash {
            crate::types::CE_BOMB
        } else if kind.range_hexes > 1 {
            crate::types::CE_SHOT
        } else {
            crate::types::CE_MELEE
        };
        emit_player_event(ctx, kind_row, p.hex_id, 0, mob_row.mob_id, kind.name, now / 1000);
        archetype_tail(ctx, mob_row, kind, &player_row, burst, now / 1000);
    }
}
