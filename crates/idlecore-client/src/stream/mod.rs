use bevy::prelude::*;
use idlecore_core::live as lv;
use idlecore_core::live_mind as lm;
use spacetimedb_sdk::Table;
use std::collections::HashMap;

use crate::net::gen::live_camera_table::LiveCameraTableAccess;
use crate::net::gen::live_duel_table::LiveDuelTableAccess;
use crate::net::gen::live_rally_table::LiveRallyTableAccess;
use crate::net::gen::bot_mind_table::BotMindTableAccess;
use crate::net::gen::live_score_table::LiveScoreTableAccess;
use crate::net::gen::live_feed_table::LiveFeedTableAccess;
use crate::net::gen::live_show_table::LiveShowTableAccess;
use crate::net::gen::live_viewer_table::LiveViewerTableAccess;
use crate::net::gen::player_table::PlayerTableAccess;
use crate::net::plugin::RemotePlayerMarker;
use crate::ui::theme;

mod shots;
pub mod cheers;
pub mod speech;
pub mod show;
pub use shots::*;
pub mod admin;
pub mod setup;

const FEED_SHOWN: usize = 7;
const LIVE_RED: Color = Color::srgb(0.86, 0.12, 0.20);

pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let exe = std::env::current_exe().ok().and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()));
        setup::wants_live(std::env::var("IDLEBOT_LIVE").ok().as_deref(), &args, exe.as_deref())
    })
}

#[derive(Resource, Default)]
pub struct Roster {
    pub faces: Vec<Face>,
    pub feed: Vec<(u64, String, String)>,
    pub live: bool,
    pub requests: Vec<(u64, String)>,
    pub ranks: Vec<String>,
    pub gifts: HashMap<String, u64>,
    pub duels: Vec<(String, String, u64, u64)>,
    pub rally: Option<(f64, f64, u64)>,
}

#[derive(Component)]
struct NameFrame(u8);

pub const BADGE_INK: [(f32, f32, f32); 5] = [(0.85, 0.95, 1.0), (0.75, 0.95, 0.8), (0.8, 0.88, 1.0), (1.0, 0.84, 0.35), (1.0, 0.6, 0.95)];
pub const BADGE_EDGE: [(f32, f32, f32, f32); 5] = [(0.0, 0.0, 0.0, 0.45), (0.35, 0.75, 0.45, 0.9), (0.6, 0.7, 0.95, 0.95), (1.0, 0.78, 0.2, 1.0), (1.0, 0.45, 0.9, 1.0)];

pub fn frame_size(text: Vec2, tier: u8) -> (Vec2, Vec2) {
    let pad = Vec2::new(16.0, 6.0) + Vec2::splat(2.0 * tier.min(4) as f32);
    let edge = if tier == 0 { 0.0 } else { 3.0 + tier.min(4) as f32 };
    let inner = text + pad * 2.0;
    (inner + Vec2::splat(edge * 2.0), inner)
}

#[derive(Component)]
struct RankBox;

#[derive(Component)]
struct RankText;

fn same_target(a: &bevy::camera::RenderTarget, b: &bevy::camera::RenderTarget) -> bool {
    use bevy::camera::RenderTarget as T;
    match (a, b) {
        (T::Image(x), T::Image(y)) => x.handle.id() == y.handle.id(),
        (T::Window(_), T::Window(_)) => true,
        _ => false,
    }
}

pub fn forced_pairs() -> bool {
    std::env::var_os("IDLEBOT_LIVE_PAIR").is_some()
}

pub fn local_items(text: &str) -> String {
    lv::named_items(text, |i| crate::net::forge::item_label(i).to_string())
}

pub fn rank_lines(active: &[(String, u32, u64, u64)], with_gifts: bool) -> Vec<String> {
    let kinds: &[u8] = if with_gifts { &[lv::RANK_LEVEL, lv::RANK_TIME, lv::RANK_GIFTS] } else { &[lv::RANK_LEVEL, lv::RANK_TIME] };
    kinds
        .iter()
        .filter_map(|k| {
            let values = active.iter().map(|(n, level, online, gifts)| (n.clone(), match *k {
                lv::RANK_TIME => *online,
                lv::RANK_GIFTS => *gifts,
                _ => u64::from(*level),
            }));
            lv::rank_line(*k, &lv::top(values.collect(), lv::RANK_SHOWN))
        })
        .collect()
}

#[derive(Resource)]
pub struct Director {
    pub shot: Shot,
    pub closes: u8,
    pub until: f64,
    pub shown: HashMap<String, u64>,
    pub look: Option<Vec2>,
    pub zoom: f32,
    pub asked_done: Option<u64>,
    pub asked: bool,
    pub gift_until: f64,
    pub asker: Option<String>,
    pub moment_at: Option<f64>,
    pub planned: Option<(Shot, u8)>,
    pub preload: Option<Vec2>,
    pub wide_turn: usize,
    pub wide_anchor: Option<Vec2>,
    pub started: f64,
    pub since_pair: u8,
    pub panes: Option<[Vec2; 2]>,
    pub reach: f32,
    pub fade_at: Option<f64>,
    pub giver: Option<(String, f64)>,
    pub duel_shown: Option<u64>,
    pub duel_pair: bool,
}

impl Default for Director {
    fn default() -> Self {
        Self {
            shot: Shot::Wide,
            closes: 0,
            until: 0.0,
            shown: HashMap::new(),
            look: None,
            zoom: WIDE_MAX,
            asked_done: None,
            asked: false,
            gift_until: 0.0,
            asker: None,
            moment_at: None,
            planned: None,
            preload: None,
            wide_turn: 0,
            wide_anchor: None,
            started: 0.0,
            since_pair: PAIR_EVERY,
            panes: None,
            reach: 0.0,
            fade_at: None,
            giver: None,
            duel_shown: None,
            duel_pair: false,
        }
    }
}

impl Director {
    fn spotlight(&mut self, address: String, now: f64, now_s: u64, secs: f64) {
        self.shot = Shot::Close(address.clone());
        self.shown.insert(address, now_s);
        self.until = now + secs;
        self.started = now;
        self.since_pair = self.since_pair.saturating_add(1);
        self.duel_pair = false;
        self.asked = true;
        self.closes = 0;
        self.asker = None;
        self.planned = None;
        self.preload = None;
    }

    fn pair_up(&mut self, a: String, b: String, now: f64, now_s: u64, secs: f64, held: bool) {
        self.shown.insert(a.clone(), now_s);
        self.shown.insert(b.clone(), now_s);
        self.cut(Shot::Pair(a, b), self.closes, now + secs);
        self.started = now;
        self.asked = held;
    }

    fn cut(&mut self, shot: Shot, closes: u8, until: f64) {
        if shot == Shot::Wide {
            self.wide_turn = self.wide_turn.wrapping_add(1);
            self.wide_anchor = None;
        }
        self.since_pair = if matches!(shot, Shot::Pair(..)) { 0 } else { self.since_pair.saturating_add(1) };
        self.duel_pair = false;
        self.shot = shot;
        self.closes = closes;
        self.until = until;
        self.asked = false;
        self.asker = None;
        self.planned = None;
        self.preload = None;
    }
}

pub const REQUEST_SHOT_SECS: f64 = 8.0;

pub fn card_title(nick: &str, requested: bool) -> String {
    if requested { format!("Pedido de {nick}") } else { nick.to_string() }
}

pub fn plan_valid(planned: &Shot, present: impl Fn(&str) -> bool) -> bool {
    match planned {
        Shot::Wide => true,
        Shot::Close(a) => present(a),
        Shot::Pair(a, b) => present(a) && present(b),
    }
}

#[derive(Component)]
struct CountText;

#[derive(Component)]
struct CloseCard;

#[derive(Component)]
struct CloseName;

#[derive(Component)]
struct CloseLine;

#[derive(Component)]
struct CloseGoal;

#[derive(Component)]
struct FeedLine(usize);

#[derive(Component)]
struct FeedColumn;

#[derive(Component)]
struct HelpStrip;

#[derive(Component)]
struct TopRow;

#[derive(Component)]
struct FeedWords;

#[derive(Component)]
struct TipRow;

#[derive(Component)]
struct BridgeText;

#[derive(Component)]
struct PaneCam;

#[derive(Component)]
struct UiCam;

#[derive(Component)]
struct FadeVeil;

#[derive(Component)]
struct PairDivider;

