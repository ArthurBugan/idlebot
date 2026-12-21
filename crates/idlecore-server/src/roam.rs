use idlecore_core::affixes as fx;
use spacetimedb::{rand::Rng, ReducerContext, Table};

use idlecore_core::action_combat as ac;
use idlecore_core::defense_config as cfg;
use idlecore_core::earth;
use idlecore_core::grid::global_to_tile;
use idlecore_core::player_combat as combat;

use crate::combat::{emit_player_event, hp_of, is_alive};
use crate::types::{
    capital, hex_coords_of, mob, player, tile_distance, tile_id_of, Mob, Player, CE_MOB_WIND,
    CE_PLAYER_DODGE, CE_PLAYER_HURT,
};

const DT: f64 = idlecore_core::combat_clock::COMBAT_TICK_MS as f64 / 1000.0;
const ROAMER_CAP_FLOOR: usize = 600;
const ROAMER_CAP_PER_PLAYER: usize = 12;
const ROAMER_CAP_CEILING: usize = 2400;

pub fn roamer_cap(online: usize) -> usize {
    online.saturating_mul(ROAMER_CAP_PER_PLAYER).clamp(ROAMER_CAP_FLOOR, ROAMER_CAP_CEILING)
}

pub fn crowd_full(me: (f64, f64), roamers: &[(f64, f64)]) -> bool {
    roamers.iter().filter(|r| dist(me, **r) <= ac::ROAM_COUNT_RADIUS).count() >= ac::ROAM_DENSITY
}
const SEPARATION: f64 = 2.6;
const WANDER_RADIUS: f64 = 10.0;
const PACK_CALL_RADIUS: f64 = 24.0;
const CHASE_SPRINT: f64 = 1.35;
const CHASE_SPRINT_GAP: f64 = 6.0;
const POISE_GAP: u32 = 5;

#[derive(Clone)]
struct Target {
    address: String,
    x: f64,
    y: f64,
    grace: bool,
    hex_id: u64,
    level: u32,
}

fn level_reach(mob_level: u32, player_level: u32) -> f64 {
    if mob_level >= player_level + POISE_GAP {
        1.3
    } else if player_level >= mob_level + 10 {
        0.4
    } else {
        1.0
    }
}

fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

fn set_pos(m: &mut Mob, x: f64, y: f64) {
    m.position_x = x;
    m.position_y = y;
    let (q, r) = global_to_tile(x, y);
    m.hex_q = q;
    m.hex_r = r;
    m.hex_id = tile_id_of(q, r);
}

fn walk(from: (f64, f64), to: (f64, f64), step: f64) -> (f64, f64) {
    let d = dist(from, to);
    if d < 1e-6 || step <= 0.0 {
        return from;
    }
    let s = step.min(d);
    let (ux, uy) = ((to.0 - from.0) / d, (to.1 - from.1) / d);
    let tries = [
        (from.0 + ux * s, from.1 + uy * s),
        (from.0 + ux.signum() * s, from.1),
        (from.0, from.1 + uy.signum() * s),
    ];
    for t in tries {
        if earth::is_land_global(t.0, t.1) {
            return t;
        }
    }
    from
}

fn slide(from: (f64, f64), dir: (f64, f64), len: f64) -> (f64, f64) {
    let mut end = from;
    let steps = (len / 0.5).ceil() as i32;
    for i in 1..=steps {
        let s = (i as f64 * 0.5).min(len);
        let next = (from.0 + dir.0 * s, from.1 + dir.1 * s);
        if !earth::is_land_global(next.0, next.1) {
            break;
        }
        end = next;
    }
    end
}

fn separate(pos: (f64, f64), me: u64, others: &[(u64, f64, f64)]) -> (f64, f64) {
    let mut push = (0.0, 0.0);
    for &(id, x, y) in others {
        if id == me {
            continue;
        }
        let d = dist(pos, (x, y));
        if d < SEPARATION && d > 1e-6 {
            let k = (SEPARATION - d) / SEPARATION * 0.6;
            push.0 += (pos.0 - x) / d * k;
            push.1 += (pos.1 - y) / d * k;
        }
    }
    let to = (pos.0 + push.0, pos.1 + push.1);
    if (push.0, push.1) != (0.0, 0.0) && earth::is_land_global(to.0, to.1) {
        to
    } else {
        pos
    }
}

