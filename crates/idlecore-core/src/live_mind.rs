use crate::live_brain::{Style, FLEE_HP, FLEE_NEAR, HEAL_HP, LOOT_NEAR};

pub const PURPOSE_STRENGTH: u8 = 0;
pub const PURPOSE_WEALTH: u8 = 1;
pub const PURPOSE_ANGLER: u8 = 2;
pub const PURPOSE_EXPLORER: u8 = 3;
pub const PURPOSE_CRAFTER: u8 = 4;

pub const STATE_EXPLORE: u8 = 0;
pub const STATE_HUNT: u8 = 1;
pub const STATE_GATHER: u8 = 2;
pub const STATE_FISH: u8 = 3;
pub const STATE_CRAFT: u8 = 4;
pub const STATE_LOOT: u8 = 5;
pub const STATE_HEAL: u8 = 6;
pub const STATE_FLEE: u8 = 7;
pub const STATE_SOCIAL: u8 = 8;
pub const STATE_OBEY: u8 = 9;
pub const STATE_CELEBRATE: u8 = 10;
pub const STATE_RETURN: u8 = 11;
pub const STATE_DUEL: u8 = 12;
pub const STATE_RALLY: u8 = 13;
pub const STATE_RESCUE: u8 = 14;

pub const CELEBRATE_MS: u64 = 3500;
pub const REWARD_XP: u64 = 60;
pub const SOCIAL_MS: u64 = 6000;
pub const SOCIAL_WALK_MS: u64 = 20_000;
pub const SOCIAL_REACH: f64 = 60.0;
pub const GREET_REACH: f64 = 14.0;
pub const WELCOME_REACH: f64 = 150.0;
pub const WELCOMERS: usize = 2;
pub const LEAN_REACH: f64 = 600.0;
pub const LEAN_MAX_DEG: f64 = 45.0;
pub const SIDE_JOB_REACH: f64 = 45.0;
pub const SOCIAL_GAP_MS: u64 = 45_000;
pub const TASK_MAX_MS: u64 = 75_000;
pub const PLAN_B_MS: u64 = 30_000;
pub const TIRED_MS: u64 = 45_000;
pub const OPPORTUNITY: f64 = 30.0;
pub const EXPLORE_LEG: f64 = 140.0;
pub const MARK_GAP: f64 = 80.0;
pub const RETURN_SHARE: f64 = 0.92;
pub const BACK_SHARE: f64 = 0.6;
pub const DUEL_MS: u64 = 30_000;
pub const DUEL_HIT_MS: u64 = 1000;
pub const DUEL_WINS: u8 = 2;
pub const DUEL_COOLDOWN_MS: u64 = 180_000;
pub const DUEL_LINGER_MS: u64 = 4000;
pub const DUEL_MEET: f64 = 3.0;
pub const DUEL_XP: u64 = 30;
pub const DUEL_BASE: u64 = 40;
pub const RALLY_FIRST_MS: u64 = 120_000;
pub const RALLY_GAP_MS: u64 = 480_000;
pub const RALLY_RETRY_MS: u64 = 60_000;
pub const RALLY_MIN: usize = 3;
pub const RALLY_REACH: f64 = 600.0;
pub const RALLY_MS: u64 = 180_000;
pub const RALLY_GROUP: f64 = 200.0;
pub const RALLY_SPOT: f64 = 30.0;
pub const RALLY_LEVEL_BONUS: u32 = 2;
pub const GOAL_BASE: u32 = 300;
pub const GOAL_STEP: u32 = 150;
pub const GOAL_PURPOSE_POINTS: u32 = 10;
pub const GOAL_RALLY_POINTS: u32 = 25;
pub const FESTIVAL_XP: u64 = 80;
pub const FESTIVAL_MS: u64 = 20_000;
pub const SQUAD_REACH: f64 = 60.0;
pub const RESCUE_REACH: f64 = 60.0;
pub const RESCUE_HP: f64 = 0.5;
pub const RESCUE_AGAIN_MS: u64 = 60_000;
pub const CRAFT_MS: u64 = 3000;
pub const CRAFT_GAP_MS: u64 = 40_000;
pub const GIVE_MS: u64 = 30_000;
pub const GIVE_REACH: f64 = GREET_REACH;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mind {
    pub purpose: u8,
    pub target: u32,
    pub progress: u32,
    pub state: u8,
    pub since_ms: u64,
    pub social_ms: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub hp: f64,
    pub mob: Option<f64>,
    pub brave_mob: Option<f64>,
    pub drop: Option<f64>,
    pub node: Option<f64>,
    pub water: Option<f64>,
    pub rod: bool,
    pub fishing: bool,
    pub can_heal: bool,
    pub can_craft: bool,
    pub ordered: bool,
    pub mate_near: bool,
    pub met_ms: Option<u64>,
    pub from_anchor: f64,
    pub leash: f64,
    pub tired: Option<u8>,
    pub rally: Option<f64>,
    pub rescue: Option<f64>,
    pub craft_due: bool,
}

pub fn first_purpose(style: Style) -> u8 {
    match style {
        Style::Fighter => PURPOSE_STRENGTH,
        Style::Gatherer => PURPOSE_WEALTH,
        Style::Fisher => PURPOSE_ANGLER,
        Style::Explorer => PURPOSE_EXPLORER,
    }
}

pub fn next_purpose(style: Style, done: u32) -> u8 {
    let cycle: [u8; 4] = match style {
        Style::Fighter => [PURPOSE_STRENGTH, PURPOSE_CRAFTER, PURPOSE_STRENGTH, PURPOSE_EXPLORER],
        Style::Gatherer => [PURPOSE_WEALTH, PURPOSE_CRAFTER, PURPOSE_STRENGTH, PURPOSE_WEALTH],
        Style::Fisher => [PURPOSE_ANGLER, PURPOSE_WEALTH, PURPOSE_ANGLER, PURPOSE_STRENGTH],
        Style::Explorer => [PURPOSE_EXPLORER, PURPOSE_STRENGTH, PURPOSE_WEALTH, PURPOSE_EXPLORER],
    };
    cycle[(done as usize + 1) % cycle.len()]
}

