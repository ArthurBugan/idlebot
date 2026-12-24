use idlecore_core::notices as nt;
use idlecore_core::action_combat as ac;
use idlecore_core::powers::{self as pw, Power, Powers};
use idlecore_core::talents as tl;
use spacetimedb::{ReducerContext, Table};

use idlecore_core::combat_event::CE_SPLASH;

use crate::combat::{hp_of, max_hp_of};
use crate::economy::{find_player, spend_gold};
use crate::types::{gear, hero_fire, mob, player, skill_loadout, talent_pick, HeroFire, Mob, Player, TalentPick};

fn row(ctx: &ReducerContext, who: &str) -> TalentPick {
    let Some(old) = ctx.db.talent_pick().player().find(who.to_string()) else {
        return TalentPick { player: who.to_string(), picks: Vec::new(), saved_ms: 0, charged: false, board: tl::BOARD };
    };
    if old.board >= tl::BOARD {
        return old;
    }
    let (picks, back) = tl::on_board(&old.picks, old.board);
    let now = ctx.db.talent_pick().player().update(TalentPick { picks, board: tl::BOARD, ..old });
    if back > 0 {
        crate::letters::send(ctx, who, tl::moved_letter(back));
    }
    now
}

pub fn settle(ctx: &ReducerContext, who: &str) {
    if ctx.db.talent_pick().player().find(who.to_string()).is_some_and(|r| r.board < tl::BOARD) {
        row(ctx, who);
        crate::loot::refresh_stats(ctx, who);
    }
}

fn save(ctx: &ReducerContext, r: TalentPick) {
    if ctx.db.talent_pick().player().find(&r.player).is_some() {
        ctx.db.talent_pick().player().update(r);
    } else {
        ctx.db.talent_pick().insert(r);
    }
}

pub fn of(ctx: &ReducerContext, who: &str) -> Powers {
    let mut p = Powers::default();
    if crate::crafting::is_bot(ctx, who) {
        return p;
    }
    tl::grant(&row(ctx, who).picks, &mut p);
    crate::meals::grant(ctx, who, &mut p);
    for (power, n) in ctx.db.gear().gear_by_owner().filter(who).filter(|g| g.equipped).filter_map(|g| pw::item_power(&g.name, g.rarity)) {
        p.add(power, n);
    }
    p
}

pub fn pick(ctx: &ReducerContext, who: &str, tier: u8, option: u8) -> Result<(), String> {
    let p = find_player(ctx, who).ok_or(nt::NO_PLAYER)?;
    let mut r = row(ctx, who);
    r.picks = tl::pick(p.level, &r.picks, tier as usize, option as usize)?;
    save(ctx, r);
    crate::loot::refresh_stats(ctx, who);
    Ok(())
}

pub fn reset(ctx: &ReducerContext, who: &str) -> Result<(), String> {
    let mut p = find_player(ctx, who).ok_or(nt::NO_PLAYER)?;
    let mut r = row(ctx, who);
    if tl::count(&r.picks) == 0 {
        return Err(nt::NENHUM_TALENTO.wire());
    }
    let price = tl::reset_cost(&r.picks);
    if p.gold < price {
        return Err(nt::REFAZER_TALENTOS_CUSTA.with(&[&price]));
    }
    spend_gold(ctx, &mut p, price, "reset_talents")?;
    r.picks = Vec::new();
    save(ctx, r);
    crate::loot::refresh_stats(ctx, who);
    Ok(())
}

pub fn heal_pct(ctx: &ReducerContext, who: &str, pct: u32) {
    let Some(mut p) = find_player(ctx, who).filter(|_| pct > 0) else { return };
    let (max, hp) = (max_hp_of(&p), hp_of(&p));
    if hp < max && crate::combat::is_alive(&p, crate::types::now_secs(ctx)) {
        p.player_hp = hp.saturating_add(pw::part_of(max, pct)).min(max);
        ctx.db.player().address().update(p);
    }
}

pub struct Landed {
    pub at: (f64, f64),
    pub mob_id: u64,
    pub dmg: u32,
    pub died: bool,
}

fn splash(ctx: &ReducerContext, who: &str, from: (f64, f64), id: u64, dmg: u32, now_ms: u64) {
    let Some(mut m) = ctx.db.mob().mob_id().find(id) else { return };
    let detail = idlecore_core::combat_event::splash_detail(from, dmg, who);
    crate::combat::emit_player_event(ctx, CE_SPLASH, m.hex_id, 0, m.mob_id, &detail, now_ms / 1000);
    crate::hunt::provoke(ctx, &mut m, who, now_ms);
    crate::combat::kill_or_wound(ctx, &m, dmg, Some(who));
}