fn attack_of(m: &Mob, kind: &cfg::MobKind) -> ac::MobAttack {
    let a = ac::mob_profile(kind.name).attack;
    let full = if m.max_hp > 0 { m.max_hp } else { kind.hp };
    if kind.name == "Big Slime" && crate::combat::boss_enraged(m.hp, full) {
        ac::enraged_attack(a)
    } else {
        a
    }
}

pub fn tick_ms(ctx: &ReducerContext, now_ms: u64) {
    let now_s = now_ms / 1000;
    let targets: Vec<Target> = crate::player::online_players(ctx)
        .filter(|p| is_alive(p, now_s))
        .map(|p| Target {
            address: p.address.clone(),
            x: p.position_x,
            y: p.position_y,
            grace: p.grace_until > now_s,
            hex_id: p.hex_id,
            level: p.level.max(1),
        })
        .collect();
    let roamers: Vec<Mob> = ctx
        .db
        .mob()
        .iter()
        .filter(|m| m.capital_id == 0 && crate::types::mob_is_active(m, now_s))
        .collect();
    let spots: Vec<(u64, f64, f64)> = roamers.iter().map(|m| (m.mob_id, m.position_x, m.position_y)).collect();
    let mut attackers: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut pack_targets: std::collections::HashMap<u64, (String, f64, f64)> = std::collections::HashMap::new();
    for m in &roamers {
        if m.pack_id != 0 && !m.aggro_target.is_empty() && m.aggro_until_secs > now_s {
            pack_targets.entry(m.pack_id).or_insert((m.aggro_target.clone(), m.position_x, m.position_y));
        }
    }
    for m in &roamers {
        if m.ai_state == ac::AI_WINDUP && !m.aggro_target.is_empty() {
            *attackers.entry(m.aggro_target.clone()).or_default() += 1;
        }
    }

    let present: Vec<(f64, f64)> = crate::player::online_players(ctx)
        .map(|p| (p.position_x, p.position_y))
        .collect();
    for m in roamers {
        let here = (m.position_x, m.position_y);
        if should_despawn(here, &present) && !crate::world_boss::is_boss(ctx, m.mob_id) {
            ctx.db.mob().mob_id().delete(m.mob_id);
            continue;
        }
        let Some(kind) = cfg::mob_kind(&m.kind) else {
            ctx.db.mob().mob_id().delete(m.mob_id);
            continue;
        };
        let prof = ac::mob_profile(kind.name);
        let mut row = m.clone();

        let mut target = if !row.aggro_target.is_empty() && row.aggro_until_secs > now_s {
            targets.iter().find(|t| t.address == row.aggro_target && !t.grace).cloned()
        } else {
            None
        };
        if let Some(t) = &target {
            if dist(here, (t.x, t.y)) > prof.leash as f64 {
                target = None;
            }
        }
        if target.is_none() && row.ai_state != ac::AI_WINDUP {
            let lost = !row.aggro_target.is_empty();
            if lost {
                row.aggro_target.clear();
                row.aggro_until_secs = 0;
            }
            let radius = if row.elite { prof.aggro_radius * 1.3 } else { prof.aggro_radius } as f64;
            target = targets
                .iter()
                .filter(|t| !t.grace && dist(here, (t.x, t.y)) <= radius * level_reach(row.mob_level, t.level))
                .min_by(|a, b| dist(here, (a.x, a.y)).total_cmp(&dist(here, (b.x, b.y))))
                .cloned();
            if target.is_none() {
                if let Some((addr, px, py)) = pack_targets.get(&row.pack_id) {
                    if row.pack_id != 0 && dist(here, (*px, *py)) <= PACK_CALL_RADIUS {
                        target = targets
                            .iter()
                            .find(|t| &t.address == addr && !t.grace && dist(here, (t.x, t.y)) <= prof.leash as f64)
                            .cloned();
                    }
                }
            }
            if let Some(t) = &target {
                row.aggro_target = t.address.clone();
                row.aggro_until_secs = now_s + combat::MOB_AGGRO_SECS;
                if row.ai_state == ac::AI_IDLE {
                    row.ai_state = ac::AI_NOTICE;
                    row.state_until_ms = now_ms + ac::NOTICE_MS;
                }
            } else {
                if lost && row.max_hp > 0 {
                    row.hp = row.max_hp;
                }
                if row.ai_state == ac::AI_CHASE {
                    row.ai_state = ac::AI_IDLE;
                }
            }
        }
        let pinned = row.pinned_until_secs > now_s;

        match row.ai_state {
            ac::AI_NOTICE | ac::AI_STAGGER => {
                if now_ms >= row.state_until_ms {
                    row.ai_state = if target.is_some() { ac::AI_CHASE } else { ac::AI_IDLE };
                }
            }
            ac::AI_WINDUP => {
                let lock_at = row
                    .state_until_ms
                    .saturating_sub(u64::from(row.windup_ms) * (100 - ac::AIM_TRACK_PCT) / 100);
                if now_ms < lock_at {
                    if let Some(t) = &target {
                        let atk = attack_of(&row, kind);
                        let aim = aim_for(&atk, here, (t.x, t.y));
                        row.aim_x = aim.0;
                        row.aim_y = aim.1;
                    }
                }
                if now_ms >= row.state_until_ms {
                    if let Some(n) = attackers.get_mut(&row.aggro_target) {
                        *n = n.saturating_sub(1);
                    }
                    resolve_attack(ctx, &mut row, kind, &targets, now_ms);
                }
            }
            ac::AI_RECOVER => {
                if now_ms >= row.state_until_ms {
                    row.ai_state = if target.is_some() { ac::AI_CHASE } else { ac::AI_IDLE };
                }
            }
            ac::AI_CHASE => {
                if let Some(t) = &target {
                    let tp = (t.x, t.y);
                    let d = dist(here, tp);
                    let atk = attack_of(&row, kind);
                    let busy = attackers.get(&t.address).copied().unwrap_or(0) >= ac::MAX_ATTACKERS_PER_PLAYER;
                    if d <= atk.trigger_range as f64 && busy {
                        if !prof.rooted && !pinned {
                            let next = separate(circle_step(here, tp, row.mob_id, prof.speed as f64 * 0.55 * DT, atk.trigger_range as f64 * 1.15), row.mob_id, &spots);
                            set_pos(&mut row, next.0, next.1);
                        }
                    } else if d <= atk.trigger_range as f64 {
                        *attackers.entry(t.address.clone()).or_default() += 1;
                        start_windup(ctx, &mut row, atk, tp, t.hex_id, now_ms);
                    } else if !prof.rooted && !pinned {
                        let sprint = if d > atk.trigger_range as f64 + CHASE_SPRINT_GAP { CHASE_SPRINT } else { 1.0 };
                        let swift = if fx::has(row.affixes, fx::SWIFT) { fx::SWIFT_SPEED_MULT } else { 1.0 };
                        let step = prof.speed as f64 * sprint * swift * DT;
                        let to = if prof.keep_away > 0.0 && d < prof.keep_away as f64 {
                            let (ux, uy) = ac::unit(tp, here);
                            (here.0 + ux * 10.0, here.1 + uy * 10.0)
                        } else {
                            tp
                        };
                        let next = separate(walk(here, to, step), row.mob_id, &spots);
                        set_pos(&mut row, next.0, next.1);
                    }
                } else {
                    row.ai_state = ac::AI_IDLE;
                }
            }
            _ => {
                if !prof.rooted && !pinned {
                    let goal = (row.goal_x, row.goal_y);
                    if goal != (0.0, 0.0) && dist(here, goal) < 1.0 {
                        let mut rng = ctx.rng();
                        row.goal_x = 0.0;
                        row.goal_y = 0.0;
                        row.state_until_ms = now_ms + rng.gen_range(1200..4000);
                    } else if goal == (0.0, 0.0) {
                        if now_ms >= row.state_until_ms {
                            let mut rng = ctx.rng();
                            let a: f64 = rng.gen_range(0.0..std::f64::consts::TAU);
                            let r: f64 = rng.gen_range(4.0..WANDER_RADIUS);
                            row.goal_x = here.0 + a.cos() * r;
                            row.goal_y = here.1 + a.sin() * r;
                        }
                    } else {
                        let step = prof.speed as f64 * 0.4 * DT;
                        let next = walk(here, goal, step);
                        if next == here {
                            row.goal_x = 0.0;
                            row.goal_y = 0.0;
                        }
                        let next = separate(next, row.mob_id, &spots);
                        set_pos(&mut row, next.0, next.1);
                    }
                }
            }
        }

        if !same_row(&row, &m) {
            ctx.db.mob().mob_id().update(row);
        }
    }
}

