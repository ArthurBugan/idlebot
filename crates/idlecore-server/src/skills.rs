use spacetimedb::{ReducerContext, Table};

use idlecore_core::action_combat as ac;
use idlecore_core::constellation as cs;
use idlecore_core::mastery as ms;
use idlecore_core::player_combat as combat;
use idlecore_core::skills::{self as sk, Levels, Loadout, Slot};
use idlecore_core::stamina::Use;

use crate::types::{now_ms, now_secs, player, skill_loadout, SkillLoadout};

pub fn starter_row(player: &str) -> SkillLoadout {
    row_from(player, &Loadout::starter())
}

pub fn loadout_of(r: &SkillLoadout) -> Loadout {
    Loadout { ids: [r.q.clone(), r.e.clone(), r.r.clone()], ready_ms: [r.q_ready_ms, r.e_ready_ms, r.r_ready_ms] }
}

pub fn row_from(player: &str, l: &Loadout) -> SkillLoadout {
    SkillLoadout {
        player: player.to_string(),
        q: l.ids[0].clone(),
        e: l.ids[1].clone(),
        r: l.ids[2].clone(),
        q_ready_ms: l.ready_ms[0],
        e_ready_ms: l.ready_ms[1],
        r_ready_ms: l.ready_ms[2],
    }
}

fn load(ctx: &ReducerContext, addr: &str) -> Loadout {
    ctx.db.skill_loadout().player().find(addr.to_string()).map(|r| loadout_of(&r)).unwrap_or_else(Loadout::starter)
}

fn save(ctx: &ReducerContext, addr: &str, l: &Loadout) {
    let row = row_from(addr, l);
    if ctx.db.skill_loadout().player().find(addr.to_string()).is_some() {
        ctx.db.skill_loadout().player().update(row);
    } else {
        ctx.db.skill_loadout().insert(row);
    }
}

pub fn ensure_row(ctx: &ReducerContext, addr: &str) {
    if ctx.db.skill_loadout().player().find(addr.to_string()).is_none() {
        ctx.db.skill_loadout().insert(starter_row(addr));
    }
}

pub fn levels_of(ctx: &ReducerContext, addr: &str, player_level: u32) -> Levels {
    let mut mastery = [0u32; ms::TYPE_COUNT as usize];
    for (t, slot) in mastery.iter_mut().enumerate() {
        *slot = ms::level_for(crate::mastery::xp_of(ctx, addr, t as u8));
    }
    Levels { mastery, vigor: crate::stamina::level_of(ctx, addr), player: player_level }
}

pub fn aim_angle(dir_x: f32, dir_y: f32) -> f32 {
    if !dir_x.is_finite() || !dir_y.is_finite() || dir_x.abs() + dir_y.abs() < 1e-6 {
        0.0
    } else {
        dir_y.atan2(dir_x)
    }
}

pub fn equip_skill(ctx: &ReducerContext, addr: &str, slot: u8, skill_id: String) -> Result<(), String> {
    let slot = Slot::from_u8(slot).ok_or("Espaço de habilidade inválido")?;
    let p = crate::economy::find_player(ctx, addr).ok_or("Player not found")?;
    let levels = levels_of(ctx, &p.address, p.level);
    let next = sk::equip(&load(ctx, &p.address), slot, skill_id.trim(), &levels).map_err(str::to_string)?;
    save(ctx, &p.address, &next);
    Ok(())
}

