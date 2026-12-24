use std::collections::{HashMap, HashSet};

use idlecore_core::action_combat::{self as ac, dist};
use idlecore_core::affixes as fx;
use idlecore_core::mob_config as cfg;
use idlecore_core::housing::{slot_at_global, slot_center_global, slot_gap};
use idlecore_core::mob_ai::{self as ai, Act, Family, Foe, Mind, Notice, Rival, View};
use idlecore_core::mob_path as mp;
use idlecore_core::player_combat::MOB_AGGRO_SECS;
use spacetimedb::{rand::Rng, ReducerContext, Table};

use crate::combat::emit_player_event;
use crate::roam;
use crate::types::{mob, mob_blast, mob_brain, mob_hazard, player, Mob, MobBrain, MobHazard, MobThreat};

mod boss;
mod grid;
mod hazard;

use grid::{Crowd, Grid, Herd, Quarry};

const DT: f64 = ai::TICK_MS as f64 / 1000.0;
const PACK_CALL_RADIUS: f64 = 24.0;
const PACK_LOOSE: f64 = 14.0;
const WANDER_RADIUS: f64 = 10.0;
const MAX_THREATS: usize = 6;
const WAYPOINT_REACH: f64 = 1.2;
const PATH_SHIFT: i32 = 2;

struct World<'a> {
    ctx: &'a ReducerContext,
    now_ms: u64,
    crowd: Crowd,
    grid: Grid<'a>,
    herd: Herd,
    busy: HashMap<usize, usize>,
    slots: HashMap<u64, f64>,
    calls: HashMap<u64, (usize, (f64, f64))>,
    leads: HashMap<u64, (u64, (f64, f64))>,
    pack_size: HashMap<u64, usize>,
    helpers: HashMap<u64, usize>,
    menders: Vec<(u64, (f64, f64))>,
    searches: usize,
}

fn here(m: &Mob) -> (f64, f64) {
    (m.position_x, m.position_y)
}

pub fn fresh(mob_id: u64, home: (f64, f64)) -> MobBrain {
    MobBrain { mob_id, home_x: home.0, home_y: home.1, ..Default::default() }
}

fn mind_of(b: &MobBrain) -> Mind {
    Mind {
        home: (b.home_x, b.home_y),
        seen: (b.seen_x, b.seen_y),
        lost_ms: b.lost_ms,
        state_ms: b.state_ms,
        rest_until_ms: b.rest_until_ms,
        calm_until_ms: b.calm_until_ms,
        walled_ms: b.walled_ms,
        fled: b.fled,
    }
}

fn keep(b: &mut MobBrain, m: Mind) {
    (b.home_x, b.home_y) = m.home;
    (b.seen_x, b.seen_y) = m.seen;
    b.lost_ms = m.lost_ms;
    b.state_ms = m.state_ms;
    b.rest_until_ms = m.rest_until_ms;
    b.calm_until_ms = m.calm_until_ms;
    b.walled_ms = m.walled_ms;
    b.fled = m.fled;
}

pub fn add_threat(b: &mut MobBrain, who: &str) {
    if let Some(t) = b.threats.iter_mut().find(|t| t.who == who) {
        t.hits = t.hits.saturating_add(1);
        return;
    }
    if b.threats.len() >= MAX_THREATS {
        let least = (0..b.threats.len()).min_by_key(|i| b.threats[*i].hits).unwrap_or(0);
        b.threats.remove(least);
    }
    b.threats.push(MobThreat { who: who.to_string(), hits: 1 });
}

fn hits_by(b: &MobBrain, who: &str) -> u32 {
    b.threats.iter().find(|t| t.who == who).map_or(0, |t| t.hits)
}

fn save(ctx: &ReducerContext, old: Option<&MobBrain>, new: MobBrain) {
    match old {
        Some(o) if *o == new => {}
        Some(_) => {
            ctx.db.mob_brain().mob_id().update(new);
        }
        None => {
            ctx.db.mob_brain().insert(new);
        }
    }
}

