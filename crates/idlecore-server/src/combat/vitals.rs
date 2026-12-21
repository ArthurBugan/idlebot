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
            let camp = crate::crafting::bound_campfire(ctx, &p.address);
            if let Some(capital) = ctx
                .db
                .capital()
                .capital_by_owner()
                .filter(&p.address)
                .find(|c| !c.destroyed)
                .filter(|_| camp.is_none())
            {
                let mut s = p.clone();
                let (cq, cr) = hex_coords_of(capital.hex_id);
                let (cx, cy) = tile_center(cq, cr);
                s.hex_id = capital.hex_id;
                s.hex_q = cq;
                s.hex_r = cr;
                s.position_x = cx;
                s.position_y = cy;
                s.player_hp = max_hp_of(&p);
                s.grace_until = now + combat::RESPAWN_GRACE_SECS;
                s.death_until = 0;
                s.dash_until = 0;
                s.hostile_until = 0;
                ctx.db.player().address().update(s);
                tracing::info!("PLAYER-RESPAWN {}", p.address);
            } else {
                let mut s = p.clone();
                let (rq, rr) = respawn_tile(ctx, &p);
                let (rx, ry) = tile_center(rq, rr);
                s.hex_id = crate::types::tile_id_of(rq, rr);
                s.hex_q = rq;
                s.hex_r = rr;
                s.position_x = rx;
                s.position_y = ry;
                s.player_hp = max_hp_of(&p);
                s.grace_until = now + combat::RESPAWN_GRACE_SECS;
                s.death_until = 0;
                s.dash_until = 0;
                s.hostile_until = 0;
                ctx.db.player().address().update(s);
                crate::world::ensure_tiles_around(ctx, rq, rr);
                crate::world::ensure_deco_around(ctx, rq, rr);
                tracing::info!("PLAYER-RESPAWN {} at ({rq},{rr})", p.address);
            }
            continue;
        }
        remember_safe_spot(ctx, &p, now);
        let max = max_hp_of(&p);
        let cur = hp_of(&p);
        if p.poisoned_until > now && cur > 1 {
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

pub fn raider_strike(ctx: &ReducerContext, mob_row: &Mob, now: u64) -> bool {
    let Some(kind) = cfg::mob_kind(&mob_row.kind) else { return false };
    roamer_strike(ctx, mob_row, kind, now)
}

pub fn hunting_player_hex(ctx: &ReducerContext, mob_row: &Mob, now: u64) -> Option<(i32, i32)> {
    if mob_row.aggro_until_secs <= now {
        return None;
    }
    hunted_player(ctx, &mob_row.aggro_target, now).map(|p| (p.hex_q, p.hex_r))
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

pub(crate) fn hex_walled(ctx: &ReducerContext, q: i32, r: i32) -> bool {
    ctx.db
        .defense_structure()
        .structure_by_hex()
        .filter(tile_id_of(q, r))
        .any(|st| cfg::defense_kind(&st.kind).is_some_and(|k| k.is_wall))
}

pub fn player_defense(ctx: &ReducerContext, address: &str) -> u32 {
    crate::economy::find_player(ctx, address).map(|p| p.gear_def).unwrap_or(0)
}
