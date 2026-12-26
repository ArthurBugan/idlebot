use idlecore_core::notices as nt;
use super::*;
use idlecore_core::materials as mt;
use idlecore_core::powers::Power;

pub fn player_strike(ctx: &ReducerContext, address: &str, angle: f32) -> Result<(), String> {
    let angle = ac::strike_angle(angle).ok_or(nt::DIRECAO_INVALIDA)?;
    let now = now_secs(ctx);
    let now_ms_val = now_ms(ctx);
    let mut p = crate::economy::find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| nt::NO_PLAYER.wire())?;
    if !is_alive(&p, now) {
        return Err(nt::DEAD.wire());
    }
    if p.attack_cd_until_ms > now_ms_val + 120 {
        return Err(nt::ATTACK_WAIT.wire());
    }
    crate::vehicles::fight(ctx, &mut p)?;
    let weapon = combat::weapon(p.weapon).ok_or(nt::WEAPON_GONE.wire())?;
    if let Some(ammo) = weapon.ammo {
        if crate::objects::count_item(ctx, &p.address, ammo) < 1 {
            return Err(nt::CRAFT_MORE.with(&[&ammo]));
        }
        crate::objects::remove_item(ctx, &p.address, ammo, 1);
    }
    let power = strike_power(ctx, &p.address, now_ms_val);
    let step = ac::next_combo_step(p.combo_step, p.combo_until_ms, now_ms_val);
    let sw = ac::weapon_swing(weapon.anim, step);
    let recovery = ms::recovery_ms(crate::mastery::level_of(ctx, &p.address, p.weapon), sw.recovery_ms);
    let (sw, boost) = take_empower(&mut p, sw, now_ms_val);
    let boost = boost * crate::powers::take_skill_empower(ctx, &p.address, &crate::powers::of(ctx, &p.address));
    p.strike_angle = angle;
    p.combo_step = step;
    p.attack_cd_until_ms = now_ms_val + recovery;
    p.combo_until_ms = now_ms_val + recovery + ac::COMBO_WINDOW_MS;
    p.move_lock_until_ms = now_ms_val + sw.commit_ms;
    p.attack_cd_until = 0;
    if p.grace_until > now {
        p.grace_until = 0;
    }
    ctx.db.player().address().update(p.clone());
    resolve_swing_at(ctx, &p, weapon, angle, sw, now_ms_val, power * boost, 10.0, step + 1 == ac::COMBO_LEN);
    Ok(())
}

pub(crate) fn take_empower(p: &mut Player, sw: ac::Swing, now_ms: u64) -> (ac::Swing, f32) {
    let out = fight::empower(sw, p.empowered_until_ms, now_ms);
    if out.1 > 1.0 {
        p.empowered_until_ms = 0;
    }
    out
}