#[derive(Component)]
struct PairLabel(usize);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub feed_lines: usize,
    pub feed_width: f32,
    pub card_bottom: f32,
    pub help_size: f32,
    pub left: f32,
    pub top: f32,
    pub tip_top: f32,
    pub tip_width: f32,
    pub feed_top: f32,
    pub feed_left: bool,
    pub banner_top: f32,
    pub clear_top: f32,
    pub clear_bottom: f32,
}

pub const TOAST_SECS: f64 = 4.0;
pub const TOAST_ROW: f32 = 34.0;
pub const CLOSE_GLIDE: f32 = 9.0;
pub const CARD_GAP: f32 = 10.0;

pub fn lift(height: f32, f: &Fit, zoom: f32) -> f32 {
    (height / 2.0 - (f.clear_top + f.clear_bottom) / 2.0) / zoom.max(1.0)
}

pub fn fresh_lines<'a>(feed: &'a [(u64, String, String)], born: &HashMap<u64, f64>, now: f64, cap: usize) -> Vec<&'a (u64, String, String)> {
    feed.iter().filter(|f| toast_worthy(&f.2) && born.get(&f.0).is_some_and(|at| now < at + TOAST_SECS)).take(cap).collect()
}

pub fn toast_worthy(text: &str) -> bool {
    let bannered = [lv::CHEER_LIKE, lv::CHEER_GIFT, lv::CHEER_FOLLOW, lv::CHEER_SHARE, lv::EVENT_BACK, lv::EVENT_JOIN].map(lv::cheer_text);
    !bannered.contains(&text) && text != "foi descansar"
}

pub fn banner_bottom(card_bottom: f32, card_height: Option<f32>) -> f32 {
    card_bottom + card_height.map_or(0.0, |h| h + CARD_GAP)
}

pub const SAFE_TOP: f32 = 0.13;
pub const SAFE_BOTTOM: f32 = 0.31;
pub const SAFE_LEFT: f32 = 0.04;
pub const SAFE_RIGHT: f32 = 0.16;
pub const BANNER_AT: f32 = 0.515;

pub fn fit(width: f32, height: f32) -> Fit {
    if width < height {
        let left = (width * SAFE_LEFT).max(12.0);
        let top = height * SAFE_TOP;
        let usable = width * (1.0 - SAFE_LEFT - SAFE_RIGHT);
        Fit {
            feed_lines: 2,
            feed_width: usable.min(420.0),
            card_bottom: height * SAFE_BOTTOM,
            help_size: theme::FONT_BODY,
            left,
            top,
            tip_top: top + 46.0,
            tip_width: usable,
            feed_top: top + 84.0,
            feed_left: true,
            banner_top: height * BANNER_AT,
            clear_top: top + 84.0 + 2.0 * TOAST_ROW + 10.0,
            clear_bottom: height * (1.0 - SAFE_BOTTOM) - 75.0 - CARD_GAP - 85.0,
        }
    } else {
        Fit {
            feed_lines: FEED_SHOWN,
            feed_width: (width * 0.3).clamp(260.0, 380.0),
            card_bottom: 76.0,
            help_size: theme::FONT_TITLE,
            left: 20.0,
            top: 18.0,
            tip_top: height - 60.0,
            tip_width: width * 0.9,
            feed_top: 70.0,
            feed_left: false,
            banner_top: height * 0.16,
            clear_top: 60.0,
            clear_bottom: height - 80.0,
        }
    }
}

pub struct StreamPlugin;

impl Plugin for StreamPlugin {
    fn build(&self, app: &mut App) {
        if !on() {
            return;
        }
        admin::register(app);
        cheers::register(app);
        app.init_resource::<Roster>()
            .init_resource::<Toasts>()
            .init_resource::<Director>()
            .add_systems(Startup, spawn_overlay)
            .add_systems(Update, (read_roster, direct, steer_zoom.after(direct), aim_world.after(direct), size_names.after(steer_zoom), draw_overlay, draw_toasts, pair_cameras.after(direct), draw_pair.after(direct), stack_banner, fit_overlay, show_bridge, hide_camera, stand_up, rotate_ranks, fireworks, dress_names));
    }
}

fn read_roster(time: Res<Time>, net: Res<crate::net::plugin::Net>, mut roster: ResMut<Roster>, mut next: Local<f64>) {
    let now = time.elapsed_secs_f64();
    if now < *next {
        return;
    }
    *next = now + 0.5;
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    let faces: Vec<Face> = conn
        .db
        .live_viewer()
        .iter()
        .filter(|v| v.active)
        .map(|v| Face {
            level: conn.db.player().address().find(&v.address).map_or(1, |p| p.level),
            mind: conn.db.bot_mind().address().find(&v.address).map(|r| lm::Mind { purpose: r.purpose, target: r.target, progress: r.progress, state: r.state, since_ms: r.since_ms, social_ms: r.social_ms }),
            address: v.address,
            nick: v.nickname,
            order: v.order,
            arg: v.order_arg,
            until: v.order_until,
            joined_at: v.joined_at,
            said_ms: v.last_said_ms,
        })
        .collect();
    let mut feed: Vec<(u64, String, String)> = conn.db.live_feed().iter().map(|f| (f.feed_id, f.nickname, local_items(&f.text))).collect();
    feed.sort_by_key(|f| std::cmp::Reverse(f.0));
    feed.truncate(FEED_SHOWN);
    roster.live = conn.db.live_show().iter().any(|s| s.on);
    let now_s = crate::time_ext::now_unix_secs();
    let scored: Vec<(String, u32, u64, u64)> = faces
        .iter()
        .map(|f| {
            let s = conn.db.live_score().address().find(&f.address);
            (f.nick.clone(), f.level, s.as_ref().map_or(0, |s| lv::online_now(s.online_secs, s.since, now_s)), s.map_or(0, |s| s.gifts))
        })
        .collect();
    let gifts: HashMap<String, u64> = faces.iter().filter_map(|f| conn.db.live_score().address().find(&f.address).map(|s| (f.address.clone(), s.gifts))).collect();
    if roster.gifts != gifts {
        roster.gifts = gifts;
    }
    let mut ranks = rank_lines(&scored, admin::wide());
    if !admin::wide() {
        use crate::net::gen::live_goal_table::LiveGoalTableAccess;
        if let Some(g) = conn.db.live_goal().id().find(&0) {
            let left = g.reward_until_ms.saturating_sub(crate::time_ext::now_unix_ms());
            ranks.push(show::goal_line(g.kind, g.progress, g.target, left));
        }
    }
    if roster.ranks != ranks {
        roster.ranks = ranks;
    }
    let mut requests: Vec<(u64, String)> = conn.db.live_camera().iter().map(|c| (c.seq, c.address)).collect();
    requests.sort_by_key(|r| r.0);
    if roster.requests != requests {
        roster.requests = requests;
    }
    let now_ms = crate::time_ext::now_unix_ms();
    let mut duels: Vec<(String, String, u64, u64)> = conn.db.live_duel().iter().filter(|d| d.winner.is_empty() && d.until_ms > now_ms).map(|d| (d.a, d.b, d.started_ms, d.until_ms)).collect();
    duels.sort_by_key(|d| d.2);
    if roster.duels != duels {
        roster.duels = duels;
    }
    let rally = conn.db.live_rally().iter().filter(|r| r.until_ms > now_ms).max_by_key(|r| r.started_ms).map(|r| (r.x, r.y, r.until_ms));
    if roster.rally != rally {
        roster.rally = rally;
    }
    if roster.faces != faces {
        roster.faces = faces;
    }
    if roster.feed != feed {
        roster.feed = feed;
    }
}