pub fn target_of(purpose: u8, done: u32) -> u32 {
    let more = done.min(6);
    match purpose {
        PURPOSE_STRENGTH => 5 + more / 2,
        PURPOSE_WEALTH => 12 + more * 3,
        PURPOSE_ANGLER => 3 + more / 2,
        PURPOSE_EXPLORER => 5 + more,
        _ => 2 + more / 2,
    }
}

pub fn fresh(style: Style, now_ms: u64) -> Mind {
    let purpose = first_purpose(style);
    Mind { purpose, target: target_of(purpose, 0), progress: 0, state: STATE_EXPLORE, since_ms: now_ms, social_ms: now_ms }
}

pub fn purpose_title(purpose: u8) -> &'static str {
    match purpose {
        PURPOSE_STRENGTH => "Derrotar monstros",
        PURPOSE_WEALTH => "Juntar materiais",
        PURPOSE_ANGLER => "Pescar peixes",
        PURPOSE_EXPLORER => "Explorar o mapa",
        _ => "Fabricar itens",
    }
}

pub fn state_label(state: u8) -> &'static str {
    match state {
        STATE_HUNT => "caçando",
        STATE_GATHER => "coletando",
        STATE_FISH => "pescando",
        STATE_CRAFT => "fabricando",
        STATE_LOOT => "pegando itens",
        STATE_HEAL => "se curando",
        STATE_FLEE => "fugindo",
        STATE_SOCIAL => "conversando",
        STATE_OBEY => "seguindo o chat",
        STATE_CELEBRATE => "comemorando",
        STATE_RETURN => "voltando",
        STATE_DUEL => "duelando",
        STATE_RALLY => "enfrentando o chefão",
        STATE_RESCUE => "ajudando um amigo",
        _ => "explorando",
    }
}

pub fn goal_line(m: &Mind) -> String {
    format!("{} {}/{}", purpose_title(m.purpose), m.progress.min(m.target), m.target)
}

pub fn favourite(purpose: u8, look: &Look) -> u8 {
    match purpose {
        PURPOSE_STRENGTH => STATE_HUNT,
        PURPOSE_WEALTH => STATE_GATHER,
        PURPOSE_ANGLER if look.rod => STATE_FISH,
        PURPOSE_ANGLER | PURPOSE_CRAFTER if look.can_craft => STATE_CRAFT,
        PURPOSE_ANGLER | PURPOSE_CRAFTER => STATE_GATHER,
        _ => STATE_EXPLORE,
    }
}

pub fn plan_b(purpose: u8) -> &'static [u8] {
    match purpose {
        PURPOSE_STRENGTH => &[STATE_GATHER, STATE_FISH],
        PURPOSE_WEALTH => &[STATE_HUNT, STATE_FISH],
        PURPOSE_ANGLER => &[STATE_GATHER, STATE_HUNT],
        PURPOSE_CRAFTER => &[STATE_GATHER, STATE_HUNT, STATE_FISH],
        PURPOSE_EXPLORER => &[STATE_HUNT, STATE_GATHER],
        _ => &[],
    }
}

pub fn available(state: u8, look: &Look) -> bool {
    match state {
        STATE_HUNT => look.brave_mob.is_some(),
        STATE_GATHER => look.node.is_some(),
        STATE_FISH => look.rod && (look.fishing || look.water.is_some()),
        STATE_CRAFT => look.can_craft,
        STATE_LOOT => look.drop.is_some(),
        _ => true,
    }
}

fn holding(m: &Mind, now_ms: u64, span: u64) -> bool {
    now_ms < m.since_ms + span
}

fn job_distance(state: u8, look: &Look) -> Option<f64> {
    match state {
        STATE_HUNT => look.brave_mob,
        STATE_GATHER => look.node,
        STATE_FISH if look.rod && look.fishing => Some(0.0),
        STATE_FISH if look.rod => look.water,
        _ => None,
    }
}

pub fn social_holds(m: &Mind, look: &Look, now_ms: u64) -> bool {
    if m.state != STATE_SOCIAL || !look.mate_near {
        return false;
    }
    match look.met_ms {
        Some(t) => now_ms < t + SOCIAL_MS,
        None => holding(m, now_ms, SOCIAL_WALK_MS),
    }
}

pub fn greets(distance: f64) -> bool {
    distance <= GREET_REACH
}

pub fn step(m: &Mind, look: &Look, now_ms: u64) -> u8 {
    if look.ordered {
        return STATE_OBEY;
    }
    if look.hp < FLEE_HP && look.mob.is_some_and(|d| d <= FLEE_NEAR) {
        return STATE_FLEE;
    }
    if look.hp < HEAL_HP && look.can_heal {
        return STATE_HEAL;
    }
    if look.rescue.is_some() && look.hp >= RESCUE_HP {
        return STATE_RESCUE;
    }
    if look.rally.is_some() && look.hp >= RESCUE_HP {
        return STATE_RALLY;
    }
    if m.state == STATE_CELEBRATE && holding(m, now_ms, CELEBRATE_MS) {
        return STATE_CELEBRATE;
    }
    let far = if m.state == STATE_RETURN { look.leash * BACK_SHARE } else { look.leash * RETURN_SHARE };
    if look.from_anchor > far {
        return STATE_RETURN;
    }
    if look.drop.is_some_and(|d| d <= LOOT_NEAR) {
        return STATE_LOOT;
    }
    if craft_holds(m, look, now_ms) {
        return STATE_CRAFT;
    }
    if social_holds(m, look, now_ms) {
        return STATE_SOCIAL;
    }
    let busy = matches!(m.state, STATE_HUNT | STATE_GATHER | STATE_FISH);
    let span = if tiring(m.purpose, m.state) && m.state != favourite(m.purpose, look) { PLAN_B_MS } else { TASK_MAX_MS };
    if busy && available(m.state, look) && holding(m, now_ms, span) {
        return m.state;
    }
    if look.can_craft && look.craft_due {
        return STATE_CRAFT;
    }
    if look.mate_near && now_ms >= m.social_ms + SOCIAL_GAP_MS {
        return STATE_SOCIAL;
    }
    let fav = favourite(m.purpose, look);
    let fresh_b = |s: u8| look.tired != Some(s) && !(tiring(m.purpose, s) && s == m.state && !holding(m, now_ms, PLAN_B_MS));
    if fav == STATE_EXPLORE {
        if let Some(b) = plan_b(m.purpose).iter().copied().find(|s| job_distance(*s, look).is_some_and(|d| d <= SIDE_JOB_REACH) && fresh_b(*s)) {
            return b;
        }
    }
    if available(fav, look) {
        return fav;
    }
    if let Some(b) = plan_b(m.purpose).iter().copied().find(|s| available(*s, look) && fresh_b(*s)) {
        return b;
    }
    if look.brave_mob.is_some_and(|d| d <= OPPORTUNITY) {
        return STATE_HUNT;
    }
    if look.node.is_some_and(|d| d <= OPPORTUNITY) {
        return STATE_GATHER;
    }
    STATE_EXPLORE
}