pub fn provoke(ctx: &ReducerContext, m: &mut Mob, attacker: &str, now_ms: u64) {
    let old = ctx.db.mob_brain().mob_id().find(m.mob_id);
    let mut b = old.clone().unwrap_or_else(|| fresh(m.mob_id, here(m)));
    add_threat(&mut b, attacker);
    let calm = matches!(m.ai_state, ac::AI_IDLE | ac::AI_NOTICE | ai::AI_SEARCH | ai::AI_RETURN);
    if calm || m.aggro_target.is_empty() {
        m.aggro_target = attacker.to_string();
        if calm {
            m.ai_state = ac::AI_CHASE;
            b.lost_ms = 0;
            b.walled_ms = 0;
            b.state_ms = now_ms;
        }
    }
    m.aggro_until_secs = now_ms / 1000 + MOB_AGGRO_SECS;
    save(ctx, old.as_ref(), b);
}

pub fn on_death(ctx: &ReducerContext, mob_id: u64) -> bool {
    let summoned = ctx.db.mob_brain().mob_id().find(mob_id).is_some_and(|b| b.owner_mob != 0);
    ctx.db.mob_brain().mob_id().delete(mob_id);
    if !summoned {
        dismiss(ctx, mob_id);
        if crate::sites::is_boss(ctx, mob_id) || crate::world_boss::is_boss(ctx, mob_id) {
            hazard::clear(ctx, mob_id);
        }
    }
    summoned
}

pub fn dismiss(ctx: &ReducerContext, owner: u64) {
    let helpers: Vec<u64> = ctx.db.mob_brain().brain_by_owner().filter(owner).map(|b| b.mob_id).collect();
    for id in helpers.into_iter().filter(|_| owner != 0) {
        ctx.db.mob_brain().mob_id().delete(id);
        ctx.db.mob().mob_id().delete(id);
        hazard::clear(ctx, id);
    }
}

pub fn summon(ctx: &ReducerContext, owner: &Mob, kind: &str, at: (f64, f64), level: u32, now_ms: u64) {
    let Some(mut m) = roam::spawn_one(ctx, kind, at, level.max(1), false, 0, owner.pack_id, now_ms / 1000) else { return };
    ctx.db.mob_brain().insert(MobBrain { owner_mob: owner.mob_id, ..fresh(m.mob_id, at) });
    m.aggro_target = owner.aggro_target.clone();
    m.aggro_until_secs = owner.aggro_until_secs;
    m.ai_state = ac::AI_NOTICE;
    m.state_until_ms = now_ms + 2 * ac::NOTICE_MS;
    ctx.db.mob().mob_id().update(m);
}

pub fn tick_ms(ctx: &ReducerContext, now_ms: u64) {
    let now_s = now_ms / 1000;
    crate::powers::tick(ctx, now_ms);
    let mobs: Vec<Mob> = ctx.db.mob().mob_by_capital().filter(0u64).filter(|m| crate::types::mob_is_active(m, now_s)).collect();
    if mobs.is_empty() && ctx.db.mob_brain().count() == 0 && ctx.db.mob_hazard().count() == 0 {
        return;
    }
    let crowd = Crowd::read(ctx, now_ms);
    hazard::tick(ctx, now_ms, &crowd);
    let mut brains: HashMap<u64, MobBrain> = ctx.db.mob_brain().iter().map(|b| (b.mob_id, b)).collect();
    let lairs = boss::lairs(ctx);
    let ids: HashSet<u64> = if brains.is_empty() { HashSet::new() } else { mobs.iter().map(|m| m.mob_id).collect() };
    let lost: Vec<(u64, bool)> = brains
        .values()
        .filter(|b| !ids.contains(&b.mob_id) || b.owner_mob != 0 && !ids.contains(&b.owner_mob))
        .map(|b| (b.mob_id, b.owner_mob != 0))
        .collect();
    let mut gone: HashSet<u64> = HashSet::new();
    for (id, helper) in lost {
        brains.remove(&id);
        ctx.db.mob_brain().mob_id().delete(id);
        if helper {
            ctx.db.mob().mob_id().delete(id);
            gone.insert(id);
        }
    }
    let mut w = World {
        ctx,
        now_ms,
        crowd,
        grid: Grid::new(ctx),
        herd: Herd::default(),
        busy: HashMap::new(),
        slots: HashMap::new(),
        calls: HashMap::new(),
        leads: HashMap::new(),
        pack_size: HashMap::new(),
        helpers: HashMap::new(),
        menders: Vec::new(),
        searches: mp::SEARCHES_PER_TICK,
    };
    for b in brains.values().filter(|b| b.owner_mob != 0) {
        *w.helpers.entry(b.owner_mob).or_default() += 1;
    }
    w.survey(&mobs, &lairs);
    for m in mobs {
        if gone.contains(&m.mob_id) {
            continue;
        }
        let brain = brains.remove(&m.mob_id);
        w.act(m, brain, &lairs);
    }
}