pub fn nearest(all: impl Iterator<Item = (u64, (f64, f64))>, at: (f64, f64), reach: f64, skip: &[u64], n: usize) -> Vec<u64> {
    let mut near: Vec<(f64, u64)> = all.filter(|(id, _)| !skip.contains(id)).map(|(id, p)| (ac::dist(p, at), id)).filter(|(d, _)| *d <= reach).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    near.into_iter().take(n).map(|(_, id)| id).collect()
}

fn around(ctx: &ReducerContext, at: (f64, f64), reach: f64, skip: &[u64], n: usize, now_ms: u64) -> Vec<u64> {
    let mobs = ctx.db.mob();
    let live = mobs.iter().filter(|m| crate::types::mob_is_active(m, now_ms / 1000)).filter(|m| crate::housing::clear_shot(ctx, at, (m.position_x, m.position_y)));
    nearest(live.map(|m| (m.mob_id, (m.position_x, m.position_y))), at, reach, skip, n)
}

pub fn after_swing(ctx: &ReducerContext, who: &str, p: &Powers, hits: &[Landed], finisher: bool, crit: bool, now_ms: u64) {
    let Some(first) = hits.first() else { return };
    let struck: Vec<u64> = hits.iter().map(|h| h.mob_id).collect();
    let mut fallen = hits.iter().filter(|h| h.died).count() as u32;
    let mut extra = |at: (f64, f64), reach: f64, skip: &[u64], n: usize, dmg: u32| {
        for id in around(ctx, at, reach, skip, n, now_ms) {
            splash(ctx, who, at, id, dmg, now_ms);
            fallen += u32::from(ctx.db.mob().mob_id().find(id).is_none());
        }
    };
    if p.has(Power::Ricochet) {
        extra(first.at, pw::RICOCHET_REACH, &struck, 1, pw::part_of(first.dmg, p.of(Power::Ricochet)));
    }
    if finisher && p.has(Power::Storm) {
        extra(first.at, pw::STORM_REACH, &struck, pw::STORM_TARGETS, pw::part_of(first.dmg, p.of(Power::Storm)));
    }
    if p.has(Power::KillBlast) {
        for h in hits.iter().filter(|h| h.died) {
            extra(h.at, pw::BLAST_RADIUS, &[], usize::MAX, pw::part_of(h.dmg, p.of(Power::KillBlast)));
        }
    }
    if crit {
        heal_pct(ctx, who, p.of(Power::LeechCrit));
    }
    if fallen > 0 {
        on_kills(ctx, who, p, fallen, now_ms);
    }
}

fn on_kills(ctx: &ReducerContext, who: &str, p: &Powers, n: u32, now_ms: u64) {
    heal_pct(ctx, who, p.of(Power::HealOnKill) * n);
    if p.has(Power::BreathOnKill) {
        crate::stamina::restore(ctx, who, (p.of(Power::BreathOnKill) * n) as f32, now_ms);
    }
    if let Some(mut l) = ctx.db.skill_loadout().player().find(who.to_string()).filter(|_| p.has(Power::HasteOnKill)) {
        let sooner = u64::from(p.of(Power::HasteOnKill) * n) * 100;
        for at in [&mut l.q_ready_ms, &mut l.e_ready_ms, &mut l.r_ready_ms] {
            *at = at.saturating_sub(sooner);
        }
        ctx.db.skill_loadout().player().update(l);
    }
}

pub fn after_dodge(ctx: &ReducerContext, me: &Player, now_ms: u64) {
    let p = of(ctx, &me.address);
    if p.has(Power::LightStep) {
        crate::stamina::restore(ctx, &me.address, crate::stamina::dodge_cost(ctx, &me.address) * p.pct(Power::LightStep), now_ms);
    }
    if p.has(Power::FireTrail) {
        let weapon = idlecore_core::player_combat::weapon(me.weapon).map_or(1, |w| w.dmg);
        let dmg = pw::part_of(ac::hit_damage(weapon, me.gear_dmg, 1.0, false), p.of(Power::FireTrail));
        ctx.db.hero_fire().insert(HeroFire { fire_id: 0, owner: me.address.clone(), x: me.position_x, y: me.position_y, radius: pw::FIRE_RADIUS, dmg, mob_id: 0, born_ms: now_ms, until_ms: now_ms + pw::FIRE_MS });
    }
}

pub fn after_skill(ctx: &ReducerContext, who: &str) {
    let p = of(ctx, who);
    heal_pct(ctx, who, p.of(Power::SkillHeal));
    if p.has(Power::SkillEmpower) {
        let mut r = row(ctx, who);
        r.charged = true;
        save(ctx, r);
    }
}

