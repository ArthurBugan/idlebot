use super::*;

pub const TICKS_PER_SEC: u64 = 4;

pub fn offline_regen(cur: u32, max: u32, offline_secs: u64) -> u32 {
    let gained = offline_secs.saturating_mul(TICKS_PER_SEC).saturating_mul(combat::PLAYER_REGEN_PER_TICK as u64);
    (cur as u64).saturating_add(gained).min(max as u64) as u32
}

pub(super) fn player_pass(ctx: &ReducerContext, now: u64) {
    for p in crate::player::online_players(ctx).collect::<Vec<Player>>() {
        if !is_alive(&p, now) {
            continue;
        }
        if respawn_due(p.death_until, now) {
            if crate::depths::wake_outside(ctx, &p, now) {
                continue;
            }
            if let Some((x, y)) = crate::housing::home_spawn(ctx, &p.address) {
                wake_at_home(ctx, &p, x, y, now);
                continue;
            }
            let camp = crate::crafting::bound_campfire(ctx, &p.address);
            let mut s = p.clone();
            let (rq, rr) = respawn_tile(ctx, &p);
            let spot = if camp.is_none() { crate::villages::respawn_spot(ctx, &p, (rq, rr)) } else { None };
            crate::villages::put(&mut s, spot.unwrap_or_else(|| tile_center(rq, rr)));
            let (rq, rr) = (s.hex_q, s.hex_r);
            s.player_hp = max_hp_of(&p);
            s.grace_until = now + combat::RESPAWN_GRACE_SECS;
            s.death_until = 0;
            s.dash_until = 0;
            s.hostile_until = 0;
            ctx.db.player().address().update(s);
            crate::world::ensure_tiles_around(ctx, rq, rr);
            crate::world::ensure_deco_around(ctx, rq, rr);
            tracing::info!("PLAYER-RESPAWN {} at ({rq},{rr})", p.address);
            continue;
        }
        remember_safe_spot(ctx, &p, now);
        let max = max_hp_of(&p);
        let cur = hp_of(&p);
        if p.poisoned_until > now && cur > 1 && !crate::villages::is_safe(&p) {
            let mut s = p.clone();
            s.player_hp = cur.saturating_sub(idlecore_core::affixes::poison_tick(max)).max(1);
            ctx.db.player().address().update(s);
            continue;
        }
        if cur < max && cur > 0 && p.hostile_until < now {
            let mut s = p.clone();
            let regen = if p.rested_until > now { combat::PLAYER_REGEN_PER_TICK * idlecore_core::crafting::RESTED_REGEN_MULT } else { combat::PLAYER_REGEN_PER_TICK };
            s.player_hp = (cur + regen).min(max);
            ctx.db.player().address().update(s);
        }
    }
}

fn wake_at_home(ctx: &ReducerContext, p: &Player, x: f64, y: f64, now: u64) {
    let (q, r) = idlecore_core::grid::global_to_tile(x, y);
    let mut s = p.clone();
    s.hex_id = tile_id_of(q, r);
    s.hex_q = q;
    s.hex_r = r;
    s.position_x = x;
    s.position_y = y;
    s.player_hp = max_hp_of(p);
    s.grace_until = now + combat::RESPAWN_GRACE_SECS;
    s.death_until = 0;
    s.dash_until = 0;
    s.hostile_until = 0;
    ctx.db.player().address().update(s);
    crate::world::ensure_tiles_around(ctx, q, r);
    crate::world::ensure_deco_around(ctx, q, r);
    tracing::info!("PLAYER-RESPAWN {} at home ({q},{r})", p.address);
}

pub(super) const SAFE_SPOT_CALM_SECS: u64 = 8;

pub(super) fn remember_safe_spot(ctx: &ReducerContext, p: &Player, now: u64) {
    use crate::types::{respawn_point, RespawnPoint};
    if p.status != STATUS_ONLINE || p.hostile_until + SAFE_SPOT_CALM_SECS > now {
        return;
    }
    let here = (p.hex_q, p.hex_r);
    if crate::crafting::bound_campfire(ctx, &p.address).is_some() {
        return;
    }
    let stored = ctx.db.respawn_point().player().find(&p.address);
    if stored.as_ref().is_some_and(|s| (s.hex_q, s.hex_r) == here) {
        return;
    }
    if !idlecore_core::zones::is_safe_for(here.0, here.1, p.level) {
        return;
    }
    let row = RespawnPoint { player: p.address.clone(), hex_q: here.0, hex_r: here.1, set_at: now, campfire_id: 0 };
    if stored.is_some() {
        ctx.db.respawn_point().player().update(row);
    } else {
        ctx.db.respawn_point().insert(row);
    }
}

pub fn respawn_tile(ctx: &ReducerContext, p: &Player) -> (i32, i32) {
    use crate::types::respawn_point;
    if let Some(r) = ctx.db.respawn_point().player().find(&p.address) {
        if r.campfire_id == 0 || crate::crafting::bound_campfire(ctx, &p.address).is_some() {
            return (r.hex_q, r.hex_r);
        }
        return idlecore_core::zones::nearest_safe_tile(r.hex_q, r.hex_r, p.level, idlecore_core::zones::SAFE_SEARCH_RADIUS)
            .unwrap_or((r.hex_q, r.hex_r));
    }
    idlecore_core::zones::nearest_safe_tile(p.hex_q, p.hex_r, p.level, idlecore_core::zones::SAFE_SEARCH_RADIUS)
        .unwrap_or((p.hex_q, p.hex_r))
}

pub(crate) fn emit_player_event(
    ctx: &ReducerContext,
    kind: &str,
    target_hex_id: u64,
    wave_id: u64,
    attacker_mob: u64,
    detail: &str,
    now: u64,
) {
    ctx.db.combat_event().insert(crate::types::CombatEvent {
        event_id: 0,
        capital_id: 0,
        wave_id,
        tick_at: now,
        kind: kind.to_string(),
        attacker_mob,
        target_hex_id,
        target_slot_x: -1,
        target_slot_y: -1,
        detail: detail.to_string(),
    });
}

pub fn player_defense(ctx: &ReducerContext, address: &str) -> u32 {
    crate::economy::find_player(ctx, address).map(|p| p.gear_def).unwrap_or(0)
}