#[allow(clippy::too_many_arguments)]
fn direct(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    roster: Res<Roster>,
    windows: Query<&Window>,
    bodies: Query<(&RemotePlayerMarker, &Transform)>,
    mut director: ResMut<Director>,
    mut cheers: ResMut<cheers::Cheers>,
) {
    let now = time.elapsed_secs_f64();
    let now_s = crate::time_ext::now_unix_secs();
    let now_ms = crate::time_ext::now_unix_ms();
    let spots: HashMap<&str, Vec2> = bodies.iter().map(|(m, t)| (m.0.as_str(), t.translation.xy())).collect();
    if now >= director.gift_until {
        if let Some(a) = cheers::next_gift(&mut cheers.gifts, |a| spots.contains_key(a)) {
            director.giver = Some((a.clone(), now));
            director.spotlight(a, now, now_s, cheers::GIFT_SHOT_SECS);
            director.gift_until = director.until;
        }
    }
    let duel_on = |shot: &Shot| roster.duels.iter().any(|d| d.3 > now_ms && shot.has(&d.0) && shot.has(&d.1));
    let is_lost = |d: &Director| shot_lost(&d.shot, &spots) || (d.duel_pair && !duel_on(&d.shot));
    let free = |d: &Director| !d.asked || now >= d.until || is_lost(d);
    if free(&director) && now >= director.gift_until {
        let last = director.moment_at;
        if let Some(a) = cheers::next_moment(&mut cheers.moments, last, now, |a| spots.contains_key(a)) {
            if let Some(at) = spots.get(a.as_str()) {
                crate::particles::request(crate::particles::effects::Effect::LevelUp, *at, None);
            }
            director.spotlight(a, now, now_s, cheers::MOMENT_SHOT_SECS);
            director.moment_at = Some(now);
        }
    }
    let duel = roster.duels.iter().find(|d| d.3 > now_ms && director.duel_shown != Some(d.2)).cloned();
    if let (true, Some((a, b, started, until))) = (free(&director) && now >= director.gift_until, duel) {
        let cue = PairCue { duel: Some((a, b)), ..default() };
        if let Some((a, b)) = pick_pair(&cue, &spots) {
            director.pair_up(a, b, now, now_s, duel_secs(until, now_ms), true);
            director.duel_pair = true;
            director.duel_shown = Some(started);
        }
    }
    let seen: Vec<&Face> = roster.faces.iter().filter(|f| spots.contains_key(f.address.as_str())).collect();
    let done = *director.asked_done.get_or_insert_with(|| roster.requests.last().map_or(0, |r| r.0));
    let present = |a: &str| spots.contains_key(a);
    let (upto, ask) = next_request(&roster.requests, done, present);
    if let (true, Some(a)) = (free(&director), ask) {
        let (after, second) = next_request(&roster.requests, upto, present);
        let cue = PairCue { asks: second.map(|b| vec![a.to_string(), b.to_string()]).unwrap_or_default(), ..default() };
        match pair_allowed(director.since_pair).then(|| pick_pair(&cue, &spots)).flatten() {
            Some((x, y)) => {
                director.pair_up(x, y, now, now_s, REQUEST_SHOT_SECS, true);
                director.asked_done = Some(after);
            }
            None => {
                director.spotlight(a.to_string(), now, now_s, REQUEST_SHOT_SECS);
                director.asked_done = Some(upto);
            }
        }
        director.asker = Some(a.to_string());
    } else if free(&director) && upto > done {
        director.asked_done = Some(upto);
    }
    if forced_pairs() && !matches!(director.shot, Shot::Pair(..)) {
        let apart = seen.iter().enumerate().flat_map(|(i, x)| seen[i + 1..].iter().map(move |y| (x, y))).find(|(x, y)| {
            let d = spots[x.address.as_str()].distance(spots[y.address.as_str()]);
            (60.0..200.0).contains(&d)
        });
        if let Some((x, y)) = apart {
            director.pair_up(x.address.clone(), y.address.clone(), now, now_s, 10.0, true);
        }
    }
    let face_of = |a: &str| roster.faces.iter().find(|f| f.address == a);
    let lost = is_lost(&director);
    let held = director.asked && now < director.until;
    let newbie = newcomer_cut(&director.shot, held, director.started, now, &seen, &director.shown, now_s);
    if held && !lost {
    } else if keys.just_pressed(KeyCode::PageUp) {
        director.cut(Shot::Wide, 0, now + WIDE_SECS);
        director.started = now;
    } else if let Some(a) = newbie {
        director.shown.insert(a.clone(), now_s);
        let shot = Shot::Close(a);
        let secs = shot_secs(&shot, None, now_s);
        director.cut(shot, 0, now + secs);
        director.started = now;
    } else if now >= director.until || lost || keys.just_pressed(KeyCode::PageDown) {
        let planned = director.planned.take().filter(|(s, _)| plan_valid(s, |a| spots.contains_key(a)));
        let (shot, closes) = planned.unwrap_or_else(|| next_shot(&director.shot, director.closes, &seen, &director.shown, now_s));
        let shot = match shot {
            Shot::Close(c) if pair_allowed(director.since_pair) || forced_pairs() => {
                let cue = PairCue {
                    social: seen.iter().filter(|f| f.mind.is_some_and(|m| m.state == lm::STATE_SOCIAL)).map(|f| f.address.clone()).collect(),
                    giver: director.giver.as_ref().filter(|(_, at)| now - at < GIVER_SECS).map(|(g, _)| g.clone()).or_else(|| forced_pairs().then(|| c.clone())),
                    crowd: seen.iter().map(|f| f.address.clone()).collect(),
                    ..default()
                };
                pick_pair(&cue, &spots).map(|(a, b)| Shot::Pair(a, b)).unwrap_or(Shot::Close(c))
            }
            s => s,
        };
        match &shot {
            Shot::Close(a) => {
                director.shown.insert(a.clone(), now_s);
            }
            Shot::Pair(a, b) => {
                director.shown.insert(a.clone(), now_s);
                director.shown.insert(b.clone(), now_s);
            }
            Shot::Wide => {}
        }
        let secs = shot_secs(&shot, match &shot {
            Shot::Close(a) => face_of(a),
            _ => None,
        }, now_s);
        director.cut(shot, closes, now + secs);
        director.started = now;
    }
    let points: Vec<Vec2> = seen.iter().filter_map(|f| spots.get(f.address.as_str()).copied()).collect();
    let rally = roster.rally.filter(|r| r.2 > now_ms).map(|r| crate::floating_origin::server_to_local(r.0, r.1));
    if preload_due(director.until, now) {
        if director.planned.is_none() {
            let plan = next_shot(&director.shot, director.closes, &seen, &director.shown, now_s);
            director.planned = Some(plan);
        }
        director.preload = match &director.planned {
            Some((Shot::Close(a), _)) => spots.get(a.as_str()).copied(),
            Some((Shot::Pair(a, b), _)) => middle(&[a, b].iter().filter_map(|x| spots.get(x.as_str()).copied()).collect::<Vec<_>>()),
            Some((Shot::Wide, _)) => rally.or_else(|| {
                let gs = groups(&points, WIDE_GROUPS);
                pick_group(&gs, director.wide_turn.wrapping_add(1), None).and_then(|i| middle(&gs[i]))
            }),
            None => None,
        };
    }
    let screen = windows.single().map(|w| Vec2::new(w.width(), w.height())).unwrap_or(Vec2::new(1600.0, 900.0));
    let f = fit(screen.x, screen.y);
    let clear = Vec2::new(screen.x, (f.clear_bottom - f.clear_top).max(screen.y * 0.3));
    let lifted = |(p, z): (Vec2, f32)| (p - Vec2::new(0.0, lift(screen.y, &f, z)), z, None, 0.0);
    let goal: Option<(Vec2, f32, Option<[Vec2; 2]>, f32)> = match director.shot.clone() {
        Shot::Close(a) => spots.get(a.as_str()).map(|p| lifted((*p, CLOSE_ZOOM))),
        Shot::Wide => match rally.and_then(|r| rally_frame(r, &points, clear)) {
            Some(framed) => Some(lifted(framed)),
            None => {
                let gs = groups(&points, WIDE_GROUPS);
                let pick = pick_group(&gs, director.wide_turn, director.wide_anchor);
                director.wide_anchor = pick.and_then(|i| middle(&gs[i]));
                pick.and_then(|i| wide_frame(&gs[i], clear)).map(lifted)
            }
        },
        Shot::Pair(a, b) => match (spots.get(a.as_str()).copied(), spots.get(b.as_str()).copied()) {
            (Some(p), Some(q)) if pair_view(p, q) == PairView::Split => {
                let l = pair_panes(screen.x, screen.y, f.clear_top, f.clear_bottom, SAFE_LEFT, SAFE_RIGHT);
                let looks = [pane_look(p, l.focus[0], l.rects[0], PAIR_ZOOM), pane_look(q, l.focus[1], l.rects[1], PAIR_ZOOM)];
                Some(((p + q) / 2.0, PAIR_ZOOM, Some(looks), pair_reach(p, q, l.rects[0].size(), PAIR_ZOOM)))
            }
            (Some(p), Some(q)) => wide_frame(&[p, q], clear).map(lifted),
            _ => None,
        },
    };
    let dt = time.delta_secs();
    if let Some((look, zoom, panes, reach)) = goal {
        let to = panes.map_or(look, |p| p[0]);
        let from = director.panes.map(|p| p[0]).or(director.look);
        let settled = director.fade_at.is_none_or(|t| now - t >= FADE_SECS);
        let jump = from.is_some_and(|at| at.distance(to) > CUT_DISTANCE || panes.is_some() != director.panes.is_some());
        if settled && jump {
            director.fade_at = Some(now);
        }
        if !fade_hold(director.fade_at, now) {
            let rate = if director.shot.is_close() { CLOSE_GLIDE } else { GLIDE_RATE };
            director.look = Some(director.look.map_or(look, |l| glide_look_at(l, look, dt, rate)));
            director.panes = match (director.panes, panes) {
                (Some(o), Some(p)) => Some([glide_look_at(o[0], p[0], dt, CLOSE_GLIDE), glide_look_at(o[1], p[1], dt, CLOSE_GLIDE)]),
                (_, p) => p,
            };
            director.zoom = zoom;
            director.reach = reach;
        }
    } else {
        director.look = None;
        director.panes = None;
        director.reach = 0.0;
    }
    if director.fade_at.is_some_and(|t| now - t >= FADE_SECS) {
        director.fade_at = None;
    }
}

