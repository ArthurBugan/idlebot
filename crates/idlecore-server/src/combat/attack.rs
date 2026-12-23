use super::*;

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
                && crate::housing::clear_shot(ctx, origin, (m.position_x, m.position_y))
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
    let mastery = crate::mastery::level_of(ctx, &p.address, p.weapon);
    let mut mastery_xp = 0;
    for (_, m) in victims {
        let gear_crit = p.gear_crit > 0 && ctx.random::<u32>() % 100 < p.gear_crit;
        let crit = gear_crit || (ms::crit_unlocked(mastery) && ms::crit_hits(mastery, ctx.random::<u32>()));
        let punish = m.ai_state == ac::AI_RECOVER;
        let base = ms::apply_damage(ac::hit_damage(weapon.dmg, p.gear_dmg, sw.dmg_mult, crit), mastery);
        let base = ((base as f32 * idlecore_core::zones::outgoing_gap_mult(m.mob_level, p.level)).round() as u32).max(1);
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
        crate::roam::on_player_hit(ctx, &mut hit, &p.address, p.level, origin, sw.knockback, sw.staggers, now_ms_val);
        kill_or_wound(ctx, &hit, dmg, Some(&p.address));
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
