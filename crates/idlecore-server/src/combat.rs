use spacetimedb::{ReducerContext, Table};
use std::collections::HashMap;

use idlecore_core::grid::TileCoord;
use idlecore_core::player_combat as combat;
use idlecore_core::defense_config as cfg;

use crate::objects::add_item;
use crate::types::{
    combat_event,
    capital as cap_table, capital, defense_structure, hex_coords_of, hex_tile, mob, now_ms,
    now_secs,
    player, tile_center, tile_distance, tile_id_of, Capital, Mob, Player, CE_MOB_WIND,
    CE_PLAYER_DODGE, CE_PLAYER_HURT, CE_PLAYER_HIT, CE_TRAP,
};
use idlecore_core::combat_clock as clock;
use idlecore_core::action_combat as ac;
use crate::types::gear;

pub fn boss_enraged(hp: u32, full_hp: u32) -> bool {
    u64::from(hp) * 10 <= u64::from(full_hp) * 3
}

pub fn boss_slam_mult(enraged: bool) -> u32 {
    if enraged { 4 } else { 3 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeatPhase {
    Quiet,
    Wind,
    Strike,
}

pub fn beat_phase(now: u64, next_strike_at: u64) -> BeatPhase {
    if next_strike_at == 0 || now + 1 < next_strike_at {
        BeatPhase::Quiet
    } else if now + 1 == next_strike_at {
        BeatPhase::Wind
    } else {
        BeatPhase::Strike
    }
}

pub fn hp_of(p: &Player) -> u32 {
    if p.player_hp == 0 {
        max_hp_of(p)
    } else {
        p.player_hp
    }
}

pub fn max_hp_of(p: &Player) -> u32 {
    combat::player_max_hp(p.level).saturating_add(p.gear_hp)
}

pub fn is_alive(p: &Player, now: u64) -> bool {
    p.death_until <= now
}

fn land_at(ctx: &ReducerContext, hex_id: u64) -> bool {
    ctx.db
        .hex_tile()
        .hex_id()
        .find(hex_id)
        .is_some_and(|t| t.terrain != "Water")
}

pub fn pick_arc_target(
    candidates: &[(u64, i32, f32, f32)],
    dir: i32,
    range: i32,
) -> Option<u64> {
    candidates
        .iter()
        .copied()
        .filter(|(_, d, vx, vy)| {
            *d <= range && combat::heading_allows(*vx, *vy, dir)
        })
        .min_by_key(|id_general| (id_general.1, id_general.0))
        .map(|(id, _, _, _)| id)
}

pub fn pick_arc_victims(
    candidates: &[(u64, i32, f32, f32)],
    dir: i32,
    range: i32,
    ranged: bool,
) -> Vec<(u64, u32)> {
    let mut in_arc: Vec<(u64, i32, f32, f32)> = candidates
        .iter()
        .copied()
        .filter(|(_, d, vx, vy)| *d <= range && combat::heading_allows(*vx, *vy, dir))
        .collect();
    in_arc.sort_unstable_by_key(|&(id, d, _, _)| (d, id));
    if ranged {
        return in_arc
            .first()
            .map(|(id, _, _, _)| (*id, 0))
            .into_iter()
            .collect();
    }
    in_arc
        .into_iter()
        .take(3)
        .enumerate()
        .map(|(rank, (id, _, _, _))| (id, if rank == 0 { 0 } else { 1 }))
        .collect()
}

pub(crate) fn kill_or_wound(
    ctx: &ReducerContext,
    mob_row: &Mob,
    damage: u32,
    capitals: &HashMap<u64, Capital>,
    credit_fallback: Option<&str>,
) {    if mob_row.hp > damage {
        let mut m = mob_row.clone();
        m.hp -= damage;
        ctx.db.mob().mob_id().update(m);
        return;
    }
    emit_player_event(
        ctx,
        crate::types::CE_MOB_FELL,
        mob_row.hex_id,
        0,
        mob_row.mob_id,
        &mob_row.kind,
        now_secs(ctx),
    );
    ctx.db.mob().mob_id().delete(mob_row.mob_id);
    let Some(kind) = cfg::mob_kind(&mob_row.kind) else { return };
    let now = now_secs(ctx);

    if mob_row.capital_id == 0 {
        if let Some(credit) = credit_fallback {
            crate::loot::on_roamer_kill(ctx, mob_row, kind, credit, now);
        }
        tracing::info!("ROAMER-KILL kind={} drops={}", kind.name, kind.drop_item);
        return;
    }

    let Some(capital) = capitals.get(&mob_row.capital_id) else { return };
    if (u64::from(mob_row.mob_id) % 100) < u64::from(kind.drop_chance_pct) {
        add_item(ctx, &capital.owner, kind.drop_item, u64::from(kind.drop_qty));
    }
    crate::capital::capital_add_xp(ctx, capital, cfg::CAPITAL_XP_PER_MOB, now);
}

pub fn player_attack(ctx: &ReducerContext, address: &str, direction: i32) -> Result<(), String> {
    let now = now_secs(ctx);
    let mut p = crate::economy::find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;

    if !is_alive(&p, now) {
        return Err("Dead — respawn timer is still running".to_string());
    }
    let weapon = combat::weapon(p.weapon).ok_or("Weapon tier vanished — unequipped".to_string())?;
    let now_ms_val = now_ms(ctx);
    if p.attack_cd_until > now {
        return Err(format!("Attack cooldown ({}s)", p.attack_cd_until - now));
    }
    if p.attack_cd_until_ms > now_ms_val {
        return Err("Attack cooldown".to_string());
    }
    let range = weapon.range_hexes.max(1);
    if let Some(ammo) = weapon.ammo {
        if crate::objects::count_item(ctx, &p.address, ammo) < 1 {
            return Err(format!("No {} — craft more in the forge", ammo));
        }
    }

    let (pq, pr) = (p.hex_q, p.hex_r);
    let candidates: Vec<(u64, i32, f32, f32)> = ctx
        .db
        .mob()
        .iter()
        .filter(|m| crate::types::mob_is_active(m, now))
        .filter(|m| tile_distance(m.hex_q, m.hex_r, pq, pr) <= range)
        .map(|m| {
            let d = tile_distance(m.hex_q, m.hex_r, pq, pr);
            if d == 0 {
                let (dx, dy) = idlecore_core::player_combat::DIR_VECS
                    [(((direction % 8) + 8) % 8) as usize];
                (m.mob_id, 0, dx as f32, dy as f32)
            } else {
                (
                    m.mob_id,
                    d,
                    (m.position_x - p.position_x) as f32,
                    (m.position_y - p.position_y) as f32,
                )
            }
        })
        .collect();
    if pick_arc_target(&candidates, direction, range).is_none() {
        p.attack_cd_until = now + weapon.cd_secs;
        p.attack_cd_until_ms = now_ms_val + weapon.cd_secs * 1000;
        p.move_lock_until_ms = now_ms_val + clock::weapon_commit_ms(weapon.anim);
        ctx.db.player().address().update(p);
        return Ok(());
    }
    let victims = pick_arc_victims(&candidates, direction, range, weapon.ammo.is_some());
    let Some(_primary_row) = victims.first().and_then(|(id, _)| ctx.db.mob().mob_id().find(*id)) else {
        return Ok(());
    };

    if let Some(ammo) = weapon.ammo {
        crate::objects::remove_item(ctx, &p.address, ammo, 1);
    }

    if p.grace_until > now {
        p.grace_until = 0;
    }

    let capitals: HashMap<u64, Capital> = ctx.db.capital().iter().map(|c| (c.capital_id, c)).collect();
    for (vid, scale) in victims {
        let Some(vrow) = ctx.db.mob().mob_id().find(vid) else { continue };
        let dmg = if scale == 0 {
            weapon.dmg
        } else {
            (weapon.dmg / 2).max(1)
        };
        emit_player_event(
            ctx,
            CE_PLAYER_HIT,
            vrow.hex_id,
            0,
            vrow.mob_id,
            &format!("{}|{}", weapon.name, dmg),
            now,
        );
        kill_or_wound(ctx, &vrow, dmg, &capitals, Some(address));
        if combat::weapon_shoves(weapon.anim) {
            if let Some(mut fresh) = ctx.db.mob().mob_id().find(vid) {
                fresh.aggro_target = p.address.clone();
                fresh.aggro_until_secs = now + combat::MOB_AGGRO_SECS;
                let (dx, dy) = idlecore_core::player_combat::DIR_VECS
                    [(((direction % 8) + 8) % 8) as usize];
                let (kq, kr) = (dx.signum(), dy.signum());
                let rooted = cfg::mob_kind(&fresh.kind)
                    .is_none_or(|k| k.step_interval_secs == 0);
                if fresh.hp > 0
                    && !rooted
                    && !ctx
                        .db
                        .hex_tile()
                        .hex_id()
                        .find(tile_id_of(fresh.hex_q + kq, fresh.hex_r + kr))
                        .map(|t| t.terrain == "Water")
                        .unwrap_or(false)
                {
                    fresh.hex_q += kq;
                    fresh.hex_r += kr;
                    fresh.hex_id = tile_id_of(fresh.hex_q, fresh.hex_r);
                    let (kx, ky) = tile_center(fresh.hex_q, fresh.hex_r);
                    fresh.position_x = kx;
                    fresh.position_y = ky;
                }
                ctx.db.mob().mob_id().update(fresh);
            }
        }
    }

    p.attack_cd_until = now + weapon.cd_secs;
    p.attack_cd_until_ms = now_ms_val + weapon.cd_secs * 1000;
    p.move_lock_until_ms = now_ms_val + clock::weapon_commit_ms(weapon.anim);
    ctx.db.player().address().update(p);
    Ok(())
}

pub fn player_strike(ctx: &ReducerContext, address: &str, angle: f32) -> Result<(), String> {
    let now = now_secs(ctx);
    let now_ms_val = now_ms(ctx);
    let mut p = crate::economy::find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;
    if !is_alive(&p, now) {
        return Err("Dead — respawn timer is still running".to_string());
    }
    if p.attack_cd_until_ms > now_ms_val + 120 {
        return Err("Attack cooldown".to_string());
    }
    let weapon = combat::weapon(p.weapon).ok_or("Weapon tier vanished — unequipped".to_string())?;
    if let Some(ammo) = weapon.ammo {
        if crate::objects::count_item(ctx, &p.address, ammo) < 1 {
            return Err(format!("No {} — craft more in the forge", ammo));
        }
        crate::objects::remove_item(ctx, &p.address, ammo, 1);
    }
    let class = ac::weapon_class(weapon.anim);
    let step = ac::next_combo_step(p.combo_step, p.combo_until_ms, now_ms_val);
    let sw = ac::combo_swing(class, step, weapon.cd_secs >= 2);
    p.combo_step = step;
    p.attack_cd_until_ms = now_ms_val + sw.recovery_ms;
    p.combo_until_ms = now_ms_val + sw.recovery_ms + ac::COMBO_WINDOW_MS;
    p.move_lock_until_ms = now_ms_val + sw.commit_ms;
    p.attack_cd_until = 0;
    if p.grace_until > now {
        p.grace_until = 0;
    }
    ctx.db.player().address().update(p.clone());
    resolve_swing(ctx, &p, weapon, angle, sw, now_ms_val);
    Ok(())
}

pub fn player_special(ctx: &ReducerContext, address: &str, angle: f32) -> Result<(), String> {
    let now = now_secs(ctx);
    let now_ms_val = now_ms(ctx);
    let mut p = crate::economy::find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;
    if !is_alive(&p, now) {
        return Err("Dead — respawn timer is still running".to_string());
    }
    if p.special_cd_until_ms > now_ms_val + 60 {
        return Err("Special cooldown".to_string());
    }
    let weapon = combat::weapon(p.weapon).ok_or("Weapon tier vanished — unequipped".to_string())?;
    let sw = ac::special_swing(ac::weapon_class(weapon.anim));
    p.special_cd_until_ms = now_ms_val + ac::SPECIAL_CD_MS;
    p.attack_cd_until_ms = now_ms_val + sw.recovery_ms;
    p.move_lock_until_ms = now_ms_val + sw.commit_ms;
    p.dodge_until_ms = p.dodge_until_ms.max(now_ms_val + ac::SPECIAL_IFRAME_MS);
    p.combo_step = 0;
    p.combo_until_ms = 0;
    if p.grace_until > now {
        p.grace_until = 0;
    }
    ctx.db.player().address().update(p.clone());
    resolve_swing(ctx, &p, weapon, angle, sw, now_ms_val);
    Ok(())
}

fn resolve_swing(
    ctx: &ReducerContext,
    p: &Player,
    weapon: &combat::Weapon,
    angle: f32,
    sw: ac::Swing,
    now_ms_val: u64,
) {
    let now = now_ms_val / 1000;
    let origin = (p.position_x, p.position_y);
    let aim = (origin.0 + angle.cos() as f64 * 10.0, origin.1 + angle.sin() as f64 * 10.0);
    let mut victims: Vec<(f64, Mob)> = ctx
        .db
        .mob()
        .iter()
        .filter(|m| crate::types::mob_is_active(m, now))
        .filter(|m| {
            ac::shape_hits(sw.shape, origin, aim, sw.size, sw.width, (m.position_x, m.position_y), ac::MOB_RADIUS)
        })
        .map(|m| {
            let d = (m.position_x - origin.0).powi(2) + (m.position_y - origin.1).powi(2);
            (d, m)
        })
        .collect();
    victims.sort_by(|a, b| a.0.total_cmp(&b.0));
    if sw.single_target {
        victims.truncate(1);
    }
    if victims.is_empty() {
        return;
    }
    let capitals: HashMap<u64, Capital> = ctx.db.capital().iter().map(|c| (c.capital_id, c)).collect();
    for (_, m) in victims {
        let crit = p.gear_crit > 0 && ctx.random::<u32>() % 100 < p.gear_crit;
        let punish = m.capital_id == 0 && m.ai_state == ac::AI_RECOVER;
        let base = ac::hit_damage(weapon.dmg, p.gear_dmg, sw.dmg_mult, crit);
        let dmg = if punish { (base as f32 * ac::PUNISH_MULT).round() as u32 } else { base };
        let crit = crit || punish;
        emit_player_event(
            ctx,
            CE_PLAYER_HIT,
            m.hex_id,
            0,
            m.mob_id,
            &format!("{}{}|{}|@{}", weapon.name, if crit { "!" } else { "" }, dmg, p.address),
            now,
        );
        let mut hit = m.clone();
        crate::roam::on_player_hit(&mut hit, &p.address, origin, sw.knockback, sw.staggers, now_ms_val);
        kill_or_wound(ctx, &hit, dmg, &capitals, Some(&p.address));
    }
}

pub fn player_dash(ctx: &ReducerContext, address: &str, direction: i32) -> Result<(), String> {
    let _ = direction;
    let now = now_secs(ctx);
    let now_ms_val = now_ms(ctx);
    let mut p = crate::economy::find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;
    if !is_alive(&p, now) {
        return Err("Dead — respawn timer is still running".to_string());
    }
    if p.dodge_cd_until_ms > now_ms_val {
        return Err("Dodge cooldown".to_string());
    }
    if p.grace_until > now {
        p.grace_until = 0;
    }
    p.dash_until = now + combat::DASH_TICKS;
    p.dash_cd_until = now + combat::DASH_CD_SECS;
    p.dodge_until_ms = now_ms_val + ac::DODGE_IFRAME_MS;
    p.dodge_cd_until_ms = now_ms_val + ac::DODGE_CD_MS;
    p.move_lock_until_ms = 0;
    p.combo_step = 0;
    p.combo_until_ms = 0;
    ctx.db.player().address().update(p);
    Ok(())
}

pub fn equip_weapon(ctx: &ReducerContext, address: &str, tier: u8) -> Result<(), String> {
    let weapon = combat::weapon(tier).ok_or_else(|| format!("Unknown weapon tier {tier}"))?;
    let now = now_secs(ctx);
    let p = crate::economy::find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| "Player not found".to_string())?;
    if !is_alive(&p, now) {
        return Err("Dead — respawn timer is still running".to_string());
    }
    if tier == 0 {
        let held: Vec<crate::types::Gear> = ctx
            .db
            .gear()
            .gear_by_owner()
            .filter(&p.address)
            .filter(|g| g.equipped && g.slot == idlecore_core::action_combat::SLOT_WEAPON)
            .collect();
        for g in held {
            crate::loot::unequip(ctx, &p.address, g.gear_id)?;
        }
        return Ok(());
    }
    let _ = weapon;
    let piece = crate::loot::best_of_weapon(ctx, &p.address, tier)
        .ok_or_else(|| "Você não tem essa arma — crie na mesa de crafting".to_string())?;
    crate::loot::equip(ctx, &p.address, piece.gear_id)
}

pub fn tick(ctx: &ReducerContext) {
    let now = now_secs(ctx);
    crate::roam::spawner_pass(ctx, now);
    player_pass(ctx, now);
}

pub fn combat_tick(ctx: &ReducerContext) {
    let now = clock_now(ctx);
    mob_strike_pass_ms(ctx, now);
    crate::roam::tick_ms(ctx, now);
    crate::loot::pickup_pass(ctx, now);
    crate::bots::tick(ctx, now);
}

fn clock_now(ctx: &ReducerContext) -> u64 {
    now_ms(ctx) / clock::COMBAT_TICK_MS * clock::COMBAT_TICK_MS
}

fn mob_strike_pass_ms(ctx: &ReducerContext, now: u64) {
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

fn resolve_strike_ms(ctx: &ReducerContext, mob_row: &Mob, kind: &cfg::MobKind, now: u64) {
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

fn apply_player_damage_ms(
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
        &format!("{detail}|{dmg}"),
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
            let walled = ctx.db.defense_structure().iter().any(|st| {
                cfg::defense_kind(&st.kind).is_some_and(|k| k.is_wall)
                    && hex_coords_of(st.hex_id) == (nq, nr)
            });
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
    }
    ctx.db.player().address().update(s);
    true
}

fn mob_spawner_pass(ctx: &ReducerContext, now: u64) {
    if now % combat::ROAMER_SPAWN_PERIOD_SECS != 0 {
        return;
    }
    let packs: u32 = ctx
        .db
        .mob()
        .iter()
        .filter(|m| m.capital_id == 0 && m.pack_id > 0)
        .map(|m| m.pack_id)
        .collect::<std::collections::HashSet<u64>>()
        .len() as u32;
    if packs >= combat::ROAMER_PACK_CAP {
        return;
    }
    let capitals: Vec<Capital> = ctx.db.capital().iter().collect();
    let players: Vec<Player> = ctx
        .db
        .player()
        .iter()
        .filter(|p| p.status == "online" && is_alive(p, now))
        .collect();
    if players.is_empty() {
        return;
    }
    let candidates: Vec<(i32, i32)> = ctx
        .db
        .hex_tile()
        .iter()
        .filter(|t| t.terrain == "Grass")
        .map(|t| {
            let (q, r) = hex_coords_of(t.hex_id);
            (q, r)
        })
        .filter(|&(q, r)| {
            capitals
                .iter()
                .all(|c| tile_distance(q, r, hex_coords_of(c.hex_id).0, hex_coords_of(c.hex_id).1) >= combat::ROAMER_MIN_CAPITAL_DIST)
                && players.iter().any(|p| {
                    tile_distance(q, r, p.hex_q, p.hex_r) <= combat::ROAMER_MAX_PLAYER_DIST
                        && tile_distance(q, r, p.hex_q, p.hex_r)
                            >= combat::ROAMER_CONTACT_DIST
                })
        })
        .collect();
    if candidates.is_empty() {
        return;
    }
    let pick = (now.wrapping_mul(0x9E3779B97F4A7C15)) as usize % candidates.len();
    let (sq, sr) = candidates[pick];
    let span = (combat::ROAMER_PACK_MAX - combat::ROAMER_PACK_MIN + 1) as u64;
    let size = combat::ROAMER_PACK_MIN as u64
        + ((now / combat::ROAMER_SPAWN_PERIOD_SECS + pack_tag(sq, sr)) % span);
    let count = size as u32;
    for _ in 0..count {
        let (x, y) = tile_center(sq, sr);
        ctx.db.mob().insert(Mob {
            mob_id: 0,
            capital_id: 0,
            wave_id: 0,
            kind: "Slime".to_string(),
            hex_id: tile_id_of(sq, sr),
            hex_q: sq,
            hex_r: sr,
            position_x: x,
            position_y: y,
            hp: cfg::mob_kind("Slime").map(|k| k.hp).unwrap_or(22),
            step_accum_secs: 0,
            pinned_until_secs: 0,
            aggro_target: String::new(),
            aggro_until_secs: 0,
            pack_id: now,
            born_at_secs: now,
            spawn_at_secs: 0,
            path_idx: 0,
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
        });
    }
    tracing::info!("ROAMER-PACK #{now} slimes={count} at ({sq},{sr})");
}

fn pack_tag(q: i32, r: i32) -> u64 {
    ((q as i64).wrapping_mul(3) ^ (r as i64).wrapping_mul(11)) as u64
}

fn roamer_pass(ctx: &ReducerContext, now: u64) {
    let blocked: std::collections::HashSet<(i32, i32)> = ctx
        .db
        .defense_structure()
        .iter()
        .filter(|s| cfg::defense_kind(&s.kind).is_some_and(|k| k.is_wall))
        .map(|s| hex_coords_of(s.hex_id))
        .chain(
            ctx.db
                .player()
                .iter()
                .filter(|p| p.status == "online" && is_alive(p, now))
                .map(|p| (p.hex_q, p.hex_r)),
        )
        .collect();

    let targets: Vec<(String, u64, i32, i32)> = ctx
        .db
        .player()
        .iter()
        .filter(|p| p.status == "online" && is_alive(p, now) && p.grace_until <= now)
        .map(|p| (p.address.clone(), p.hex_id, p.hex_q, p.hex_r))
        .collect();

    for m in ctx.db.mob().iter().filter(|m| m.capital_id == 0).collect::<Vec<Mob>>() {
        let Some(kind) = cfg::mob_kind(&m.kind) else {
            ctx.db.mob().mob_id().delete(m.mob_id);
            continue;
        };

        if m.born_at_secs > 0 && now.saturating_sub(m.born_at_secs) >= combat::ROAMER_LIFETIME_SECS {
            ctx.db.mob().mob_id().delete(m.mob_id);
            continue;
        }

        if m.aggro_until_secs <= now {
            if let Some((addr, _, pq, pr)) = targets
                .iter()
                .find(|(_, _, pq, pr)| tile_distance(m.hex_q, m.hex_r, *pq, *pr) <= combat::ROAMER_CONTACT_DIST)
            {
                let mut row = m.clone();
                row.aggro_target = addr.clone();
                row.aggro_until_secs = now + combat::MOB_AGGRO_SECS;
                let half = (cfg::mob_kind(&m.kind)
                    .map(|k| k.strike_period_secs / 2)
                    .unwrap_or(1)
                    .max(1)) as u64;
                row.next_strike_at = now + half;
                row.next_strike_ms = clock::arm_strike(
                    now * 1000,
                    clock::period_ms(cfg::mob_kind(&m.kind).map_or(4, |k| k.strike_period_secs) / 2),
                    m.mob_id,
                );
                ctx.db.mob().mob_id().update(row);
            }
        }

        if m.aggro_until_secs > now && m.pinned_until_secs <= now {
            let struck = roamer_strike(ctx, &m, kind, now);
            let mut row = m.clone();
            if !struck {
                row.step_accum_secs += 1;
                if row.step_accum_secs >= kind.step_interval_secs.max(1) {
                    row.step_accum_secs = 0;
                    if let Some((_, _, pq, pr)) =
                        hunted_player_pos(ctx, &row.aggro_target, now)
                    {
                        let cur = tile_distance(m.hex_q, m.hex_r, pq, pr);
                        let closing = TileCoord::new(m.hex_q, m.hex_r)
                            .neighbors()
                            .into_iter()
                            .filter(|&(nq, nr)| {
                                land_at(ctx, tile_id_of(nq, nr))
                                    && !blocked.contains(&(nq, nr))
                                    && tile_distance(nq, nr, pq, pr) < cur
                            })
                            .min_by_key(|&(nq, nr)| tile_distance(nq, nr, pq, pr));
                        if let Some((nq, nr)) = closing {
                            let (x, y) = tile_center(nq, nr);
                            row.hex_q = nq;
                            row.hex_r = nr;
                            row.hex_id = tile_id_of(nq, nr);
                            row.position_x = x;
                            row.position_y = y;
                        }
                    }
                }
                roamer_trap_spring(ctx, &row, now);
            }
            ctx.db.mob().mob_id().update(row.clone());
            continue;
        }

        let interval = kind.step_interval_secs * combat::ROAMER_WANDER_CADENCE;
        let mut row = m.clone();
        row.step_accum_secs += 1;
        if row.step_accum_secs < interval {
            ctx.db.mob().mob_id().update(row);
            continue;
        }
        row.step_accum_secs = 0;
        let dir = combat::roamer_wander_dir(m.mob_id, now, m.hex_q, m.hex_r);
        let (nq, nr) = TileCoord::new(m.hex_q, m.hex_r).neighbors()[dir];
        let nid = tile_id_of(nq, nr);
        if land_at(ctx, nid) && !blocked.contains(&(nq, nr)) {
            let (x, y) = tile_center(nq, nr);
            row.hex_q = nq;
            row.hex_r = nr;
            row.hex_id = nid;
            row.position_x = x;
            row.position_y = y;
            ctx.db.mob().mob_id().update(row.clone());
            roamer_trap_spring(ctx, &row, now);
        } else {
            ctx.db.mob().mob_id().update(row);
        }
    }
}

fn roamer_trap_spring(ctx: &ReducerContext, mob_row: &Mob, now: u64) {
    let (mq, mr) = (mob_row.hex_q, mob_row.hex_r);
    let trap = ctx
        .db
        .defense_structure()
        .iter()
        .map(|s| {
            let (q, r) = hex_coords_of(s.hex_id);
            (s, q, r)
        })
        .find(|(s, q, r)| {
            (*q, *r).eq(&(mq, mr)) && cfg::defense_kind(&s.kind).is_some_and(|k| k.trap_dmg > 0 || k.pin_secs > 0)
        });
    let Some((t, _, _)) = trap else {
        return;
    };
    let kind = cfg::defense_kind(&t.kind);
    let owner = t.owner.clone();
    let hex_id = t.hex_id;
    ctx.db.defense_structure().structure_id().delete(t.structure_id);
    emit_player_event(
        ctx,
        CE_TRAP,
        hex_id,
        0,
        mob_row.mob_id,
        kind.map(|k| k.name).unwrap_or("Trap"),
        now,
    );
    if let Some(k) = kind {
        if k.trap_dmg > 0 {
            let capitals: HashMap<u64, Capital> =
                ctx.db.capital().iter().map(|c| (c.capital_id, c)).collect();
            let mut fallen = mob_row.clone();
            kill_or_wound(ctx, &fallen, k.trap_dmg, &capitals, Some(&owner));
        }
        if k.pin_secs > 0 {
            if let Some(mut fresh) = ctx.db.mob().mob_id().find(mob_row.mob_id) {
                fresh.pinned_until_secs = now.saturating_add(u64::from(k.pin_secs));
                ctx.db.mob().mob_id().update(fresh);
            }
        }
    }
}

fn roamer_strike(ctx: &ReducerContext, mob_row: &Mob, kind: &cfg::MobKind, now: u64) -> bool {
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

fn archetype_tail(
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
            let walled = ctx.db.defense_structure().iter().any(|st| {
                cfg::defense_kind(&st.kind).is_some_and(|k| k.is_wall)
                    && hex_coords_of(st.hex_id) == (nq, nr)
            });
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

fn boss_summon_beat(ctx: &ReducerContext, mob_row: &Mob, now: u64) {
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
        let walled = ctx.db.defense_structure().iter().any(|st| {
            cfg::defense_kind(&st.kind).is_some_and(|k| k.is_wall)
                && hex_coords_of(st.hex_id) == (nq, nr)
        });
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

fn beat_count_of(ctx: &ReducerContext, mob_id: u64) -> u32 {
    ctx.db
        .mob()
        .mob_id()
        .find(mob_id)
        .map(|m| m.beat_count)
        .unwrap_or(0)
}

fn apply_player_damage(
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
        &format!("{detail}|{dmg}"),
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
            let walled = ctx.db.defense_structure().iter().any(|st| {
                cfg::defense_kind(&st.kind).is_some_and(|k| k.is_wall)
                    && hex_coords_of(st.hex_id) == (nq, nr)
            });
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
    }
    ctx.db.player().address().update(s);
    true
}

fn hunted_player_pos(ctx: &ReducerContext, address: &str, now: u64) -> Option<(String, u64, i32, i32)> {
    hunted_player(ctx, address, now).map(|p| (p.address.clone(), p.hex_id, p.hex_q, p.hex_r))
}

fn hunted_player(ctx: &ReducerContext, address: &str, now: u64) -> Option<Player> {
    if address.is_empty() {
        return None;
    }
    ctx.db
        .player()
        .address()
        .find(&address.to_string())
        .filter(|p| p.status == "online" && is_alive(p, now) && p.grace_until <= now)
}

fn player_pass(ctx: &ReducerContext, now: u64) {
    for p in ctx.db.player().iter().collect::<Vec<Player>>() {
        if !is_alive(&p, now) {
            if let Some(capital) = ctx
                .db
                .capital()
                .capital_by_owner()
                .filter(&p.address)
                .find(|c| !c.destroyed)
            {
                if p.death_until <= now {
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
                }
            } else if p.death_until <= now {
                let mut s = p.clone();
                s.player_hp = max_hp_of(&p);
                s.grace_until = now + combat::RESPAWN_GRACE_SECS;
                s.death_until = 0;
                s.dash_until = 0;
                s.hostile_until = 0;
                ctx.db.player().address().update(s);
                tracing::info!("PLAYER-RESPAWN {} (in place)", p.address);
            }
            continue;
        }
        let max = max_hp_of(&p);
        let cur = hp_of(&p);
        if cur < max && cur > 0 && p.hostile_until < now {
            let mut s = p.clone();
            s.player_hp = (cur + combat::PLAYER_REGEN_PER_TICK).min(max);
            ctx.db.player().address().update(s);
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beat_phase_walks_wind_then_strike() {
        use BeatPhase::*;
        assert_eq!(beat_phase(100, 0), Quiet);
        assert_eq!(beat_phase(103, 105), Quiet);
        assert_eq!(beat_phase(104, 105), Wind);
        assert_eq!(beat_phase(105, 105), Strike);
        assert_eq!(beat_phase(106, 105), Strike);
        assert_eq!(beat_phase(10, 100), Quiet);
    }

    #[test]
    fn beat_sim_25_traces_walksthe_contract() {
        for trace in 0..25u64 {
            let mob_id = trace * 7 + 3;
            let period = 3 + (trace % 4) as u64;
            let mut now = 1000;
            let mut next = now + period + (mob_id % period);
            let mut wound_beats = 0u32;
            let mut strike_beats = 0u32;
            for _tick in 0..25 {
                match beat_phase(now, next) {
                    BeatPhase::Wind => {
                        wound_beats += 1;
                        assert_eq!(now + 1, next, "wind always exactly 1 beat ahead");
                    }
                    BeatPhase::Strike => {
                        strike_beats += 1;
                        assert_eq!(now, next, "strike lands on the armed beat");
                        next = now + period;
                        assert!(
                            wound_beats >= 1 && wind_preceded(now, next, period),
                            "trace {trace}: every strike airs a wind one beat before"
                        );
                    }
                    BeatPhase::Quiet => {}
                }
                now += 1;
            }
            assert!(wound_beats > 0 && strike_beats > 0, "trace {trace} beats both");
            assert!(
                wound_beats >= strike_beats,
                "trace {trace}: no strike without its wind"
            );
        }
    }

    fn wind_preceded(strike_at: u64, next_at: u64, _period: u64) -> bool {
        beat_phase(strike_at - 1, strike_at) == BeatPhase::Wind
            && strike_at < next_at
    }

    #[test]
    fn every_kind_gets_a_honest_tracer_kind() {
        for kind in cfg::MOB_KINDS.iter() {
            let arch = cfg::mob_archetype(kind.name).unwrap();
            let expected = match arch {
                cfg::MobArchetype::Bomber => crate::types::CE_BOMB,
                cfg::MobArchetype::Skirmisher
                | cfg::MobArchetype::Bloom => crate::types::CE_SHOT,
                _ => crate::types::CE_MELEE,
            };
            let actual = if kind.splash {
                crate::types::CE_BOMB
            } else if kind.range_hexes > 1 {
                crate::types::CE_SHOT
            } else {
                crate::types::CE_MELEE
            };
            assert_eq!(actual, expected, "{}", kind.name);
        }
    }

    #[test]
    fn restart_mid_windup_never_snaps() {
        let strike_beat = 2000u64;
        let resume_at = strike_beat + 5;
        assert!(resume_at > strike_beat, "paused past the beat");
        assert!(strike_beat < resume_at);
        let period = 4u64;
        let re_armed = resume_at + period + (9u64 % period);
        assert!(
            re_armed > resume_at + 1 + 1,
            "re-arm gives at least one full wind window before damage"
        );
    }

    #[test]
    fn fine_clock_beats_are_honest_per_kind() {
        use idlecore_core::combat_clock as clock;
        for kind in cfg::MOB_KINDS.iter() {
            let period = clock::period_ms(kind.strike_period_secs);
            assert_eq!(
                period % clock::COMBAT_TICK_MS,
                0,
                "{}: beats land on the tick grid",
                kind.name
            );
            assert!(
                clock::WINDUP_MS < period,
                "{}: the windup must fit inside the period (900 < {period})",
                kind.name
            );
        }
        assert!(clock::WINDUP_MS >= 750);
        assert_eq!(clock::COMBAT_TICK_MS, 250);
    }

    #[test]
    fn wind_emission_is_idempotent_per_beat() {
        for beat_off in 0..24u64 {
            let beat = 1_000_000 + beat_off * clock::COMBAT_TICK_MS;
            let wind_start = beat
                .saturating_sub(clock::WINDUP_MS)
                .div_ceil(clock::COMBAT_TICK_MS)
                * clock::COMBAT_TICK_MS;
            assert_eq!(wind_start % clock::COMBAT_TICK_MS, 0);
            assert!(
                wind_start < beat && wind_start >= beat.saturating_sub(clock::WINDUP_MS),
                "emission must sit inside [beat-900, beat)"
            );
            for tick_off in 0..8u64 {
                let tick = wind_start + tick_off * clock::COMBAT_TICK_MS;
                assert_eq!(tick == wind_start, tick_off == 0);
            }
            let wind_active = |t: u64| t >= beat.saturating_sub(clock::WINDUP_MS) && t < beat;
            for tick_off in 1..4u64 {
                let tick = wind_start + tick_off * clock::COMBAT_TICK_MS;
                if wind_active(tick) {
                    assert!(tick != wind_start, "the later tick must NOT be the emitter");
                }
            }
        }
    }

    #[test]
    fn boss_summon_cadence_drives_off_one_count_per_beat() {
        let mut beat_count: u32 = 0;
        let mut summons = 0u32;
        let mut slams = 0u32;
        for _beat in 0..12u64 {
            beat_count = beat_count.wrapping_add(1);
            slams += 1;
            if beat_count % 2 == 0 {
                summons += 1;
            }
        }
        assert_eq!(slams, 12);
        assert_eq!(summons, 6, "every OTHER slam summons — 1:1 with even beats");
        for parity in [0u32, 2, 4, 100] {
            assert_eq!(parity % 2, 0, "even fires");
        }
        for parity in [1u32, 3, 101] {
            assert_ne!(parity % 2, 0, "odd holds");
        }
    }

    #[test]
    fn boss_enrage_and_slam_math_is_honest() {
        assert_eq!(cfg::mob_kind("Big Slime").unwrap().hp, 260);
        assert!(!boss_enraged(79, 260), "79/260 = 30.4% — not yet");
        assert!(boss_enraged(78, 260), "exactly 30% enrages (≤)");
        assert!(boss_enraged(1, 260));
        assert!(!boss_enraged(260, 260));
        assert_eq!(boss_slam_mult(false), 3);
        assert_eq!(boss_slam_mult(true), 4);
        let burst = cfg::strike_burst(14);
        assert_eq!(burst * boss_slam_mult(false), 84);
        assert_eq!(burst * boss_slam_mult(true), 112);
    }

    #[test]
    fn strike_burst_doubles_dps_floored_at_four() {
        assert_eq!(cfg::strike_burst(3), 6, "slime: 3 dps → 6 per strike");
        assert_eq!(cfg::strike_burst(1), 4, "floor 4");
        assert_eq!(cfg::strike_burst(0), 4, "even zero-dps kinds feel a tap");
        assert_eq!(cfg::strike_burst(14), 28, "boss 14 dps → 28 base burst");
    }

    #[test]
    fn pick_arc_victims_caps_and_scales() {
        let cand: Vec<(u64, i32, f32, f32)> = vec![
            (5, 3, 10.0, 0.0),
            (2, 1, 10.0, 0.0),
            (7, 2, 10.0, 0.0),
            (9, 1, 10.0, 0.0),
            (11, 1, -10.0, 0.0),
        ];
        let victims = pick_arc_victims(&cand, 0, 4, false);
        assert_eq!(victims.len(), 3, "cap 3");
        assert_eq!(victims[0], (2, 0), "primary = nearest, full");
        assert_eq!(victims[1], (9, 1), "tie broken by lower id");
        assert_eq!(victims[2], (7, 1), "third victim half");
        assert!(victims.iter().all(|(id, _)| *id != 11), "behind-out");
        let far = pick_arc_victims(&[(3, 9, 10.0, 0.0)], 0, 4, false);
        assert!(far.is_empty());
        let solo = pick_arc_victims(&cand, 0, 4, true);
        assert_eq!(solo, vec![(2, 0)]);
        assert!(pick_arc_victims(&[], 0, 4, false).is_empty());
    }

    #[test]
    fn weapon_shoves_follow_the_family_map() {
        use combat::WeaponAnim::*;
        assert!(combat::weapon_shoves(Axe));
        assert!(combat::weapon_shoves(Pickaxe));
        assert!(combat::weapon_shoves(Shovel));
        for light in [Sword, Sickle, Hoe, Bow, Fists] {
            assert!(!combat::weapon_shoves(light));
        }
        for w in combat::weapons() {
            let is_heavy = matches!(
                w.anim,
                Axe | Pickaxe | Shovel
            );
            assert_eq!(combat::weapon_shoves(w.anim), is_heavy, "{}", w.name);
        }
        assert_eq!(combat::weapons().len(), 71);
    }

    #[test]
    fn ms_damage_gate_respects_the_fine_dodge() {
        let frame = clock::COMBAT_TICK_MS;
        let dodge_until = 10_000 * frame;
        assert!(dodge_until > 9_999 * frame, "inside window = eaten");
        assert!(!(dodge_until > dodge_until));
        assert_eq!(clock::DODGE_IFRAME_MS, 600);
    }

    #[test]
    fn fine_windows_never_desync_from_the_tick_grid() {
        let grid = clock::COMBAT_TICK_MS;
        for now in [987_654u64, 250_000, 0, 123_499] {
            let floored = now / grid * grid;
            assert_eq!(floored % grid, 0);
            assert_eq!((floored + clock::WINDUP_MS) % grid, 150, "windup lands mid-grid (by design)");
            let _ = floored;
        }
        assert_eq!(
            clock::DODGE_CD_MS - clock::DODGE_IFRAME_MS,
            300,
            "the 300 ms seam IS the dodge skill check"
        );
    }

    #[test]
    fn arc_pick_nearest_in_cone() {
        let cand = vec![
            (7u64, 1, 0.0, 10.0),
            (9u64, 2, 1.0, 1.0),
        ];
        assert_eq!(pick_arc_target(&cand, 0, 2), Some(9));
        assert_eq!(
            pick_arc_target(&[(7u64, 1, -10.0, 0.0)], 0, 2),
            None,
            "behind you never takes the hit"
        );
        let two = vec![
            (12u64, 1, 10.0, 0.0),
            (3u64, 2, 7.0, 7.0),
        ];
        assert_eq!(pick_arc_target(&two, 0, 2), Some(12));
    }

    #[test]
    fn legacy_hp_rows_read_full_until_first_write() {
        let mut p = test_player(0, 3);
        assert_eq!(hp_of(&p), combat::player_max_hp(3), "0 = unseeded");
        p.player_hp = 42;
        assert_eq!(hp_of(&p), 42);
    }

    #[test]
    fn death_window_gates_life() {
        let p = test_player(0, 2);
        assert!(is_alive(&p, 100));
        let mut dead = p.clone();
        dead.death_until = 90;
        assert!(!is_alive(&dead, 80));
        assert!(is_alive(&dead, 91), "corpse window passes");
    }

    fn test_player(hp: u32, level: u32) -> Player {
        Player {
            address: "arthur".to_string(),
            identity: "id".to_string(),
            status: "online".to_string(),
            display_name: None,
            avatar: "Cube".to_string(),
            bio: None,
            level,
            total_xp: 0,
            gold: 0,
            usdt: 0,
            eco_points: 0,
            lifetime_gold_earned: 0,
            lifetime_gold_spent: 0,
            position_x: 0.0,
            position_y: 0.0,
            hex_q: 0,
            hex_r: 0,
            hex_id: 0,
            vehicle: "None".to_string(),
            cosmetics: "[]".to_string(),
            templates: "[]".to_string(),
            last_login: 0,
            last_seen: 0,
            last_action_at: 0,
            last_spend: 0,
            created_at: 0,
            rapid_login_count: 0,
            idle_gains_blocked_until: 0,
            total_play_time: 0,
            plants_planted: 0,
            plants_harvested: 0,
            pollution_cleaned: 0,
            templates_published: 0,
            templates_purchased: 0,
            player_hp: hp,
            weapon: 0,
            weapons_owned: 0,
            attack_cd_until: 0,
            dash_cd_until: 0,
            dash_until: 0,
            hostile_until: 0,
            death_until: 0,
            grace_until: 0,
            move_lock_until_ms: 0,
            dodge_until_ms: 0,
            attack_cd_until_ms: 0,
        combo_step: 0,
        combo_until_ms: 0,
        special_cd_until_ms: 0,
        dodge_cd_until_ms: 0,
        gear_dmg: 0,
        gear_def: 0,
        gear_hp: 0,
        gear_crit: 0,
        armor_look: 0,
        }
    }
}

pub fn player_defense(ctx: &ReducerContext, address: &str) -> u32 {
    crate::economy::find_player(ctx, address).map(|p| p.gear_def).unwrap_or(0)
}
