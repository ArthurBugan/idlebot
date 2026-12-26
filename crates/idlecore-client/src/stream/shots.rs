use bevy::prelude::*;
use idlecore_core::live as lv;
use idlecore_core::live_mind::{self as lm, Mind};
use std::collections::HashMap;

pub const WIDE_SECS: f64 = 9.0;
pub const CLOSE_MIN_SECS: f64 = 7.0;
pub const CLOSE_MAX_SECS: f64 = 12.0;
pub const FIGHT_EXTRA_SECS: f64 = 4.0;
pub const SAID_NAME_MS: u64 = 10_000;
pub const WIDE_GROUPS: usize = 3;
pub const PRELOAD_SECS: f64 = 1.0;
pub const CLOSES_PER_WIDE: u8 = 2;
pub const CLOSE_ZOOM: f32 = 25.0;
pub const WIDE_MIN: f32 = 10.0;
pub const CROWD_REACH: f32 = 45.0;
pub const WIDE_MAX: f32 = 16.0;
pub const NEW_FACE_SECS: u64 = 90;
pub const FRESH_ORDER_MS: u64 = 30_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub address: String,
    pub nick: String,
    pub level: u32,
    pub order: u8,
    pub arg: String,
    pub until: u64,
    pub joined_at: u64,
    pub said_ms: u64,
    pub mind: Option<Mind>,
}

impl Face {
    pub fn doing(&self, now_s: u64) -> String {
        if lv::order_live(self.until, now_s) {
            return lv::label(self.order, &self.arg);
        }
        match &self.mind {
            Some(m) => lm::state_label(m.state).to_string(),
            None => lv::label(lv::ORDER_FREE, ""),
        }
    }

    pub fn fighting(&self, now_s: u64) -> bool {
        if lv::order_live(self.until, now_s) {
            return self.order == lv::ORDER_FIGHT;
        }
        self.mind.as_ref().is_some_and(|m| m.state == lm::STATE_HUNT)
    }

    pub fn goal(&self) -> String {
        self.mind.as_ref().map(|m| format!("Meta: {}", lm::goal_line(m))).unwrap_or_default()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shot {
    Wide,
    Close(String),
    Pair(String, String),
}

impl Shot {
    pub fn is_close(&self) -> bool {
        !matches!(self, Shot::Wide)
    }

    pub fn has(&self, address: &str) -> bool {
        match self {
            Shot::Wide => false,
            Shot::Close(a) => a == address,
            Shot::Pair(a, b) => a == address || b == address,
        }
    }
}

pub fn newcomer<'a>(faces: &[&'a Face], shown: &HashMap<String, u64>, now_s: u64) -> Option<&'a Face> {
    let last = |f: &Face| shown.get(&f.address).copied().unwrap_or(0);
    faces.iter().copied().filter(|f| f.joined_at + NEW_FACE_SECS >= now_s && last(f) < f.joined_at).max_by_key(|f| f.joined_at)
}

pub const NEWCOMER_WAIT_SECS: f64 = 3.0;

pub fn newcomer_cut(shot: &Shot, asked: bool, started: f64, now: f64, faces: &[&Face], shown: &HashMap<String, u64>, now_s: u64) -> Option<String> {
    if *shot != Shot::Wide || asked || now - started < NEWCOMER_WAIT_SECS {
        return None;
    }
    newcomer(faces, shown, now_s).map(|f| f.address.clone())
}

pub fn pick_close(faces: &[&Face], shown: &HashMap<String, u64>, now_s: u64) -> Option<String> {
    let last = |f: &Face| shown.get(&f.address).copied().unwrap_or(0);
    if let Some(f) = newcomer(faces, shown, now_s) {
        return Some(f.address.clone());
    }
    let caller = faces.iter().filter(|f| f.said_ms + FRESH_ORDER_MS >= now_s * 1000 && last(f) * 1000 < f.said_ms).max_by_key(|f| f.said_ms);
    if let Some(f) = caller {
        return Some(f.address.clone());
    }
    faces.iter().min_by_key(|f| (last(f), f.address.clone())).map(|f| f.address.clone())
}

pub fn next_request<'a>(requests: &'a [(u64, String)], done: u64, present: impl Fn(&str) -> bool) -> (u64, Option<&'a str>) {
    let mut upto = done;
    for (seq, address) in requests.iter().filter(|(seq, _)| *seq > done) {
        upto = *seq;
        if present(address) {
            return (upto, Some(address.as_str()));
        }
    }
    (upto, None)
}

