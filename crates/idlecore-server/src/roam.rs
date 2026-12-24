use idlecore_core::action_combat::dist;
use idlecore_core::affixes as fx;
use spacetimedb::{rand::Rng, ReducerContext, Table};

use idlecore_core::action_combat as ac;
use idlecore_core::fight;
use idlecore_core::mob_config as cfg;
use idlecore_core::earth;
use idlecore_core::grid::global_to_tile;
use idlecore_core::player_combat as combat;

use crate::combat::{emit_player_event, hp_of, is_alive};
use crate::types::{
    mob, player, resting_ground, tile_id_of, Mob, Player, RestingGround, CE_MOB_WIND,
    CE_PLAYER_DODGE, CE_PLAYER_HURT,
};

const ROAMER_CAP_FLOOR: usize = 600;
const ROAMER_CAP_PER_PLAYER: usize = 12;
const ROAMER_CAP_CEILING: usize = 2400;

pub fn roamer_cap(online: usize) -> usize {
    online.saturating_mul(ROAMER_CAP_PER_PLAYER).clamp(ROAMER_CAP_FLOOR, ROAMER_CAP_CEILING)
}

pub fn crowd_full(me: (f64, f64), roamers: &[(f64, f64)], quiet: &[(f64, f64)]) -> bool {
    roamers.iter().chain(quiet).filter(|r| dist(me, **r) <= ac::ROAM_COUNT_RADIUS).count() >= ac::ROAM_DENSITY
}
const POISE_GAP: u32 = 5;
const PULL_STOP: f64 = 2.4;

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
    if ac::is_colossal(kind.name) && crate::combat::boss_enraged(m.hp, full) {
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
        && a.poise == b.poise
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

pub struct Blow<'a> {
    pub dmg: u32,
    pub source: &'a str,
    pub mob_id: u64,
    pub level: u32,
    pub affixes: u8,
    pub shove_from: Option<(f64, f64)>,
    pub rival: Option<&'a str>,
}

fn reward_dodge(ctx: &ReducerContext, p: &Player, source: &str, mob_id: u64, now_ms: u64) {
    let until = fight::empowered_until(p.dodge_cd_until_ms);
    let perfect = fight::dodged_in_time(p.dodge_cd_until_ms, now_ms);
    let name = if perfect { format!("{source}!") } else { source.to_string() };
    emit_player_event(ctx, CE_PLAYER_DODGE, p.hex_id, 0, mob_id, &idlecore_core::combat_event::dodge_detail(&name, &p.address), now_ms / 1000);
    if perfect && p.empowered_until_ms != until {
        crate::stamina::refund_dodge(ctx, &p.address, now_ms);
        ctx.db.player().address().update(Player { empowered_until_ms: until, ..p.clone() });
    }
}

pub fn hurt_player(ctx: &ReducerContext, p: &Player, blow: Blow, now_ms: u64) {
    let now_s = now_ms / 1000;
    if crate::villages::is_safe(p) {
        return;
    }
    if p.dodge_until_ms > now_ms {
        reward_dodge(ctx, p, blow.source, blow.mob_id, now_ms);
        return;
    }
    let gap = if blow.rival.is_some() { 1.0 } else { idlecore_core::zones::incoming_gap_mult(blow.level, p.level) };
    let dmg = (blow.dmg as f32 * gap).round() as u32;
    let firm = crate::constellation::bonus(ctx, &p.address, idlecore_core::constellation::RESOLVE);
    let powers = crate::powers::of(ctx, &p.address);
    let dmg = idlecore_core::constellation::cut(u64::from(dmg), firm + powers.guard_pct(hp_of(p), crate::combat::max_hp_of(p))) as u32;
    let dmg = dmg.saturating_sub(crate::combat::player_defense(ctx, &p.address)).max(1);
    emit_player_event(ctx, CE_PLAYER_HURT, p.hex_id, 0, blow.mob_id, &idlecore_core::combat_event::strike_detail(blow.source, false, dmg, Some(&p.address)), now_s);
    if let Some(from) = blow.shove_from.filter(|_| !crate::vehicles::sailing(p)) {
        let detail = fight::shove_detail(from, (p.position_x, p.position_y), &p.address);
        emit_player_event(ctx, crate::types::CE_SHOVE, p.hex_id, 0, blow.mob_id, &detail, now_s);
    }
    let cur = hp_of(p);
    let mut s = p.clone();
    crate::vehicles::dismount(ctx, &mut s);
    if cur > dmg {
        s.player_hp = cur - dmg;
        s.hostile_until = now_s + combat::MOB_AGGRO_SECS;
        if fx::has(blow.affixes, fx::POISON) {
            s.poisoned_until = now_s + fx::POISON_SECS;
        }
    } else if crate::powers::cheats_death(ctx, &p.address, &powers, now_ms) {
        s.player_hp = (crate::combat::max_hp_of(p) / 10).max(1);
        s.dodge_until_ms = now_ms + idlecore_core::powers::LAST_STAND_GUARD_MS;
        s.hostile_until = now_s + combat::MOB_AGGRO_SECS;
        emit_player_event(ctx, idlecore_core::combat_event::CE_LAST_STAND, p.hex_id, 0, blow.mob_id, &p.address, now_s);
    } else {
        s.player_hp = 0;
        s.poisoned_until = 0;
        s.death_until = now_s + if crate::party::ally_near(ctx, p, now_s) { idlecore_core::party::DOWNED_SECS } else { combat::DEATH_RESPAWN_SECS };
        s.dash_until = 0;
        s.dodge_until_ms = 0;
        s.empowered_until_ms = 0;
        s.hostile_until = 0;
        s.combo_step = 0;
        spacetimedb::log::info!("PLAYER-DIED {} to {}", p.address, blow.source);
        if !idlecore_core::depths::inside(p.position_x, p.position_y) {
            let guard = if blow.rival.is_some() { 0 } else { crate::loot::DEATH_DROP_LOCK_SECS };
            crate::loot::drop_on_death(ctx, &p.address, p.position_x, p.position_y, now_s, guard);
        }
    }
    ctx.db.player().address().update(s);
    crate::powers::thorns(ctx, p, &powers, blow.mob_id, dmg, now_ms);
}

