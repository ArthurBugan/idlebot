use std::cell::RefCell;
use std::collections::HashMap;

use idlecore_core::live as lv;
use idlecore_core::live_mind as lm;
use spacetimedb::{ReducerContext, Table};

use crate::bots::Crowd;
use crate::types::{bot_mind, gear, live_duel, live_goal, live_rally, live_viewer, mob, player, LiveDuel, LiveGoal, LiveRally, Mob};

thread_local! {
    static NEXT_RALLY: RefCell<Option<u64>> = const { RefCell::new(None) };
    static RALLY_HITS: RefCell<(u64, HashMap<String, u32>)> = RefCell::new((0, HashMap::new()));
    static DUEL_LAST: RefCell<HashMap<String, u64>> = RefCell::new(HashMap::new());
    static DUEL_CLOCK: RefCell<HashMap<String, (u64, u32)>> = RefCell::new(HashMap::new());
}

fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

pub fn nick(ctx: &ReducerContext, address: &str) -> String {
    ctx.db.live_viewer().address().find(address.to_string()).map_or_else(|| address.trim_start_matches(lv::ADDRESS_PREFIX).to_string(), |v| v.nickname)
}

fn set_state(ctx: &ReducerContext, address: &str, state: u8, now_ms: u64) {
    let Some(mut row) = ctx.db.bot_mind().address().find(address.to_string()) else { return };
    let m = crate::minds::mind_of(&row);
    let m = if state == lm::STATE_CELEBRATE { lm::celebrate(&m, now_ms) } else { lm::enter(&m, state, now_ms) };
    crate::minds::put(&mut row, &m);
    ctx.db.bot_mind().address().update(row);
}

fn reward(ctx: &ReducerContext, address: &str, xp: u64, heal: bool) {
    let Some(mut p) = ctx.db.player().address().find(address.to_string()) else { return };
    if heal {
        p.player_hp = crate::combat::max_hp_of(&p);
    }
    crate::economy::add_xp(ctx, &mut p, xp, "live_purpose");
}

pub fn resolve(ctx: &ReducerContext, name: &str) -> Option<String> {
    let want = lm::wanted_name(name);
    if want.is_empty() {
        return None;
    }
    let tagged = format!("{}{}", lv::ADDRESS_PREFIX, lv::tag(&want));
    ctx.db.live_viewer().iter().find(|v| v.active && (v.nickname.to_lowercase() == want || v.address == want || v.address == tagged)).map(|v| v.address)
}

pub fn score(ctx: &ReducerContext, address: &str) -> u32 {
    ctx.db.gear().gear_by_owner().filter(address).filter(|g| g.equipped).map(|g| idlecore_core::live_brain::gear_score(g.dmg, g.def, g.hp, g.crit_pct)).sum()
}

pub fn duel_of<'a>(crowd: &'a Crowd, address: &str) -> Option<&'a LiveDuel> {
    crowd.duels.iter().find(|d| d.a == address || d.b == address)
}

pub fn challenge(ctx: &ReducerContext, me: &str, arg: &str, crowd: &Crowd, now_ms: u64) {
    let Some(foe) = resolve(ctx, arg) else {
        crate::live::speak(ctx, me, &format!("não achei {}", lm::wanted_name(arg)));
        return;
    };
    let foe_nick = nick(ctx, &foe);
    if foe == me {
        crate::live::speak(ctx, me, "não dá pra duelar comigo mesmo!");
        return;
    }
    if !crowd.mates.contains_key(&foe) {
        crate::live::speak(ctx, me, &format!("{foe_nick} não está por aqui"));
        return;
    }
    if duel_of(crowd, me).is_some() || duel_of(crowd, &foe).is_some() || ctx.db.live_duel().a().find(me.to_string()).is_some() {
        crate::live::speak(ctx, me, &format!("{foe_nick} já está num duelo"));
        return;
    }
    let last = DUEL_LAST.with(|d| d.borrow().get(&lm::pair_key(me, &foe)).copied());
    if !lm::duel_ready(last, now_ms) {
        crate::live::speak(ctx, me, &format!("revanche com {foe_nick} só daqui a pouco"));
        return;
    }
    ctx.db.live_duel().insert(LiveDuel { a: me.to_string(), b: foe.clone(), started_ms: now_ms, until_ms: now_ms + lm::DUEL_MS, hits_a: 0, hits_b: 0, winner: String::new() });
    DUEL_CLOCK.with(|c| c.borrow_mut().remove(me));
    let my_nick = nick(ctx, me);
    crate::live::event(ctx, lv::EVENT_DUEL, &format!("{my_nick} x {foe_nick}"), me, 0);
    crate::live::speak(ctx, me, &format!("te desafio, {foe_nick}!"));
    crate::live::speak(ctx, &foe, "pode vir!");
    set_state(ctx, me, lm::STATE_DUEL, now_ms);
    set_state(ctx, &foe, lm::STATE_DUEL, now_ms);
}