pub fn tiring(purpose: u8, state: u8) -> bool {
    state == STATE_FISH || (state == STATE_GATHER && purpose != PURPOSE_WEALTH) || (purpose == PURPOSE_EXPLORER && state != STATE_EXPLORE)
}

pub fn tires(m: &Mind, next: u8, now_ms: u64) -> Option<u8> {
    let was_b = tiring(m.purpose, m.state) && plan_b(m.purpose).contains(&m.state);
    (was_b && next != m.state && now_ms >= m.since_ms + PLAN_B_MS).then_some(m.state)
}

pub fn enter(m: &Mind, state: u8, now_ms: u64) -> Mind {
    if state == m.state {
        return *m;
    }
    let social_ms = if state == STATE_SOCIAL { now_ms } else { m.social_ms };
    Mind { state, since_ms: now_ms, social_ms, ..*m }
}

pub fn credit(m: &Mind, purpose: u8, amount: u32) -> Mind {
    if m.purpose != purpose {
        return *m;
    }
    Mind { progress: m.progress.saturating_add(amount), ..*m }
}

pub fn celebrate(m: &Mind, now_ms: u64) -> Mind {
    Mind { state: STATE_CELEBRATE, since_ms: now_ms, ..*m }
}

pub fn finished(m: &Mind) -> bool {
    m.progress >= m.target
}

pub fn advance(m: &Mind, style: Style, done: u32, now_ms: u64) -> Mind {
    let purpose = next_purpose(style, done);
    Mind { purpose, target: target_of(purpose, done + 1), progress: 0, state: STATE_CELEBRATE, since_ms: now_ms, social_ms: m.social_ms }
}

pub fn next_heading(heading: f64, turn_roll: u64, blocked_edge: bool, toward_anchor: f64) -> f64 {
    if blocked_edge {
        return toward_anchor + ((turn_roll % 90) as f64 - 45.0).to_radians();
    }
    let turn = 10.0 + (turn_roll % 50) as f64;
    let side = if turn_roll % 2 == 0 { 1.0 } else { -1.0 };
    heading + (turn * side).to_radians()
}

pub fn lean_toward(heading: f64, at: (f64, f64), mate: Option<(f64, f64)>) -> f64 {
    let Some(mate) = mate else { return heading };
    let d = (mate.0 - at.0).hypot(mate.1 - at.1);
    if d <= SOCIAL_REACH || d > LEAN_REACH {
        return heading;
    }
    let want = (mate.1 - at.1).atan2(mate.0 - at.0);
    let tau = std::f64::consts::TAU;
    let gap = (want - heading + std::f64::consts::PI).rem_euclid(tau) - std::f64::consts::PI;
    let most = LEAN_MAX_DEG.to_radians();
    heading + gap.clamp(-most, most)
}

pub fn closest_mobs(mobs: impl IntoIterator<Item = (u64, (f64, f64), u32)>, at: (f64, f64), max_level: u32) -> (Option<(u64, (f64, f64), u32)>, Option<(u64, (f64, f64), u32)>) {
    let far = |m: &(u64, (f64, f64), u32)| (m.1 .0 - at.0).hypot(m.1 .1 - at.1);
    let mut any: Option<(u64, (f64, f64), u32)> = None;
    let mut fit: Option<(u64, (f64, f64), u32)> = None;
    for m in mobs {
        if any.as_ref().is_none_or(|a| far(&m) < far(a)) {
            any = Some(m);
        }
        if m.2 <= max_level && fit.as_ref().is_none_or(|f| far(&m) < far(f)) {
            fit = Some(m);
        }
    }
    (any, fit)
}

pub fn nearest_others<'a>(others: impl IntoIterator<Item = &'a (String, (f64, f64))>, me: &str, at: (f64, f64), reach: f64, count: usize) -> Vec<String> {
    let mut near: Vec<(f64, &String)> = others.into_iter().filter(|(a, _)| a != me).map(|(a, p)| ((p.0 - at.0).hypot(p.1 - at.1), a)).filter(|(d, _)| *d <= reach).collect();
    near.sort_by(|x, y| x.0.total_cmp(&y.0));
    near.into_iter().take(count).map(|(_, a)| a.clone()).collect()
}

pub const ROAM_SHARE: f64 = 0.8;
pub const TARGET_SHARE: f64 = 0.85;

pub fn courage(base: u32, purpose: u8) -> u32 {
    if purpose == PURPOSE_STRENGTH { base + 1 } else { base }
}

pub fn keep_in(anchor: (f64, f64), spot: (f64, f64), radius: f64) -> (f64, f64) {
    let (dx, dy) = (spot.0 - anchor.0, spot.1 - anchor.1);
    let d = dx.hypot(dy);
    if d <= radius {
        return spot;
    }
    (anchor.0 + dx / d * radius, anchor.1 + dy / d * radius)
}