fn same_row(a: &Mob, b: &Mob) -> bool {
    a.position_x == b.position_x
        && a.position_y == b.position_y
        && a.ai_state == b.ai_state
        && a.state_until_ms == b.state_until_ms
        && a.aggro_target == b.aggro_target
        && a.aggro_until_secs == b.aggro_until_secs
        && a.goal_x == b.goal_x
        && a.goal_y == b.goal_y
        && a.attack_shape == b.attack_shape
        && a.hp == b.hp
        && a.beat_count == b.beat_count
}

fn start_windup(
    ctx: &ReducerContext,
    row: &mut Mob,
    atk: ac::MobAttack,
    target: (f64, f64),
    target_hex: u64,
    now_ms: u64,
) {
    let here = (row.position_x, row.position_y);
    let aim = aim_for(&atk, here, target);
    let windup = (atk.windup_ms as f32 * idlecore_core::zones::windup_scale(row.mob_level)).round() as u64;
    row.ai_state = ac::AI_WINDUP;
    row.state_until_ms = now_ms + windup;
    row.windup_ms = windup as u32;
    row.attack_shape = atk.shape as u8;
    row.attack_size = atk.size;
    row.attack_width = atk.width;
    row.aim_x = aim.0;
    row.aim_y = aim.1;
    emit_player_event(ctx, CE_MOB_WIND, target_hex, 0, row.mob_id, &row.kind, now_ms / 1000);
}

