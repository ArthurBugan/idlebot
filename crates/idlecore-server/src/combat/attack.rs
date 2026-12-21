use super::*;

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
    let power = strike_power(ctx, &p.address, now_ms_val);

    if p.grace_until > now {
        p.grace_until = 0;
    }

    let capitals: HashMap<u64, Capital> = ctx.db.capital().iter().map(|c| (c.capital_id, c)).collect();
    let mastery = crate::mastery::level_of(ctx, &p.address, p.weapon);
    let mut mastery_xp = 0;
    for (vid, scale) in victims {
        let Some(vrow) = ctx.db.mob().mob_id().find(vid) else { continue };
        let dmg = powered(ms::apply_damage(if scale == 0 {
            weapon.dmg
        } else {
            (weapon.dmg / 2).max(1)
        }, mastery), power);
        emit_player_event(
            ctx,
            CE_PLAYER_HIT,
            vrow.hex_id,
            0,
            vrow.mob_id,
            &idlecore_core::combat_event::strike_detail(&weapon.name, false, dmg, None),
            now,
        );
        kill_or_wound(ctx, &vrow, dmg, &capitals, Some(address));
        mastery_xp += ms::xp_for_hit(ctx.db.mob().mob_id().find(vid).is_none());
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

    crate::mastery::grant(ctx, &p.address, p.weapon, mastery_xp);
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
    let power = strike_power(ctx, &p.address, now_ms_val);
    let class = ac::weapon_class(weapon.anim);
    let step = ac::next_combo_step(p.combo_step, p.combo_until_ms, now_ms_val);
    let sw = ac::combo_swing(class, step, weapon.cd_secs >= 2);
    let recovery = ms::recovery_ms(crate::mastery::level_of(ctx, &p.address, p.weapon), sw.recovery_ms);
    p.combo_step = step;
    p.attack_cd_until_ms = now_ms_val + recovery;
    p.combo_until_ms = now_ms_val + recovery + ac::COMBO_WINDOW_MS;
    p.move_lock_until_ms = now_ms_val + sw.commit_ms;
    p.attack_cd_until = 0;
    if p.grace_until > now {
        p.grace_until = 0;
    }
    ctx.db.player().address().update(p.clone());
    resolve_swing(ctx, &p, weapon, angle, sw, now_ms_val, power);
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
    crate::stamina::try_spend(ctx, &p.address, idlecore_core::stamina::Use::Special, now_ms_val)?;
    let sw = ac::special_swing(ac::weapon_class(weapon.anim));
    p.special_cd_until_ms = now_ms_val + ac::SPECIAL_CD_MS;
    p.attack_cd_until_ms = now_ms_val + ms::recovery_ms(crate::mastery::level_of(ctx, &p.address, p.weapon), sw.recovery_ms);
    p.move_lock_until_ms = now_ms_val + sw.commit_ms;
    p.dodge_until_ms = p.dodge_until_ms.max(now_ms_val + ac::SPECIAL_IFRAME_MS);
    p.combo_step = 0;
    p.combo_until_ms = 0;
    if p.grace_until > now {
        p.grace_until = 0;
    }
    ctx.db.player().address().update(p.clone());
    resolve_swing(ctx, &p, weapon, angle, sw, now_ms_val, 1.0);
    Ok(())
}

pub fn powered(dmg: u32, power: f32) -> u32 {
    if power >= 1.0 {
        dmg
    } else {
        ((dmg as f32 * power).round() as u32).max(1)
    }
}

pub(super) fn strike_power(ctx: &ReducerContext, address: &str, now_ms_val: u64) -> f32 {
    if crate::crafting::is_bot(ctx, address) {
        1.0
    } else {
        crate::stamina::spend_or_weaken(ctx, address, now_ms_val)
    }
}

pub(super) fn resolve_swing(
    ctx: &ReducerContext,
    p: &Player,
    weapon: &combat::Weapon,
    angle: f32,
    sw: ac::Swing,
    now_ms_val: u64,
    power: f32,
) {
    resolve_swing_at(ctx, p, weapon, angle, sw, now_ms_val, power, 10.0);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_swing_at(
    ctx: &ReducerContext,
    p: &Player,
    weapon: &combat::Weapon,
    angle: f32,
    sw: ac::Swing,
    now_ms_val: u64,
    power: f32,
    reach: f32,
) {
    let now = now_ms_val / 1000;
    let origin = (p.position_x, p.position_y);
    let reach = reach as f64;
    let aim = (origin.0 + angle.cos() as f64 * reach, origin.1 + angle.sin() as f64 * reach);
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
    let mastery = crate::mastery::level_of(ctx, &p.address, p.weapon);
    let mut mastery_xp = 0;
    for (_, m) in victims {
        let gear_crit = p.gear_crit > 0 && ctx.random::<u32>() % 100 < p.gear_crit;
        let crit = gear_crit || (ms::crit_unlocked(mastery) && ms::crit_hits(mastery, ctx.random::<u32>()));
        let punish = m.capital_id == 0 && m.ai_state == ac::AI_RECOVER;
        let base = ms::apply_damage(ac::hit_damage(weapon.dmg, p.gear_dmg, sw.dmg_mult, crit), mastery);
        let base = if m.capital_id == 0 {
            ((base as f32 * idlecore_core::zones::outgoing_gap_mult(m.mob_level, p.level)).round() as u32).max(1)
        } else {
            base
        };
        let dmg = powered(if punish { (base as f32 * ac::PUNISH_MULT).round() as u32 } else { base }, power);
        let crit = crit || punish;
        emit_player_event(
            ctx,
            CE_PLAYER_HIT,
            m.hex_id,
            0,
            m.mob_id,
            &idlecore_core::combat_event::strike_detail(&weapon.name, crit, dmg, Some(&p.address)),
            now,
        );
        let mut hit = m.clone();
        crate::roam::on_player_hit(&mut hit, &p.address, p.level, origin, sw.knockback, sw.staggers, now_ms_val);
        kill_or_wound(ctx, &hit, dmg, &capitals, Some(&p.address));
        mastery_xp += ms::xp_for_hit(ctx.db.mob().mob_id().find(m.mob_id).is_none());
    }
    crate::mastery::grant(ctx, &p.address, p.weapon, mastery_xp);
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
    crate::stamina::try_spend(ctx, &p.address, idlecore_core::stamina::Use::Dodge, now_ms_val)?;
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