pub fn next_shot(current: &Shot, closes: u8, faces: &[&Face], shown: &HashMap<String, u64>, now_s: u64) -> (Shot, u8) {
    let wide_turn = current.is_close() && closes + 1 >= CLOSES_PER_WIDE;
    if faces.is_empty() || wide_turn {
        return (Shot::Wide, 0);
    }
    let pick = pick_close(faces, shown, now_s).map(Shot::Close).unwrap_or(Shot::Wide);
    let closes = if current.is_close() && pick.is_close() { closes + 1 } else { 0 };
    (pick, closes)
}

pub fn spread(address: &str) -> f64 {
    let h = address.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    (h % 1001) as f64 / 1000.0
}

pub fn shot_secs(shot: &Shot, face: Option<&Face>, now_s: u64) -> f64 {
    match shot {
        Shot::Wide => WIDE_SECS,
        Shot::Close(a) => {
            let base = CLOSE_MIN_SECS + (CLOSE_MAX_SECS - CLOSE_MIN_SECS) * spread(a);
            if face.is_some_and(|f| f.fighting(now_s)) { base + FIGHT_EXTRA_SECS } else { base }
        }
        Shot::Pair(a, b) => PAIR_MIN_SECS + (PAIR_MAX_SECS - PAIR_MIN_SECS) * spread(&format!("{a}|{b}")),
    }
}

pub fn name_shown(shot: &Shot, owner: &str, said_ms: Option<u64>, now_ms: u64) -> bool {
    let spoke = said_ms.is_some_and(|s| s > 0 && s + SAID_NAME_MS >= now_ms);
    match shot {
        Shot::Wide => true,
        Shot::Close(_) | Shot::Pair(..) => shot.has(owner) || spoke,
    }
}

pub fn preload_due(until: f64, now: f64) -> bool {
    now < until && now >= until - PRELOAD_SECS
}