fn resolve_attack(ctx: &ReducerContext, row: &mut Mob, kind: &cfg::MobKind, targets: &[Target], now_ms: u64) {
    let atk = attack_of(row, kind);
    let shape = ac::Shape::from_u8(row.attack_shape);
    let origin = (row.position_x, row.position_y);
    let aim = (row.aim_x, row.aim_y);
    let mult = if row.elite { ac::ELITE_DMG_MULT } else { 1.0 };
    let base = idlecore_core::zones::mob_dmg_for_level(kind.dps.max(1), row.mob_level, false);
    let dmg = ((base as f32) * atk.dmg_mult * mult).round() as u32;
    for t in targets.iter().filter(|t| !t.grace) {
        if ac::shape_hits(shape, origin, aim, row.attack_size, row.attack_width, (t.x, t.y), ac::PLAYER_RADIUS) {
            if let Some(p) = ctx.db.player().address().find(&t.address) {
                spacetimedb::log::info!(
                    "MOB-HIT {} {:?} origin=({:.2},{:.2}) aim=({:.2},{:.2}) size={:.1} width={:.1} player_srv=({:.2},{:.2}) d_aim={:.2} d_origin={:.2}",
                    row.kind,
                    shape,
                    origin.0,
                    origin.1,
                    aim.0,
                    aim.1,
                    row.attack_size,
                    row.attack_width,
                    p.position_x,
                    p.position_y,
                    dist(aim, (p.position_x, p.position_y)),
                    dist(origin, (p.position_x, p.position_y)),
                );
                hurt_player(ctx, &p, dmg, &row.kind, row.mob_id, row.mob_level, row.affixes, now_ms);
            }
        }
    }
    if atk.lunge && shape == ac::Shape::Line {
        let end = slide(origin, ac::unit(origin, aim), row.attack_size as f64);
        set_pos(row, end.0, end.1);
    }
    row.beat_count = row.beat_count.wrapping_add(1);
    if kind.name == "Big Slime" && row.beat_count % 2 == 0 {
        let adds = ctx
            .db
            .mob()
            .iter()
            .filter(|o| o.capital_id == 0 && o.pack_id == row.pack_id && o.kind == "Slime")
            .count();
        if adds < 2 {
            spawn_one(ctx, "Slime", (origin.0 + 4.0, origin.1), row.mob_level, false, 0, row.pack_id, now_ms / 1000);
        }
    }
    if fx::has(row.affixes, fx::SUMMONER) && row.beat_count % fx::SUMMON_EVERY_BEATS == 0 {
        let adds = ctx
            .db
            .mob()
            .iter()
            .filter(|o| o.capital_id == 0 && o.pack_id == row.pack_id && !o.elite && o.mob_id != row.mob_id)
            .count();
        if adds < fx::SUMMON_MAX + 2 {
            let a = (row.beat_count as f64) * 2.1;
            let at = (origin.0 + a.cos() * 3.0, origin.1 + a.sin() * 3.0);
            spawn_one(ctx, &row.kind, at, row.mob_level.saturating_sub(2).max(1), false, 0, row.pack_id, now_ms / 1000);
            emit_player_event(ctx, crate::types::CE_SPLASH, row.hex_id, 0, row.mob_id, "summon", now_ms / 1000);
        }
    }
    row.ai_state = ac::AI_RECOVER;
    let recover = if row.elite { atk.recover_ms * ac::ELITE_RECOVER_PCT / 100 } else { atk.recover_ms };
    let recover = if fx::has(row.affixes, fx::SWIFT) { recover * fx::SWIFT_RECOVER_PCT / 100 } else { recover };
    let recover = (recover as f32 * idlecore_core::zones::windup_scale(row.mob_level)).round() as u64;
    row.state_until_ms = now_ms + recover;
    row.attack_shape = 0;
}