pub fn new_mark(mark: (f64, f64), at: (f64, f64)) -> bool {
    (at.0 - mark.0).hypot(at.1 - mark.1) >= MARK_GAP
}

pub fn craft_holds(m: &Mind, look: &Look, now_ms: u64) -> bool {
    m.state == STATE_CRAFT && look.can_craft && holding(m, now_ms, CRAFT_MS)
}

pub fn craft_ready(m: &Mind, now_ms: u64) -> bool {
    m.state == STATE_CRAFT && now_ms >= m.since_ms + CRAFT_MS
}

pub fn craft_due(last_ms: Option<u64>, now_ms: u64) -> bool {
    last_ms.is_none_or(|t| now_ms >= t + CRAFT_GAP_MS)
}

pub fn wanted_name(raw: &str) -> String {
    raw.trim().trim_start_matches('@').trim().to_lowercase()
}

pub fn pair_key(a: &str, b: &str) -> String {
    if a <= b { format!("{a}|{b}") } else { format!("{b}|{a}") }
}

pub fn duel_ready(last_end_ms: Option<u64>, now_ms: u64) -> bool {
    last_end_ms.is_none_or(|t| now_ms >= t + DUEL_COOLDOWN_MS)
}

pub fn midpoint(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}

pub fn duel_spot(me: (f64, f64), foe: (f64, f64)) -> (f64, f64) {
    let mid = midpoint(me, foe);
    let d = (me.0 - mid.0).hypot(me.1 - mid.1);
    if d <= DUEL_MEET / 2.0 {
        return me;
    }
    let keep = DUEL_MEET / 2.0 - 0.3;
    (mid.0 + (me.0 - mid.0) / d * keep, mid.1 + (me.1 - mid.1) / d * keep)
}

pub fn sparring(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).hypot(a.1 - b.1) <= DUEL_MEET + 1.5
}

pub fn lands(striker_score: u32, defender_score: u32, roll: u64) -> bool {
    let s = DUEL_BASE + u64::from(striker_score);
    let d = DUEL_BASE + u64::from(defender_score);
    roll % (s + d) < s
}

pub fn duel_winner(hits_a: u8, hits_b: u8) -> Option<bool> {
    if hits_a >= DUEL_WINS {
        Some(true)
    } else if hits_b >= DUEL_WINS {
        Some(false)
    } else {
        None
    }
}

pub fn duel_timeout_winner(hits_a: u8, hits_b: u8, score_a: u32, score_b: u32) -> bool {
    match hits_a.cmp(&hits_b) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => score_a >= score_b,
    }
}

pub fn rally_due(now_ms: u64, next_ms: u64, active: usize) -> bool {
    active >= RALLY_MIN && now_ms >= next_ms
}

pub fn biggest_group(points: &[(f64, f64)], reach: f64) -> Option<(f64, f64)> {
    let near = |c: (f64, f64)| points.iter().filter(move |p| (p.0 - c.0).hypot(p.1 - c.1) <= reach);
    let best = points.iter().copied().max_by_key(|c| near(*c).count())?;
    let (n, sx, sy) = near(best).fold((0.0, 0.0, 0.0), |(n, x, y), p| (n + 1.0, x + p.0, y + p.1));
    Some((sx / n, sy / n))
}

pub fn rally_hp(base_hp: u32, fighters: usize) -> u32 {
    base_hp.saturating_mul(2 + fighters.min(10) as u32)
}

pub fn rally_level(levels: &[u32]) -> u32 {
    if levels.is_empty() {
        return 1 + RALLY_LEVEL_BONUS;
    }
    let avg = levels.iter().map(|l| u64::from(*l)).sum::<u64>() / levels.len() as u64;
    avg as u32 + RALLY_LEVEL_BONUS
}

pub fn rally_xp(level: u32) -> u64 {
    120 + 15 * u64::from(level)
}

pub fn top_hitter<'a>(hits: impl IntoIterator<Item = (&'a String, &'a u32)>) -> Option<String> {
    hits.into_iter().max_by(|x, y| x.1.cmp(y.1).then_with(|| y.0.cmp(x.0))).map(|(a, _)| a.clone())
}

pub fn goal_target(round: u32) -> u32 {
    GOAL_BASE + GOAL_STEP * round.min(20)
}

pub fn goal_add(progress: u32, target: u32, amount: u32) -> (u32, bool) {
    let p = progress.saturating_add(amount);
    if p >= target { (0, true) } else { (p, false) }
}

pub fn squads(fighters: &[(String, (f64, f64), u32)], reach: f64) -> std::collections::HashMap<String, String> {
    let mut order: Vec<usize> = (0..fighters.len()).collect();
    order.sort_by(|x, y| fighters[*y].2.cmp(&fighters[*x].2).then_with(|| fighters[*x].0.cmp(&fighters[*y].0)));
    let mut taken = vec![false; fighters.len()];
    let mut out = std::collections::HashMap::new();
    for &lead in &order {
        if taken[lead] {
            continue;
        }
        taken[lead] = true;
        let (la, lp, _) = &fighters[lead];
        for &f in &order {
            let (fa, fp, _) = &fighters[f];
            if !taken[f] && (fp.0 - lp.0).hypot(fp.1 - lp.1) <= reach {
                taken[f] = true;
                out.insert(fa.clone(), la.clone());
            }
        }
    }
    out
}

pub fn rescue_pick<'a>(me: &str, at: (f64, f64), mates: impl IntoIterator<Item = (&'a str, (f64, f64), f64, bool, u64)>) -> Option<(String, u64)> {
    mates
        .into_iter()
        .filter(|(a, p, hp, fleeing, chaser)| *a != me && *fleeing && *hp < FLEE_HP && *chaser != 0 && (p.0 - at.0).hypot(p.1 - at.1) <= RESCUE_REACH)
        .min_by(|x, y| (x.1 .0 - at.0).hypot(x.1 .1 - at.1).total_cmp(&(y.1 .0 - at.0).hypot(y.1 .1 - at.1)))
        .map(|(a, _, _, _, c)| (a.to_string(), c))
}