pub fn take_skill_empower(ctx: &ReducerContext, who: &str, p: &Powers) -> f32 {
    if !p.has(Power::SkillEmpower) {
        return 1.0;
    }
    let mut r = row(ctx, who);
    if !r.charged {
        return 1.0;
    }
    r.charged = false;
    save(ctx, r);
    1.0 + p.pct(Power::SkillEmpower)
}

pub fn cheats_death(ctx: &ReducerContext, who: &str, p: &Powers, now_ms: u64) -> bool {
    if !p.has(Power::LastStand) {
        return false;
    }
    let mut r = row(ctx, who);
    if r.saved_ms > 0 && now_ms < r.saved_ms + pw::last_stand_secs(p.of(Power::LastStand)) * 1000 {
        return false;
    }
    r.saved_ms = now_ms;
    save(ctx, r);
    true
}

pub fn thorns(ctx: &ReducerContext, me: &Player, p: &Powers, mob_id: u64, dmg: u32, now_ms: u64) {
    if mob_id == 0 || !p.has(Power::Thorns) {
        return;
    }
    let dmg = pw::part_of(dmg, p.of(Power::Thorns));
    ctx.db.hero_fire().insert(HeroFire { fire_id: 0, owner: me.address.clone(), x: me.position_x, y: me.position_y, radius: 0.0, dmg, mob_id, born_ms: now_ms, until_ms: now_ms });
}

pub fn pulses(born_ms: u64, now_ms: u64) -> bool {
    let age = now_ms.saturating_sub(born_ms);
    let step = idlecore_core::mob_ai::TICK_MS;
    age / pw::FIRE_PULSE_MS > age.saturating_sub(step) / pw::FIRE_PULSE_MS || age < step
}

pub fn tick(ctx: &ReducerContext, now_ms: u64) {
    crate::meals::tick(ctx, now_ms / 1_000);
    for f in ctx.db.hero_fire().iter().collect::<Vec<HeroFire>>() {
        if f.mob_id > 0 || now_ms >= f.until_ms {
            ctx.db.hero_fire().fire_id().delete(f.fire_id);
        }
        let at = (f.x, f.y);
        let burnt = if f.mob_id > 0 {
            vec![f.mob_id]
        } else if pulses(f.born_ms, now_ms) {
            around(ctx, at, f64::from(f.radius) + f64::from(ac::MOB_RADIUS), &[], usize::MAX, now_ms)
        } else {
            Vec::new()
        };
        let mut fallen = 0;
        for id in burnt {
            let there = ctx.db.mob().mob_id().find(id).is_some_and(|m: Mob| m.hp > 0);
            splash(ctx, &f.owner, at, id, f.dmg, now_ms);
            fallen += u32::from(there && ctx.db.mob().mob_id().find(id).is_none());
        }
        if fallen > 0 {
            on_kills(ctx, &f.owner, &of(ctx, &f.owner), fallen, now_ms);
        }
    }
}

pub fn celebrate(ctx: &ReducerContext, who: &str, from: u32, to: u32) {
    for level in (from + 1..=to).filter(|l| tl::brings_gift(*l)) {
        gift(ctx, who, level);
    }
}

pub fn gift(ctx: &ReducerContext, who: &str, level: u32) {
    if !crate::quests::takes_part(who) {
        return;
    }
    let mut r = ac::Roller::new(ctx.random::<u64>());
    let Some(gear) = (0..40).map(|_| ac::roll_gear(&mut r, level, 2)).find(|g| g.rarity >= ac::RARITY_RARE) else { return };
    let g = crate::loot::grant_roll(ctx, who, gear);
    let hex = find_player(ctx, who).map_or(0, |p| p.hex_id);
    let detail = idlecore_core::combat_event::pickup_detail(&g.name, g.rarity, 1, who, false);
    crate::combat::emit_player_event(ctx, crate::types::CE_PICKUP, hex, 0, 0, &detail, crate::types::now_secs(ctx));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splashes_pick_the_closest_others() {
        let all = [(1, (0.0, 0.0)), (2, (1.0, 0.0)), (3, (3.0, 0.0)), (4, (2.0, 0.0)), (5, (30.0, 0.0))];
        assert_eq!(nearest(all.into_iter(), (0.0, 0.0), 9.0, &[1], 1), vec![2]);
        assert_eq!(nearest(all.into_iter(), (0.0, 0.0), 9.0, &[1], 9), vec![2, 4, 3]);
        assert!(nearest(all.into_iter(), (100.0, 0.0), 9.0, &[], 3).is_empty());
    }

    #[test]
    fn fire_burns_twice_a_second() {
        let step = idlecore_core::mob_ai::TICK_MS;
        let burns = (0..12).filter(|i| pulses(1_000, 1_000 + i * step)).count();
        assert_eq!(burns, 6);
    }
}