fn aim_for(atk: &ac::MobAttack, here: (f64, f64), target: (f64, f64)) -> (f64, f64) {
    match atk.shape {
        ac::Shape::Circle if atk.at_target => target,
        ac::Shape::Circle => ac::slam_center(here, target, atk.size),
        ac::Shape::Ring => here,
        _ => target,
    }
}

pub fn should_despawn(here: (f64, f64), present: &[(f64, f64)]) -> bool {
    present.iter().map(|p| dist(here, *p)).fold(f64::MAX, f64::min) > ac::ROAM_DESPAWN_RADIUS
}

fn circle_step(here: (f64, f64), player: (f64, f64), mob_id: u64, step: f64, keep: f64) -> (f64, f64) {
    let (ux, uy) = ac::unit(player, here);
    let side = if mob_id % 2 == 0 { 1.0 } else { -1.0 };
    let (tx, ty) = (-uy * side, ux * side);
    let d = dist(here, player);
    let radial = ((keep - d) * 0.5).clamp(-step, step);
    let goal = (here.0 + tx * step + ux * radial, here.1 + ty * step + uy * radial);
    walk(here, goal, step.max(radial.abs()))
}

#[allow(clippy::too_many_arguments)]
pub fn hurt_player(ctx: &ReducerContext, p: &Player, dmg: u32, kind: &str, mob_id: u64, mob_level: u32, affixes: u8, now_ms: u64) {
    let now_s = now_ms / 1000;
    if p.dodge_until_ms > now_ms {
        emit_player_event(ctx, CE_PLAYER_DODGE, p.hex_id, 0, mob_id, kind, now_s);
        return;
    }
    let dmg = (dmg as f32 * idlecore_core::zones::incoming_gap_mult(mob_level, p.level)).round() as u32;
    let dmg = dmg.saturating_sub(crate::combat::player_defense(ctx, &p.address)).max(1);
    emit_player_event(ctx, CE_PLAYER_HURT, p.hex_id, 0, mob_id, &format!("{kind}|{dmg}|@{}", p.address), now_s);
    let cur = hp_of(p);
    let mut s = p.clone();
    if cur > dmg {
        s.player_hp = cur - dmg;
        s.hostile_until = now_s + combat::MOB_AGGRO_SECS;
        if fx::has(affixes, fx::POISON) {
            s.poisoned_until = now_s + fx::POISON_SECS;
        }
    } else {
        s.player_hp = 0;
        s.poisoned_until = 0;
        s.death_until = now_s + if crate::party::has_party(ctx, &p.address) { idlecore_core::party::DOWNED_SECS } else { combat::DEATH_RESPAWN_SECS };
        s.dash_until = 0;
        s.dodge_until_ms = 0;
        s.hostile_until = 0;
        s.combo_step = 0;
        spacetimedb::log::info!("PLAYER-DIED {} to {}", p.address, kind);
        crate::loot::drop_on_death(ctx, &p.address, p.position_x, p.position_y, now_s);
    }
    ctx.db.player().address().update(s);
}

