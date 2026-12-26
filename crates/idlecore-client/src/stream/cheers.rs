use bevy::prelude::*;
use idlecore_core::live as lv;
use spacetimedb_sdk::Table;
use std::collections::{HashMap, VecDeque};

use crate::net::gen::live_aura_table::LiveAuraTableAccess;
use crate::net::gen::live_event_table::LiveEventTableAccess;
use crate::net::plugin::RemotePlayerMarker;
use crate::ui::theme;

pub const BANNER_SECS: f32 = 4.0;
pub const TIP_SECS: f32 = 30.0;
pub const TIP_SHOWN_SECS: f32 = 7.0;
pub const QUEUE_MAX: usize = 6;
const AURA_SIZE: f32 = 7.0;

pub const GOLD: Color = Color::srgb(1.0, 0.80, 0.25);
pub const ROSE: Color = Color::srgb(1.0, 0.38, 0.55);
pub const SKY: Color = Color::srgb(0.35, 0.85, 1.0);
pub const LEAF: Color = Color::srgb(0.45, 0.95, 0.55);
pub const VIOLET: Color = Color::srgb(0.78, 0.55, 1.0);

#[derive(Clone, Debug, PartialEq)]
pub struct Banner {
    pub title: String,
    pub line: String,
    pub kind: u8,
}

pub fn banner_of(kind: u8, nick: &str, amount: u32) -> Banner {
    let (title, line) = match kind {
        lv::CHEER_GIFT => (format!("{nick} enviou um presente!"), "Aura dourada, poções e muita experiência".to_string()),
        lv::CHEER_LIKE => (format!("{nick} mandou {} curtidas", amount.max(1)), "Aura de cura ativada".to_string()),
        lv::CHEER_FOLLOW => (format!("{nick} seguiu o canal!"), "Ganhou uma aura e uma poção".to_string()),
        lv::CHEER_SHARE => (format!("{nick} compartilhou a live!"), "Ganhou uma aura e uma poção".to_string()),
        lv::EVENT_BACK => (format!("{nick} voltou!"), "Seu personagem acordou".to_string()),
        lv::EVENT_LEVEL => (format!("{nick} subiu para o nível {}!", amount.max(1)), "Mais forte a cada luta".to_string()),
        lv::EVENT_GOAL => (format!("{nick} concluiu a meta!"), "Ganhou experiência e uma poção".to_string()),
        lv::EVENT_DUEL => (format!("Duelo: {nick}!"), "Quem vai vencer?".to_string()),
        lv::EVENT_DUEL_WON => (format!("{nick} venceu o duelo!"), "Mais uma vitória na conta".to_string()),
        lv::EVENT_RALLY => ("Um chefe apareceu!".to_string(), "Todos para a batalha!".to_string()),
        lv::EVENT_RALLY_WON => ("O chefe caiu!".to_string(), if nick.is_empty() { "Recompensa para todos".to_string() } else { format!("Golpe final de {nick}") }),
        lv::EVENT_COMMUNITY => ("Meta da comunidade concluída!".to_string(), "Festival para todos".to_string()),
        lv::EVENT_RESCUE => (format!("{nick} salvou um amigo!"), "Ninguém fica para trás".to_string()),
        _ => (format!("Bem-vindo, {nick}!"), "Comente !lutar, !coletar ou !explorar".to_string()),
    };
    Banner { title, line, kind }
}

pub fn color_of(kind: u8) -> Color {
    match kind {
        lv::CHEER_GIFT => GOLD,
        lv::CHEER_LIKE => ROSE,
        lv::CHEER_FOLLOW | lv::CHEER_SHARE => SKY,
        lv::EVENT_LEVEL | lv::EVENT_GOAL => VIOLET,
        lv::EVENT_DUEL | lv::EVENT_RALLY => theme::BAD,
        lv::EVENT_DUEL_WON | lv::EVENT_COMMUNITY => theme::GOLD_BRIGHT,
        lv::EVENT_RALLY_WON | lv::EVENT_RESCUE => theme::GOOD,
        _ => LEAF,
    }
}