impl World<'_> {
    fn survey(&mut self, mobs: &[Mob], lairs: &HashMap<u64, boss::Lair>) {
        let mut rings: HashMap<usize, Vec<(u64, f64)>> = HashMap::new();
        for m in mobs {
            let at = here(m);
            self.herd.add(m.mob_id, at);
            if ai::family(&m.kind) == Family::Healer && ai::mends(m.ai_state) {
                self.menders.push((m.mob_id, at));
            }
            if m.pack_id != 0 {
                *self.pack_size.entry(m.pack_id).or_default() += 1;
                let lead = self.leads.entry(m.pack_id).or_insert((m.mob_id, at));
                if m.mob_id < lead.0 {
                    *lead = (m.mob_id, at);
                }
            }
            if m.aggro_target.is_empty() || lairs.contains_key(&m.mob_id) {
                continue;
            }
            let Some(i) = self.crowd.find(&m.aggro_target) else { continue };
            if m.pack_id != 0 && matches!(m.ai_state, ac::AI_CHASE | ac::AI_WINDUP | ac::AI_RECOVER) {
                self.calls.entry(m.pack_id).or_insert((i, at));
            }
            if m.ai_state == ac::AI_WINDUP {
                *self.busy.entry(i).or_default() += 1;
            }
            if matches!(m.ai_state, ac::AI_CHASE | ac::AI_WINDUP | ac::AI_RECOVER | ac::AI_STAGGER) {
                let f = self.crowd.all[i].at;
                rings.entry(i).or_default().push((m.mob_id, (at.1 - f.1).atan2(at.0 - f.0)));
            }
        }
        for ring in rings.into_values() {
            let angles: Vec<f64> = ring.iter().map(|r| r.1).collect();
            for (r, a) in ring.iter().zip(ai::spread(&angles)) {
                self.slots.insert(r.0, a);
            }
        }
    }

    fn act(&mut self, m: Mob, brain: Option<MobBrain>, lairs: &HashMap<u64, boss::Lair>) {
        let ctx = self.ctx;
        if brain.as_ref().is_some_and(|b| b.owner_mob != 0) && ctx.db.mob().mob_id().find(m.mob_id).is_none() {
            return;
        }
        let Some(kind) = cfg::mob_kind(&m.kind) else {
            ctx.db.mob().mob_id().delete(m.mob_id);
            return;
        };
        let far = (m.mob_id ^ self.now_ms / ai::TICK_MS) % 4 == 0 && !self.crowd.anyone_within(here(&m), ac::ROAM_DESPAWN_RADIUS);
        if far && !crate::world_boss::is_boss(ctx, m.mob_id) {
            crate::sites::forget_boss(ctx, m.mob_id);
            ctx.db.mob_brain().mob_id().delete(m.mob_id);
            ctx.db.mob().mob_id().delete(m.mob_id);
            return;
        }
        let mut row = m.clone();
        let after = if let Some(lair) = lairs.get(&m.mob_id) {
            let mut b = brain.clone().unwrap_or_else(|| fresh(m.mob_id, lair.home));
            self.run_boss(&mut row, &mut b, kind, lair);
            Some(b)
        } else {
            self.run_mob(&mut row, brain.clone(), kind)
        };
        if (self.now_ms / ai::TICK_MS) % (ai::MEND_EVERY_MS / ai::TICK_MS) == 0 && ai::mends(row.ai_state) && self.menders.iter().any(|s| s.0 != m.mob_id && dist(s.1, here(&row)) <= ai::MEND_RADIUS) {
            row.hp = ai::mended(row.hp, row.max_hp, roam::has_poise(&row) || lairs.contains_key(&m.mob_id));
        }
        match after {
            Some(b) => save(ctx, brain.as_ref(), b),
            None if brain.is_some() => {
                ctx.db.mob_brain().mob_id().delete(m.mob_id);
            }
            None => {}
        }
        if !roam::same_row(&row, &m) {
            ctx.db.mob().mob_id().update(row);
        }
    }

    fn quarry(&self, row: &Mob) -> Option<usize> {
        if row.aggro_target.is_empty() {
            return None;
        }
        self.crowd.find(&row.aggro_target).filter(|i| !self.crowd.all[*i].grace)
    }

    fn senses(&self, row: &Mob, prof: &ac::MobProfile, foe: &Quarry) -> ai::Senses {
        ai::senses(prof.aggro_radius as f64, ai::family(&row.kind), row.elite, roam::level_reach(row.mob_level, foe.level))
    }

    fn perceive(&self, row: &Mob, prof: &ac::MobProfile, calm: bool) -> Option<(usize, Notice)> {
        let at = here(row);
        let mut best: Option<(usize, Notice, f64)> = None;
        for i in self.crowd.within(at, 45.0) {
            let foe = &self.crowd.all[i];
            let d = dist(at, foe.at);
            let mut s = self.senses(row, prof, foe);
            if calm {
                s = ai::Senses { sight: s.sight * 0.5, hearing: 0.0 };
            }
            if d > s.sight.max(s.hearing * 2.0) || best.is_some_and(|b| b.1 == Notice::Seen && b.2 <= d) {
                continue;
            }
            let n = ai::notice(s, d, d <= s.sight && self.grid.sees(at, foe.at), foe.noisy);
            let better = match (n, best) {
                (Notice::Nothing, _) => false,
                (_, None) => true,
                (Notice::Seen, Some(b)) => b.1 != Notice::Seen || d < b.2,
                (Notice::Heard, Some(b)) => b.1 != Notice::Seen && d < b.2,
            };
            if better {
                best = Some((i, n, d));
            }
        }
        best.map(|b| (b.0, b.1))
    }

    fn lock_on(&self, row: &mut Mob, i: usize) {
        row.aggro_target = self.crowd.all[i].address.clone();
        row.aggro_until_secs = self.now_ms / 1000 + MOB_AGGRO_SECS;
    }

    fn notice_foe(&self, row: &mut Mob, b: &mut MobBrain, i: usize) {
        self.lock_on(row, i);
        row.ai_state = ac::AI_NOTICE;
        row.state_until_ms = self.now_ms + ac::NOTICE_MS + (row.mob_id % 3) * ai::TICK_MS;
        b.lost_ms = 0;
        b.walled_ms = 0;
        b.state_ms = self.now_ms;
        b.fled = false;
    }

    fn run_mob(&mut self, row: &mut Mob, brain: Option<MobBrain>, kind: &'static cfg::MobKind) -> Option<MobBrain> {
        let now = self.now_ms;
        let prof = ac::mob_profile(kind.name);
        if row.ai_state == ac::AI_IDLE {
            return self.idle(row, brain, &prof);
        }
        let mut b = brain.unwrap_or_else(|| fresh(row.mob_id, here(row)));
        let foe = self.quarry(row);
        match row.ai_state {
            ac::AI_NOTICE | ac::AI_STAGGER | ac::AI_RECOVER => {
                if now >= row.state_until_ms {
                    row.ai_state = ac::AI_CHASE;
                }
            }
            ac::AI_WINDUP => {
                let atk = roam::attack_of(row, kind);
                self.track(row, &atk, foe);
                if now >= row.state_until_ms {
                    self.strike(row, &mut b, kind, atk);
                }
            }
            ac::AI_CHASE | ai::AI_SEARCH | ai::AI_RETURN | ai::AI_FLEE => self.hunt(row, &mut b, kind, &prof, foe),
            _ => row.ai_state = ac::AI_IDLE,
        }
        Some(b)
    }

    fn idle(&mut self, row: &mut Mob, brain: Option<MobBrain>, prof: &ac::MobProfile) -> Option<MobBrain> {
        let now = self.now_ms;
        let calm = brain.as_ref().is_some_and(|b| b.calm_until_ms > now);
        if (now / ai::TICK_MS + row.mob_id) % 2 == 0 {
            let at = here(row);
            let mut b = brain.clone().unwrap_or_else(|| fresh(row.mob_id, at));
            if b.owner_mob == 0 {
                (b.home_x, b.home_y) = at;
            }
            match self.perceive(row, prof, calm) {
                Some((i, Notice::Seen)) => {
                    self.notice_foe(row, &mut b, i);
                    return Some(b);
                }
                Some((i, _)) if !prof.rooted => {
                    (b.seen_x, b.seen_y) = self.crowd.all[i].at;
                    b.state_ms = now;
                    row.ai_state = ai::AI_SEARCH;
                    return Some(b);
                }
                _ => {}
            }
            let call = self.calls.get(&row.pack_id).copied().filter(|_| row.pack_id != 0 && !calm);
            if let Some((i, from)) = call {
                if !self.crowd.all[i].grace && dist(at, from) <= PACK_CALL_RADIUS && dist(at, self.crowd.all[i].at) <= prof.leash as f64 * 0.8 {
                    self.notice_foe(row, &mut b, i);
                    return Some(b);
                }
            }
        }
        if !prof.rooted && row.pinned_until_secs <= now / 1000 && ai::family(&row.kind) != Family::Ambusher {
            self.wander(row, prof);
        }
        brain.filter(|b| b.owner_mob != 0 || b.calm_until_ms > now)
    }

    fn wander(&mut self, row: &mut Mob, prof: &ac::MobProfile) {
        let at = here(row);
        let goal = (row.goal_x, row.goal_y);
        if goal == (0.0, 0.0) {
            if self.now_ms < row.state_until_ms {
                return;
            }
            let mut rng = self.ctx.rng();
            let a: f64 = rng.gen_range(0.0..std::f64::consts::TAU);
            let r: f64 = rng.gen_range(4.0..WANDER_RADIUS);
            let lead = self.leads.get(&row.pack_id).filter(|l| l.0 != row.mob_id && dist(l.1, at) > PACK_LOOSE).map(|l| l.1);
            let home = idlecore_core::landmarks::site_of_pack(row.pack_id).map(|s| s.center()).or(lead).unwrap_or(at);
            row.goal_x = home.0 + a.cos() * r;
            row.goal_y = home.1 + a.sin() * r;
            return;
        }
        if dist(at, goal) < 1.0 {
            self.rest_here(row);
            return;
        }
        let pace = ai::hop_pace(ai::family(&row.kind), row.mob_id, self.now_ms);
        if pace == 0.0 {
            return;
        }
        let next = roam::walk(at, goal, prof.speed as f64 * 0.4 * pace * DT);
        let end = self.grid.step(at, self.herd.apart(next, row.mob_id));
        if dist(end, at) < 0.05 {
            self.rest_here(row);
            return;
        }
        roam::set_pos(row, end.0, end.1);
    }

    fn rest_here(&self, row: &mut Mob) {
        row.goal_x = 0.0;
        row.goal_y = 0.0;
        row.state_until_ms = self.now_ms + self.ctx.rng().gen_range(1200..4000);
    }

    fn hunt(&mut self, row: &mut Mob, b: &mut MobBrain, kind: &'static cfg::MobKind, prof: &ac::MobProfile, mut foe: Option<usize>) {
        let now = self.now_ms;
        let at = here(row);
        let state = row.ai_state;
        if state == ac::AI_CHASE && ai::retarget_due(row.mob_id, now) {
            foe = self.reconsider(row, b, prof, foe);
        }
        if state == ai::AI_SEARCH {
            foe = self.perceive(row, prof, false).filter(|f| f.1 == Notice::Seen).map(|f| f.0);
        }
        if state == ai::AI_RETURN {
            foe = None;
            let full = row.max_hp.max(1);
            row.hp = row.hp.saturating_add((full * ai::RETURN_HEAL_PCT / 100).max(1)).min(full.max(row.hp));
        }
        let pinned = row.pinned_until_secs > now / 1000;
        let atk = roam::attack_of(row, kind);
        let family = ai::family(kind.name);
        let wits = ai::wits(row.mob_level, row.elite);
        let swift = if fx::has(row.affixes, fx::SWIFT) { fx::SWIFT_SPEED_MULT } else { 1.0 };
        let seen = foe.map(|i| {
            let q = &self.crowd.all[i];
            let d = dist(at, q.at);
            Foe { at: q.at, sees: self.grid.sees(at, q.at), hears: d <= self.senses(row, prof, q).hearing * if q.noisy { 2.0 } else { 1.0 } }
        });
        let taken = foe.map_or(0, |i| self.busy.get(&i).copied().unwrap_or(0));
        let view = View {
            now_ms: now,
            id: row.mob_id,
            family,
            wits,
            elite: row.elite,
            hp_frac: row.hp as f32 / row.max_hp.max(1) as f32,
            me: at,
            speed: if prof.rooted { 0.0 } else { prof.speed as f64 * swift * idlecore_core::materials::chilled_speed(row.slow_until_ms, now, false) },
            trigger: atk.trigger_range as f64,
            leash: prof.leash as f64,
            foe: seen,
            slot: self.slots.get(&row.mob_id).copied().unwrap_or_else(|| seen.map_or(0.0, |f| (at.1 - f.at.1).atan2(at.0 - f.at.0))),
            token: taken < ai::attack_tokens(row.mob_level),
        };
        let mut mind = mind_of(b);
        if family == Family::Turret {
            let short = seen.is_some_and(|f| dist(at, f.at) > view.trigger);
            mind.walled_ms = if !short { 0 } else if mind.walled_ms == 0 { now } else { mind.walled_ms };
        }
        let (next, act) = ai::decide(state, &view, &mut mind);
        keep(b, mind);
        if next != state {
            row.ai_state = next;
            if next == ac::AI_CHASE {
                if let Some(i) = foe {
                    self.lock_on(row, i);
                }
            } else if matches!(next, ai::AI_RETURN | ai::AI_SEARCH) {
                row.aggro_target.clear();
                row.aggro_until_secs = 0;
                b.threats.clear();
                b.route.clear();
            }
        }
        match act {
            Act::Hold => {}
            Act::Settle => {
                row.ai_state = ac::AI_IDLE;
                row.hp = row.hp.max(row.max_hp);
                self.rest_here(row);
            }
            Act::Strike => {
                if let Some(i) = foe {
                    *self.busy.entry(i).or_default() += 1;
                    self.begin(row, atk, i);
                }
            }
            Act::Go { to, speed } if !pinned && speed > 0.0 => {
                let toward = match next {
                    ac::AI_CHASE => seen.map(|f| f.at).filter(|f| dist(to, *f) < dist(at, *f) || !self.grid.sees(at, *f)),
                    ai::AI_SEARCH | ai::AI_RETURN => Some(to),
                    _ => None,
                };
                self.travel(row, b, to, toward, speed * DT);
                if family.ranged() && seen.is_some_and(|f| f.sees) {
                    b.walled_ms = 0;
                }
            }
            Act::Go { .. } => {}
        }
        if row.ai_state == ac::AI_CHASE && row.aggro_until_secs <= now / 1000 + 2 {
            row.aggro_until_secs = now / 1000 + MOB_AGGRO_SECS;
        }
    }

    fn reconsider(&self, row: &mut Mob, b: &MobBrain, prof: &ac::MobProfile, foe: Option<usize>) -> Option<usize> {
        let at = here(row);
        let range = prof.aggro_radius as f64 * 1.3;
        let near: Vec<usize> = self.crowd.within(at, range.min(45.0)).collect();
        if near.is_empty() || near.len() == 1 && foe == Some(near[0]) {
            return foe;
        }
        let near: Vec<usize> = near.into_iter().filter(|i| Some(*i) == foe || self.grid.sees(at, self.crowd.all[*i].at)).collect();
        let rivals: Vec<Rival> = near
            .iter()
            .map(|i| {
                let q = &self.crowd.all[*i];
                Rival { dist: dist(at, q.at), hits: hits_by(b, &q.address), current: Some(*i) == foe }
            })
            .collect();
        let pick = ai::pick_rival(&rivals, range).map(|k| near[k]);
        if pick.is_some() && pick != foe {
            self.lock_on(row, pick.unwrap_or_default());
            return pick;
        }
        foe
    }

    fn travel(&mut self, row: &mut Mob, b: &mut MobBrain, to: (f64, f64), toward: Option<(f64, f64)>, step: f64) {
        let at = here(row);
        let mut aim = to;
        if self.grid.open_walk(at, to) {
            b.route.clear();
            b.walled_ms = 0;
        } else if let Some(goal) = toward {
            aim = if self.grid.open_walk(at, goal) {
                b.route.clear();
                b.walled_ms = 0;
                goal
            } else {
                self.route(b, at, goal)
            };
        }
        let next = roam::walk(at, aim, step);
        let mut end = self.grid.step(at, self.herd.apart(next, row.mob_id));
        if end == at && next != at {
            end = self.grid.step(at, next);
        }
        roam::set_pos(row, end.0, end.1);
    }

    fn route(&mut self, b: &mut MobBrain, at: (f64, f64), goal: (f64, f64)) -> (f64, f64) {
        let g = slot_at_global(goal.0, goal.1);
        while b.route.len() >= 2 && dist(at, slot_center_global(b.route[0], b.route[1])) < WAYPOINT_REACH {
            b.route.drain(..2);
        }
        let moved = slot_gap(g, (b.route_x, b.route_y)) > PATH_SHIFT;
        let old = self.now_ms >= b.route_ms + mp::REPATH_MS;
        let stale = self.now_ms >= b.route_ms + 2 * mp::REPATH_MS;
        if (old && (moved || b.route.is_empty()) || stale) && self.searches > 0 {
            self.searches -= 1;
            let from = slot_at_global(at.0, at.1);
            let r = mp::search(from, g, mp::MAX_NODES, |x, y| self.grid.stops(x, y));
            let short = mp::straighten(at, &r.steps, |x, y| self.grid.stops(x, y));
            b.route = short.into_iter().flat_map(|s| [s.0, s.1]).collect();
            (b.route_x, b.route_y) = g;
            b.route_ms = self.now_ms;
            b.route_ok = r.reached;
            if r.reached {
                b.walled_ms = 0;
            } else if b.walled_ms == 0 {
                b.walled_ms = self.now_ms;
            }
        }
        if b.route.len() >= 2 {
            slot_center_global(b.route[0], b.route[1])
        } else if b.route_ok {
            goal
        } else {
            at
        }
    }

    fn begin(&mut self, row: &mut Mob, atk: ac::MobAttack, i: usize) {
        let q = &self.crowd.all[i];
        roam::start_windup(self.ctx, row, atk, q.at, q.hex_id, self.now_ms);
    }

    fn track(&self, row: &mut Mob, atk: &ac::MobAttack, foe: Option<usize>) {
        let lock_at = row.state_until_ms.saturating_sub(u64::from(row.windup_ms) * (100 - ac::AIM_TRACK_PCT) / 100);
        if self.now_ms >= lock_at {
            return;
        }
        if let Some(i) = foe {
            let aim = roam::aim_for(atk, here(row), self.crowd.all[i].at);
            row.aim_x = aim.0;
            row.aim_y = aim.1;
        }
    }

    fn damage(&self, row: &Mob, kind: &cfg::MobKind, mult: f32) -> u32 {
        let base = idlecore_core::zones::mob_dmg_for_level(kind.dps.max(1), row.mob_level, false);
        (base as f32 * mult * if row.elite { ac::ELITE_DMG_MULT } else { 1.0 }).round() as u32
    }

    fn hit_area(&self, row: &Mob, dmg: u32) {
        let shape = ac::Shape::from_u8(row.attack_shape);
        let origin = here(row);
        let aim = (row.aim_x, row.aim_y);
        for i in self.crowd.within(origin, 60.0) {
            let q = &self.crowd.all[i];
            if !ac::shape_hits(shape, origin, aim, row.attack_size, row.attack_width, q.at, ac::PLAYER_RADIUS) || !self.grid.sees(origin, q.at) {
                continue;
            }
            if let Some(p) = self.ctx.db.player().address().find(&q.address) {
                spacetimedb::log::info!("MOB-HIT {} {:?} on {} at {:.1}", row.kind, shape, q.address, dist(origin, q.at));
                let blow = roam::Blow { dmg, source: &row.kind, mob_id: row.mob_id, level: row.mob_level, affixes: row.affixes, shove_from: roam::has_poise(row).then_some(origin), rival: None };
                roam::hurt_player(self.ctx, &p, blow, self.now_ms);
            }
        }
    }

    fn lunge(&self, row: &mut Mob, atk: &ac::MobAttack) {
        let origin = here(row);
        let aim = (row.aim_x, row.aim_y);
        let len = match ac::Shape::from_u8(row.attack_shape) {
            ac::Shape::Line => row.attack_size as f64,
            ac::Shape::Circle => dist(origin, aim),
            _ => return,
        };
        if atk.lunge {
            let u = ac::unit(origin, aim);
            let end = self.grid.throw(origin, (origin.0 + u.0 * len, origin.1 + u.1 * len));
            roam::set_pos(row, end.0, end.1);
        }
    }

    fn strike(&mut self, row: &mut Mob, b: &mut MobBrain, kind: &'static cfg::MobKind, atk: ac::MobAttack) {
        let now = self.now_ms;
        let origin = here(row);
        let family = ai::family(kind.name);
        let wits = ai::wits(row.mob_level, row.elite);
        if let Some(n) = self.crowd.find(&row.aggro_target).and_then(|i| self.busy.get_mut(&i)) {
            *n = n.saturating_sub(1);
        }
        let dmg = self.damage(row, kind, atk.dmg_mult);
        self.hit_area(row, dmg);
        if family == Family::Spore && wits >= 1 {
            let u = ac::unit(origin, (row.aim_x, row.aim_y));
            let at = (origin.0 + u.0 * 3.5, origin.1 + u.1 * 3.5);
            hazard::spill(self.ctx, row, at, ai::CLOUD_RADIUS, (dmg / 4).max(1), ai::CLOUD_MS, now);
        }
        self.lunge(row, &atk);
        row.beat_count = row.beat_count.wrapping_add(1);
        let pack = self.pack_size.get(&row.pack_id).copied().unwrap_or(0);
        let helpers = self.helpers.get(&row.mob_id).copied().unwrap_or(0);
        let call = if ac::is_colossal(kind.name) && fx::calls_help(row.beat_count, 2) && helpers < 2 {
            Some(("Slime", row.mob_level))
        } else if fx::has(row.affixes, fx::SUMMONER) && fx::calls_help(row.beat_count, fx::SUMMON_EVERY_BEATS) && helpers < fx::SUMMON_MAX && pack < fx::SUMMON_MAX + 4 {
            Some((kind.name, row.mob_level.saturating_sub(2)))
        } else {
            None
        };
        if let Some((what, level)) = call {
            let a = f64::from(row.beat_count) * 2.1;
            let at = self.grid.throw(origin, (origin.0 + a.cos() * 4.0, origin.1 + a.sin() * 4.0));
            summon(self.ctx, row, what, at, level, now);
            emit_player_event(self.ctx, crate::types::CE_SPLASH, row.hex_id, 0, row.mob_id, "summon", now / 1000);
        }
        let recover = if row.elite { atk.recover_ms * ac::ELITE_RECOVER_PCT / 100 } else { atk.recover_ms };
        let recover = if fx::has(row.affixes, fx::SWIFT) { recover * fx::SWIFT_RECOVER_PCT / 100 } else { recover };
        self.recover(row, recover);
        b.rest_until_ms = row.state_until_ms + ai::rest_ms(family, wits);
    }

    fn recover(&self, row: &mut Mob, ms: u64) {
        row.ai_state = ac::AI_RECOVER;
        row.state_until_ms = self.now_ms + (ms as f32 * idlecore_core::zones::windup_scale(row.mob_level)).round() as u64;
        row.attack_shape = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threat_list_is_bounded_and_keeps_the_worst_offenders() {
        let mut b = fresh(1, (0.0, 0.0));
        for i in 0..MAX_THREATS {
            for _ in 0..=i {
                add_threat(&mut b, &format!("p{i}"));
            }
        }
        add_threat(&mut b, "new");
        assert_eq!(b.threats.len(), MAX_THREATS);
        assert_eq!(hits_by(&b, "p0"), 0);
        assert_eq!(hits_by(&b, "p5"), 6);
        assert_eq!(hits_by(&b, "new"), 1);
    }

    #[test]
    fn mind_and_row_round_trip() {
        let mut b = fresh(7, (3.0, 4.0));
        let m = Mind { home: (1.0, 2.0), seen: (5.0, 6.0), lost_ms: 1, state_ms: 2, rest_until_ms: 3, calm_until_ms: 4, walled_ms: 5, fled: true };
        keep(&mut b, m);
        assert_eq!(mind_of(&b), m);
        assert_eq!(b.mob_id, 7);
    }
}
