use std::f64::consts::{PI, TAU};

use crate::action_combat::{self as ac, dist, unit, AI_CHASE, AI_IDLE};

pub const AI_SEARCH: u8 = 6;
pub const AI_RETURN: u8 = 7;
pub const AI_FLEE: u8 = 8;
pub const AI_ROAR: u8 = 9;

pub const TICK_MS: u64 = crate::combat_clock::COMBAT_TICK_MS;
pub const LOST_MS: u64 = 1500;
pub const SEARCH_MS: u64 = 5000;
pub const LOOK_MS: u64 = 2500;
pub const SIEGE_MS: u64 = 8000;
pub const CALM_MS: u64 = 12_000;
pub const FLEE_MS: u64 = 2500;
pub const FLEE_HP: f32 = 0.25;
pub const RETURN_HEAL_PCT: u32 = 10;
pub const RETURN_LIMIT_MS: u64 = 15_000;
pub const RETURN_SPEED: f64 = 1.4;
pub const HOME_REACH: f64 = 3.0;
pub const RETARGET_MS: u64 = 3000;
pub const VIEW_HALF_W: f64 = 26.0;
pub const VIEW_HALF_H: f64 = 14.5;
pub const HOLD_GROUND: f64 = 16.0;
pub const CLOUD_RADIUS: f32 = 2.6;
pub const CLOUD_MS: u64 = 4000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    Hopper,
    Ambusher,
    Lancer,
    Archer,
    Bomber,
    Spore,
    Turret,
    Brute,
    Stalker,
    Charger,
    Healer,
    Runner,
}

pub const MEND_RADIUS: f64 = 14.0;
pub const MEND_EVERY_MS: u64 = 1000;
pub const MEND_PCT: u32 = 4;

pub fn mends(state: u8) -> bool {
    matches!(state, AI_CHASE | crate::action_combat::AI_WINDUP | crate::action_combat::AI_RECOVER)
}

pub fn mended(hp: u32, max_hp: u32, sturdy: bool) -> u32 {
    if hp == 0 {
        return 0;
    }
    let pct = if sturdy { 1 } else { MEND_PCT };
    hp.saturating_add((max_hp * pct / 100).max(1)).min(max_hp.max(hp))
}

pub fn family(kind: &str) -> Family {
    match kind {
        "Spear Goblin" => Family::Lancer,
        "Archer Goblin" => Family::Archer,
        "Bomb Goblin" => Family::Bomber,
        "Venom Bloom" | "Spike" => Family::Turret,
        "Wolf" | "Crow" | "Pirate" => Family::Stalker,
        "Boar" | "Hippo" => Family::Charger,
        "Goblin Shaman" => Family::Healer,
        ac::GOLDEN_SLIME => Family::Runner,
        k if ac::is_colossal(k) => Family::Brute,
        k if k.starts_with("Myconid") => Family::Spore,
        k if k.ends_with("Sprout Slime") => Family::Ambusher,
        _ => Family::Hopper,
    }
}

impl Family {
    pub fn hops(self) -> bool {
        matches!(self, Family::Hopper | Family::Ambusher | Family::Brute)
    }

    pub fn lies_in_wait(self) -> bool {
        matches!(self, Family::Ambusher | Family::Turret)
    }

    pub fn runs_when_hurt(self) -> bool {
        matches!(self, Family::Lancer | Family::Archer | Family::Bomber | Family::Healer)
    }

    pub fn ranged(self) -> bool {
        matches!(self, Family::Archer | Family::Bomber | Family::Turret | Family::Healer)
    }

    pub fn standoff(self, trigger: f64) -> f64 {
        match self {
            Family::Lancer => 7.0,
            Family::Archer => 13.0,
            Family::Bomber | Family::Healer => 11.5,
            Family::Charger => (trigger * 0.75).max(5.0),
            _ => (trigger * 0.7).max(2.6),
        }
    }
}

pub fn wits(level: u32, elite: bool) -> u8 {
    let base = match level {
        0..=4 => 0,
        5..=14 => 1,
        15..=29 => 2,
        _ => 3,
    };
    base + u8::from(elite)
}

pub fn attack_tokens(level: u32) -> usize {
    match level {
        0..=4 => 1,
        5..=14 => 2,
        _ => ac::MAX_ATTACKERS_PER_PLAYER,
    }
}

pub fn rest_ms(family: Family, wits: u8) -> u64 {
    let base = [1500, 1000, 750, 500, 250][wits.min(4) as usize];
    match family {
        Family::Ambusher => base + 1000,
        Family::Bomber => base + 750,
        Family::Turret => base / 2,
        Family::Charger => base + 500,
        _ => base,
    }
}

