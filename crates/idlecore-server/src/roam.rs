use idlecore_core::action_combat::dist;
use idlecore_core::affixes as fx;
use spacetimedb::{rand::Rng, ReducerContext, Table};

use idlecore_core::action_combat as ac;
use idlecore_core::mob_config as cfg;
use idlecore_core::earth;
use idlecore_core::grid::global_to_tile;
use idlecore_core::player_combat as combat;

use crate::combat::{emit_player_event, hp_of, is_alive};
use crate::types::{
    mob, player, tile_id_of, Mob, Player, CE_MOB_WIND,
    CE_PLAYER_DODGE, CE_PLAYER_HURT,
};

const ROAMER_CAP_FLOOR: usize = 600;
const ROAMER_CAP_PER_PLAYER: usize = 12;
const ROAMER_CAP_CEILING: usize = 2400;

pub fn roamer_cap(online: usize) -> usize {
    online.saturating_mul(ROAMER_CAP_PER_PLAYER).clamp(ROAMER_CAP_FLOOR, ROAMER_CAP_CEILING)
}

pub fn crowd_full(me: (f64, f64), roamers: &[(f64, f64)]) -> bool {
    roamers.iter().filter(|r| dist(me, **r) <= ac::ROAM_COUNT_RADIUS).count() >= ac::ROAM_DENSITY
}
const POISE_GAP: u32 = 5;

pub(crate) fn level_reach(mob_level: u32, player_level: u32) -> f64 {
    if mob_level >= player_level + POISE_GAP {
        1.3
    } else if player_level >= mob_level + 10 {
        0.4
    } else {
        1.0
    }
}

pub(crate) fn set_pos(m: &mut Mob, x: f64, y: f64) {
    m.position_x = x;
    m.position_y = y;
    let (q, r) = global_to_tile(x, y);
    m.hex_q = q;
    m.hex_r = r;
    m.hex_id = tile_id_of(q, r);
}

pub(crate) fn thrown_to(ctx: &ReducerContext, m: &mut Mob, to: (f64, f64)) {
    let end = crate::housing::mob_throw(ctx, (m.position_x, m.position_y), to);
    set_pos(m, end.0, end.1);
}

pub(crate) fn walk(from: (f64, f64), to: (f64, f64), step: f64) -> (f64, f64) {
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

pub(crate) fn slide(from: (f64, f64), dir: (f64, f64), len: f64) -> (f64, f64) {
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

pub(crate) fn attack_of(m: &Mob, kind: &cfg::MobKind) -> ac::MobAttack {
    let a = ac::mob_profile(kind.name).attack;
    let full = if m.max_hp > 0 { m.max_hp } else { kind.hp };
    if kind.name == "Big Slime" && crate::combat::boss_enraged(m.hp, full) {
        ac::enraged_attack(a)
    } else {
        a
    }
}

pub(crate) fn same_row(a: &Mob, b: &Mob) -> bool {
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
        && a.max_hp == b.max_hp
        && a.beat_count == b.beat_count
}

pub(crate) fn start_windup(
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

pub(crate) fn aim_for(atk: &ac::MobAttack, here: (f64, f64), target: (f64, f64)) -> (f64, f64) {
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

#[allow(clippy::too_many_arguments)]
pub fn hurt_player(ctx: &ReducerContext, p: &Player, dmg: u32, kind: &str, mob_id: u64, mob_level: u32, affixes: u8, now_ms: u64) {
    let now_s = now_ms / 1000;
    if crate::villages::is_safe(p) {
        return;
    }
    if p.dodge_until_ms > now_ms {
        emit_player_event(ctx, CE_PLAYER_DODGE, p.hex_id, 0, mob_id, kind, now_s);
        return;
    }
    let dmg = (dmg as f32 * idlecore_core::zones::incoming_gap_mult(mob_level, p.level)).round() as u32;
    let firm = crate::constellation::bonus(ctx, &p.address, idlecore_core::constellation::RESOLVE);
    let dmg = idlecore_core::constellation::cut(u64::from(dmg), firm) as u32;
    let dmg = dmg.saturating_sub(crate::combat::player_defense(ctx, &p.address)).max(1);
    emit_player_event(ctx, CE_PLAYER_HURT, p.hex_id, 0, mob_id, &idlecore_core::combat_event::strike_detail(kind, false, dmg, Some(&p.address)), now_s);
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
        if !idlecore_core::depths::inside(p.position_x, p.position_y) {
            crate::loot::drop_on_death(ctx, &p.address, p.position_x, p.position_y, now_s);
        }
    }
    ctx.db.player().address().update(s);
}

#[allow(clippy::too_many_arguments)]
pub fn on_player_hit(ctx: &ReducerContext, m: &mut Mob, attacker: &str, attacker_level: u32, from: (f64, f64), knockback: f32, staggers: bool, now_ms: u64) {
    let prof = ac::mob_profile(&m.kind);
    crate::hunt::provoke(ctx, m, attacker, now_ms);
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
        thrown_to(ctx, m, end);
        let end = (m.position_x, m.position_y);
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
    if idlecore_core::villages::safe(at.0, at.1) {
        return None;
    }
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
        .map(|m| (m.position_x, m.position_y))
        .collect();
    let cap = roamer_cap(players.len());
    if roamers.len() >= cap {
        return;
    }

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
            if !earth::is_land_global(at.0, at.1) || crate::housing::built_near(ctx, at) {
                continue;
            }
            if players.iter().any(|o| dist(at, (o.position_x, o.position_y)) < ac::ROAM_SPAWN_MIN * 0.8) {
                continue;
            }
            let (q, r) = global_to_tile(at.0, at.1);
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
                let elite = i == 0 && rng.gen_range(0..100u64) < ac::ELITE_CHANCE_PCT + idlecore_core::corruption::elite_bonus_pct(crate::corruption::level_at(ctx, q, r));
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
}