fn end_duel(ctx: &ReducerContext, d: &LiveDuel, now_ms: u64) {
    ctx.db.live_duel().a().delete(d.a.clone());
    DUEL_CLOCK.with(|c| c.borrow_mut().remove(&d.a));
    DUEL_LAST.with(|l| {
        let mut l = l.borrow_mut();
        l.retain(|_, t| now_ms < *t + lm::DUEL_COOLDOWN_MS);
        l.insert(lm::pair_key(&d.a, &d.b), now_ms);
    });
}

fn finish(ctx: &ReducerContext, mut d: LiveDuel, a_won: bool, now_ms: u64) {
    let (winner, loser) = if a_won { (d.a.clone(), d.b.clone()) } else { (d.b.clone(), d.a.clone()) };
    let (wn, ln) = (nick(ctx, &winner), nick(ctx, &loser));
    d.winner = winner.clone();
    d.until_ms = now_ms + lm::DUEL_LINGER_MS;
    ctx.db.live_duel().a().update(d.clone());
    crate::live::event(ctx, lv::EVENT_DUEL_WON, &wn, &winner, u32::from(d.hits_a.max(d.hits_b)));
    crate::live::say_as(ctx, &winner, &format!("venceu o duelo contra {ln}!"));
    crate::live::speak(ctx, &loser, "boa luta!");
    reward(ctx, &winner, lm::DUEL_XP, false);
    set_state(ctx, &winner, lm::STATE_CELEBRATE, now_ms);
}

pub fn duels(ctx: &ReducerContext, now_ms: u64, crowd: &Crowd) {
    for d in &crowd.duels {
        let Some(d) = ctx.db.live_duel().a().find(d.a.clone()) else { continue };
        if !d.winner.is_empty() {
            if now_ms >= d.until_ms {
                end_duel(ctx, &d, now_ms);
            }
            continue;
        }
        let (Some(ma), Some(mb)) = (crowd.mates.get(&d.a), crowd.mates.get(&d.b)) else {
            end_duel(ctx, &d, now_ms);
            continue;
        };
        if now_ms >= d.until_ms {
            let a_won = lm::duel_timeout_winner(d.hits_a, d.hits_b, score(ctx, &d.a), score(ctx, &d.b));
            finish(ctx, d, a_won, now_ms);
            continue;
        }
        if !lm::sparring(ma.at, mb.at) {
            continue;
        }
        let (next, swings) = DUEL_CLOCK.with(|c| *c.borrow_mut().entry(d.a.clone()).or_insert((now_ms + lm::DUEL_HIT_MS / 2, 0)));
        if now_ms < next {
            continue;
        }
        DUEL_CLOCK.with(|c| c.borrow_mut().insert(d.a.clone(), (now_ms + lm::DUEL_HIT_MS, swings + 1)));
        let a_strikes = swings % 2 == 0;
        let (striker, defender, from, to) = if a_strikes { (d.a.clone(), d.b.clone(), ma.at, mb.at) } else { (d.b.clone(), d.a.clone(), mb.at, ma.at) };
        let _ = crate::combat::player_strike(ctx, &striker, (to.1 - from.1).atan2(to.0 - from.0) as f32);
        if !lm::lands(score(ctx, &striker), score(ctx, &defender), ctx.random::<u64>()) {
            continue;
        }
        let mut d = d;
        if a_strikes {
            d.hits_a += 1;
        } else {
            d.hits_b += 1;
        }
        if swings == 0 {
            crate::live::speak(ctx, &striker, "toma essa!");
        }
        match lm::duel_winner(d.hits_a, d.hits_b) {
            Some(a_won) => finish(ctx, d, a_won, now_ms),
            None => {
                ctx.db.live_duel().a().update(d);
            }
        }
    }
}