fn rank(kind: u8) -> u8 {
    match kind {
        lv::CHEER_GIFT => 0,
        lv::CHEER_FOLLOW | lv::CHEER_SHARE | lv::EVENT_RALLY | lv::EVENT_COMMUNITY => 1,
        lv::EVENT_LEVEL | lv::EVENT_GOAL | lv::EVENT_DUEL | lv::EVENT_DUEL_WON | lv::EVENT_RALLY_WON | lv::EVENT_RESCUE => 2,
        lv::EVENT_JOIN | lv::EVENT_BACK => 3,
        _ => 4,
    }
}

pub fn enqueue(queue: &mut VecDeque<Banner>, b: Banner) {
    if b.kind == lv::CHEER_LIKE && queue.iter().any(|q| q.kind == lv::CHEER_LIKE && q.title.split(' ').next() == b.title.split(' ').next()) {
        return;
    }
    queue.push_back(b);
    while queue.len() > QUEUE_MAX {
        let worst = queue.iter().enumerate().max_by_key(|(i, q)| (rank(q.kind), usize::MAX - i)).map(|(i, _)| i).unwrap_or(0);
        queue.remove(worst);
    }
}

pub fn take_next(queue: &mut VecDeque<Banner>) -> Option<Banner> {
    let best = queue.iter().enumerate().min_by_key(|(i, q)| (rank(q.kind), *i)).map(|(i, _)| i)?;
    queue.remove(best)
}

pub fn tip_at(clock: f32) -> &'static str {
    let n = lv::TIPS.len() + 1;
    match (clock / TIP_SECS) as usize % n {
        0 => lv::HELP,
        i => lv::TIPS[i - 1],
    }
}

pub fn tip_shown(clock: f32) -> bool {
    clock % TIP_SECS < TIP_SHOWN_SECS
}

pub const RANK_SECS: f32 = 7.5;
pub const RANK_FADE: f32 = 0.8;

pub fn rank_at(clock: f32, count: usize) -> Option<(usize, f32)> {
    let t = clock % TIP_SECS;
    if count == 0 || t < TIP_SHOWN_SECS + RANK_FADE * 0.5 {
        return None;
    }
    let into = t - TIP_SHOWN_SECS - RANK_FADE * 0.5;
    let span = TIP_SECS - TIP_SHOWN_SECS - RANK_FADE;
    let slot = (span / count as f32).min(RANK_SECS * 1.6).max(RANK_SECS);
    let index = ((clock / TIP_SECS) as usize * 7 + (into / slot) as usize) % count;
    let local = into % slot;
    let left = (span - into).min(slot - local);
    let alpha = (local / RANK_FADE).min(left / RANK_FADE).clamp(0.0, 1.0);
    Some((index, alpha * alpha * (3.0 - 2.0 * alpha)))
}

pub const GIFT_SHOT_SECS: f64 = 8.0;
pub const FIREWORK_GAP: f64 = 0.45;
pub const GIFTS_WAITING: usize = 6;
pub const FIREWORK_COLORS: [[f32; 3]; 5] = [[1.0, 0.35, 0.55], [0.4, 0.8, 1.0], [1.0, 0.85, 0.3], [0.55, 1.0, 0.5], [0.8, 0.5, 1.0]];

pub fn firework_spot(n: u32) -> (Vec2, [f32; 3]) {
    let angle = n as f32 * 2.399;
    let reach = 18.0 + (n % 3) as f32 * 14.0;
    (Vec2::new(angle.cos() * reach, angle.sin().abs() * reach * 0.6), FIREWORK_COLORS[n as usize % FIREWORK_COLORS.len()])
}

pub fn wait_gift(queue: &mut VecDeque<String>, address: &str) {
    if queue.iter().any(|a| a == address) {
        return;
    }
    queue.push_back(address.to_string());
    while queue.len() > GIFTS_WAITING {
        queue.pop_front();
    }
}