pub fn hop_pace(family: Family, id: u64, now_ms: u64) -> f64 {
    let beat = (now_ms / TICK_MS).wrapping_add(id);
    match family {
        Family::Hopper | Family::Ambusher => [2.0, 2.0, 0.0, 0.0][(beat % 4) as usize],
        Family::Brute => [2.6, 2.6, 0.0, 0.0, 0.0][(beat % 5) as usize],
        _ => 1.0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Senses {
    pub sight: f64,
    pub hearing: f64,
}

pub fn senses(aggro: f64, family: Family, elite: bool, reach: f64) -> Senses {
    let sight = aggro * if elite { 1.3 } else { 1.0 } * reach;
    match family {
        Family::Ambusher => Senses { sight: sight * 0.45, hearing: 0.0 },
        Family::Turret => Senses { sight, hearing: 0.0 },
        _ => Senses { sight, hearing: sight * 0.35 },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    Nothing,
    Heard,
    Seen,
}

pub fn notice(s: Senses, d: f64, sees: bool, noisy: bool) -> Notice {
    if sees && d <= s.sight {
        Notice::Seen
    } else if d <= s.hearing * if noisy { 2.0 } else { 1.0 } {
        Notice::Heard
    } else {
        Notice::Nothing
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rival {
    pub dist: f64,
    pub hits: u32,
    pub current: bool,
}

pub fn pick_rival(rivals: &[Rival], range: f64) -> Option<usize> {
    let total: u32 = rivals.iter().map(|r| r.hits).sum();
    let score = |r: &Rival| {
        let near = 1.0 - (r.dist / range.max(1.0)).min(1.0);
        let share = if total == 0 { 0.0 } else { f64::from(r.hits) / f64::from(total) };
        near + 1.2 * share + if r.current { 0.4 } else { 0.0 }
    };
    (0..rivals.len()).max_by(|a, b| score(&rivals[*a]).total_cmp(&score(&rivals[*b])).then(b.cmp(a)))
}

pub fn retarget_due(id: u64, now_ms: u64) -> bool {
    now_ms / TICK_MS % (RETARGET_MS / TICK_MS) == id % (RETARGET_MS / TICK_MS)
}

pub fn on_screen(me: (f64, f64), foe: (f64, f64)) -> bool {
    (me.0 - foe.0).abs() <= VIEW_HALF_W && (me.1 - foe.1).abs() <= VIEW_HALF_H
}

pub fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

pub fn spread(angles: &[f64]) -> Vec<f64> {
    let n = angles.len();
    if n < 2 {
        return angles.to_vec();
    }
    let gap = (TAU / n as f64).min(PI * 0.55);
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|a, b| wrap(angles[*a]).total_cmp(&wrap(angles[*b])).then(a.cmp(b)));
    let mut at: Vec<f64> = order.iter().map(|i| wrap(angles[*i])).collect();
    for _ in 0..40 {
        for i in 0..n {
            let j = (i + 1) % n;
            let ahead = if j == 0 { at[0] + TAU } else { at[j] };
            let miss = gap - (ahead - at[i]);
            if miss > 1e-6 {
                at[i] -= miss * 0.5;
                at[j] += miss * 0.5;
            }
        }
    }
    let mut out = vec![0.0; n];
    for (k, i) in order.into_iter().enumerate() {
        out[i] = wrap(at[k]);
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foe {
    pub at: (f64, f64),
    pub sees: bool,
    pub hears: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub now_ms: u64,
    pub id: u64,
    pub family: Family,
    pub wits: u8,
    pub elite: bool,
    pub hp_frac: f32,
    pub me: (f64, f64),
    pub speed: f64,
    pub trigger: f64,
    pub leash: f64,
    pub foe: Option<Foe>,
    pub slot: f64,
    pub token: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mind {
    pub home: (f64, f64),
    pub seen: (f64, f64),
    pub lost_ms: u64,
    pub state_ms: u64,
    pub rest_until_ms: u64,
    pub calm_until_ms: u64,
    pub walled_ms: u64,
    pub fled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Hold,
    Go { to: (f64, f64), speed: f64 },
    Strike,
    Settle,
}

fn enter(b: &mut Mind, now: u64) {
    b.state_ms = now;
    b.walled_ms = 0;
}

fn point(center: (f64, f64), angle: f64, r: f64) -> (f64, f64) {
    (center.0 + angle.cos() * r, center.1 + angle.sin() * r)
}

fn away(me: (f64, f64), foe: (f64, f64), len: f64) -> (f64, f64) {
    let u = unit(foe, me);
    (me.0 + u.0 * len, me.1 + u.1 * len)
}

pub fn go_home(b: &mut Mind, now: u64) -> u8 {
    enter(b, now);
    b.lost_ms = 0;
    b.calm_until_ms = now + CALM_MS;
    AI_RETURN
}

pub fn decide(state: u8, v: &View, b: &mut Mind) -> (u8, Act) {
    match state {
        AI_CHASE => chase(v, b),
        AI_FLEE => flee(v, b),
        AI_SEARCH => look_around(v, b),
        AI_RETURN => head_home(v, b),
        _ => (state, Act::Hold),
    }
}

fn chase(v: &View, b: &mut Mind) -> (u8, Act) {
    let now = v.now_ms;
    let rooted = v.speed <= 0.0;
    let Some(foe) = v.foe else { return leave(v, b) };
    let ground = if v.family == Family::Spore { HOLD_GROUND + v.trigger } else { v.leash * 1.3 };
    if dist(v.me, b.home) > v.leash || dist(foe.at, b.home) > ground {
        return leave(v, b);
    }
    if foe.sees {
        b.lost_ms = 0;
    } else {
        if b.lost_ms == 0 {
            b.lost_ms = now;
            b.seen = foe.at;
        }
        if !foe.hears && now >= b.lost_ms + LOST_MS {
            if rooted {
                return leave(v, b);
            }
            enter(b, now);
            return (AI_SEARCH, Act::Hold);
        }
    }
    if b.walled_ms != 0 && now >= b.walled_ms + SIEGE_MS {
        return leave(v, b);
    }
    if v.family.runs_when_hurt() && v.wits >= 1 && !v.elite && !b.fled && v.hp_frac < FLEE_HP {
        b.fled = true;
        enter(b, now);
        return (AI_FLEE, Act::Go { to: away(v.me, foe.at, 10.0), speed: v.speed * 1.15 });
    }
    (AI_CHASE, engage(v, b, foe))
}

fn leave(v: &View, b: &mut Mind) -> (u8, Act) {
    (go_home(b, v.now_ms), Act::Hold)
}

#[allow(clippy::if_same_then_else)]
fn engage(v: &View, b: &Mind, foe: Foe) -> Act {
    let now = v.now_ms;
    let d = dist(v.me, foe.at);
    let resting = now < b.rest_until_ms;
    let ready = foe.sees && !resting && v.token && d <= v.trigger && on_screen(v.me, foe.at);
    let stand = v.family.standoff(v.trigger);
    let turn = if v.id % 2 == 0 { 1.0 } else { -1.0 };
    let orbit = |r: f64, step: f64| point(foe.at, (v.me.1 - foe.at.1).atan2(v.me.0 - foe.at.0) + step * turn, r);
    let go = |to: (f64, f64), k: f64| Act::Go { to, speed: v.speed * k };
    let dash: f64 = if d > v.trigger + 6.0 { 1.35 } else { 1.0 };
    let approach = |r: f64| if d > r * 2.0 + 6.0 { foe.at } else { point(foe.at, v.slot, r) };
    match v.family {
        Family::Turret => {
            if ready { Act::Strike } else { Act::Hold }
        }
        Family::Hopper | Family::Brute => {
            let hop = hop_pace(v.family, v.id, now);
            if ready {
                Act::Strike
            } else if hop == 0.0 {
                Act::Hold
            } else if !foe.sees {
                go(foe.at, hop)
            } else if resting || !v.token {
                go(point(foe.at, v.slot, v.trigger * 1.3), hop)
            } else {
                go(approach(stand), hop * dash.min(1.2))
            }
        }
        Family::Ambusher => {
            if resting && d < v.trigger * 2.0 {
                Act::Hold
            } else if ready {
                Act::Strike
            } else {
                let hop = hop_pace(v.family, v.id, now);
                if hop == 0.0 { Act::Hold } else { go(if foe.sees { approach(stand) } else { foe.at }, hop * 1.2) }
            }
        }
        Family::Lancer => {
            if ready && d >= 3.0 {
                Act::Strike
            } else if !foe.sees {
                go(foe.at, 1.0)
            } else if d < stand - 2.5 {
                go(away(v.me, foe.at, 6.0), 1.0)
            } else if resting || !v.token {
                go(if v.wits >= 1 { point(foe.at, v.slot + 0.35 * turn, stand + 2.5) } else { orbit(stand + 2.5, 0.4) }, 0.75)
            } else {
                go(approach(stand), dash)
            }
        }
        Family::Stalker => {
            if ready {
                Act::Strike
            } else if !foe.sees {
                go(foe.at, dash)
            } else if resting || !v.token {
                go(orbit(stand + 4.5, 0.5), 0.9)
            } else {
                go(approach(stand), dash)
            }
        }
        Family::Charger => {
            if resting && foe.sees {
                Act::Hold
            } else if ready && d >= 3.5 {
                Act::Strike
            } else if !foe.sees {
                go(foe.at, 1.0)
            } else if d < 3.5 {
                go(away(v.me, foe.at, 6.0), 1.1)
            } else {
                go(approach(stand), dash)
            }
        }
        Family::Runner => {
            let out = away(v.me, foe.at, 9.0);
            let side = orbit(d + 4.0, 0.3);
            go(((out.0 * 3.0 + side.0) / 4.0, (out.1 * 3.0 + side.1) / 4.0), 1.0)
        }
        Family::Archer | Family::Bomber | Family::Healer => {
            let near = stand * 0.7;
            if d < near && (resting || d < near * 0.6 || v.wits >= 2) {
                let back = away(v.me, foe.at, 8.0);
                let side = orbit(stand, 0.5);
                go(((back.0 + side.0) * 0.5, (back.1 + side.1) * 0.5), 1.15)
            } else if ready {
                Act::Strike
            } else if !foe.sees || d > v.trigger * 0.95 || !on_screen(v.me, foe.at) {
                go(foe.at, dash)
            } else if v.wits >= 1 || d < near {
                go(orbit(stand, 0.45), 0.7)
            } else {
                Act::Hold
            }
        }
        Family::Spore => {
            if ready {
                Act::Strike
            } else if d <= stand && foe.sees {
                Act::Hold
            } else {
                go(approach(stand), 0.9)
            }
        }
    }
}

fn flee(v: &View, b: &mut Mind) -> (u8, Act) {
    let Some(foe) = v.foe else { return leave(v, b) };
    if v.now_ms >= b.state_ms + FLEE_MS || dist(v.me, b.home) > v.leash {
        enter(b, v.now_ms);
        return (AI_CHASE, Act::Hold);
    }
    let out = unit(foe.at, v.me);
    let back = unit(v.me, b.home);
    let toward_home = if out.0 * back.0 + out.1 * back.1 > 0.0 && dist(v.me, b.home) > 4.0 { 0.6 } else { 0.0 };
    let to = (v.me.0 + (out.0 + back.0 * toward_home) * 8.0, v.me.1 + (out.1 + back.1 * toward_home) * 8.0);
    (AI_FLEE, Act::Go { to, speed: v.speed * 1.15 })
}

fn look_around(v: &View, b: &mut Mind) -> (u8, Act) {
    let now = v.now_ms;
    if v.foe.is_some_and(|f| f.sees) {
        enter(b, now);
        b.lost_ms = 0;
        return (AI_CHASE, Act::Hold);
    }
    if now >= b.state_ms + SEARCH_MS + LOOK_MS || dist(v.me, b.home) > v.leash {
        return leave(v, b);
    }
    let hop = hop_pace(v.family, v.id, now);
    if dist(v.me, b.seen) > 2.5 && now < b.state_ms + SEARCH_MS {
        return (AI_SEARCH, if hop == 0.0 { Act::Hold } else { Act::Go { to: b.seen, speed: v.speed * 0.8 * hop } });
    }
    let side = now / 1000 + v.id;
    if side % 2 == 0 || hop == 0.0 {
        return (AI_SEARCH, Act::Hold);
    }
    (AI_SEARCH, Act::Go { to: point(b.seen, (side * 5 % 6) as f64, 3.0), speed: v.speed * 0.4 * hop })
}

fn head_home(v: &View, b: &mut Mind) -> (u8, Act) {
    let there = dist(v.me, b.home) <= HOME_REACH || v.speed <= 0.0;
    if there && v.hp_frac >= 1.0 || v.now_ms >= b.state_ms + RETURN_LIMIT_MS {
        return (AI_IDLE, Act::Settle);
    }
    if there {
        return (AI_RETURN, Act::Hold);
    }
    let hop = hop_pace(v.family, v.id, v.now_ms);
    (AI_RETURN, if hop == 0.0 { Act::Hold } else { Act::Go { to: b.home, speed: v.speed * RETURN_SPEED.max(hop) } })
}

#[cfg(test)]
mod tests;