pub fn struck(address: &str, mob_id: u64) {
    RALLY_HITS.with(|r| {
        let mut r = r.borrow_mut();
        if r.0 == mob_id && mob_id != 0 {
            *r.1.entry(address.to_string()).or_default() += 1;
        }
    });
}

pub fn joined(address: &str, mob_id: u64) -> bool {
    RALLY_HITS.with(|r| {
        let mut r = r.borrow_mut();
        if r.0 != mob_id || r.1.contains_key(address) {
            return false;
        }
        r.1.insert(address.to_string(), 0);
        true
    })
}

fn goal_row(ctx: &ReducerContext) -> LiveGoal {
    ctx.db.live_goal().id().find(0).unwrap_or_else(|| ctx.db.live_goal().insert(LiveGoal { id: 0, kind: 0, progress: 0, target: lm::goal_target(0), round: 0, reward_until_ms: 0 }))
}

pub fn count(ctx: &ReducerContext, amount: u32) {
    if amount == 0 {
        return;
    }
    let mut g = goal_row(ctx);
    let (progress, reached) = lm::goal_add(g.progress, g.target, amount);
    g.progress = progress;
    if reached {
        let now_ms = crate::types::now_ms(ctx);
        g.round += 1;
        g.target = lm::goal_target(g.round);
        g.reward_until_ms = now_ms + lm::FESTIVAL_MS;
        crate::live::event(ctx, lv::EVENT_COMMUNITY, "Comunidade", "", g.round);
        festival(ctx, now_ms);
    }
    ctx.db.live_goal().id().update(g);
}

fn festival(ctx: &ReducerContext, now_ms: u64) {
    let crowd: Vec<String> = ctx.db.live_viewer().iter().filter(|v| v.active).map(|v| v.address).collect();
    for (i, a) in crowd.iter().enumerate() {
        reward(ctx, a, lm::FESTIVAL_XP, true);
        set_state(ctx, a, lm::STATE_CELEBRATE, now_ms);
        if i < 3 {
            crate::live::speak(ctx, a, "festa! meta da comunidade!");
        }
    }
}

fn clear_rally(ctx: &ReducerContext, next_ms: u64) {
    ctx.db.live_rally().id().delete(0);
    NEXT_RALLY.with(|n| *n.borrow_mut() = Some(next_ms));
    RALLY_HITS.with(|r| *r.borrow_mut() = (0, HashMap::new()));
}

pub fn tick(ctx: &ReducerContext, now_ms: u64, crowd: &Crowd) {
    goal_row(ctx);
    let now_s = now_ms / 1000;
    if let Some(r) = ctx.db.live_rally().id().find(0) {
        let boss = ctx.db.mob().mob_id().find(r.mob_id);
        if boss.as_ref().is_none_or(|m| !crate::types::mob_is_active(m, now_s)) || now_ms >= r.until_ms {
            if boss.is_some() {
                ctx.db.mob().mob_id().delete(r.mob_id);
            }
            clear_rally(ctx, now_ms + lm::RALLY_GAP_MS / 2);
        } else {
            RALLY_HITS.with(|h| {
                let mut h = h.borrow_mut();
                if h.0 != r.mob_id {
                    *h = (r.mob_id, HashMap::new());
                }
            });
        }
        return;
    }
    let next = NEXT_RALLY.with(|n| *n.borrow_mut().get_or_insert(now_ms + lm::RALLY_FIRST_MS));
    if !lm::rally_due(now_ms, next, crowd.mates.len()) {
        return;
    }
    if !spawn_rally(ctx, now_ms, crowd) {
        NEXT_RALLY.with(|n| *n.borrow_mut() = Some(now_ms + lm::RALLY_RETRY_MS));
    }
}