pub fn wide_frame(points: &[Vec2], screen: Vec2) -> Option<(Vec2, f32)> {
    let first = *points.first()?;
    let (lo, hi) = points.iter().fold((first, first), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    let span = (hi - lo) + Vec2::splat(24.0);
    let zoom = (screen.x / span.x).min(screen.y / span.y).clamp(WIDE_MIN, WIDE_MAX);
    Some(((lo + hi) / 2.0, zoom))
}

pub fn crowd(points: &[Vec2]) -> Vec<Vec2> {
    let near = |a: Vec2| points.iter().filter(|b| a.distance(**b) <= CROWD_REACH).count();
    let Some(heart) = points.iter().copied().max_by_key(|p| near(*p)) else { return Vec::new() };
    points.iter().copied().filter(|p| p.distance(heart) <= CROWD_REACH * 1.3).collect()
}

pub fn groups(points: &[Vec2], n: usize) -> Vec<Vec<Vec2>> {
    let mut rest = points.to_vec();
    let mut out: Vec<Vec<Vec2>> = Vec::new();
    while out.len() < n {
        let g = crowd(&rest);
        if g.is_empty() || (!out.is_empty() && g.len() < 2) {
            break;
        }
        rest.retain(|p| !g.contains(p));
        out.push(g);
    }
    out
}

pub fn middle(points: &[Vec2]) -> Option<Vec2> {
    let first = *points.first()?;
    let (lo, hi) = points.iter().fold((first, first), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    Some((lo + hi) / 2.0)
}

pub fn pick_group(groups: &[Vec<Vec2>], turn: usize, anchor: Option<Vec2>) -> Option<usize> {
    if groups.is_empty() {
        return None;
    }
    match anchor {
        None => Some(turn % groups.len()),
        Some(at) => groups.iter().enumerate().filter_map(|(i, g)| middle(g).map(|m| (i, m.distance(at)))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i),
    }
}

pub fn glide_zoom(now: f32, to: f32, dt: f32) -> f32 {
    let k = 1.0 - (-1.6 * dt.min(0.1)).exp();
    (now.ln() + (to.ln() - now.ln()) * k).exp()
}

pub const CUT_DISTANCE: f32 = 60.0;
pub const GLIDE_RATE: f32 = 4.0;

pub fn glide_look(now: Vec2, to: Vec2, dt: f32) -> Vec2 {
    glide_look_at(now, to, dt, GLIDE_RATE)
}

pub fn glide_look_at(now: Vec2, to: Vec2, dt: f32, rate: f32) -> Vec2 {
    if now.distance(to) > CUT_DISTANCE {
        return to;
    }
    now + (to - now) * (1.0 - (-rate * dt.min(0.1)).exp())
}

pub const PAIR_REACH: f32 = 220.0;
pub const PAIR_KEEP: f32 = PAIR_REACH * 1.25;
pub const PAIR_TOGETHER: f32 = 25.0;
pub const PAIR_EVERY: u8 = 3;
pub const PAIR_MIN_SECS: f64 = 8.0;
pub const PAIR_MAX_SECS: f64 = 10.0;
pub const DUEL_MAX_SECS: f64 = 15.0;
pub const DUEL_MIN_SECS: f64 = 3.0;
pub const PAIR_ZOOM: f32 = CLOSE_ZOOM * 0.8;
pub const GIVER_SECS: f64 = 60.0;
pub const PANE_BIAS: f32 = 0.55;
pub const DIVIDER: f32 = 3.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PairCue {
    pub duel: Option<(String, String)>,
    pub social: Vec<String>,
    pub asks: Vec<String>,
    pub giver: Option<String>,
    pub crowd: Vec<String>,
}

pub fn pick_pair(cue: &PairCue, spots: &HashMap<&str, Vec2>) -> Option<(String, String)> {
    let gap = |a: &str, b: &str| match (spots.get(a), spots.get(b)) {
        (Some(p), Some(q)) if a != b => Some(p.distance(*q)),
        _ => None,
    };
    let near = |a: &str, b: &str| gap(a, b).is_some_and(|d| d <= PAIR_REACH);
    if let Some((a, b)) = &cue.duel {
        if near(a, b) {
            return Some((a.clone(), b.clone()));
        }
    }
    let social = cue
        .social
        .iter()
        .enumerate()
        .flat_map(|(i, a)| cue.social[i + 1..].iter().filter_map(move |b| gap(a, b).map(|d| (a, b, d))))
        .filter(|(_, _, d)| *d <= PAIR_REACH)
        .min_by(|x, y| x.2.total_cmp(&y.2));
    if let Some((a, b, _)) = social {
        return Some((a.clone(), b.clone()));
    }
    if let [a, b, ..] = cue.asks.as_slice() {
        if near(a, b) {
            return Some((a.clone(), b.clone()));
        }
    }
    let giver = cue.giver.as_deref()?;
    cue.crowd
        .iter()
        .filter_map(|b| gap(giver, b).map(|d| (b, d)))
        .filter(|(_, d)| *d <= PAIR_REACH)
        .min_by(|x, y| x.1.total_cmp(&y.1))
        .map(|(b, _)| (giver.to_string(), b.clone()))
}

pub fn pair_allowed(since_pair: u8) -> bool {
    since_pair >= PAIR_EVERY
}

pub fn duel_secs(until_ms: u64, now_ms: u64) -> f64 {
    (until_ms.saturating_sub(now_ms) as f64 / 1000.0).clamp(DUEL_MIN_SECS, DUEL_MAX_SECS)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PairView {
    Together,
    Split,
    Apart,
}

pub fn pair_view(a: Vec2, b: Vec2) -> PairView {
    let d = a.distance(b);
    if d <= PAIR_TOGETHER {
        PairView::Together
    } else if d <= PAIR_KEEP {
        PairView::Split
    } else {
        PairView::Apart
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Panes {
    pub rects: [Rect; 2],
    pub focus: [Vec2; 2],
    pub divider: Rect,
    pub tall: bool,
}

pub fn pair_panes(width: f32, height: f32, clear_top: f32, clear_bottom: f32, safe_left: f32, safe_right: f32) -> Panes {
    if width < height {
        let split = (clear_top + clear_bottom) / 2.0;
        let x = width * (safe_left + (1.0 - safe_left - safe_right) / 2.0);
        let at = |lo: f32, hi: f32| lo + (hi - lo) * PANE_BIAS;
        Panes {
            rects: [Rect::new(0.0, 0.0, width, split), Rect::new(0.0, split, width, height)],
            focus: [Vec2::new(x, at(clear_top, split)), Vec2::new(x, at(split, clear_bottom))],
            divider: Rect::new(0.0, split - DIVIDER / 2.0, width, split + DIVIDER / 2.0),
            tall: true,
        }
    } else {
        let half = width / 2.0;
        let y = (clear_top + clear_bottom) / 2.0;
        Panes {
            rects: [Rect::new(0.0, 0.0, half, height), Rect::new(half, 0.0, width, height)],
            focus: [Vec2::new(half / 2.0, y), Vec2::new(half + half / 2.0, y)],
            divider: Rect::new(half - DIVIDER / 2.0, 0.0, half + DIVIDER / 2.0, height),
            tall: false,
        }
    }
}

pub fn pane_look(character: Vec2, focus: Vec2, pane: Rect, zoom: f32) -> Vec2 {
    let c = pane.center();
    character + Vec2::new(c.x - focus.x, focus.y - c.y) / zoom.max(1e-3)
}

pub fn pane_px(pane: Rect, scale: f32, window_px: UVec2) -> (UVec2, UVec2) {
    let max = window_px.max(UVec2::ONE);
    let pos = (pane.min * scale).round().max(Vec2::ZERO).as_uvec2().min(max - UVec2::ONE);
    let end = (pane.max * scale).round().max(Vec2::ZERO).as_uvec2().min(max);
    (pos, (end.saturating_sub(pos)).max(UVec2::ONE))
}

pub fn pair_reach(a: Vec2, b: Vec2, pane: Vec2, zoom: f32) -> f32 {
    let mid = (a + b) / 2.0;
    mid.distance(a).max(mid.distance(b)) + (pane / zoom.max(1e-3)).length() / 2.0
}

pub fn shot_lost(shot: &Shot, spots: &HashMap<&str, Vec2>) -> bool {
    match shot {
        Shot::Wide => false,
        Shot::Close(a) => !spots.contains_key(a.as_str()),
        Shot::Pair(a, b) => match (spots.get(a.as_str()), spots.get(b.as_str())) {
            (Some(p), Some(q)) => pair_view(*p, *q) == PairView::Apart,
            _ => true,
        },
    }
}

pub const FADE_SECS: f64 = 0.18;

pub fn fade_dark(elapsed: f64) -> f32 {
    let t = (elapsed / FADE_SECS) as f32;
    if !(0.0..=1.0).contains(&t) {
        return 0.0;
    }
    let u = 1.0 - (2.0 * t - 1.0).abs();
    u * u * (3.0 - 2.0 * u)
}

pub fn fade_hold(started: Option<f64>, now: f64) -> bool {
    started.is_some_and(|t| now - t < FADE_SECS / 2.0)
}

pub const RALLY_REACH: f32 = 90.0;

pub fn rally_frame(spot: Vec2, points: &[Vec2], screen: Vec2) -> Option<(Vec2, f32)> {
    let mut near: Vec<Vec2> = points.iter().copied().filter(|p| p.distance(spot) <= RALLY_REACH).collect();
    near.push(spot);
    wide_frame(&near, screen)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(a: &str, joined_at: u64, said_ms: u64) -> Face {
        Face { address: a.into(), nick: a.into(), level: 1, order: 0, arg: String::new(), until: 0, joined_at, said_ms, mind: None }
    }

    #[test]
    fn a_newcomer_is_shown_first_and_then_whoever_gave_an_order() {
        let (a, b, c) = (face("a", 100, 0), face("b", 990, 0), face("c", 100, 995_000));
        let all = [&a, &b, &c];
        let mut shown = HashMap::new();
        assert_eq!(pick_close(&all, &shown, 1000).as_deref(), Some("b"));
        shown.insert("b".to_string(), 1000);
        assert_eq!(pick_close(&all, &shown, 1001).as_deref(), Some("c"));
        shown.insert("c".to_string(), 1001);
        assert_eq!(pick_close(&all, &shown, 1002).as_deref(), Some("a"));
        shown.insert("a".to_string(), 1002);
        assert_eq!(pick_close(&all, &shown, 1003).as_deref(), Some("b"));
        assert_eq!(pick_close(&[], &shown, 1003), None);
    }

    #[test]
    fn the_show_alternates_wide_views_and_close_ups() {
        let (a, b) = (face("a", 0, 0), face("b", 0, 0));
        let all = [&a, &b];
        let shown = HashMap::new();
        let (s1, n1) = next_shot(&Shot::Wide, 0, &all, &shown, 10_000);
        assert!(matches!(s1, Shot::Close(_)) && n1 == 0);
        let (s2, n2) = next_shot(&s1, n1, &all, &shown, 10_000);
        assert!(matches!(s2, Shot::Close(_)) && n2 == 1);
        assert_eq!(next_shot(&s2, n2, &all, &shown, 10_000), (Shot::Wide, 0));
        assert_eq!(next_shot(&Shot::Wide, 0, &[], &shown, 10_000), (Shot::Wide, 0));
        assert_eq!(shot_secs(&Shot::Wide, None, 0), WIDE_SECS);
    }

    #[test]
    fn close_ups_last_between_seven_and_twelve_seconds_and_longer_in_a_fight() {
        let lens: Vec<f64> = (0..40).map(|i| shot_secs(&Shot::Close(format!("tt-p{i}")), None, 0)).collect();
        assert!(lens.iter().all(|l| (CLOSE_MIN_SECS..=CLOSE_MAX_SECS).contains(l)));
        assert!(lens.iter().any(|l| (l - lens[0]).abs() > 1.0), "lengths vary between characters");
        assert_eq!(shot_secs(&Shot::Close("tt-a".into()), None, 0), shot_secs(&Shot::Close("tt-a".into()), None, 0));
        let mut f = face("tt-a", 0, 0);
        let calm = shot_secs(&Shot::Close("tt-a".into()), Some(&f), 100);
        f.mind = Some(Mind { purpose: lm::PURPOSE_WEALTH, target: 1, progress: 0, state: lm::STATE_HUNT, since_ms: 0, social_ms: 0 });
        assert!(f.fighting(100));
        assert_eq!(shot_secs(&Shot::Close("tt-a".into()), Some(&f), 100), calm + FIGHT_EXTRA_SECS);
        let mut g = face("tt-b", 0, 0);
        g.order = lv::ORDER_FIGHT;
        g.until = 200;
        assert!(g.fighting(100) && !g.fighting(300));
        g.order = lv::ORDER_REST;
        g.mind = f.mind;
        assert!(!g.fighting(100), "a live order other than fighting wins over the hunt state");
    }

    #[test]
    fn a_viewer_who_just_spoke_sees_their_name_in_the_crowd() {
        let close = Shot::Close("tt-a".into());
        assert!(name_shown(&close, "tt-a", None, 50_000));
        assert!(!name_shown(&close, "tt-b", None, 50_000));
        assert!(name_shown(&close, "tt-b", Some(45_000), 50_000));
        assert!(name_shown(&close, "tt-b", Some(40_000), 50_000));
        assert!(!name_shown(&close, "tt-b", Some(39_999), 50_000));
        assert!(!name_shown(&close, "tt-b", Some(0), 5_000));
        assert!(name_shown(&Shot::Wide, "tt-b", None, 50_000));
    }

    #[test]
    fn the_next_shot_loads_just_before_the_cut() {
        assert!(!preload_due(10.0, 5.0));
        assert!(preload_due(10.0, 10.0 - PRELOAD_SECS));
        assert!(preload_due(10.0, 9.9));
        assert!(!preload_due(10.0, 10.0));
    }

    #[test]
    fn wide_views_rotate_between_the_biggest_groups() {
        let mut all = vec![Vec2::new(0.0, 0.0), Vec2::new(10.0, 5.0), Vec2::new(-8.0, 3.0), Vec2::new(4.0, -6.0)];
        all.extend([Vec2::new(300.0, 0.0), Vec2::new(310.0, 4.0), Vec2::new(295.0, -5.0)]);
        all.extend([Vec2::new(0.0, 400.0), Vec2::new(8.0, 405.0)]);
        all.push(Vec2::new(-900.0, -900.0));
        let gs = groups(&all, WIDE_GROUPS);
        assert_eq!(gs.iter().map(Vec::len).collect::<Vec<_>>(), vec![4, 3, 2], "biggest first and lone wanderers left out");
        assert!(groups(&all, 1).len() == 1 && groups(&[], 3).is_empty());
        assert_eq!(groups(&[Vec2::ONE], 3), vec![vec![Vec2::ONE]]);
        let picks: Vec<usize> = (0..4).map(|t| pick_group(&gs, t, None).unwrap()).collect();
        assert_eq!(picks, vec![0, 1, 2, 0]);
        assert_eq!(pick_group(&gs, 0, Some(Vec2::new(290.0, 10.0))), Some(1), "a group already framed stays framed as people move");
        assert_eq!(pick_group(&[], 1, None), None);
        assert_eq!(middle(&[Vec2::ZERO, Vec2::new(10.0, 4.0)]), Some(Vec2::new(5.0, 2.0)));
    }

    #[test]
    fn the_wide_view_fits_everyone() {
        let screen = Vec2::new(1600.0, 900.0);
        let (center, zoom) = wide_frame(&[Vec2::new(-20.0, 0.0), Vec2::new(20.0, 10.0)], screen).unwrap();
        assert_eq!(center, Vec2::new(0.0, 5.0));
        assert!((WIDE_MIN..=WIDE_MAX).contains(&zoom));
        assert!(64.0 * zoom <= screen.x + 1e-3);
        let (_, far) = wide_frame(&[Vec2::ZERO, Vec2::new(5000.0, 0.0)], screen).unwrap();
        assert!(64.0 * WIDE_MIN > 0.0);
        assert_eq!(far, WIDE_MIN);
        assert_eq!(wide_frame(&[Vec2::ZERO], screen).unwrap().1, WIDE_MAX);
        assert!(wide_frame(&[], screen).is_none());
    }

    #[test]
    fn the_wide_view_picks_the_biggest_group() {
        let group = [Vec2::new(0.0, 0.0), Vec2::new(10.0, 5.0), Vec2::new(-8.0, 3.0)];
        let mut all = group.to_vec();
        all.push(Vec2::new(170.0, 0.0));
        let picked = crowd(&all);
        assert_eq!(picked.len(), 3);
        assert!(picked.iter().all(|p| p.x < 100.0));
        assert!(crowd(&[]).is_empty());
        assert_eq!(crowd(&[Vec2::ONE]), vec![Vec2::ONE]);
    }

    #[test]
    fn the_camera_glides_without_overshooting() {
        let z = glide_zoom(10.0, 30.0, 0.016);
        assert!(z > 10.0 && z < 30.0);
        let p = glide_look(Vec2::ZERO, Vec2::new(10.0, 0.0), 0.016);
        assert!(p.x > 0.0 && p.x < 10.0);
        assert_eq!(glide_look(Vec2::ZERO, Vec2::new(1000.0, 0.0), 0.016), Vec2::new(1000.0, 0.0));
    }

    #[test]
    fn a_face_says_what_it_is_doing() {
        let mut f = face("a", 0, 0);
        assert_eq!(f.doing(5), "vivendo a vida");
        f.order = lv::ORDER_FIGHT;
        f.until = 10;
        assert_eq!(f.doing(5), "caçando monstros");
        assert_eq!(f.doing(10), "vivendo a vida");
    }

    #[test]
    fn camera_requests_play_in_order_and_skip_whoever_left() {
        let reqs = vec![(3, "a".to_string()), (5, "gone".to_string()), (7, "b".to_string())];
        let here = |a: &str| a != "gone";
        assert_eq!(next_request(&reqs, 0, here), (3, Some("a")));
        assert_eq!(next_request(&reqs, 3, here), (7, Some("b")));
        assert_eq!(next_request(&reqs, 7, here), (7, None));
        assert_eq!(next_request(&[(9, "gone".to_string())], 7, here), (9, None));
    }

    #[test]
    fn far_shots_cut_and_near_ones_glide_quickly() {
        assert_eq!(glide_look(Vec2::ZERO, Vec2::new(CUT_DISTANCE + 1.0, 0.0), 0.016), Vec2::new(CUT_DISTANCE + 1.0, 0.0));
        let mut at = Vec2::ZERO;
        for _ in 0..60 {
            at = glide_look(at, Vec2::new(20.0, 0.0), 1.0 / 60.0);
        }
        assert!(at.x > 19.0);
    }

    #[test]
    fn the_card_tells_the_goal_and_what_the_character_is_doing() {
        let mut f = face("a", 0, 0);
        assert_eq!(f.goal(), "");
        f.mind = Some(Mind { purpose: lm::PURPOSE_WEALTH, target: 12, progress: 3, state: lm::STATE_GATHER, since_ms: 0, social_ms: 0 });
        assert_eq!(f.doing(100), lm::state_label(lm::STATE_GATHER));
        assert_eq!(f.goal(), format!("Meta: {} 3/12", lm::purpose_title(lm::PURPOSE_WEALTH)));
        f.order = lv::ORDER_FIGHT;
        f.until = 200;
        assert_eq!(f.doing(100), lv::label(lv::ORDER_FIGHT, ""));
    }

    fn spots_of<'a>(list: &[(&'a str, Vec2)]) -> HashMap<&'a str, Vec2> {
        list.iter().copied().collect()
    }

    fn strings(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_duel_wins_over_every_other_reason_to_show_two_characters() {
        let spots = spots_of(&[("a", Vec2::ZERO), ("b", Vec2::new(30.0, 0.0)), ("c", Vec2::new(5.0, 0.0)), ("d", Vec2::new(8.0, 0.0))]);
        let cue = PairCue { duel: Some(("a".into(), "b".into())), social: strings(&["c", "d"]), asks: strings(&["c", "d"]), giver: Some("c".into()), crowd: strings(&["a", "b", "c", "d"]) };
        assert_eq!(pick_pair(&cue, &spots), Some(("a".into(), "b".into())));
        let far = spots_of(&[("a", Vec2::ZERO), ("b", Vec2::new(PAIR_REACH + 1.0, 0.0)), ("c", Vec2::new(5.0, 0.0)), ("d", Vec2::new(8.0, 0.0))]);
        assert_eq!(pick_pair(&cue, &far), Some(("c".into(), "d".into())), "a duel too far apart for the split gives way");
    }

    #[test]
    fn talking_characters_then_requests_then_a_giver_make_a_pair() {
        let spots = spots_of(&[("a", Vec2::ZERO), ("b", Vec2::new(100.0, 0.0)), ("c", Vec2::new(150.0, 0.0)), ("d", Vec2::new(900.0, 0.0)), ("e", Vec2::new(60.0, 0.0))]);
        let social = PairCue { social: strings(&["a", "b", "c", "d"]), ..default() };
        assert_eq!(pick_pair(&social, &spots), Some(("b".into(), "c".into())), "the closest talking pair");
        assert_eq!(pick_pair(&PairCue { social: strings(&["a", "d"]), ..default() }, &spots), None);
        assert_eq!(pick_pair(&PairCue { asks: strings(&["a", "b", "c"]), ..default() }, &spots), Some(("a".into(), "b".into())));
        assert_eq!(pick_pair(&PairCue { asks: strings(&["a", "d", "b"]), ..default() }, &spots), None, "requests keep their order");
        assert_eq!(pick_pair(&PairCue { asks: strings(&["a"]), ..default() }, &spots), None);
        let gift = PairCue { giver: Some("a".into()), crowd: strings(&["a", "b", "d", "e"]), ..default() };
        assert_eq!(pick_pair(&gift, &spots), Some(("a".into(), "e".into())), "the giver and the nearest other character");
        assert_eq!(pick_pair(&PairCue { giver: Some("d".into()), crowd: strings(&["a", "b"]), ..default() }, &spots), None);
        assert_eq!(pick_pair(&PairCue { giver: Some("gone".into()), crowd: strings(&["a"]), ..default() }, &spots), None);
        assert_eq!(pick_pair(&PairCue::default(), &spots), None);
    }

    #[test]
    fn pair_shots_are_rare_and_last_eight_to_ten_seconds() {
        assert!(!pair_allowed(0) && !pair_allowed(PAIR_EVERY - 1) && pair_allowed(PAIR_EVERY));
        for i in 0..30 {
            let l = shot_secs(&Shot::Pair(format!("tt-{i}"), "tt-x".into()), None, 0);
            assert!((PAIR_MIN_SECS..=PAIR_MAX_SECS).contains(&l));
        }
        assert_eq!(duel_secs(100_000, 90_000), 10.0);
        assert_eq!(duel_secs(200_000, 90_000), DUEL_MAX_SECS);
        assert_eq!(duel_secs(80_000, 90_000), DUEL_MIN_SECS);
    }

    #[test]
    fn a_pair_counts_as_a_close_up_and_shows_both_names() {
        let pair = Shot::Pair("tt-a".into(), "tt-b".into());
        assert!(pair.is_close() && pair.has("tt-a") && pair.has("tt-b") && !pair.has("tt-c"));
        assert!(name_shown(&pair, "tt-a", None, 0) && name_shown(&pair, "tt-b", None, 0));
        assert!(!name_shown(&pair, "tt-c", None, 50_000));
        let (a, b) = (face("a", 0, 0), face("b", 0, 0));
        let (s, n) = next_shot(&pair, 0, &[&a, &b], &HashMap::new(), 10_000);
        assert!(matches!(s, Shot::Close(_)) && n == 1);
        assert_eq!(next_shot(&pair, 1, &[&a, &b], &HashMap::new(), 10_000), (Shot::Wide, 0));
    }

    #[test]
    fn two_close_characters_share_one_frame_and_far_ones_are_not_split() {
        assert_eq!(pair_view(Vec2::ZERO, Vec2::new(PAIR_TOGETHER, 0.0)), PairView::Together);
        assert_eq!(pair_view(Vec2::ZERO, Vec2::new(100.0, 0.0)), PairView::Split);
        assert_eq!(pair_view(Vec2::ZERO, Vec2::new(PAIR_REACH, 0.0)), PairView::Split);
        assert_eq!(pair_view(Vec2::ZERO, Vec2::new(PAIR_KEEP + 1.0, 0.0)), PairView::Apart);
    }

    #[test]
    fn a_wide_screen_splits_into_left_and_right_halves() {
        let p = pair_panes(1920.0, 1080.0, 60.0, 1000.0, 0.04, 0.16);
        assert!(!p.tall);
        assert_eq!(p.rects[0], Rect::new(0.0, 0.0, 960.0, 1080.0));
        assert_eq!(p.rects[1], Rect::new(960.0, 0.0, 1920.0, 1080.0));
        assert!(p.rects[0].contains(p.focus[0]) && p.rects[1].contains(p.focus[1]));
        assert!((p.divider.center().x - 960.0).abs() < 1e-3);
        let (pos, size) = pane_px(p.rects[1], 2.0, UVec2::new(3840, 2160));
        assert_eq!((pos, size), (UVec2::new(1920, 0), UVec2::new(1920, 2160)));
        let (pos, size) = pane_px(Rect::new(0.0, 0.0, 5000.0, 5000.0), 1.0, UVec2::new(100, 50));
        assert_eq!((pos, size), (UVec2::ZERO, UVec2::new(100, 50)), "a pane never leaves the window");
    }

    #[test]
    fn each_pane_camera_puts_its_character_on_the_pane_focus() {
        let p = pair_panes(540.0, 960.0, 290.0, 490.0, 0.04, 0.16);
        let character = Vec2::new(100.0, -40.0);
        for i in 0..2 {
            let look = pane_look(character, p.focus[i], p.rects[i], PAIR_ZOOM);
            let c = p.rects[i].center();
            let on_screen = Vec2::new(c.x + (character.x - look.x) * PAIR_ZOOM, c.y - (character.y - look.y) * PAIR_ZOOM);
            assert!(on_screen.distance(p.focus[i]) < 1e-2, "{on_screen:?} {:?}", p.focus[i]);
        }
        let reach = pair_reach(Vec2::ZERO, Vec2::new(200.0, 0.0), Vec2::new(540.0, 480.0), PAIR_ZOOM);
        assert!(reach > 100.0 && reach < 130.0);
    }

    #[test]
    fn far_cuts_fade_through_dark_and_back() {
        assert_eq!(fade_dark(0.0), 0.0);
        assert!((fade_dark(FADE_SECS / 2.0) - 1.0).abs() < 1e-4);
        assert!(fade_dark(FADE_SECS) < 1e-4);
        assert_eq!(fade_dark(-0.1), 0.0);
        assert_eq!(fade_dark(FADE_SECS * 2.0), 0.0);
        let rising: Vec<f32> = (0..=5).map(|i| fade_dark(FADE_SECS / 2.0 * i as f64 / 5.0)).collect();
        assert!(rising.windows(2).all(|w| w[1] >= w[0]));
        assert!((fade_dark(FADE_SECS * 0.25) - fade_dark(FADE_SECS * 0.75)).abs() < 1e-4);
        assert!((150.0..=200.0).contains(&(FADE_SECS * 1000.0)));
        assert!(fade_hold(Some(10.0), 10.05) && !fade_hold(Some(10.0), 10.0 + FADE_SECS * 0.6) && !fade_hold(None, 1.0));
    }

    #[test]
    fn a_newcomer_cuts_into_a_wide_shot_after_three_seconds() {
        let (old, new) = (face("old", 100, 0), face("new", 995, 0));
        let all = [&old, &new];
        let shown = HashMap::new();
        assert_eq!(newcomer_cut(&Shot::Wide, false, 10.0, 12.0, &all, &shown, 1000), None, "too soon");
        assert_eq!(newcomer_cut(&Shot::Wide, false, 10.0, 13.0, &all, &shown, 1000).as_deref(), Some("new"));
        assert_eq!(newcomer_cut(&Shot::Wide, true, 10.0, 13.0, &all, &shown, 1000), None, "a requested shot is never cut");
        assert_eq!(newcomer_cut(&Shot::Close("old".into()), false, 10.0, 13.0, &all, &shown, 1000), None);
        let seen: HashMap<String, u64> = [("new".to_string(), 999)].into_iter().collect();
        assert_eq!(newcomer_cut(&Shot::Wide, false, 10.0, 13.0, &all, &seen, 1000), None, "already shown");
        assert_eq!(newcomer_cut(&Shot::Wide, false, 10.0, 13.0, &[&old], &shown, 1000), None);
    }

    #[test]
    fn a_rally_frames_the_boss_spot_and_the_crowd_around_it() {
        let spot = Vec2::new(500.0, 500.0);
        let points = [Vec2::new(520.0, 510.0), Vec2::new(470.0, 490.0), Vec2::new(-400.0, 0.0)];
        let screen = Vec2::new(1600.0, 900.0);
        let (centre, zoom) = rally_frame(spot, &points, screen).unwrap();
        assert!(centre.distance(spot) < 40.0);
        assert!((WIDE_MIN..=WIDE_MAX).contains(&zoom));
        assert_eq!(rally_frame(spot, &[], screen), Some((spot, WIDE_MAX)), "an empty rally still shows the spot");
    }

    #[test]
    fn a_pair_is_lost_when_one_leaves_or_they_drift_apart() {
        let pair = Shot::Pair("a".into(), "b".into());
        assert!(!shot_lost(&pair, &spots_of(&[("a", Vec2::ZERO), ("b", Vec2::new(PAIR_REACH, 0.0))])));
        assert!(shot_lost(&pair, &spots_of(&[("a", Vec2::ZERO), ("b", Vec2::new(PAIR_KEEP + 5.0, 0.0))])));
        assert!(shot_lost(&pair, &spots_of(&[("a", Vec2::ZERO)])));
        assert!(shot_lost(&Shot::Close("x".into()), &spots_of(&[("a", Vec2::ZERO)])));
        assert!(!shot_lost(&Shot::Wide, &HashMap::new()));
    }
}