fn aim_world(director: Res<Director>, body: Query<&Transform, With<crate::plugins::player::PhysicsBody>>, mut view: ResMut<crate::player::PlayerTransform>) {
    let tile = |l: Vec2| {
        let (x, y) = crate::floating_origin::local_to_server(l);
        idlecore_core::grid::global_to_tile(x, y)
    };
    let ear = director.look.map(tile);
    crate::audio::set_ear(ear);
    crate::net::region::set_focus(director.preload.map(tile).or(ear));
    let Some(at) = director.look.map(|l| l.extend(0.0)).or_else(|| body.single().ok().map(|t| t.translation)) else { return };
    if view.translation != at {
        view.translation = at;
    }
}

fn stack_banner(
    windows: Query<&Window>,
    card: Query<(&ComputedNode, &Visibility), With<CloseCard>>,
    mut banner: Query<&mut Node, With<cheers::BannerRow>>,
) {
    let Ok(w) = windows.single() else { return };
    let f = fit(w.width(), w.height());
    let shown = card.single().ok().filter(|(_, v)| **v != Visibility::Hidden).map(|(c, _)| c.size().y * c.inverse_scale_factor());
    let bottom = Val::Px(banner_bottom(f.card_bottom, shown));
    for mut n in &mut banner {
        if n.bottom != bottom || n.top != Val::Auto {
            n.bottom = bottom;
            n.top = Val::Auto;
        }
    }
}

#[derive(Resource, Default)]
struct Toasts {
    born: HashMap<u64, f64>,
    primed: bool,
}

#[allow(clippy::type_complexity)]
fn draw_toasts(
    time: Res<Time>,
    roster: Res<Roster>,
    windows: Query<&Window>,
    mut toasts: ResMut<Toasts>,
    mut feed: Query<(&FeedLine, &Children, &mut Visibility)>,
    mut feed_text: Query<&mut Text, (Without<CountText>, Without<CloseName>, Without<CloseLine>)>,
) {
    let now = time.elapsed_secs_f64();
    let start = if toasts.primed { now } else { now - TOAST_SECS };
    for (id, _, _) in &roster.feed {
        toasts.born.entry(*id).or_insert(start);
    }
    toasts.primed = toasts.primed || !roster.feed.is_empty();
    toasts.born.retain(|_, at| now < *at + TOAST_SECS * 4.0);
    let cap = windows.single().map(|w| fit(w.width(), w.height()).feed_lines).unwrap_or(FEED_SHOWN);
    let lines = fresh_lines(&roster.feed, &toasts.born, now, cap);
    for (slot, children, mut vis) in &mut feed {
        let entry = lines.get(slot.0);
        vis.set_if_neq(if entry.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let (Some((_, nick, text)), Some(child)) = (entry, children.first()) {
            if let Ok(mut t) = feed_text.get_mut(*child) {
                t.set_if_neq(Text(feed_line(nick, text)));
            }
        }
    }
}

fn size_names(
    zoom: Res<crate::plugins::camera::CameraZoom>,
    director: Res<Director>,
    roster: Res<Roster>,
    owners: Query<&RemotePlayerMarker>,
    mut names: Query<(&ChildOf, &mut Transform, &mut Visibility), With<crate::net::plugin::Nameplate>>,
) {
    let s = crate::net::plugin::live_name_scale(zoom.scale);
    let now_ms = crate::time_ext::now_unix_ms();
    let said: HashMap<&str, u64> = roster.faces.iter().map(|f| (f.address.as_str(), f.said_ms)).collect();
    for (parent, mut t, mut vis) in &mut names {
        if (t.scale.x - s).abs() > 1e-4 {
            t.scale = Vec3::splat(s);
        }
        let shown = owners.get(parent.parent()).is_ok_and(|m| name_shown(&director.shot, &m.0, said.get(m.0.as_str()).copied(), now_ms));
        vis.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    }
}

#[allow(clippy::type_complexity)]
fn dress_names(
    mut commands: Commands,
    roster: Res<Roster>,
    owners: Query<(&RemotePlayerMarker, Option<&Children>)>,
    mut names: Query<(&ChildOf, &mut Text2d, &mut TextColor, &bevy::text::TextLayoutInfo, &Transform, &Visibility), With<crate::net::plugin::Nameplate>>,
    mut frames: Query<(&NameFrame, &mut Sprite, &mut Transform, &mut Visibility), Without<crate::net::plugin::Nameplate>>,
) {
    for (parent, mut text, mut ink, info, place, shown) in &mut names {
        let Ok((owner, kids)) = owners.get(parent.parent()) else { continue };
        let Some(face) = roster.faces.iter().find(|f| f.address == owner.0) else { continue };
        let gifts = roster.gifts.get(&owner.0).copied().unwrap_or(0);
        let tier = lv::badge(face.level, gifts);
        let want = lv::badged_name(&face.nick, face.level, gifts);
        if text.0 != want {
            text.0 = want;
        }
        let (r, g, b) = BADGE_INK[tier as usize];
        ink.set_if_neq(TextColor(Color::srgb(r, g, b)));
        if info.size.x <= 0.0 {
            continue;
        }
        let (outer, inner) = frame_size(info.size, tier);
        let (er, eg, eb, ea) = BADGE_EDGE[tier as usize];
        let edge = Color::srgba(er, eg, eb, ea);
        let plate = Color::srgba(0.05, 0.06, 0.1, 0.78);
        let scale = place.scale.x;
        let laid: Vec<(Vec3, Vec2, Color)> = frame_parts(outer, inner)
            .iter()
            .enumerate()
            .map(|(i, (c, sz))| ((place.translation.xy() + *c * scale).extend(place.translation.z - 0.05), *sz * scale, if i == 0 { plate } else { edge }))
            .collect();
        let mut have = 0;
        for kid in kids.into_iter().flatten() {
            let Ok((f, mut sprite, mut t, mut vis)) = frames.get_mut(*kid) else { continue };
            let Some((at, size, color)) = laid.get(f.0 as usize).copied() else { continue };
            if sprite.custom_size != Some(size) {
                sprite.custom_size = Some(size);
            }
            if sprite.color != color {
                sprite.color = color;
            }
            if t.translation != at {
                t.translation = at;
            }
            vis.set_if_neq(*shown);
            have += 1;
        }
        if have == 0 {
            commands.entity(parent.parent()).with_children(|c| {
                for (i, (at, size, color)) in laid.iter().enumerate() {
                    c.spawn((NameFrame(i as u8), Sprite { color: *color, custom_size: Some(*size), ..default() }, Transform::from_translation(*at), *shown));
                }
            });
        }
    }
}

pub fn frame_parts(outer: Vec2, inner: Vec2) -> [(Vec2, Vec2); 5] {
    let t = ((outer - inner) * 0.5).max(Vec2::ZERO);
    let (hx, hy) = (inner.x * 0.5 + t.x * 0.5, inner.y * 0.5 + t.y * 0.5);
    [
        (Vec2::ZERO, inner),
        (Vec2::new(0.0, hy), Vec2::new(outer.x, t.y)),
        (Vec2::new(0.0, -hy), Vec2::new(outer.x, t.y)),
        (Vec2::new(-hx, 0.0), Vec2::new(t.x, inner.y)),
        (Vec2::new(hx, 0.0), Vec2::new(t.x, inner.y)),
    ]
}

fn steer_zoom(time: Res<Time>, director: Res<Director>, mut zoom: ResMut<crate::plugins::camera::CameraZoom>) {
    let want = if director.look.is_some() { director.zoom } else { CLOSE_ZOOM * 0.8 };
    let next = glide_zoom(zoom.scale, want, time.delta_secs());
    if (next - zoom.scale).abs() > 1e-4 {
        zoom.scale = next;
    }
}

fn pill(text: &str, bg: Color) -> impl Bundle {
    (
        Node { padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_2)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_LG)), ..default() },
        BackgroundColor(bg),
        children![theme::text(text.to_string(), theme::FONT_TITLE, theme::TEXT_ON_ACCENT)],
    )
}