pub(crate) fn has_poise(m: &Mob) -> bool {
    m.elite || ac::is_colossal(&m.kind)
}

pub struct Shock<'a> {
    pub who: &'a str,
    pub level: u32,
    pub from: (f64, f64),
    pub sw: ac::Swing,
    pub heavy: bool,
}

fn wear_poise(ctx: &ReducerContext, m: &mut Mob, hit: &Shock, outclassed: bool, now_ms: u64) {
    if m.ai_state == ac::AI_STAGGER || m.ai_state == idlecore_core::mob_ai::AI_ROAR {
        return;
    }
    let world = crate::world_boss::is_boss(ctx, m.mob_id);
    let boss = world || ac::is_colossal(&m.kind) || crate::sites::is_boss(ctx, m.mob_id);
    let foes = boss.then(|| if world { crate::world_boss::contributors(ctx, m.mob_id).len().max(1) } else { 1 });
    let add = fight::poise_hit(&hit.sw, hit.heavy, foes, outclassed);
    match fight::poise_after(m.poise, m.poise_ms, now_ms, add) {
        Some(p) => m.poise = p,
        None => {
            m.poise = 0;
            m.ai_state = ac::AI_STAGGER;
            m.state_until_ms = now_ms + if boss { fight::BOSS_STUN_MS } else { fight::ELITE_STUN_MS };
            m.attack_shape = 0;
        }
    }
    m.poise_ms = now_ms;
}

pub fn on_player_hit(ctx: &ReducerContext, m: &mut Mob, hit: &Shock, now_ms: u64) {
    let prof = ac::mob_profile(&m.kind);
    crate::hunt::provoke(ctx, m, hit.who, now_ms);
    let outclassed = m.mob_level >= hit.level + POISE_GAP;
    let interruptible = prof.interruptible && !outclassed && !m.elite;
    let knockback = if outclassed { hit.sw.knockback * 0.2 } else { hit.sw.knockback };
    if has_poise(m) {
        wear_poise(ctx, m, hit, outclassed, now_ms);
    } else if hit.sw.staggers && interruptible && m.ai_state == ac::AI_WINDUP {
        m.ai_state = ac::AI_STAGGER;
        m.state_until_ms = now_ms + ac::POISE_BREAK_MS;
        m.attack_shape = 0;
    } else if interruptible && matches!(m.ai_state, ac::AI_CHASE | ac::AI_NOTICE | ac::AI_IDLE) {
        m.ai_state = ac::AI_STAGGER;
        m.state_until_ms = now_ms + ac::FLINCH_MS;
    }
    if prof.rooted || knockback == 0.0 {
        return;
    }
    let kb = f64::from(if has_poise(m) { knockback * 0.35 } else { knockback });
    let here = (m.position_x, m.position_y);
    let (ux, uy) = ac::unit(hit.from, here);
    let end = if kb > 0.0 {
        slide(here, (ux, uy), kb)
    } else {
        slide(here, (-ux, -uy), pull_length(-kb, dist(hit.from, here)))
    };
    thrown_to(ctx, m, end);
    if m.ai_state == ac::AI_WINDUP && ac::Shape::from_u8(m.attack_shape) == ac::Shape::Ring {
        (m.aim_x, m.aim_y) = (m.position_x, m.position_y);
    }
}

pub fn pull_length(pull: f64, distance: f64) -> f64 {
    pull.min(distance - PULL_STOP).max(0.0)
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
        slow_until_ms: 0,
        poise: 0,
        poise_ms: 0,
    }))
}