pub fn use_skill(ctx: &ReducerContext, addr: &str, slot: u8, dir_x: f32, dir_y: f32) -> Result<(), String> {
    let slot = Slot::from_u8(slot).ok_or("Espaço de habilidade inválido")?;
    let now = now_secs(ctx);
    let now_ms_val = now_ms(ctx);
    let mut p = crate::economy::find_player(ctx, &addr.to_lowercase()).ok_or("Player not found")?;
    if !crate::combat::is_alive(&p, now) {
        return Err("Dead — respawn timer is still running".to_string());
    }
    let weapon = combat::weapon(p.weapon).ok_or("Weapon tier vanished — unequipped")?;
    let levels = levels_of(ctx, &p.address, p.level);
    let loadout = load(ctx, &p.address);
    let skill = sk::check_use(&loadout, slot, ms::weapon_type(p.weapon), &levels, now_ms_val + 80).map_err(sk::block_message)?;
    let class = ac::weapon_class(weapon.anim);
    let ammo = weapon.ammo.filter(|_| sk::needs_ammo(skill, class == ac::WeaponClass::Ranged));
    if let Some(ammo) = ammo {
        if crate::objects::count_item(ctx, &p.address, ammo) < 1 {
            return Err(format!("No {} — craft more in the forge", ammo));
        }
    }
    crate::vehicles::fight(ctx, &mut p)?;
    if !crate::crafting::is_bot(ctx, &p.address) {
        crate::stamina::try_spend_cost(ctx, &p.address, Use::Skill, skill.stamina, now_ms_val)?;
    }
    if let Some(ammo) = ammo {
        crate::objects::remove_item(ctx, &p.address, ammo, 1);
    }
    let stars = crate::constellation::chart(ctx, &p.address);
    save(ctx, &p.address, &sk::after_use(&loadout, slot, skill, now_ms_val, cs::bonus(&stars, cs::RHYTHM)));
    let mut sw = sk::swing(skill, class);
    sw.dmg_mult *= 1.0 + cs::bonus(&stars, cs::FURY) as f32 / 100.0;
    sw.size *= 1.0 + cs::bonus(&stars, cs::SWEEP) as f32 / 100.0;
    let mastery = crate::mastery::level_of(ctx, &p.address, p.weapon);
    p.attack_cd_until_ms = now_ms_val + ms::recovery_ms(mastery, sw.recovery_ms);
    p.move_lock_until_ms = now_ms_val + sw.commit_ms;
    if skill.guard_ms > 0 {
        p.dodge_until_ms = p.dodge_until_ms.max(now_ms_val + skill.guard_ms);
    }
    if skill.dash {
        p.dash_until = now + combat::DASH_TICKS;
    }
    if skill.heal_pct > 0 {
        let max = crate::combat::max_hp_of(&p);
        p.player_hp = crate::combat::hp_of(&p).saturating_add(sk::heal_amount(max, skill.heal_pct)).min(max);
    }
    if skill.weapon_special {
        p.special_cd_until_ms = now_ms_val + skill.cooldown_ms;
    }
    let (sw, boost) = crate::combat::take_empower(&mut p, sw, now_ms_val);
    p.combo_step = 0;
    p.combo_until_ms = 0;
    if p.grace_until > now {
        p.grace_until = 0;
    }
    ctx.db.player().address().update(p.clone());
    crate::combat::resolve_swing_at(ctx, &p, weapon, aim_angle(dir_x, dir_y), sw, now_ms_val, boost, sk::aim_reach(skill), false);
    crate::powers::after_skill(ctx, &p.address);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starter_row_maps_the_default_loadout() {
        let r = starter_row("0xabc");
        assert_eq!(r.player, "0xabc");
        assert_eq!(r.q, sk::STARTER_NORMAL);
        assert_eq!(r.e, "");
        assert_eq!(r.r, sk::STARTER_SPECIAL);
        assert_eq!((r.q_ready_ms, r.e_ready_ms, r.r_ready_ms), (0, 0, 0));
    }

    #[test]
    fn rows_round_trip_through_the_core_loadout() {
        let l = Loadout { ids: ["investida".into(), "machadada".into(), "terremoto".into()], ready_ms: [1, 2, 3] };
        let r = row_from("p", &l);
        assert_eq!((r.q.as_str(), r.e.as_str(), r.r.as_str()), ("investida", "machadada", "terremoto"));
        assert_eq!(loadout_of(&r), l);
    }

    #[test]
    fn aim_angle_handles_zero_and_garbage() {
        assert_eq!(aim_angle(0.0, 0.0), 0.0);
        assert_eq!(aim_angle(f32::NAN, 1.0), 0.0);
        assert!((aim_angle(0.0, 1.0) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert!((aim_angle(-2.0, 0.0) - std::f32::consts::PI).abs() < 1e-6);
    }
}