#[allow(clippy::too_many_arguments)]
pub fn on_player_hit(m: &mut Mob, attacker: &str, attacker_level: u32, from: (f64, f64), knockback: f32, staggers: bool, now_ms: u64) {
    let now_s = now_ms / 1000;
    m.aggro_target = attacker.to_string();
    m.aggro_until_secs = now_s + combat::MOB_AGGRO_SECS;
    if m.capital_id != 0 {
        return;
    }
    let prof = ac::mob_profile(&m.kind);
    if m.ai_state == ac::AI_IDLE {
        m.ai_state = ac::AI_CHASE;
    }
    let outclassed = m.mob_level >= attacker_level + POISE_GAP;
    let prof = ac::MobProfile { interruptible: prof.interruptible && !outclassed, ..prof };
    let knockback = if outclassed { knockback * 0.2 } else { knockback };
    if staggers && prof.interruptible && !m.elite && m.ai_state == ac::AI_WINDUP {
        m.ai_state = ac::AI_STAGGER;
        m.state_until_ms = now_ms + ac::POISE_BREAK_MS;
        m.attack_shape = 0;
    } else if !m.elite && prof.interruptible && matches!(m.ai_state, ac::AI_CHASE | ac::AI_NOTICE | ac::AI_IDLE) {
        m.ai_state = ac::AI_STAGGER;
        m.state_until_ms = now_ms + ac::FLINCH_MS;
    }
    if !prof.rooted && knockback > 0.0 {
        let kb = if m.elite || m.kind == "Big Slime" { knockback * 0.35 } else { knockback } as f64;
        let here = (m.position_x, m.position_y);
        let (ux, uy) = ac::unit(from, here);
        let end = slide(here, (ux, uy), kb);
        set_pos(m, end.0, end.1);
        if m.ai_state == ac::AI_WINDUP {
            let shape = ac::Shape::from_u8(m.attack_shape);
            if shape == ac::Shape::Ring {
                m.aim_x = end.0;
                m.aim_y = end.1;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_one(ctx: &ReducerContext, kind_name: &str, at: (f64, f64), level: u32, elite: bool, affixes: u8, pack: u64, now_s: u64) -> Option<Mob> {
    let kind = cfg::mob_kind(kind_name)?;
    let hp = ac::mob_hp_for_level(kind.hp, level, elite);
    let (q, r) = global_to_tile(at.0, at.1);
    Some(ctx.db.mob().insert(Mob {
        mob_id: 0,
        capital_id: 0,
        wave_id: 0,
        kind: kind.name.to_string(),
        hex_id: tile_id_of(q, r),
        hex_q: q,
        hex_r: r,
        position_x: at.0,
        position_y: at.1,
        hp,
        step_accum_secs: 0,
        pinned_until_secs: 0,
        aggro_target: String::new(),
        aggro_until_secs: 0,
        pack_id: pack,
        born_at_secs: now_s,
        spawn_at_secs: 0,
        path_idx: 0,
        next_strike_at: 0,
        beat_count: 0,
        next_strike_ms: 0,
        ai_state: ac::AI_IDLE,
        state_until_ms: 0,
        attack_shape: 0,
        aim_x: 0.0,
        aim_y: 0.0,
        attack_size: 0.0,
        attack_width: 0.0,
        windup_ms: 0,
        goal_x: at.0,
        goal_y: at.1,
        elite,
        max_hp: hp,
        mob_level: level.max(1),
        affixes,
    }))
}

pub fn spawner_pass(ctx: &ReducerContext, now_s: u64) {
    let players: Vec<Player> = crate::player::online_players(ctx)
        .filter(|p| is_alive(p, now_s))
        .collect();
    if players.is_empty() {
        return;
    }
    let mut roamers: Vec<(f64, f64)> = ctx
        .db
        .mob()
        .iter()
        .filter(|m| m.capital_id == 0)
        .map(|m| (m.position_x, m.position_y))
        .collect();
    let cap = roamer_cap(players.len());
    if roamers.len() >= cap {
        return;
    }
    let capitals: Vec<(i32, i32)> = ctx
        .db
        .capital()
        .iter()
        .filter(|c| !c.destroyed)
        .map(|c| hex_coords_of(c.hex_id))
        .collect();

    for p in &players {
        let me = (p.position_x, p.position_y);
        if roamers.len() >= cap || crowd_full(me, &roamers) {
            continue;
        }
        let mut rng = ctx.rng();
        if rng.gen_range(0..3u32) != 0 {
            continue;
        }
        for _ in 0..8 {
            let a: f64 = rng.gen_range(0.0..std::f64::consts::TAU);
            let d: f64 = rng.gen_range(ac::ROAM_SPAWN_MIN..ac::ROAM_SPAWN_MAX);
            let at = (me.0 + a.cos() * d, me.1 + a.sin() * d);
            if !earth::is_land_global(at.0, at.1) {
                continue;
            }
            if players.iter().any(|o| dist(at, (o.position_x, o.position_y)) < ac::ROAM_SPAWN_MIN * 0.8) {
                continue;
            }
            let (q, r) = global_to_tile(at.0, at.1);
            if capitals.iter().any(|&(cq, cr)| tile_distance(q, r, cq, cr) <= 4) {
                continue;
            }
            let Some(biome) = earth::biome_at_tile(q, r) else { continue };
            let roster = ac::biome_roster(biome);
            let zone = idlecore_core::zones::zone_level(q, r);
            let level = (zone + rng.gen_range(0..=2u32)).min(idlecore_core::zones::LEVEL_CAP);
            let pack = now_s.wrapping_mul(1_000_003) ^ ctx.random::<u32>() as u64;
            let roll = rng.gen_range(0..100u64);
            if roll < ac::BOSS_CHANCE_PCT {
                spawn_one(ctx, "Big Slime", at, (zone + 3).min(idlecore_core::zones::LEVEL_CAP), false, 0, pack, now_s);
                roamers.push(at);
                spacetimedb::log::info!("ROAM-SPAWN boss near {} at ({:.0},{:.0})", p.address, at.0, at.1);
                break;
            }
            let lead = roster[rng.gen_range(0..roster.len())];
            let rooted = ac::mob_profile(lead).rooted;
            let size = if rooted { 1 } else { rng.gen_range(1..=3usize) };
            for i in 0..size {
                let kind = if i == 0 { lead } else { roster[rng.gen_range(0..roster.len())] };
                let kind = if ac::mob_profile(kind).rooted && i > 0 { lead } else { kind };
                let off = if i == 0 {
                    at
                } else {
                    let oa: f64 = rng.gen_range(0.0..std::f64::consts::TAU);
                    let o = (at.0 + oa.cos() * 4.0, at.1 + oa.sin() * 4.0);
                    if earth::is_land_global(o.0, o.1) { o } else { at }
                };
                let elite = i == 0 && rng.gen_range(0..100u64) < ac::ELITE_CHANCE_PCT;
                let affixes = if elite { idlecore_core::affixes::roll(level, |n| rng.gen_range(0..n)) } else { 0 };
                spawn_one(ctx, kind, off, level, elite, affixes, pack, now_s);
                roamers.push(off);
            }
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn roamer_cap_scales_with_online_players_within_bounds() {
        assert_eq!(super::roamer_cap(0), 600);
        assert_eq!(super::roamer_cap(10), 600);
        assert_eq!(super::roamer_cap(100), 1200);
        assert_eq!(super::roamer_cap(150), 1800);
        assert_eq!(super::roamer_cap(10_000), 2400);
    }

    #[test]
    fn crowd_full_counts_only_nearby_roamers() {
        let near = (10.0, 0.0);
        let far = (500.0, 0.0);
        assert!(!super::crowd_full((0.0, 0.0), &[near, near, near, far, far]));
        assert!(super::crowd_full((0.0, 0.0), &[near, near, near, near]));
        assert!(!super::crowd_full((0.0, 0.0), &[]));
    }

    #[test]
    fn mobs_stay_while_any_online_player_is_near_even_if_downed() {
        assert!(!super::should_despawn((0.0, 0.0), &[(10.0, 0.0)]));
        assert!(super::should_despawn((0.0, 0.0), &[]));
        assert!(super::should_despawn((0.0, 0.0), &[(ac::ROAM_DESPAWN_RADIUS + 1.0, 0.0)]));
        assert!(!super::should_despawn((0.0, 0.0), &[(ac::ROAM_DESPAWN_RADIUS + 1.0, 0.0), (5.0, 5.0)]));
    }

    use super::*;

    fn shore() -> ((f64, f64), (f64, f64)) {
        let (gx, gy) = earth::lonlat_to_global(-8.0, 39.5);
        let mut x = gx;
        while earth::is_land_global(x - 1.0, gy) {
            x -= 1.0;
        }
        ((x, gy), (-1.0, 0.0))
    }

    #[test]
    fn walking_never_enters_water() {
        let (p, dir) = shore();
        assert!(earth::is_land_global(p.0, p.1));
        let sea = (p.0 + dir.0 * 50.0, p.1 + dir.1 * 50.0);
        let mut at = p;
        for _ in 0..40 {
            at = walk(at, sea, 1.5);
            assert!(earth::is_land_global(at.0, at.1), "walked into the sea at {at:?}");
        }
    }

    #[test]
    fn slides_stop_at_the_shore() {
        let (p, dir) = shore();
        let start = (p.0 - dir.0 * 3.0, p.1 - dir.1 * 3.0);
        let end = slide(start, dir, 20.0);
        assert!(earth::is_land_global(end.0, end.1));
        assert!(dist(start, end) < 4.0, "shoved past the shoreline: {start:?} -> {end:?}");
        let inland = (p.0 - dir.0 * 60.0, p.1 - dir.1 * 60.0);
        let far = slide(inland, (-dir.0, -dir.1), 6.0);
        assert!((dist(inland, far) - 6.0).abs() < 1e-6);
    }

    #[test]
    fn separation_pushes_apart() {
        let others = [(1, 0.0, 0.0), (2, 0.5, 0.0)];
        let (gx, gy) = earth::lonlat_to_global(-98.0, 38.5);
        let others: Vec<(u64, f64, f64)> = others.iter().map(|&(i, x, y)| (i, gx + x, gy + y)).collect();
        let me = (gx + 0.5, gy);
        let pushed = separate(me, 2, &others);
        assert!(pushed.0 > me.0, "should move away from the neighbour: {pushed:?}");
    }

    #[test]
    fn waiting_mobs_circle_at_reach() {
        let (gx, gy) = earth::lonlat_to_global(-98.0, 38.5);
        let player = (gx, gy);
        let mut here = (gx + 4.0, gy);
        let start_angle = (here.1 - player.1).atan2(here.0 - player.0);
        for _ in 0..10 {
            here = circle_step(here, player, 2, 0.8, 5.0);
        }
        let d = dist(here, player);
        assert!((d - 5.0).abs() < 1.0, "orbits near the keep distance: {d}");
        let angle = (here.1 - player.1).atan2(here.0 - player.0);
        assert!((angle - start_angle).abs() > 0.5, "actually goes around: {start_angle} -> {angle}");
    }
}