pub fn formation(at: (f64, f64), facing: (f64, f64), squad: &[&str]) -> Vec<(f64, f64)> {
    let (ux, uy) = ac::unit(at, facing);
    squad
        .iter()
        .enumerate()
        .map(|(i, kind)| {
            let depth = if ac::mob_profile(kind).keep_away > 0.0 { -5.0 } else { 0.0 };
            let side = (i as f64 - (squad.len() as f64 - 1.0) / 2.0) * 3.2;
            (at.0 + ux * depth - uy * side, at.1 + uy * depth + ux * side)
        })
        .collect()
}

pub fn rest_ground(ctx: &ReducerContext, m: &Mob, now_s: u64) {
    if crate::region_events::owns(ctx, m.pack_id) {
        return;
    }
    ctx.db.resting_ground().insert(RestingGround { rest_id: 0, x: m.position_x, y: m.position_y, until: now_s + ac::ROAM_REST_SECS });
}

fn resting(ctx: &ReducerContext, now_s: u64) -> Vec<(f64, f64)> {
    let (over, live): (Vec<RestingGround>, Vec<RestingGround>) = ctx.db.resting_ground().iter().partition(|g| g.until <= now_s);
    for g in over {
        ctx.db.resting_ground().rest_id().delete(g.rest_id);
    }
    live.iter().map(|g| (g.x, g.y)).collect()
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

    let quiet = resting(ctx, now_s);
    for p in &players {
        let me = (p.position_x, p.position_y);
        if roamers.len() >= cap || crowd_full(me, &roamers, &quiet) {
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
            if !earth::is_land_global(at.0, at.1) || crate::housing::built_near(ctx, at) || crate::sites::at_peace(ctx, at, now_s) {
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
            let wild = zone > idlecore_core::zones::STARTER_MAX_LEVEL;
            if wild && roll < ac::GIANT_CHANCE_PCT {
                spawn_one(ctx, ac::GIANT_SLIME, at, (zone + 3).min(idlecore_core::zones::LEVEL_CAP), false, 0, pack, now_s);
                roamers.push(at);
                break;
            }
            if wild && roll < ac::GIANT_CHANCE_PCT + ac::GOLDEN_CHANCE_PCT {
                spawn_one(ctx, ac::GOLDEN_SLIME, at, level, false, 0, pack, now_s);
                roamers.push(at);
                break;
            }
            if wild && roll < ac::GIANT_CHANCE_PCT + ac::GOLDEN_CHANCE_PCT + ac::PACK_CHANCE_PCT {
                let packs = ac::biome_packs(biome);
                let squad = packs[rng.gen_range(0..packs.len())];
                for (off, kind) in formation(at, me, squad).into_iter().zip(squad) {
                    let off = if earth::is_land_global(off.0, off.1) { off } else { at };
                    spawn_one(ctx, kind, off, level, false, 0, pack, now_s);
                    roamers.push(off);
                }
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
        assert!(!super::crowd_full((0.0, 0.0), &[near, near, near, far, far], &[]));
        assert!(super::crowd_full((0.0, 0.0), &[near, near, near, near], &[]));
        assert!(!super::crowd_full((0.0, 0.0), &[], &[]));
    }

    #[test]
    fn a_fresh_kill_still_holds_its_place() {
        let (near, far) = ((10.0, 0.0), (500.0, 0.0));
        assert!(super::crowd_full((0.0, 0.0), &[near], &[near, near, near]));
        assert!(!super::crowd_full((0.0, 0.0), &[near], &[near, near, far]));
        assert!(!super::crowd_full((490.0, 0.0), &[near], &[near, near, near]));
    }

    #[test]
    fn mobs_stay_while_any_online_player_is_near_even_if_downed() {
        assert!(!super::should_despawn((0.0, 0.0), &[(10.0, 0.0)]));
        assert!(super::should_despawn((0.0, 0.0), &[]));
        assert!(super::should_despawn((0.0, 0.0), &[(ac::ROAM_DESPAWN_RADIUS + 1.0, 0.0)]));
        assert!(!super::should_despawn((0.0, 0.0), &[(ac::ROAM_DESPAWN_RADIUS + 1.0, 0.0), (5.0, 5.0)]));
    }

    use super::*;

    #[test]
    fn archers_stand_behind_the_spears() {
        let squad = ["Spear Goblin", "Spear Goblin", "Archer Goblin"];
        let at = formation((0.0, 0.0), (50.0, 0.0), &squad);
        assert!(at[2].0 < at[0].0 - 4.0 && (at[0].0 - at[1].0).abs() < 1e-9);
        assert!(dist(at[0], at[1]) > 3.0);
    }

    #[test]
    fn a_pull_never_drags_the_foe_past_the_hero() {
        assert_eq!(pull_length(4.0, 10.0), 4.0);
        assert!((pull_length(4.0, 4.4) - 2.0).abs() < 1e-9);
        assert_eq!(pull_length(4.0, 1.0), 0.0);
    }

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