pub fn gift_choice<'a>(wanted: &[&'a str], spare: &[&'a str], have: impl Fn(&str) -> u64) -> Option<(&'a str, u64)> {
    if let Some(item) = wanted.iter().copied().find(|i| have(i) >= 2) {
        return Some((item, (have(item) / 2).clamp(1, 4)));
    }
    spare.iter().copied().find(|i| have(i) >= 1).map(|i| (i, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look() -> Look {
        Look { hp: 1.0, leash: 180.0, ..Look::default() }
    }

    fn mind(purpose: u8, state: u8) -> Mind {
        Mind { purpose, target: 3, progress: 0, state, since_ms: 0, social_ms: 0 }
    }

    #[test]
    fn the_chat_and_danger_come_first() {
        let m = mind(PURPOSE_STRENGTH, STATE_HUNT);
        assert_eq!(step(&m, &Look { ordered: true, ..look() }, 1000), STATE_OBEY);
        assert_eq!(step(&m, &Look { hp: 0.2, mob: Some(5.0), ..look() }, 1000), STATE_FLEE);
        assert_eq!(step(&m, &Look { hp: 0.4, can_heal: true, ..look() }, 1000), STATE_HEAL);
    }

    #[test]
    fn each_purpose_pulls_toward_its_own_work() {
        let l = Look { brave_mob: Some(50.0), node: Some(50.0), water: Some(40.0), rod: true, can_craft: true, ..look() };
        assert_eq!(step(&mind(PURPOSE_STRENGTH, STATE_EXPLORE), &l, 1), STATE_HUNT);
        assert_eq!(step(&mind(PURPOSE_WEALTH, STATE_EXPLORE), &l, 1), STATE_GATHER);
        assert_eq!(step(&mind(PURPOSE_ANGLER, STATE_EXPLORE), &l, 1), STATE_FISH);
        assert_eq!(step(&mind(PURPOSE_CRAFTER, STATE_EXPLORE), &l, 1), STATE_CRAFT);
        assert_eq!(step(&mind(PURPOSE_EXPLORER, STATE_EXPLORE), &l, 1), STATE_EXPLORE);
    }

    #[test]
    fn an_angler_without_a_rod_makes_one_first() {
        assert_eq!(favourite(PURPOSE_ANGLER, &Look { can_craft: true, ..look() }), STATE_CRAFT);
        assert_eq!(favourite(PURPOSE_ANGLER, &look()), STATE_GATHER);
    }

    #[test]
    fn when_the_main_work_is_missing_they_do_the_next_useful_thing() {
        let mobs = Look { brave_mob: Some(80.0), ..look() };
        assert_eq!(step(&mind(PURPOSE_WEALTH, STATE_EXPLORE), &mobs, 1), STATE_HUNT);
        let trees = Look { node: Some(80.0), ..look() };
        assert_eq!(step(&mind(PURPOSE_STRENGTH, STATE_EXPLORE), &trees, 1), STATE_GATHER);
        assert_eq!(step(&mind(PURPOSE_EXPLORER, STATE_EXPLORE), &mobs, 1), STATE_EXPLORE);
    }

    #[test]
    fn a_fallback_job_gets_boring_and_they_move_on() {
        let l = Look { water: Some(20.0), rod: true, ..look() };
        let fishing = Mind { since_ms: 0, ..mind(PURPOSE_STRENGTH, STATE_FISH) };
        assert_eq!(step(&fishing, &l, 10_000), STATE_FISH);
        let next = step(&fishing, &l, PLAN_B_MS + 1);
        assert_ne!(next, STATE_FISH);
        assert_eq!(tires(&fishing, next, PLAN_B_MS + 1), Some(STATE_FISH));
        let rested = Mind { state: STATE_EXPLORE, since_ms: PLAN_B_MS + 1, ..fishing };
        assert_ne!(step(&rested, &Look { tired: Some(STATE_FISH), ..l }, PLAN_B_MS + 2), STATE_FISH);
        assert_eq!(step(&rested, &l, PLAN_B_MS + 2), STATE_FISH);
        assert_eq!(tires(&mind(PURPOSE_STRENGTH, STATE_HUNT), STATE_EXPLORE, PLAN_B_MS + 1), None);
        let hunting = Mind { since_ms: 0, ..mind(PURPOSE_WEALTH, STATE_HUNT) };
        assert_eq!(step(&hunting, &Look { brave_mob: Some(9.0), ..look() }, PLAN_B_MS + 5), STATE_HUNT);
    }

    #[test]
    fn with_nothing_in_sight_they_search_and_grab_chances_nearby() {
        assert_eq!(step(&mind(PURPOSE_STRENGTH, STATE_EXPLORE), &look(), 1), STATE_EXPLORE);
        let chance = Look { node: Some(OPPORTUNITY - 1.0), ..look() };
        assert_eq!(step(&mind(PURPOSE_STRENGTH, STATE_EXPLORE), &chance, 1), STATE_GATHER);
    }

    #[test]
    fn work_in_progress_is_finished_before_switching() {
        let m = Mind { since_ms: 0, ..mind(PURPOSE_STRENGTH, STATE_GATHER) };
        let l = Look { node: Some(10.0), brave_mob: Some(50.0), ..look() };
        assert_eq!(step(&m, &l, 10_000), STATE_GATHER);
        assert_eq!(step(&m, &l, TASK_MAX_MS + 1), STATE_HUNT);
    }

    #[test]
    fn nearby_drops_and_the_leash_win_over_work() {
        let m = mind(PURPOSE_WEALTH, STATE_GATHER);
        assert_eq!(step(&m, &Look { node: Some(5.0), drop: Some(LOOT_NEAR - 1.0), ..look() }, 1), STATE_LOOT);
        assert_eq!(step(&m, &Look { node: Some(5.0), from_anchor: 175.0, ..look() }, 1), STATE_RETURN);
        let back = mind(PURPOSE_WEALTH, STATE_RETURN);
        assert_eq!(step(&back, &Look { from_anchor: 130.0, ..look() }, 1), STATE_RETURN);
        assert_eq!(step(&back, &Look { from_anchor: 90.0, ..look() }, 1), STATE_EXPLORE);
    }

    #[test]
    fn friends_meet_now_and_then_but_not_all_the_time() {
        let m = Mind { social_ms: 0, ..mind(PURPOSE_EXPLORER, STATE_EXPLORE) };
        let l = Look { mate_near: true, ..look() };
        assert_eq!(step(&m, &l, SOCIAL_GAP_MS + 1), STATE_SOCIAL);
        let met = enter(&m, STATE_SOCIAL, SOCIAL_GAP_MS + 1);
        assert_eq!(step(&met, &l, SOCIAL_GAP_MS + 1000), STATE_SOCIAL);
        let after = enter(&met, STATE_EXPLORE, SOCIAL_GAP_MS + SOCIAL_MS + 10);
        assert_eq!(step(&after, &l, SOCIAL_GAP_MS + SOCIAL_MS + 20), STATE_EXPLORE);
    }

    #[test]
    fn finishing_a_purpose_celebrates_and_picks_the_next() {
        let m = credit(&mind(PURPOSE_WEALTH, STATE_GATHER), PURPOSE_WEALTH, 3);
        assert!(finished(&m));
        assert_eq!(credit(&m, PURPOSE_ANGLER, 5).progress, 3);
        let next = advance(&m, Style::Gatherer, 0, 500);
        assert_eq!(next.state, STATE_CELEBRATE);
        assert_eq!(next.progress, 0);
        assert_ne!(next.purpose, PURPOSE_WEALTH);
        assert_eq!(step(&next, &look(), 1000), STATE_CELEBRATE);
        assert_ne!(step(&next, &look(), 500 + CELEBRATE_MS + 1), STATE_CELEBRATE);
        assert!(target_of(PURPOSE_WEALTH, 5) > target_of(PURPOSE_WEALTH, 0));
    }

    #[test]
    fn those_who_want_strength_take_on_tougher_monsters() {
        assert_eq!(courage(1, PURPOSE_STRENGTH), 2);
        assert_eq!(courage(1, PURPOSE_WEALTH), 1);
        assert!(TARGET_SHARE < RETURN_SHARE);
    }

    #[test]
    fn explore_legs_stay_well_inside_the_leash() {
        let leg = keep_in((0.0, 0.0), (300.0, 0.0), 180.0 * ROAM_SHARE);
        assert!((leg.0 - 144.0).abs() < 1e-9);
        assert!(180.0 * ROAM_SHARE < 180.0 * RETURN_SHARE);
        assert_eq!(keep_in((0.0, 0.0), (10.0, 0.0), 50.0), (10.0, 0.0));
    }

    #[test]
    fn explorers_keep_a_heading_and_turn_back_at_the_edge() {
        let h = next_heading(0.0, 7, false, 3.0);
        let turned = h.to_degrees().abs();
        assert!((10.0..=60.0).contains(&turned), "journeys keep going roughly the same way");
        let back = next_heading(0.0, 45, true, 3.0);
        assert!((back - 3.0).abs() < 1e-9);
        assert!(new_mark((0.0, 0.0), (MARK_GAP, 0.0)));
        assert!(!new_mark((0.0, 0.0), (MARK_GAP - 1.0, 0.0)));
        assert!(goal_line(&mind(PURPOSE_ANGLER, STATE_FISH)).contains("0/3"));
    }

    #[test]
    fn strength_means_defeating_a_handful_of_monsters() {
        assert!((5..=8).contains(&target_of(PURPOSE_STRENGTH, 0)));
        assert!((5..=8).contains(&target_of(PURPOSE_STRENGTH, 50)));
        assert!(target_of(PURPOSE_STRENGTH, 6) > target_of(PURPOSE_STRENGTH, 0));
        assert_eq!(purpose_title(PURPOSE_STRENGTH), "Derrotar monstros");
        let m = credit(&fresh(Style::Fighter, 0), PURPOSE_STRENGTH, 1);
        assert!(goal_line(&m).contains("1/5"));
    }

    #[test]
    fn levelling_up_starts_a_celebration() {
        let m = celebrate(&mind(PURPOSE_WEALTH, STATE_GATHER), 1000);
        assert_eq!(m.state, STATE_CELEBRATE);
        assert_eq!(step(&m, &Look { node: Some(5.0), ..look() }, 2000), STATE_CELEBRATE);
        assert_eq!(step(&m, &Look { node: Some(5.0), ..look() }, 1000 + CELEBRATE_MS + 1), STATE_GATHER);
        assert_eq!(m.progress, 0);
    }

    #[test]
    fn a_strong_monster_close_by_does_not_hide_a_weaker_one() {
        let mobs = vec![(1, (5.0, 0.0), 9), (2, (20.0, 0.0), 3), (3, (40.0, 0.0), 2)];
        let (any, fit) = closest_mobs(mobs.clone(), (0.0, 0.0), 4);
        assert_eq!(any.map(|m| m.0), Some(1));
        assert_eq!(fit.map(|m| m.0), Some(2));
        assert_eq!(closest_mobs(mobs, (0.0, 0.0), 1).1, None);
        assert_eq!(closest_mobs(Vec::new(), (0.0, 0.0), 9), (None, None));
    }

    #[test]
    fn friends_walk_over_before_they_talk() {
        assert!(SOCIAL_REACH > GREET_REACH * 2.0);
        assert!(greets(GREET_REACH) && !greets(GREET_REACH + 1.0));
        let walking = Mind { since_ms: 0, ..mind(PURPOSE_EXPLORER, STATE_SOCIAL) };
        let far = Look { mate_near: true, ..look() };
        assert_eq!(step(&walking, &far, SOCIAL_MS + 1000), STATE_SOCIAL);
        assert_ne!(step(&walking, &far, SOCIAL_WALK_MS + 1), STATE_SOCIAL);
        let talking = Look { met_ms: Some(10_000), ..far };
        assert_eq!(step(&walking, &talking, 10_000 + SOCIAL_MS - 1), STATE_SOCIAL);
        assert_ne!(step(&walking, &talking, 10_000 + SOCIAL_MS + 1), STATE_SOCIAL);
        assert_ne!(step(&walking, &Look { mate_near: false, ..far }, 100), STATE_SOCIAL);
    }

    #[test]
    fn the_closest_friends_go_to_greet_a_newcomer() {
        let crowd = vec![("a".to_string(), (10.0, 0.0)), ("b".to_string(), (200.0, 0.0)), ("c".to_string(), (5.0, 0.0)), ("new".to_string(), (0.0, 0.0)), ("d".to_string(), (60.0, 0.0))];
        assert_eq!(nearest_others(&crowd, "new", (0.0, 0.0), WELCOME_REACH, WELCOMERS), vec!["c".to_string(), "a".to_string()]);
        assert!(nearest_others(&crowd, "new", (1000.0, 0.0), WELCOME_REACH, WELCOMERS).is_empty());
    }

    #[test]
    fn explorers_drift_toward_other_players_they_can_almost_see() {
        let h = lean_toward(0.0, (0.0, 0.0), Some((0.0, 200.0)));
        assert!((h - LEAN_MAX_DEG.to_radians()).abs() < 1e-9);
        let small = lean_toward(0.0, (0.0, 0.0), Some((200.0, 10.0)));
        assert!(small > 0.0 && small < LEAN_MAX_DEG.to_radians());
        assert_eq!(lean_toward(0.5, (0.0, 0.0), None), 0.5);
        assert_eq!(lean_toward(0.5, (0.0, 0.0), Some((LEAN_REACH + 1.0, 0.0))), 0.5);
        assert_eq!(lean_toward(0.5, (0.0, 0.0), Some((SOCIAL_REACH - 1.0, 0.0))), 0.5);
        let back = lean_toward(3.0, (0.0, 0.0), Some((0.0, -200.0)));
        assert!((back - (3.0 + LEAN_MAX_DEG.to_radians())).abs() < 1e-9);
    }

    #[test]
    fn explorers_take_side_jobs_close_to_their_path_then_move_on() {
        let m = mind(PURPOSE_EXPLORER, STATE_EXPLORE);
        assert_eq!(step(&m, &Look { brave_mob: Some(SIDE_JOB_REACH - 1.0), ..look() }, 1), STATE_HUNT);
        assert_eq!(step(&m, &Look { node: Some(SIDE_JOB_REACH - 1.0), ..look() }, 1), STATE_GATHER);
        assert_eq!(step(&m, &Look { node: Some(SIDE_JOB_REACH + 1.0), ..look() }, 1), STATE_EXPLORE);
        let hunting = Mind { since_ms: 0, ..mind(PURPOSE_EXPLORER, STATE_HUNT) };
        let l = Look { brave_mob: Some(10.0), ..look() };
        assert_eq!(step(&hunting, &l, PLAN_B_MS - 1), STATE_HUNT);
        let next = step(&hunting, &l, PLAN_B_MS + 1);
        assert_eq!(next, STATE_EXPLORE);
        assert_eq!(tires(&hunting, next, PLAN_B_MS + 1), Some(STATE_HUNT));
        assert!(!plan_b(PURPOSE_EXPLORER).is_empty());
    }

    #[test]
    fn gathering_as_a_side_job_tires_but_the_wealth_seeker_keeps_at_it() {
        assert!(tiring(PURPOSE_CRAFTER, STATE_GATHER));
        assert!(tiring(PURPOSE_ANGLER, STATE_GATHER));
        assert!(!tiring(PURPOSE_WEALTH, STATE_GATHER));
        assert!(!tiring(PURPOSE_STRENGTH, STATE_HUNT));
    }

    #[test]
    fn a_rescue_or_a_boss_pulls_them_but_not_when_they_are_hurt() {
        let m = mind(PURPOSE_WEALTH, STATE_GATHER);
        let l = Look { node: Some(5.0), ..look() };
        assert_eq!(step(&m, &Look { rescue: Some(20.0), ..l }, 1), STATE_RESCUE);
        assert_eq!(step(&m, &Look { rally: Some(300.0), ..l }, 1), STATE_RALLY);
        assert_eq!(step(&m, &Look { rally: Some(300.0), rescue: Some(10.0), ..l }, 1), STATE_RESCUE);
        assert_eq!(step(&m, &Look { hp: 0.45, rally: Some(30.0), ..l }, 1), STATE_GATHER);
        assert_eq!(step(&m, &Look { hp: 0.3, mob: Some(3.0), rally: Some(30.0), ..l }, 1), STATE_FLEE);
        assert_eq!(step(&m, &Look { ordered: true, rally: Some(30.0), ..l }, 1), STATE_OBEY);
        assert_eq!(state_label(STATE_RALLY), "enfrentando o chefão");
    }

    #[test]
    fn crafting_takes_a_few_seconds_and_happens_now_and_then() {
        let m = Mind { since_ms: 1000, ..mind(PURPOSE_STRENGTH, STATE_CRAFT) };
        let l = Look { can_craft: true, brave_mob: Some(10.0), ..look() };
        assert_eq!(step(&m, &l, 1000 + CRAFT_MS - 1), STATE_CRAFT);
        assert!(!craft_ready(&m, 1000 + CRAFT_MS - 1));
        assert!(craft_ready(&m, 1000 + CRAFT_MS));
        assert_eq!(step(&m, &l, 1000 + CRAFT_MS + 1), STATE_HUNT);
        assert_eq!(step(&mind(PURPOSE_STRENGTH, STATE_EXPLORE), &Look { craft_due: true, ..l }, 1), STATE_CRAFT);
        assert_eq!(step(&mind(PURPOSE_STRENGTH, STATE_EXPLORE), &Look { craft_due: true, can_craft: false, ..l }, 1), STATE_HUNT);
        assert!(craft_due(None, 5));
        assert!(!craft_due(Some(100), 100 + CRAFT_GAP_MS - 1));
        assert!(craft_due(Some(100), 100 + CRAFT_GAP_MS));
    }

    #[test]
    fn duels_are_best_of_three_and_gear_tilts_each_blow() {
        assert_eq!(duel_winner(1, 1), None);
        assert_eq!(duel_winner(2, 1), Some(true));
        assert_eq!(duel_winner(0, 2), Some(false));
        assert!(duel_timeout_winner(1, 0, 0, 99));
        assert!(!duel_timeout_winner(0, 1, 99, 0));
        assert!(duel_timeout_winner(1, 1, 50, 50));
        assert!(!duel_timeout_winner(1, 1, 10, 50));
        let strong = (0..1000).filter(|r| lands(200, 0, *r)).count();
        let weak = (0..1000).filter(|r| lands(0, 200, *r)).count();
        assert!(strong > 700 && weak < 300 && weak > 0, "the weaker one still lands some blows");
        assert_eq!((0..1800).filter(|r| lands(50, 50, *r)).count(), 900);
    }

    #[test]
    fn the_same_pair_waits_before_a_rematch() {
        assert_eq!(pair_key("b", "a"), pair_key("a", "b"));
        assert!(duel_ready(None, 0));
        assert!(!duel_ready(Some(1000), 1000 + DUEL_COOLDOWN_MS - 1));
        assert!(duel_ready(Some(1000), 1000 + DUEL_COOLDOWN_MS));
        assert_eq!(wanted_name("  @Maria "), "maria");
    }

    #[test]
    fn duelists_meet_in_the_middle_without_overlapping() {
        let a = duel_spot((0.0, 0.0), (20.0, 0.0));
        let b = duel_spot((20.0, 0.0), (0.0, 0.0));
        assert!(a.0 < 10.0 && b.0 > 10.0);
        assert!(sparring(a, b));
        assert!(!sparring((0.0, 0.0), (20.0, 0.0)));
        assert_eq!(duel_spot((0.0, 0.0), (1.0, 0.0)), (0.0, 0.0));
        assert_eq!(midpoint((0.0, 0.0), (4.0, 2.0)), (2.0, 1.0));
    }

    #[test]
    fn the_boss_comes_to_the_biggest_crowd_only_when_enough_play() {
        assert!(!rally_due(10, 5, RALLY_MIN - 1));
        assert!(!rally_due(4, 5, RALLY_MIN));
        assert!(rally_due(5, 5, RALLY_MIN));
        let pts = vec![(0.0, 0.0), (10.0, 0.0), (5.0, 5.0), (1000.0, 1000.0)];
        let c = biggest_group(&pts, RALLY_GROUP).unwrap();
        assert!(c.0 < 10.0 && c.1 < 5.0);
        assert_eq!(biggest_group(&[], RALLY_GROUP), None);
        assert!(rally_hp(100, 8) > rally_hp(100, 3));
        assert_eq!(rally_hp(100, 50), rally_hp(100, 10));
        assert_eq!(rally_level(&[4, 6]), 5 + RALLY_LEVEL_BONUS);
        assert!(rally_xp(10) > rally_xp(1));
        let hits: std::collections::HashMap<String, u32> = [("a".to_string(), 3), ("b".to_string(), 9)].into_iter().collect();
        assert_eq!(top_hitter(&hits), Some("b".to_string()));
    }

    #[test]
    fn the_community_goal_fills_then_grows() {
        assert_eq!(goal_target(0), GOAL_BASE);
        assert!(goal_target(3) > goal_target(2));
        assert_eq!(goal_target(100), goal_target(20));
        assert_eq!(goal_add(10, 300, 5), (15, false));
        assert_eq!(goal_add(298, 300, 5), (0, true));
    }

    #[test]
    fn fighters_close_together_follow_the_strongest() {
        let f = vec![("a".to_string(), (0.0, 0.0), 3), ("b".to_string(), (30.0, 0.0), 7), ("c".to_string(), (500.0, 0.0), 9), ("d".to_string(), (50.0, 0.0), 2)];
        let s = squads(&f, SQUAD_REACH);
        assert_eq!(s.get("a"), Some(&"b".to_string()));
        assert_eq!(s.get("d"), Some(&"b".to_string()));
        assert_eq!(s.get("b"), None);
        assert_eq!(s.get("c"), None);
    }

    #[test]
    fn a_friend_fleeing_close_by_gets_help() {
        let mates = vec![("x", (10.0, 0.0), 0.2, true, 7u64), ("y", (5.0, 0.0), 0.9, true, 8), ("z", (200.0, 0.0), 0.1, true, 9), ("w", (3.0, 0.0), 0.1, false, 4)];
        assert_eq!(rescue_pick("me", (0.0, 0.0), mates.clone()), Some(("x".to_string(), 7)));
        assert_eq!(rescue_pick("x", (10.0, 0.0), vec![mates[0]]), None);
        assert_eq!(rescue_pick("me", (0.0, 0.0), vec![("x", (10.0, 0.0), 0.2, true, 0u64)]), None);
    }

    #[test]
    fn a_gift_is_something_the_friend_needs_or_a_spare_cure() {
        let have = |i: &str| match i { "wood" => 10, "stone" => 1, "potion" => 2, _ => 0 };
        assert_eq!(gift_choice(&["stone", "wood"], &["potion"], have), Some(("wood", 4)));
        assert_eq!(gift_choice(&["stone"], &["bandage", "potion"], have), Some(("potion", 1)));
        assert_eq!(gift_choice(&[], &["bandage"], have), None);
    }
}