fn panel_paint() -> impl Bundle {
    (BackgroundColor(Color::srgba(0.07, 0.05, 0.04, 0.82)), BorderColor::all(theme::GOLD.with_alpha(0.55)))
}

fn spawn_overlay(mut commands: Commands) {
    let box_node = |n: Node| Node { padding: UiRect::axes(Val::Px(theme::SPACE_5), Val::Px(theme::SPACE_3)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)), ..n };
    commands
        .spawn((Name::new("live-overlay"), Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, GlobalZIndex(500), Pickable::IGNORE))
        .with_children(|root| {
            root.spawn((FadeVeil, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::BLACK.with_alpha(0.0)), Pickable::IGNORE));
            root.spawn((PairDivider, Node { position_type: PositionType::Absolute, ..default() }, BackgroundColor(theme::GOLD.with_alpha(0.9)), Visibility::Hidden, Pickable::IGNORE));
            for i in 0..2 {
                root.spawn((PairLabel(i), box_node(Node { position_type: PositionType::Absolute, padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_1)), ..default() }), panel_paint(), Visibility::Hidden))
                    .with_child(theme::text("", theme::FONT_HEADING, theme::TEXT_GOLD));
            }
            root.spawn((TopRow, Node { position_type: PositionType::Absolute, left: Val::Px(20.0), top: Val::Px(18.0), column_gap: Val::Px(theme::SPACE_4), align_items: AlignItems::Center, ..default() })).with_children(|top| {
                top.spawn(pill("● AO VIVO", LIVE_RED));
                top.spawn((box_node(Node::default()), panel_paint())).with_child((CountText, theme::text("", theme::FONT_TITLE, theme::TEXT_TITLE)));
                top.spawn((BridgeText, box_node(Node::default()), panel_paint(), Visibility::Hidden)).with_child(theme::text("", theme::FONT_HEADING, theme::TEXT_BODY));
            });
            root.spawn((CloseCard, box_node(Node { position_type: PositionType::Absolute, left: Val::Px(20.0), bottom: Val::Px(76.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_1), ..default() }), panel_paint(), Visibility::Hidden))
                .with_children(|card| {
                    card.spawn((CloseName, theme::text("", theme::FONT_DISPLAY, theme::TEXT_GOLD)));
                    card.spawn((CloseLine, theme::text("", theme::FONT_TITLE, theme::TEXT_BODY)));
                    card.spawn((CloseGoal, theme::text("", theme::FONT_BODY, theme::TEXT_GOLD)));
                });
            root.spawn((FeedColumn, Node { position_type: PositionType::Absolute, right: Val::Px(20.0), top: Val::Px(70.0), width: Val::Px(380.0), flex_direction: FlexDirection::Column, align_items: AlignItems::FlexStart, row_gap: Val::Px(theme::SPACE_1), ..default() })).with_children(|col| {
                for i in 0..FEED_SHOWN {
                    col.spawn((FeedLine(i), box_node(Node { padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_1)), ..default() }), panel_paint(), Visibility::Hidden)).with_child((FeedWords, theme::text("", theme::FONT_HEADING, theme::TEXT_BODY)));
                }
            });
            root.spawn((TipRow, Node { position_type: PositionType::Absolute, left: Val::Px(20.0), top: Val::Px(840.0), justify_content: JustifyContent::FlexStart, ..default() }))
                .with_children(|row| {
                    row.spawn((cheers::TipBox, box_node(Node { padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_2)), ..default() }), panel_paint(), children![(HelpStrip, cheers::TipText, theme::text(lv::HELP, theme::FONT_TITLE, theme::TEXT_TITLE))]));
                    row.spawn((RankBox, box_node(Node { padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_2)), ..default() }), panel_paint(), Visibility::Hidden, children![(RankText, theme::text("", theme::FONT_BODY, theme::TEXT_GOLD))]));
                });
        });
}

pub const LABEL_ROW: f32 = 34.0;

pub fn label_spots(p: &Panes, f: &Fit) -> [Vec2; 2] {
    if p.tall {
        [Vec2::new(f.left, p.divider.min.y - LABEL_ROW - 4.0), Vec2::new(f.left, p.divider.max.y + 6.0)]
    } else {
        let top = f.top + 124.0;
        [Vec2::new(p.rects[0].min.x + f.left, top), Vec2::new(p.rects[1].min.x + f.left, top)]
    }
}

#[allow(clippy::type_complexity)]
fn pair_cameras(
    mut commands: Commands,
    director: Res<Director>,
    zoom: Res<crate::plugins::camera::CameraZoom>,
    windows: Query<&Window>,
    mut main: Query<(Entity, &mut Camera, &bevy::camera::RenderTarget), (With<crate::plugins::camera::MainCam>, Without<PaneCam>, Without<UiCam>)>,
    mut panes: Query<(Entity, &mut Camera, &mut Transform, &mut Projection, &mut bevy::camera::RenderTarget), (With<PaneCam>, Without<crate::plugins::camera::MainCam>, Without<UiCam>)>,
    mut ui: Query<(Entity, &mut bevy::camera::RenderTarget), (With<UiCam>, Without<PaneCam>, Without<crate::plugins::camera::MainCam>)>,
) {
    let Ok((main_e, mut cam, target)) = main.single_mut() else { return };
    let target = target.clone();
    let (Some(looks), Ok(w)) = (director.panes, windows.single()) else {
        if cam.viewport.is_some() {
            cam.viewport = None;
        }
        for (e, ..) in &panes {
            commands.entity(e).despawn();
        }
        for (e, _) in &ui {
            commands.entity(e).despawn();
            commands.entity(main_e).insert(IsDefaultUiCamera);
        }
        return;
    };
    if ui.is_empty() {
        commands.entity(main_e).remove::<IsDefaultUiCamera>();
        commands.spawn((Name::new("live-ui-camera"), UiCam, Camera2d, Camera { order: 2, clear_color: ClearColorConfig::None, ..default() }, target.clone(), IsDefaultUiCamera, bevy::camera::visibility::RenderLayers::layer(30)));
        return;
    }
    for (_, mut t) in &mut ui {
        if !same_target(&t, &target) {
            *t = target.clone();
        }
    }
    let f = fit(w.width(), w.height());
    let layout = pair_panes(w.width(), w.height(), f.clear_top, f.clear_bottom, SAFE_LEFT, SAFE_RIGHT);
    let window_px = UVec2::new(w.physical_width(), w.physical_height());
    let view = |r: Rect| {
        let (physical_position, physical_size) = pane_px(r, w.scale_factor(), window_px);
        bevy::camera::Viewport { physical_position, physical_size, ..default() }
    };
    let same = |a: &Option<bevy::camera::Viewport>, b: &bevy::camera::Viewport| a.as_ref().is_some_and(|v| v.physical_position == b.physical_position && v.physical_size == b.physical_size);
    let (va, vb) = (view(layout.rects[0]), view(layout.rects[1]));
    if !same(&cam.viewport, &va) {
        cam.viewport = Some(va);
    }
    let scale = 1.0 / zoom.scale.max(1e-6);
    let at = looks[1].extend(1000.0);
    if let Some((_, mut c, mut t, mut p, mut aim)) = panes.iter_mut().next() {
        if !same_target(&aim, &target) {
            *aim = target.clone();
        }
        if !same(&c.viewport, &vb) {
            c.viewport = Some(vb);
        }
        if t.translation != at {
            t.translation = at;
        }
        if let Projection::Orthographic(o) = p.as_mut() {
            if o.scale != scale {
                o.scale = scale;
            }
        }
    } else {
        commands.spawn((
            Name::new("pane-camera"),
            PaneCam,
            Camera2d,
            Camera { order: 1, viewport: Some(vb), clear_color: ClearColorConfig::None, ..default() },
            target,
            Transform::from_translation(at),
            Projection::Orthographic(OrthographicProjection { scale, near: -350_000.0, far: 350_000.0, ..OrthographicProjection::default_2d() }),
        ));
    }
}