fn spawn_rally(ctx: &ReducerContext, now_ms: u64, crowd: &Crowd) -> bool {
    let points: Vec<(f64, f64)> = crowd.mates.values().map(|m| m.at).collect();
    let Some(center) = lm::biggest_group(&points, lm::RALLY_GROUP) else { return false };
    let near: Vec<u32> = crowd.mates.values().filter(|m| dist(m.at, center) <= lm::RALLY_REACH).map(|m| m.level).collect();
    let level = lm::rally_level(&near).min(idlecore_core::zones::LEVEL_CAP);
    let turn = (ctx.random::<u64>() % 6283) as f64 / 1000.0;
    for i in 0..8 {
        let a = turn + f64::from(i) * std::f64::consts::TAU / 8.0;
        let at = (center.0 + a.cos() * lm::RALLY_SPOT, center.1 + a.sin() * lm::RALLY_SPOT);
        let (q, r) = crate::movement::tile_at(at.0, at.1);
        if !idlecore_core::earth::is_land_global(at.0, at.1) || idlecore_core::fishing::water_at_tile(q, r).is_some() {
            continue;
        }
        let Some(row) = crate::roam::spawn_one(ctx, idlecore_core::world_boss::KIND, at, level, true, 0, 0, now_ms / 1000) else { continue };
        let mut m = row.clone();
        m.max_hp = lm::rally_hp(row.max_hp, near.len());
        m.hp = m.max_hp;
        ctx.db.mob().mob_id().update(m);
        ctx.db.live_rally().insert(LiveRally { id: 0, x: at.0, y: at.1, mob_id: row.mob_id, started_ms: now_ms, until_ms: now_ms + lm::RALLY_MS, next_ms: now_ms + lm::RALLY_GAP_MS });
        RALLY_HITS.with(|h| *h.borrow_mut() = (row.mob_id, HashMap::new()));
        crate::live::event(ctx, lv::EVENT_RALLY, "Chefão", "", level);
        if let Some((addr, _)) = crowd.mates.iter().min_by(|x, y| dist(x.1.at, at).total_cmp(&dist(y.1.at, at))) {
            crate::live::say_as(ctx, addr, "um chefão apareceu! todos juntos!");
        }
        return true;
    }
    false
}

pub fn on_kill(ctx: &ReducerContext, m: &Mob, killer: &str) {
    let live_killer = lv::is_live(killer);
    if live_killer {
        count(ctx, 1);
    }
    let Some(r) = ctx.db.live_rally().id().find(0) else { return };
    if r.mob_id != m.mob_id {
        return;
    }
    let mut hits = RALLY_HITS.with(|h| {
        let h = h.borrow();
        if h.0 == m.mob_id { h.1.clone() } else { HashMap::new() }
    });
    if live_killer {
        *hits.entry(killer.to_string()).or_default() += 1;
    }
    let xp = lm::rally_xp(m.mob_level);
    for a in hits.keys() {
        reward(ctx, a, xp, false);
    }
    let now_ms = crate::types::now_ms(ctx);
    let top = lm::top_hitter(&hits);
    let hero = top.clone().unwrap_or_else(|| killer.to_string());
    crate::live::event(ctx, lv::EVENT_RALLY_WON, &nick(ctx, &hero), &hero, hits.len() as u32);
    if let Some(t) = &top {
        crate::live::say_as(ctx, t, "foi quem mais bateu no chefão!");
        set_state(ctx, t, lm::STATE_CELEBRATE, now_ms);
    }
    if live_killer && top.as_deref() != Some(killer) {
        crate::live::speak(ctx, killer, "golpe final!");
    }
    clear_rally(ctx, now_ms + lm::RALLY_GAP_MS);
    count(ctx, lm::GOAL_RALLY_POINTS);
}