pub fn next_gift(queue: &mut VecDeque<String>, seen: impl Fn(&str) -> bool) -> Option<String> {
    while let Some(a) = queue.pop_front() {
        if seen(&a) {
            return Some(a);
        }
    }
    None
}

pub const MOMENT_SHOT_SECS: f64 = 6.0;
pub const MOMENT_GAP_SECS: f64 = 20.0;
pub const MOMENTS_WAITING: usize = 4;
pub const MOMENT_STALE_SECS: f64 = 60.0;

pub fn is_moment(kind: u8) -> bool {
    matches!(kind, lv::EVENT_LEVEL | lv::EVENT_GOAL | lv::EVENT_DUEL_WON | lv::EVENT_RALLY_WON | lv::EVENT_RESCUE)
}

pub fn wait_moment(queue: &mut VecDeque<(String, f64)>, address: &str, at: f64) {
    if queue.iter().any(|(a, _)| a == address) {
        return;
    }
    queue.push_back((address.to_string(), at));
    while queue.len() > MOMENTS_WAITING {
        queue.pop_front();
    }
}

pub fn moment_ready(last: Option<f64>, now: f64) -> bool {
    last.is_none_or(|t| now - t >= MOMENT_GAP_SECS)
}

pub fn next_moment(queue: &mut VecDeque<(String, f64)>, last: Option<f64>, now: f64, seen: impl Fn(&str) -> bool) -> Option<String> {
    if !moment_ready(last, now) {
        return None;
    }
    while let Some((a, at)) = queue.pop_front() {
        if now - at <= MOMENT_STALE_SECS && seen(&a) {
            return Some(a);
        }
    }
    None
}

pub fn pulse(clock: f32, kind: u8) -> f32 {
    let speed = if kind == lv::CHEER_GIFT { 3.2 } else { 2.2 };
    1.0 + 0.12 * (clock * speed).sin()
}

#[derive(Resource, Default)]
pub struct Cheers {
    pub queue: VecDeque<Banner>,
    pub showing: Option<(Banner, f32)>,
    pub seen: u64,
    pub primed: bool,
    pub auras: HashMap<String, u8>,
    pub gifts: VecDeque<String>,
    pub moments: VecDeque<(String, f64)>,
}

#[derive(Component)]
pub struct BannerRow;

#[derive(Component)]
struct BannerBox;

#[derive(Component)]
struct BannerTitle;

#[derive(Component)]
struct BannerLine;

#[derive(Component)]
pub struct TipText;

#[derive(Component)]
struct AuraGlow(u8);

#[derive(Resource)]
struct AuraArt(Handle<Image>);