#[allow(clippy::type_complexity)]
fn draw_pair(
    time: Res<Time>,
    director: Res<Director>,
    roster: Res<Roster>,
    windows: Query<&Window>,
    mut veil: Query<&mut BackgroundColor, With<FadeVeil>>,
    mut divider: Query<(&mut Node, &mut Visibility), (With<PairDivider>, Without<PairLabel>)>,
    mut labels: Query<(&PairLabel, &mut Node, &mut Visibility, &Children), Without<PairDivider>>,
    mut texts: Query<&mut Text>,
) {
    let now = time.elapsed_secs_f64();
    let dark = director.fade_at.map_or(0.0, |t| fade_dark(now - t));
    for mut bg in &mut veil {
        bg.set_if_neq(BackgroundColor(Color::BLACK.with_alpha(dark)));
    }
    let pair = match (&director.shot, director.panes, windows.single()) {
        (Shot::Pair(a, b), Some(_), Ok(w)) => Some(([a, b], w)),
        _ => None,
    };
    let Some((who, w)) = pair else {
        for (_, mut v) in &mut divider {
            v.set_if_neq(Visibility::Hidden);
        }
        for (_, _, mut v, _) in &mut labels {
            v.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let f = fit(w.width(), w.height());
    let layout = pair_panes(w.width(), w.height(), f.clear_top, f.clear_bottom, SAFE_LEFT, SAFE_RIGHT);
    for (mut n, mut v) in &mut divider {
        let r = layout.divider;
        let (left, top, width, height) = (Val::Px(r.min.x), Val::Px(r.min.y), Val::Px(r.width()), Val::Px(r.height()));
        if n.left != left || n.top != top || n.width != width || n.height != height {
            (n.left, n.top, n.width, n.height) = (left, top, width, height);
        }
        v.set_if_neq(Visibility::Inherited);
    }
    let spots = label_spots(&layout, &f);
    for (slot, mut n, mut v, kids) in &mut labels {
        let Some(address) = who.get(slot.0) else { continue };
        let at = spots[slot.0.min(1)];
        if n.left != Val::Px(at.x) || n.top != Val::Px(at.y) {
            n.left = Val::Px(at.x);
            n.top = Val::Px(at.y);
        }
        let line = roster.faces.iter().find(|f| &f.address == *address).map(|f| format!("{} · Nv {}", card_title(&f.nick, director.asker.as_deref() == Some(f.address.as_str())), f.level.max(1))).unwrap_or_default();
        for k in kids.iter() {
            if let Ok(mut t) = texts.get_mut(k) {
                t.set_if_neq(Text(line.clone()));
            }
        }
        v.set_if_neq(Visibility::Inherited);
    }
}

fn fireworks(time: Res<Time>, director: Res<Director>, bodies: Query<(&RemotePlayerMarker, &Transform)>, mut next: Local<f64>, mut count: Local<u32>) {
    let now = time.elapsed_secs_f64();
    if now >= director.gift_until || now < *next {
        return;
    }
    let Shot::Close(a) = &director.shot else { return };
    let Some((_, t)) = bodies.iter().find(|(m, _)| &m.0 == a) else { return };
    *next = now + cheers::FIREWORK_GAP;
    let (offset, color) = cheers::firework_spot(*count);
    *count = count.wrapping_add(1);
    crate::particles::request(crate::particles::effects::Effect::Firework(color), t.translation.xy() + offset, None);
}

fn rotate_ranks(time: Res<Time>, roster: Res<Roster>, mut boxes: Query<&mut Visibility, With<RankBox>>, mut texts: Query<(&mut Text, &mut TextColor), With<RankText>>) {
    let shown = cheers::rank_at(time.elapsed_secs(), roster.ranks.len());
    for mut v in &mut boxes {
        v.set_if_neq(if shown.is_some_and(|(_, a)| a > 0.02) { Visibility::Inherited } else { Visibility::Hidden });
    }
    let Some((i, alpha)) = shown else { return };
    for (mut t, mut c) in &mut texts {
        t.set_if_neq(Text(roster.ranks[i].clone()));
        c.set_if_neq(TextColor(theme::TEXT_GOLD.with_alpha(alpha)));
    }
}

fn hide_camera(mut bodies: Query<&mut Visibility, (With<crate::plugins::player::PhysicsBody>, Without<RemotePlayerMarker>)>) {
    for mut v in &mut bodies {
        v.set_if_neq(Visibility::Hidden);
    }
}

pub const PORTRAIT: (f32, f32) = (540.0, 960.0);
pub const PORTRAIT_SHARE: f32 = 0.88;

pub const WIDE: (f32, f32) = (1920.0, 1080.0);

pub fn wide_size(screen_w: f32, screen_h: f32) -> (f32, f32) {
    let w = WIDE.0.min(screen_w * 0.9).min(screen_h * 0.9 * 16.0 / 9.0).round();
    (w, (w * 9.0 / 16.0).round())
}

pub fn portrait_size(screen_h: f32) -> (f32, f32) {
    let h = (screen_h * PORTRAIT_SHARE).round().max(PORTRAIT.1 * 0.5);
    ((h * 9.0 / 16.0).round(), h)
}

fn stand_up(monitors: Query<&bevy::window::Monitor, With<bevy::window::PrimaryMonitor>>, mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>, mut done: Local<Option<bool>>) {
    #[cfg(not(target_arch = "wasm32"))]
    let shot = crate::devshot::window_size().is_some();
    #[cfg(target_arch = "wasm32")]
    let shot = true;
    let wide = admin::wide();
    if *done == Some(wide) || shot {
        return;
    }
    let (Ok(m), Ok(mut w)) = (monitors.single(), windows.single_mut()) else { return };
    *done = Some(wide);
    let screen = (m.physical_width as f32 / m.scale_factor as f32, m.physical_height as f32 / m.scale_factor as f32);
    let (width, height) = if admin::wide() { wide_size(screen.0, screen.1) } else { portrait_size(screen.1) };
    w.resolution.set(width, height);
    w.position = WindowPosition::Centered(MonitorSelection::Primary);
    w.title = "IdleBot Live".to_string();
}

pub const BRIDGE_SHOWN_SECS: f64 = 10.0;

pub fn bridge_visible(changed_at: Option<f64>, now: f64) -> bool {
    changed_at.is_some_and(|t| now - t < BRIDGE_SHOWN_SECS)
}

fn show_bridge(time: Res<Time<Real>>, bridge: Res<admin::Bridge>, mut boxes: Query<(&mut Visibility, &Children), With<BridgeText>>, mut texts: Query<&mut Text>, mut seen: Local<(String, Option<f64>)>) {
    let Ok((mut vis, kids)) = boxes.single_mut() else { return };
    let now = time.elapsed_secs_f64();
    let line = bridge.last().map(|l| format!("Chat: {l}")).unwrap_or_default();
    if line != seen.0 {
        seen.0 = line.clone();
        seen.1 = (!line.is_empty()).then_some(now);
        for k in kids.iter() {
            if let Ok(mut t) = texts.get_mut(k) {
                t.set_if_neq(Text::new(line.clone()));
            }
        }
    }
    vis.set_if_neq(if bridge_visible(seen.1, now) { Visibility::Inherited } else { Visibility::Hidden });
}

#[allow(clippy::type_complexity)]
#[allow(clippy::type_complexity)]
fn fit_overlay(
    windows: Query<&Window, Changed<Window>>,
    mut column: Query<&mut Node, (With<FeedColumn>, Without<CloseCard>, Without<TopRow>, Without<TipRow>, Without<cheers::BannerRow>)>,
    mut card: Query<&mut Node, (With<CloseCard>, Without<FeedColumn>, Without<TopRow>, Without<TipRow>, Without<cheers::BannerRow>)>,
    mut top: Query<&mut Node, (With<TopRow>, Without<FeedColumn>, Without<CloseCard>, Without<TipRow>, Without<cheers::BannerRow>)>,
    mut tip: Query<&mut Node, (With<TipRow>, Without<FeedColumn>, Without<CloseCard>, Without<TopRow>, Without<cheers::BannerRow>)>,
    mut banner: Query<&mut Node, (With<cheers::BannerRow>, Without<FeedColumn>, Without<CloseCard>, Without<TopRow>, Without<TipRow>)>,
    mut help: Query<&mut TextFont, (With<HelpStrip>, Without<FeedWords>)>,
    mut words: Query<&mut TextFont, (With<FeedWords>, Without<HelpStrip>)>,
    mut lines: Query<(&FeedLine, &mut Node), (Without<FeedColumn>, Without<CloseCard>, Without<TopRow>, Without<TipRow>, Without<cheers::BannerRow>)>,
) {
    let Ok(w) = windows.single() else { return };
    let f = fit(w.width(), w.height());
    for mut n in &mut column {
        n.width = Val::Px(f.feed_width);
        n.top = Val::Px(f.feed_top);
        (n.left, n.right) = if f.feed_left { (Val::Px(f.left), Val::Auto) } else { (Val::Auto, Val::Px(f.left)) };
    }
    for mut n in &mut card {
        n.bottom = Val::Px(f.card_bottom);
        n.left = Val::Px(f.left);
    }
    for mut n in &mut top {
        n.top = Val::Px(f.top);
        n.left = Val::Px(f.left);
    }
    for mut n in &mut tip {
        n.top = Val::Px(f.tip_top);
        n.left = Val::Px(f.left);
        n.max_width = Val::Px(f.tip_width);
    }
    let _ = &mut banner;
    for mut t in &mut words {
        t.font_size = f.help_size.into();
    }
    for mut t in &mut help {
        t.font_size = f.help_size.into();
    }
    for (line, mut n) in &mut lines {
        n.display = if line.0 < f.feed_lines { Display::Flex } else { Display::None };
        n.max_width = Val::Px(f.feed_width);
    }
}

pub fn count_line(n: usize, live: bool) -> String {
    match (live, n) {
        (false, _) => "Live desligada".to_string(),
        (true, 0) => "Comente para entrar no jogo".to_string(),
        (true, 1) => "1 personagem no jogo".to_string(),
        (true, n) => format!("{n} personagens no jogo"),
    }
}

pub fn feed_line(nick: &str, text: &str) -> String {
    if nick.is_empty() { text.to_string() } else { format!("{nick}: {text}") }
}

#[allow(clippy::type_complexity)]
fn draw_overlay(
    roster: Res<Roster>,
    director: Res<Director>,
    mut count: Query<&mut Text, (With<CountText>, Without<CloseName>, Without<CloseLine>)>,
    mut card: Query<&mut Visibility, (With<CloseCard>, Without<FeedLine>)>,
    mut name: Query<&mut Text, (With<CloseName>, Without<CountText>, Without<CloseLine>)>,
    mut line: Query<&mut Text, (With<CloseLine>, Without<CountText>, Without<CloseName>)>,
    mut goal: Query<&mut Text, (With<CloseGoal>, Without<CloseLine>, Without<CountText>, Without<CloseName>)>,
) {
    if !roster.is_changed() && !director.is_changed() {
        return;
    }
    for mut t in &mut count {
        t.set_if_neq(Text(count_line(roster.faces.len(), roster.live)));
    }
    let face = match &director.shot {
        Shot::Close(a) => roster.faces.iter().find(|f| &f.address == a),
        _ => None,
    };
    for mut v in &mut card {
        v.set_if_neq(if face.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    }
    if let Some(f) = face {
        let now_s = crate::time_ext::now_unix_secs();
        for mut t in &mut name {
            t.set_if_neq(Text(card_title(&f.nick, director.asker.as_deref() == Some(f.address.as_str()))));
        }
        for mut t in &mut line {
            t.set_if_neq(Text(format!("Nível {} · {}", f.level.max(1), f.doing(now_s))));
        }
        for mut t in &mut goal {
            t.set_if_neq(Text(f.goal()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_edge_wraps_the_plate_without_covering_it() {
        let (outer, inner) = frame_size(Vec2::new(100.0, 20.0), 3);
        let parts = frame_parts(outer, inner);
        let covers = |c: Vec2, sz: Vec2| (c.x.abs() - sz.x * 0.5) < inner.x * 0.5 - 0.01 && (c.y.abs() - sz.y * 0.5) < inner.y * 0.5 - 0.01;
        for (c, sz) in &parts[1..] {
            assert!(!covers(*c, *sz) || sz.x == 0.0 || sz.y == 0.0, "{c:?} {sz:?}");
        }
        assert!((parts[1].0.y + parts[1].1.y * 0.5 - outer.y * 0.5).abs() < 1e-3);
    }

    #[test]
    fn name_frames_grow_thicker_for_higher_badges() {
        let text = Vec2::new(100.0, 20.0);
        let (o0, i0) = frame_size(text, 0);
        assert_eq!(o0, i0, "no edge without a badge");
        let (o4, i4) = frame_size(text, 4);
        assert!(o4.x - i4.x > 0.0 && i4.x > i0.x);
        assert_eq!(BADGE_INK.len(), lv::BADGES.len());
        assert_eq!(BADGE_EDGE.len(), lv::BADGES.len());
    }

    #[test]
    fn rankings_name_the_best_and_gifts_only_on_the_wide_live() {
        let people = vec![("Ana".to_string(), 5, 600, 0), ("Bia".to_string(), 9, 60, 12), ("Caio".to_string(), 2, 4000, 3)];
        let tall = rank_lines(&people, false);
        assert_eq!(tall.len(), 2);
        assert!(tall[0].contains("1º Bia Nv 9"));
        assert!(tall[1].contains("1º Caio 1h06"));
        let wide = rank_lines(&people, true);
        assert_eq!(wide.len(), 3);
        assert!(wide[2].contains("1º Bia 12") && wide[2].contains("2º Caio 3") && !wide[2].contains("Ana"));
    }

    #[test]
    fn the_wide_window_is_sixteen_by_nine_and_fits() {
        assert_eq!(wide_size(2560.0, 1440.0), (1920.0, 1080.0));
        let (w, h) = wide_size(1000.0, 700.0);
        assert!(w <= 900.0 && h <= 630.0 && ((w / h) - 16.0 / 9.0).abs() < 0.01);
    }

    #[test]
    fn the_live_window_stands_up_inside_the_screen() {
        let (w, h) = portrait_size(1080.0);
        assert!(h <= 1080.0 && h >= 900.0);
        assert!((w / h - 9.0 / 16.0).abs() < 0.01);
        assert!(portrait_size(300.0).1 >= PORTRAIT.1 * 0.5);
    }

    #[test]
    fn bridge_news_shows_briefly() {
        assert!(!bridge_visible(None, 5.0));
        assert!(bridge_visible(Some(1.0), 5.0));
        assert!(!bridge_visible(Some(1.0), 1.0 + BRIDGE_SHOWN_SECS));
    }

    #[test]
    fn the_overlay_fits_a_standing_phone_live() {
        let tall = fit(720.0, 1280.0);
        let wide = fit(1600.0, 900.0);
        assert!(tall.feed_lines < wide.feed_lines);
        assert!(tall.card_bottom > wide.card_bottom);
        assert!(wide.feed_width <= 380.0 && wide.feed_lines == FEED_SHOWN);
    }

    #[test]
    fn events_show_as_quick_toasts_and_then_leave() {
        let feed = vec![(3, "Ana".to_string(), "oi".to_string()), (2, "Bia".to_string(), "voltou".to_string())];
        let born: HashMap<u64, f64> = [(3, 10.0), (2, 1.0)].into_iter().collect();
        let now = fresh_lines(&feed, &born, 6.5, 3);
        assert_eq!(now.len(), 1);
        assert_eq!(now[0].0, 3);
        assert!(fresh_lines(&feed, &born, 10.0 + TOAST_SECS, 3).is_empty());
    }

    #[test]
    fn likes_and_joins_only_get_the_banner_not_a_second_line() {
        assert!(!toast_worthy(lv::cheer_text(lv::CHEER_LIKE)));
        assert!(!toast_worthy("entrou no jogo"));
        assert!(!toast_worthy("foi descansar"));
        assert!(toast_worthy("pediu a câmera"));
    }

    #[test]
    fn the_featured_character_sits_between_the_toasts_and_the_banner() {
        let (w, h) = (540.0, 960.0);
        let f = fit(w, h);
        let toasts_end = f.feed_top + f.feed_lines as f32 * TOAST_ROW;
        assert!(f.clear_top >= toasts_end);
        let centre = (f.clear_top + f.clear_bottom) / 2.0;
        assert!(centre - 60.0 > toasts_end && centre + 50.0 < f.clear_bottom + 1.0);
    }

    #[test]
    fn close_ups_show_only_the_featured_name() {
        assert!(name_shown(&Shot::Wide, "tt-a", None, 0));
        assert!(name_shown(&Shot::Close("tt-a".into()), "tt-a", None, 0));
        assert!(!name_shown(&Shot::Close("tt-a".into()), "tt-b", None, 0));
    }

    #[test]
    fn a_requested_shot_says_who_asked_and_lasts_longer() {
        assert_eq!(card_title("Ana", true), "Pedido de Ana");
        assert_eq!(card_title("Ana", false), "Ana");
        assert!(REQUEST_SHOT_SECS > lv::CAMERA_SHOT_SECS);
    }

    #[test]
    fn a_planned_shot_is_dropped_when_its_character_left() {
        assert!(plan_valid(&Shot::Wide, |_| false));
        assert!(plan_valid(&Shot::Close("tt-a".into()), |a| a == "tt-a"));
        assert!(!plan_valid(&Shot::Close("tt-a".into()), |_| false));
    }

    #[test]
    fn the_director_clears_plans_on_every_cut_and_turns_the_wide_view() {
        let mut d = Director::default();
        d.planned = Some((Shot::Wide, 0));
        d.preload = Some(Vec2::ONE);
        d.cut(Shot::Wide, 0, 9.0);
        assert_eq!(d.wide_turn, 1);
        assert!(d.planned.is_none() && d.preload.is_none() && d.wide_anchor.is_none());
        d.cut(Shot::Close("tt-a".into()), 0, 20.0);
        assert_eq!(d.wide_turn, 1);
        d.asker = Some("tt-a".into());
        d.spotlight("tt-b".into(), 21.0, 100, cheers::MOMENT_SHOT_SECS);
        assert!(d.asked && d.asker.is_none() && d.until == 21.0 + cheers::MOMENT_SHOT_SECS);
        assert_eq!(d.shown.get("tt-b"), Some(&100));
    }

    #[test]
    fn the_banner_always_stacks_above_the_card() {
        assert_eq!(banner_bottom(300.0, None), 300.0);
        assert_eq!(banner_bottom(300.0, Some(75.0)), 300.0 + 75.0 + CARD_GAP);
    }

    #[test]
    fn the_crowd_is_framed_inside_the_clear_middle_of_the_screen() {
        let f = fit(540.0, 960.0);
        let up = lift(960.0, &f, 20.0);
        assert!(up > 0.0, "the middle band sits above the screen centre, so the camera looks a bit lower");
        assert!(f.clear_top < f.clear_bottom);
    }

    #[test]
    fn nothing_sits_under_the_tiktok_buttons_or_comments() {
        let (w, h) = (540.0, 960.0);
        let f = fit(w, h);
        assert!(f.top >= h * SAFE_TOP && f.tip_top > f.top && f.feed_top > f.tip_top);
        assert!(f.left >= w * SAFE_LEFT - 1e-3);
        assert!(f.left + f.feed_width <= w * (1.0 - SAFE_RIGHT) + 1e-3);
        assert!(f.left + f.tip_width <= w * (1.0 - SAFE_RIGHT) + 1e-3);
        assert!(f.card_bottom >= h * SAFE_BOTTOM);
        let feed_end = f.feed_top + f.feed_lines as f32 * 44.0;
        assert!(feed_end < f.banner_top);
        assert!(f.banner_top > h * 0.5, "the banner stays below the featured character");
        assert!(f.banner_top + 90.0 < h - f.card_bottom - 70.0, "and above the card");
    }

    #[test]
    fn overlay_lines_read_well() {
        assert_eq!(count_line(0, true), "Comente para entrar no jogo");
        assert_eq!(count_line(1, true), "1 personagem no jogo");
        assert_eq!(count_line(12, true), "12 personagens no jogo");
        assert_eq!(count_line(5, false), "Live desligada");
        assert_eq!(feed_line("Ana", "caçando monstros"), "Ana: caçando monstros");
        assert_eq!(feed_line("", "A live começou"), "A live começou");
    }

    #[test]
    fn a_standing_split_keeps_both_characters_in_the_clear_band() {
        let body_up = 60.0 * PAIR_ZOOM / CLOSE_ZOOM;
        let body_down = 50.0 * PAIR_ZOOM / CLOSE_ZOOM;
        for (w, h) in [(540.0, 960.0), (720.0, 1280.0), (1080.0, 1920.0)] {
            let f = fit(w, h);
            let p = pair_panes(w, h, f.clear_top, f.clear_bottom, SAFE_LEFT, SAFE_RIGHT);
            assert!(p.tall);
            for c in p.focus {
                assert!(c.y > f.clear_top && c.y < f.clear_bottom, "{w}x{h} {c:?}");
                assert!(c.x > w * SAFE_LEFT && c.x < w * (1.0 - SAFE_RIGHT));
            }
            assert!(p.focus[0].y - body_up >= f.clear_top && p.focus[0].y + body_down <= p.divider.min.y, "the top character stays out of the toasts and above the line");
            assert!(p.focus[1].y - body_up >= p.divider.max.y && p.focus[1].y + body_down <= f.clear_bottom, "the bottom character stays below the line and above the banner");
            assert!(p.rects[0].contains(p.focus[0]) && p.rects[1].contains(p.focus[1]));
            assert_eq!(p.rects[0].max.y, p.rects[1].min.y);
            let labels = label_spots(&p, &f);
            for l in labels {
                assert!(l.y >= h * SAFE_TOP && l.y + LABEL_ROW <= h * (1.0 - SAFE_BOTTOM), "nothing goes under the comments");
                assert!(l.x >= w * SAFE_LEFT - 1e-3);
            }
            assert!(labels[0].y + LABEL_ROW <= p.divider.min.y && labels[1].y >= p.divider.max.y);
        }
    }

    #[test]
    fn a_lying_split_puts_each_name_in_its_own_half() {
        let (w, h) = (1920.0, 1080.0);
        let f = fit(w, h);
        let p = pair_panes(w, h, f.clear_top, f.clear_bottom, SAFE_LEFT, SAFE_RIGHT);
        assert!(!p.tall);
        let labels = label_spots(&p, &f);
        assert!(p.rects[0].contains(labels[0]) && p.rects[1].contains(labels[1]));
        assert!(labels[0].y > f.top + 40.0, "below the live pill");
        for c in p.focus {
            assert!(c.y > f.clear_top && c.y < f.clear_bottom);
        }
    }

    #[test]
    fn a_pair_cut_shows_both_and_resets_the_pair_count() {
        let mut d = Director::default();
        assert!(pair_allowed(d.since_pair), "the first pair can come early");
        d.pair_up("tt-a".into(), "tt-b".into(), 5.0, 100, 9.0, false);
        assert_eq!(d.shot, Shot::Pair("tt-a".into(), "tt-b".into()));
        assert_eq!((d.since_pair, d.started, d.until), (0, 5.0, 14.0));
        assert!(d.shown.contains_key("tt-a") && d.shown.contains_key("tt-b") && !d.asked);
        d.cut(Shot::Wide, 0, 20.0);
        d.cut(Shot::Close("tt-c".into()), 0, 30.0);
        assert!(!pair_allowed(d.since_pair));
        d.spotlight("tt-d".into(), 31.0, 101, 6.0);
        assert!(pair_allowed(d.since_pair), "at most one pair every three shots");
        assert!(plan_valid(&Shot::Pair("a".into(), "b".into()), |_| true));
        assert!(!plan_valid(&Shot::Pair("a".into(), "b".into()), |x| x == "a"));
    }
}