pub fn powered(dmg: u32, power: f32) -> u32 {
    if power == 1.0 {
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
    finisher: bool,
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
    let mut rivals = rivals_hit(ctx, p, aim, &sw, now);
    if sw.single_target {
        victims.truncate(1);
        rivals.truncate(1);
        if let (Some(v), Some(r)) = (victims.first(), rivals.first()) {
            if r.0 < v.0 { victims.clear() } else { rivals.clear() }
        }
    }
    for (_, foe) in rivals {
        strike_rival(ctx, p, &foe, weapon, &sw, power, now_ms_val);
    }
    if victims.is_empty() {
        return;
    }
    let heavy = ac::is_heavy(weapon.anim);
    let mastery = crate::mastery::level_of(ctx, &p.address, p.weapon);
    let mut mastery_xp = 0;
    let effect = mt::effect_of(weapon.id);
    let mut dealt = 0u32;
    let powers = crate::powers::of(ctx, &p.address);
    let (my_hp, my_max) = (hp_of(p), max_hp_of(p));
    let mut landed: Vec<crate::powers::Landed> = Vec::new();
    let mut any_crit = false;
    for (_, m) in victims {
        if ctx.db.mob().mob_id().find(m.mob_id).is_none() {
            continue;
        }
        let gear_crit = p.gear_crit > 0 && ctx.random::<u32>() % 100 < p.gear_crit;
        let crit = gear_crit || (ms::crit_unlocked(mastery) && ms::crit_hits(mastery, ctx.random::<u32>()));
        let big = powers.has(Power::GiantSlayer) && (m.elite || ac::is_colossal(&m.kind) || crate::world_boss::is_boss(ctx, m.mob_id) || crate::sites::is_boss(ctx, m.mob_id));
        let punish = m.ai_state == ac::AI_RECOVER || m.ai_state == ac::AI_STAGGER && crate::roam::has_poise(&m);
        let force = sw.dmg_mult * mt::effect_mult(effect, m.hp, m.max_hp.max(m.hp), ctx.random::<u32>()) * powers.damage_mult(m.hp, m.max_hp.max(m.hp), my_hp, my_max) * powers.swing_mult(big, finisher);
        let base = ms::apply_damage(ac::hit_damage(weapon.dmg, p.gear_dmg, force, crit), mastery);
        let base = ((base as f32 * idlecore_core::zones::outgoing_gap_mult(m.mob_level, p.level)).round() as u32).max(1);
        let dmg = powered(if punish { (base as f32 * ac::PUNISH_MULT).round() as u32 } else { base }, power);
        any_crit |= crit;
        let crit = crit || punish || power > 1.0;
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
        dealt = dealt.saturating_add(dmg.min(m.hp));
        if effect == Some(mt::Effect::Chill) {
            hit.slow_until_ms = now_ms_val + mt::CHILL_MS;
        }
        if finisher && powers.has(Power::Frost) {
            hit.slow_until_ms = hit.slow_until_ms.max(now_ms_val + u64::from(powers.of(Power::Frost)) * 100);
        }
        crate::roam::on_player_hit(ctx, &mut hit, &crate::roam::Shock { who: &p.address, level: p.level, from: origin, sw, heavy }, now_ms_val);
        kill_or_wound(ctx, &hit, dmg, Some(&p.address));
        let died = ctx.db.mob().mob_id().find(m.mob_id).is_none();
        landed.push(crate::powers::Landed { at: (m.position_x, m.position_y), mob_id: m.mob_id, dmg, died });
        mastery_xp += ms::xp_for_hit(died);
    }
    crate::powers::after_swing(ctx, &p.address, &powers, &landed, finisher, any_crit, now_ms_val);
    match effect {
        Some(mt::Effect::Leech) => leech(ctx, &p.address, dealt),
        Some(mt::Effect::Breath) => {
            crate::stamina::restore(ctx, &p.address, mt::BREATH_PER_HIT, now_ms_val);
        }
        _ => {}
    }
    crate::mastery::grant(ctx, &p.address, p.weapon, mastery_xp);
}

pub fn may_duel(a: &Player, b: &Player, now: u64) -> bool {
    a.address != b.address
        && is_alive(b, now)
        && b.grace_until <= now
        && !crate::vehicles::sailing(b)
        && fight::pvp_at(a.position_x, a.position_y)
        && fight::pvp_at(b.position_x, b.position_y)
}

fn rivals_hit(ctx: &ReducerContext, p: &Player, aim: (f64, f64), sw: &ac::Swing, now: u64) -> Vec<(f64, Player)> {
    let origin = (p.position_x, p.position_y);
    if !fight::pvp_at(origin.0, origin.1) {
        return Vec::new();
    }
    let mut hit: Vec<(f64, Player)> = crate::player::online_players(ctx)
        .filter(|o| ac::shape_hits(sw.shape, origin, aim, sw.size, sw.width, (o.position_x, o.position_y), ac::PLAYER_RADIUS))
        .filter(|o| may_duel(p, o, now) && !crate::party::same_party(ctx, &p.address, &o.address))
        .filter(|o| crate::housing::clear_shot(ctx, origin, (o.position_x, o.position_y)))
        .map(|o| ((o.position_x - origin.0).powi(2) + (o.position_y - origin.1).powi(2), o))
        .collect();
    hit.sort_by(|a, b| a.0.total_cmp(&b.0));
    hit
}

fn strike_rival(ctx: &ReducerContext, p: &Player, foe: &Player, weapon: &combat::Weapon, sw: &ac::Swing, power: f32, now_ms_val: u64) {
    let crit = p.gear_crit > 0 && ctx.random::<u32>() % 100 < p.gear_crit;
    let base = ms::apply_damage(ac::hit_damage(weapon.dmg, p.gear_dmg, sw.dmg_mult, crit), crate::mastery::level_of(ctx, &p.address, p.weapon));
    let dmg = powered(base, power * fight::PVP_DMG_MULT);
    let source = p.display_name.as_deref().unwrap_or(&p.address).replace(['|', '!'], " ");
    let blow = crate::roam::Blow {
        dmg,
        source: &source,
        mob_id: 0,
        level: p.level,
        affixes: 0,
        shove_from: sw.staggers.then_some((p.position_x, p.position_y)),
        rival: Some(&p.address),
    };
    if foe.dodge_until_ms <= now_ms_val {
        let detail = idlecore_core::combat_event::strike_detail(&weapon.name, crit || power > 1.0, dmg, Some(&p.address));
        emit_player_event(ctx, CE_PLAYER_HIT, foe.hex_id, 0, 0, &detail, now_ms_val / 1000);
    }
    crate::roam::hurt_player(ctx, foe, blow, now_ms_val);
    if let Some(mut me) = crate::economy::find_player(ctx, &p.address) {
        me.hostile_until = now_ms_val / 1000 + combat::MOB_AGGRO_SECS;
        ctx.db.player().address().update(me);
    }
}

fn leech(ctx: &ReducerContext, address: &str, dealt: u32) {
    let Some(mut p) = crate::economy::find_player(ctx, address) else { return };
    let max = max_hp_of(&p);
    let hp = hp_of(&p);
    if dealt > 0 && hp < max {
        p.player_hp = (hp + mt::leech(dealt, max)).min(max);
        ctx.db.player().address().update(p);
    }
}

pub fn player_dash(ctx: &ReducerContext, address: &str, direction: i32) -> Result<(), String> {
    let _ = direction;
    let now = now_secs(ctx);
    let now_ms_val = now_ms(ctx);
    let mut p = crate::economy::find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| nt::NO_PLAYER.wire())?;
    if !is_alive(&p, now) {
        return Err(nt::DEAD.wire());
    }
    if crate::vehicles::swimming(&p) {
        return Err(nt::NO_ESQUIVAR_NADANDO.wire());
    }
    if p.dodge_cd_until_ms > now_ms_val {
        return Err(nt::DODGE_WAIT.wire());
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
    ctx.db.player().address().update(p.clone());
    crate::powers::after_dodge(ctx, &p, now_ms_val);
    Ok(())
}

pub fn equip_weapon(ctx: &ReducerContext, address: &str, tier: u8) -> Result<(), String> {
    let weapon = combat::weapon(tier).ok_or_else(|| nt::WEAPON_UNKNOWN.wire())?;
    let now = now_secs(ctx);
    let p = crate::economy::find_player(ctx, &address.to_lowercase())
        .ok_or_else(|| nt::NO_PLAYER.wire())?;
    if !is_alive(&p, now) {
        return Err(nt::DEAD.wire());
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
        .ok_or_else(|| nt::NO_TEM_ARMA_CRIE_MESA.wire())?;
    crate::loot::equip(ctx, &p.address, piece.gear_id)
}