pub fn register(app: &mut App) {
    app.init_resource::<Cheers>()
        .add_systems(Startup, (spawn_banner, make_art))
        .add_systems(Update, (read_events, show_banner, rotate_tips, wear_auras, pulse_auras, shot_stingers));
    super::speech::register(app);
    super::show::register(app);
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct StingerWatch {
    pub gift_until: f64,
    pub moment_at: Option<f64>,
}

pub fn shot_stinger(last: StingerWatch, gift_until: f64, moment_at: Option<f64>) -> Option<crate::audio::Stinger> {
    if gift_until > last.gift_until {
        Some(crate::audio::Stinger::Gift)
    } else if moment_at.is_some() && moment_at != last.moment_at {
        Some(crate::audio::Stinger::Moment)
    } else {
        None
    }
}

pub fn event_stingers(kinds: impl Iterator<Item = u8>) -> Vec<crate::audio::Stinger> {
    let mut out = Vec::new();
    for s in kinds.filter_map(crate::audio::stinger_of) {
        if !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

fn shot_stingers(director: Res<super::Director>, mut last: Local<StingerWatch>) {
    if !director.is_changed() {
        return;
    }
    if let Some(s) = shot_stinger(*last, director.gift_until, director.moment_at) {
        crate::audio::stinger(s);
    }
    *last = StingerWatch { gift_until: director.gift_until, moment_at: director.moment_at };
}

fn make_art(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut img = crate::shadows::blob_image(64);
    if let Some(data) = img.data.as_mut() {
        whiten(data);
    }
    commands.insert_resource(AuraArt(images.add(img)));
}

pub fn whiten(px: &mut [u8]) {
    for p in px.chunks_exact_mut(4) {
        p[0] = 255;
        p[1] = 255;
        p[2] = 255;
    }
}

fn spawn_banner(mut commands: Commands) {
    commands
        .spawn((Name::new("live-banner"), BannerRow, Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), bottom: Val::Percent(40.0), justify_content: JustifyContent::Center, ..default() }, GlobalZIndex(520), Pickable::IGNORE))
        .with_children(|row| {
            row.spawn((
                BannerBox,
                Node {
                    max_width: Val::Percent(90.0),
                    padding: UiRect::axes(Val::Px(theme::SPACE_5), Val::Px(theme::SPACE_4)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(theme::SPACE_1),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.06, 0.05, 0.10, 0.88)),
                BorderColor::all(GOLD),
                Visibility::Hidden,
            ))
            .with_children(|b| {
                b.spawn((BannerTitle, theme::text("", theme::FONT_DISPLAY, theme::TEXT_GOLD)));
                b.spawn((BannerLine, theme::text("", theme::FONT_TITLE, theme::TEXT_BODY)));
            });
        });
}

fn read_events(time: Res<Time>, net: Res<crate::net::plugin::Net>, bodies: Query<&RemotePlayerMarker>, mut watched: ResMut<Cheers>, mut next: Local<f64>) {
    let now = time.elapsed_secs_f64();
    if now < *next {
        return;
    }
    *next = now + 0.5;
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    let cheers = watched.bypass_change_detection();
    let mut events: Vec<_> = conn.db.live_event().iter().filter(|e| e.event_id > cheers.seen).collect();
    events.sort_by_key(|e| e.event_id);
    if let Some(last) = events.last() {
        let fresh = cheers.primed;
        cheers.seen = last.event_id;
        cheers.primed = true;
        if fresh {
            for s in event_stingers(events.iter().map(|e| e.kind)) {
                crate::audio::stinger(s);
            }
            for e in events {
                if e.kind == lv::CHEER_GIFT {
                    wait_gift(&mut cheers.gifts, &e.address);
                }
                if is_moment(e.kind) && bodies.iter().any(|m| m.0 == e.address) {
                    wait_moment(&mut cheers.moments, &e.address, now);
                }
                enqueue(&mut cheers.queue, banner_of(e.kind, &e.nickname, e.amount));
            }
        }
    } else {
        cheers.primed = true;
    }
    let now_s = crate::time_ext::now_unix_secs();
    let auras: HashMap<String, u8> = conn.db.live_aura().iter().filter(|a| a.until > now_s).map(|a| (a.address, a.kind)).collect();
    if cheers.auras != auras {
        cheers.auras = auras;
        watched.set_changed();
    }
}

fn show_banner(
    time: Res<Time>,
    mut watched: ResMut<Cheers>,
    mut boxes: Query<(&mut Visibility, &mut BorderColor), With<BannerBox>>,
    mut title: Query<(&mut Text, &mut TextColor), (With<BannerTitle>, Without<BannerLine>)>,
    mut line: Query<&mut Text, (With<BannerLine>, Without<BannerTitle>)>,
) {
    let cheers = watched.bypass_change_detection();
    let dt = time.delta_secs();
    let expired = cheers.showing.as_mut().is_none_or(|(_, left)| {
        *left -= dt;
        *left <= 0.0
    });
    if !expired {
        return;
    }
    cheers.showing = take_next(&mut cheers.queue).map(|b| (b, BANNER_SECS));
    for (mut v, mut border) in &mut boxes {
        v.set_if_neq(if cheers.showing.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some((b, _)) = &cheers.showing {
            *border = BorderColor::all(color_of(b.kind));
        }
    }
    let Some((b, _)) = &cheers.showing else { return };
    for (mut t, mut c) in &mut title {
        t.set_if_neq(Text(b.title.clone()));
        c.set_if_neq(TextColor(color_of(b.kind)));
    }
    for mut t in &mut line {
        t.set_if_neq(Text(b.line.clone()));
    }
}

#[derive(Component)]
pub struct TipBox;

fn rotate_tips(time: Res<Time>, mut tips: Query<&mut Text, With<TipText>>, mut boxes: Query<&mut Visibility, With<TipBox>>) {
    let clock = time.elapsed_secs();
    for mut v in &mut boxes {
        v.set_if_neq(if tip_shown(clock) { Visibility::Inherited } else { Visibility::Hidden });
    }
    let tip = tip_at(clock);
    for mut t in &mut tips {
        if t.0 != tip {
            t.0 = tip.to_string();
        }
    }
}

fn wear_auras(
    mut commands: Commands,
    cheers: Res<Cheers>,
    art: Option<Res<AuraArt>>,
    bodies: Query<(Entity, &RemotePlayerMarker, Option<&Children>)>,
    arrived: Query<(), Changed<RemotePlayerMarker>>,
    glows: Query<(Entity, &AuraGlow)>,
) {
    let Some(art) = art else { return };
    if !cheers.is_changed() && !art.is_added() && arrived.is_empty() {
        return;
    }
    for (body, marker, children) in &bodies {
        let worn: Vec<(Entity, u8)> = children.map(|c| c.iter().filter_map(|e| glows.get(e).ok().map(|(g, a)| (g, a.0))).collect()).unwrap_or_default();
        let want = cheers.auras.get(&marker.0).copied();
        for (g, kind) in &worn {
            if Some(*kind) != want {
                commands.entity(*g).despawn();
            }
        }
        if let Some(kind) = want {
            if !worn.iter().any(|(_, k)| *k == kind) {
                let glow = commands
                    .spawn((
                        Name::new("live-aura"),
                        AuraGlow(kind),
                        Sprite { image: art.0.clone(), color: color_of(kind).with_alpha(0.55), custom_size: Some(Vec2::splat(AURA_SIZE)), ..default() },
                        Transform::from_xyz(0.0, 1.6, -0.35),
                    ))
                    .id();
                commands.entity(body).add_child(glow);
            }
        }
    }
}

fn pulse_auras(time: Res<Time>, mut glows: Query<(&AuraGlow, &mut Transform)>) {
    let clock = time.elapsed_secs();
    for (g, mut t) in &mut glows {
        t.scale = Vec3::splat(pulse(clock, g.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn showing_banners_does_not_mark_the_cheers_changed() {
        #[derive(Resource, Default)]
        struct Seen(Vec<bool>);
        let mut w = World::new();
        w.insert_resource(Time::<()>::default());
        w.init_resource::<Cheers>();
        w.init_resource::<Seen>();
        enqueue(&mut w.resource_mut::<Cheers>().queue, banner_of(lv::CHEER_LIKE, "Ana", 1));
        let mut s = Schedule::default();
        s.add_systems((show_banner, |c: Res<Cheers>, mut seen: ResMut<Seen>| seen.0.push(c.is_changed())).chain());
        for _ in 0..3 {
            s.run(&mut w);
        }
        assert_eq!(w.resource::<Seen>().0, [true, false, false]);
        assert!(w.resource::<Cheers>().showing.is_some());
    }

    #[test]
    fn auras_reach_late_arrivals_but_are_not_rebuilt_every_frame() {
        let mut w = World::new();
        let mut cheers = Cheers::default();
        cheers.auras = HashMap::from([("ana".to_string(), lv::CHEER_GIFT), ("bia".to_string(), lv::CHEER_LIKE)]);
        w.insert_resource(cheers);
        w.insert_resource(AuraArt(Handle::default()));
        let mut s = Schedule::default();
        s.add_systems(wear_auras);
        let glows_on = |w: &mut World, who: &str| {
            let mut q = w.query::<(&AuraGlow, &ChildOf)>();
            let mut bodies = w.query::<&RemotePlayerMarker>();
            q.iter(w).filter(|(_, c)| bodies.get(w, c.parent()).is_ok_and(|m| m.0 == who)).count()
        };
        w.spawn(RemotePlayerMarker("ana".into(), String::new()));
        s.run(&mut w);
        assert_eq!(glows_on(&mut w, "ana"), 1);
        w.spawn(RemotePlayerMarker("bia".into(), String::new()));
        s.run(&mut w);
        assert_eq!(glows_on(&mut w, "bia"), 1, "a body that arrives later still gets its aura");
        let glow = w.query_filtered::<Entity, With<AuraGlow>>().iter(&w).next().unwrap();
        w.despawn(glow);
        s.run(&mut w);
        assert_eq!(glows_on(&mut w, "ana") + glows_on(&mut w, "bia"), 1, "nothing changed, so nothing is rebuilt");
        w.resource_mut::<Cheers>().set_changed();
        s.run(&mut w);
        assert_eq!(glows_on(&mut w, "ana") + glows_on(&mut w, "bia"), 2);
    }

    #[test]
    fn every_kind_of_event_has_its_own_banner() {
        assert!(banner_of(lv::EVENT_JOIN, "Ana", 0).title.contains("Bem-vindo, Ana"));
        assert!(banner_of(lv::CHEER_GIFT, "Ana", 3).title.contains("presente"));
        assert!(banner_of(lv::CHEER_LIKE, "Ana", 12).title.contains("12 curtidas"));
        assert_ne!(color_of(lv::CHEER_GIFT), color_of(lv::CHEER_LIKE));
    }

    #[test]
    fn gifts_jump_the_queue_and_likes_do_not_pile_up() {
        let mut q = VecDeque::new();
        enqueue(&mut q, banner_of(lv::CHEER_LIKE, "Bia", 5));
        enqueue(&mut q, banner_of(lv::CHEER_LIKE, "Bia", 9));
        enqueue(&mut q, banner_of(lv::EVENT_JOIN, "Caio", 0));
        enqueue(&mut q, banner_of(lv::CHEER_GIFT, "Duda", 1));
        assert_eq!(q.len(), 3);
        assert_eq!(take_next(&mut q).unwrap().kind, lv::CHEER_GIFT);
        assert_eq!(take_next(&mut q).unwrap().kind, lv::EVENT_JOIN);
        for i in 0..20 {
            enqueue(&mut q, banner_of(lv::CHEER_LIKE, &format!("p{i}"), 1));
        }
        enqueue(&mut q, banner_of(lv::CHEER_GIFT, "Eva", 1));
        assert!(q.len() <= QUEUE_MAX);
        assert_eq!(take_next(&mut q).unwrap().kind, lv::CHEER_GIFT);
    }

    #[test]
    fn tips_rotate_through_help_and_every_tip() {
        assert_eq!(tip_at(0.0), lv::HELP);
        let seen: std::collections::HashSet<&str> = (0..60).map(|i| tip_at(i as f32 * TIP_SECS)).collect();
        assert_eq!(seen.len(), lv::TIPS.len() + 1);
    }

    #[test]
    fn the_aura_glow_is_white_so_it_takes_any_colour() {
        let mut px = vec![0u8, 0, 0, 120, 0, 0, 0, 0];
        whiten(&mut px);
        assert_eq!(px, vec![255, 255, 255, 120, 255, 255, 255, 0]);
    }

    #[test]
    fn gift_givers_wait_their_turn_once_and_off_screen_ones_are_skipped() {
        let mut q = VecDeque::new();
        wait_gift(&mut q, "tt-a");
        wait_gift(&mut q, "tt-b");
        wait_gift(&mut q, "tt-a");
        assert_eq!(q.len(), 2);
        for i in 0..10 {
            wait_gift(&mut q, &format!("tt-x{i}"));
        }
        assert_eq!(q.len(), GIFTS_WAITING);
        let mut q: VecDeque<String> = ["tt-gone", "tt-here", "tt-next"].map(String::from).into();
        assert_eq!(next_gift(&mut q, |a| a != "tt-gone").as_deref(), Some("tt-here"));
        assert_eq!(q.len(), 1);
    }

    #[test]
    fn fireworks_burst_above_the_giver_in_changing_colours() {
        let spots: Vec<(Vec2, [f32; 3])> = (0..10).map(firework_spot).collect();
        assert!(spots.iter().all(|(o, _)| o.y >= 0.0 && o.length() < 60.0));
        assert_ne!(spots[0].1, spots[1].1);
        assert_ne!(spots[0].0, spots[1].0);
    }

    #[test]
    fn level_ups_and_goals_get_banners_below_gifts() {
        let lvl = banner_of(lv::EVENT_LEVEL, "Ana", 12);
        assert_eq!(lvl.title, "Ana subiu para o nível 12!");
        assert_eq!(banner_of(lv::EVENT_GOAL, "Bia", 0).title, "Bia concluiu a meta!");
        assert_eq!(color_of(lv::EVENT_GOAL), VIOLET);
        let mut q = VecDeque::new();
        enqueue(&mut q, banner_of(lv::EVENT_JOIN, "Caio", 0));
        enqueue(&mut q, lvl);
        enqueue(&mut q, banner_of(lv::CHEER_GIFT, "Duda", 1));
        enqueue(&mut q, banner_of(lv::CHEER_FOLLOW, "Eva", 0));
        let order: Vec<u8> = std::iter::from_fn(|| take_next(&mut q)).map(|b| b.kind).collect();
        assert_eq!(order, vec![lv::CHEER_GIFT, lv::CHEER_FOLLOW, lv::EVENT_LEVEL, lv::EVENT_JOIN]);
    }

    #[test]
    fn big_moments_wait_once_and_play_at_most_every_twenty_seconds() {
        let mut q = VecDeque::new();
        wait_moment(&mut q, "tt-a", 0.0);
        wait_moment(&mut q, "tt-a", 1.0);
        wait_moment(&mut q, "tt-b", 2.0);
        assert_eq!(q.len(), 2);
        for i in 0..10 {
            wait_moment(&mut q, &format!("tt-x{i}"), 3.0);
        }
        assert_eq!(q.len(), MOMENTS_WAITING);
        assert!(is_moment(lv::EVENT_LEVEL) && is_moment(lv::EVENT_GOAL) && !is_moment(lv::CHEER_GIFT));
        assert!(moment_ready(None, 0.0));
        assert!(!moment_ready(Some(10.0), 10.0 + MOMENT_GAP_SECS - 0.1));
        assert!(moment_ready(Some(10.0), 10.0 + MOMENT_GAP_SECS));
        let mut q: VecDeque<(String, f64)> = [("tt-old", 0.0), ("tt-gone", 90.0), ("tt-here", 95.0), ("tt-next", 96.0)].map(|(a, t)| (a.to_string(), t)).into();
        assert_eq!(next_moment(&mut q, Some(90.0), 100.0, |_| true), None, "too soon after the last one");
        assert_eq!(q.len(), 4);
        assert_eq!(next_moment(&mut q, None, 100.0, |a| a != "tt-gone").as_deref(), Some("tt-here"), "stale and off-screen ones are dropped");
        assert_eq!(q.len(), 1);
    }

    #[test]
    fn rankings_take_the_tip_spot_and_fade_in_and_out() {
        assert_eq!(rank_at(1.0, 2), None, "the tip has the spot");
        assert_eq!(rank_at(20.0, 0), None);
        let (_, mid) = rank_at(TIP_SHOWN_SECS + 3.0, 2).unwrap();
        assert!(mid > 0.99);
        let (_, edge) = rank_at(TIP_SHOWN_SECS + RANK_FADE * 0.5 + 0.1, 2).unwrap();
        assert!(edge < 0.2, "it fades in");
        let (_, end) = rank_at(TIP_SECS - 0.05, 2).unwrap();
        assert!(end < 0.2, "and out before the tip comes back");
        let seen: std::collections::HashSet<usize> = (0..600).filter_map(|i| rank_at(i as f32 * 0.5, 3).map(|r| r.0)).collect();
        assert_eq!(seen.len(), 3, "every card gets its turn");
    }

    #[test]
    fn tips_come_and_go_instead_of_staying_on_screen() {
        assert!(tip_shown(1.0));
        assert!(!tip_shown(TIP_SHOWN_SECS + 1.0));
        assert!(tip_shown(TIP_SECS + 1.0));
    }

    #[test]
    fn duels_rallies_and_rescues_have_banners_ranks_and_moments() {
        assert_eq!(banner_of(lv::EVENT_DUEL, "Ana", 0).title, "Duelo: Ana!");
        assert_eq!(banner_of(lv::EVENT_DUEL, "Ana", 0).line, "Quem vai vencer?");
        assert_eq!(banner_of(lv::EVENT_DUEL_WON, "Ana", 0).title, "Ana venceu o duelo!");
        assert_eq!(banner_of(lv::EVENT_RALLY, "", 0).title, "Um chefe apareceu!");
        assert_eq!(banner_of(lv::EVENT_RALLY, "", 0).line, "Todos para a batalha!");
        assert_eq!(banner_of(lv::EVENT_RALLY_WON, "", 0).title, "O chefe caiu!");
        assert!(banner_of(lv::EVENT_RALLY_WON, "Bia", 0).line.contains("Bia"));
        assert_eq!(banner_of(lv::EVENT_COMMUNITY, "", 0).line, "Festival para todos");
        assert_eq!(banner_of(lv::EVENT_RESCUE, "Caio", 0).title, "Caio salvou um amigo!");
        for k in [lv::EVENT_DUEL, lv::EVENT_DUEL_WON, lv::EVENT_RALLY, lv::EVENT_RALLY_WON, lv::EVENT_COMMUNITY, lv::EVENT_RESCUE] {
            assert_ne!(color_of(k), LEAF);
            assert!(rank(k) > rank(lv::CHEER_GIFT) && rank(k) < rank(lv::EVENT_JOIN));
        }
        assert!(rank(lv::EVENT_RALLY) < rank(lv::EVENT_DUEL));
        assert!(is_moment(lv::EVENT_DUEL_WON) && is_moment(lv::EVENT_RALLY_WON) && is_moment(lv::EVENT_RESCUE));
        assert!(!is_moment(lv::EVENT_DUEL) && !is_moment(lv::EVENT_RALLY) && !is_moment(lv::EVENT_COMMUNITY));
    }

    #[test]
    fn stingers_mark_new_spotlights_and_live_events_once() {
        use crate::audio::Stinger;
        let start = StingerWatch::default();
        assert_eq!(shot_stinger(start, 0.0, None), None);
        assert_eq!(shot_stinger(start, 18.0, None), Some(Stinger::Gift));
        let after = StingerWatch { gift_until: 18.0, moment_at: None };
        assert_eq!(shot_stinger(after, 18.0, None), None);
        assert_eq!(shot_stinger(after, 18.0, Some(40.0)), Some(Stinger::Moment));
        assert_eq!(shot_stinger(StingerWatch { gift_until: 18.0, moment_at: Some(40.0) }, 18.0, Some(40.0)), None);
        let kinds = [lv::EVENT_DUEL, lv::EVENT_JOIN, lv::EVENT_DUEL, lv::EVENT_RALLY, lv::EVENT_DUEL_WON];
        assert_eq!(event_stingers(kinds.into_iter()), vec![Stinger::DuelStart, Stinger::Rally, Stinger::DuelEnd]);
    }

    #[test]
    fn auras_breathe_gently() {
        for i in 0..100 {
            let p = pulse(i as f32 * 0.1, lv::CHEER_GIFT);
            assert!((0.85..=1.15).contains(&p));
        }
    }
}
