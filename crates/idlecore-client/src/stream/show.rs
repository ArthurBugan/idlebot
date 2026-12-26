use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::text::TextLayoutInfo;
use spacetimedb_sdk::Table;

use crate::net::gen::live_duel_table::LiveDuelTableAccess;
use crate::net::gen::live_goal_table::LiveGoalTableAccess;
use crate::net::gen::live_rally_table::LiveRallyTableAccess;
use crate::net::gen::live_viewer_table::LiveViewerTableAccess;
use crate::ui::theme;

pub const GOAL_HEIGHT: f32 = 30.0;
pub const CHIP_HEIGHT: f32 = 24.0;
pub const ROW_GAP: f32 = 4.0;
pub const EDGE_GAP: f32 = 6.0;
pub const FILL_RATE: f32 = 3.5;
pub const WINNER_SHOWN_MS: u64 = 5000;
const INK: f32 = 0.034;
const OVER_ALL: f32 = 45.0;
const READ_SECS: f64 = 0.25;
const TRACK: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
const MARK_PLATE: Color = Color::srgba(0.30, 0.04, 0.04, 0.85);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub left: f32,
    pub top: f32,
    pub width: f32,
}

pub fn show_spot(width: f32, height: f32) -> Spot {
    let f = super::fit(width, height);
    Spot { left: f.left, top: f.clear_top + EDGE_GAP, width: f.feed_width }
}

pub fn goal_words(kind: u8) -> &'static str {
    match kind {
        1 => "monstros",
        2 => "peixes",
        3 => "materiais",
        _ => "pontos de aventura",
    }
}

pub fn clock(ms: u64) -> String {
    let s = ms.div_ceil(1000);
    format!("{}:{:02}", s / 60, s % 60)
}

pub fn goal_line(kind: u8, progress: u32, target: u32, reward_left_ms: u64) -> String {
    if reward_left_ms > 0 {
        return format!("Festival da comunidade! {}", clock(reward_left_ms));
    }
    format!("Comunidade: {}/{} {}", progress.min(target), target, goal_words(kind))
}

pub fn goal_fraction(progress: u32, target: u32, rewarding: bool) -> f32 {
    if rewarding {
        return 1.0;
    }
    if target == 0 { 0.0 } else { (progress as f32 / target as f32).clamp(0.0, 1.0) }
}

pub fn fill_toward(current: f32, want: f32, dt: f32) -> f32 {
    let next = current + (want - current) * (1.0 - (-dt * FILL_RATE).exp());
    if (next - want).abs() < 0.001 { want } else { next }
}

pub fn rally_chip(left_ms: u64) -> String {
    format!("CHEFE  {}", clock(left_ms))
}

pub fn duel_chip(a: &str, b: &str, hits_a: u8, hits_b: u8, winner: Option<&str>) -> String {
    match winner {
        Some(w) => format!("{w} venceu o duelo!"),
        None => format!("{a} {hits_a}  VS  {hits_b} {b}"),
    }
}

pub fn rally_active(started_ms: u64, until_ms: u64, now_ms: u64) -> bool {
    started_ms <= now_ms + 2000 && now_ms < until_ms
}

pub fn duel_shown(until_ms: u64, decided: bool, now_ms: u64) -> bool {
    now_ms < until_ms || decided && now_ms < until_ms + WINNER_SHOWN_MS
}

pub fn mark_pulse(clock: f32) -> f32 {
    1.0 + 0.15 * (clock * 4.0).sin().abs()
}

#[derive(Clone, Debug, PartialEq)]
struct GoalView {
    kind: u8,
    progress: u32,
    target: u32,
    round: u32,
    reward_until_ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
struct RallyView {
    id: u8,
    at: Vec2,
    until_ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
struct DuelView {
    a: String,
    b: String,
    hits_a: u8,
    hits_b: u8,
    winner: Option<String>,
    until_ms: u64,
}

#[derive(Resource, Default)]
struct ShowState {
    goal: Option<GoalView>,
    rallies: Vec<RallyView>,
    duel: Option<DuelView>,
    fill: f32,
    round: u32,
}

#[derive(Component)]
struct ShowColumn;

#[derive(Component)]
struct GoalBox;

#[derive(Component)]
struct GoalText;

#[derive(Component)]
struct GoalFill;

#[derive(Component)]
struct RallyChip;

#[derive(Component)]
struct DuelChip;

#[derive(Component)]
struct ChipText;

#[derive(Component)]
struct RallyMark(u8);

#[derive(Component)]
struct RallyMarkText;

pub fn register(app: &mut App) {
    app.init_resource::<ShowState>()
        .add_systems(Startup, spawn_show)
        .add_systems(Update, (read_show, place_show, draw_goal, draw_chips, mark_rallies, shape_marks).chain());
}

fn chip(tag: impl Component, ink: Color, edge: Color) -> impl Bundle {
    (
        tag,
        Node {
            height: Val::Px(CHIP_HEIGHT),
            padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_1)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(theme::RADIUS_LG)),
            align_items: AlignItems::Center,
            display: Display::None,
            ..default()
        },
        BackgroundColor(Color::srgba(0.07, 0.05, 0.04, 0.86)),
        BorderColor::all(edge),
        children![(ChipText, theme::text("", theme::FONT_LABEL, ink))],
    )
}

fn spawn_show(mut commands: Commands) {
    commands
        .spawn((
            Name::new("live-show"),
            ShowColumn,
            Node { position_type: PositionType::Absolute, left: Val::Px(20.0), top: Val::Px(66.0), width: Val::Px(380.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(ROW_GAP), ..default() },
            GlobalZIndex(505),
            Pickable::IGNORE,
            Visibility::Hidden,
        ))
        .with_children(|col| {
            col.spawn((
                GoalBox,
                Node {
                    height: Val::Px(GOAL_HEIGHT),
                    padding: UiRect::axes(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_1)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    row_gap: Val::Px(2.0),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.07, 0.05, 0.04, 0.82)),
                BorderColor::all(theme::GOLD.with_alpha(0.55)),
            ))
            .with_children(|b| {
                b.spawn((GoalText, theme::text("", theme::FONT_LABEL, theme::TEXT_TITLE)));
                b.spawn((Node { width: Val::Percent(100.0), height: Val::Px(6.0), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() }, BackgroundColor(TRACK)))
                    .with_child((GoalFill, Node { width: Val::Percent(0.0), height: Val::Percent(100.0), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() }, BackgroundColor(theme::GOOD)));
            });
            col.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(theme::SPACE_2), ..default() }).with_children(|row| {
                row.spawn(chip(RallyChip, theme::TEXT_ON_ACCENT, theme::BAD));
                row.spawn(chip(DuelChip, theme::TEXT_GOLD, theme::GOLD_BRIGHT));
            });
        });
}

fn read_show(time: Res<Time>, net: Res<crate::net::plugin::Net>, mut state: ResMut<ShowState>, mut next: Local<f64>) {
    let now = time.elapsed_secs_f64();
    if now < *next {
        return;
    }
    *next = now + READ_SECS;
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    let now_ms = crate::time_ext::now_unix_ms();
    let goal = conn.db.live_goal().iter().min_by_key(|g| g.id).map(|g| GoalView { kind: g.kind, progress: g.progress, target: g.target, round: g.round, reward_until_ms: g.reward_until_ms });
    let mut rallies: Vec<RallyView> = conn
        .db
        .live_rally()
        .iter()
        .filter(|r| rally_active(r.started_ms, r.until_ms, now_ms))
        .map(|r| RallyView { id: r.id, at: crate::floating_origin::server_to_local(r.x, r.y), until_ms: r.until_ms })
        .collect();
    rallies.sort_by_key(|r| r.until_ms);
    let nick = |a: &str| conn.db.live_viewer().address().find(&a.to_string()).map_or_else(|| a.to_string(), |v| v.nickname);
    let duel = conn
        .db
        .live_duel()
        .iter()
        .filter(|d| duel_shown(d.until_ms, !d.winner.is_empty(), now_ms))
        .max_by_key(|d| d.started_ms)
        .map(|d| DuelView { a: nick(&d.a), b: nick(&d.b), hits_a: d.hits_a, hits_b: d.hits_b, winner: (!d.winner.is_empty()).then(|| nick(&d.winner)), until_ms: d.until_ms });
    if state.goal != goal {
        state.goal = goal;
    }
    if state.rallies != rallies {
        state.rallies = rallies;
    }
    if state.duel != duel {
        state.duel = duel;
    }
}

fn place_show(windows: Query<&Window, Changed<Window>>, mut column: Query<&mut Node, With<ShowColumn>>) {
    let Ok(w) = windows.single() else { return };
    let s = show_spot(w.width(), w.height());
    for mut n in &mut column {
        n.left = Val::Px(s.left);
        n.top = Val::Px(s.top);
        n.width = Val::Px(s.width);
    }
}

#[allow(clippy::type_complexity)]
fn draw_goal(
    time: Res<Time>,
    mut state: ResMut<ShowState>,
    mut column: Query<&mut Visibility, With<ShowColumn>>,
    mut boxes: Query<&mut Node, (With<GoalBox>, Without<GoalFill>)>,
    mut texts: Query<&mut Text, With<GoalText>>,
    mut fills: Query<(&mut Node, &mut BackgroundColor), (With<GoalFill>, Without<GoalBox>)>,
) {
    let now_ms = crate::time_ext::now_unix_ms();
    let anything = super::admin::wide() && (state.goal.is_some() || !state.rallies.is_empty() || state.duel.is_some());
    for mut v in &mut column {
        v.set_if_neq(if anything { Visibility::Inherited } else { Visibility::Hidden });
    }
    let Some(g) = state.goal.clone() else {
        for mut n in &mut boxes {
            if n.display != Display::None {
                n.display = Display::None;
            }
        }
        return;
    };
    for mut n in &mut boxes {
        if n.display != Display::Flex {
            n.display = Display::Flex;
        }
    }
    let reward_left = g.reward_until_ms.saturating_sub(now_ms);
    if g.round != state.round {
        state.round = g.round;
        state.fill = 0.0;
    }
    let want = goal_fraction(g.progress, g.target, reward_left > 0);
    let fill = fill_toward(state.fill, want, time.delta_secs());
    if fill != state.fill {
        state.fill = fill;
    }
    let line = goal_line(g.kind, g.progress, g.target, reward_left);
    for mut t in &mut texts {
        if t.0 != line {
            t.0.clone_from(&line);
        }
    }
    let ink = if reward_left > 0 { theme::GOLD_BRIGHT } else { theme::GOOD };
    for (mut n, mut bg) in &mut fills {
        let w = Val::Percent(fill * 100.0);
        if n.width != w {
            n.width = w;
        }
        bg.set_if_neq(BackgroundColor(ink));
    }
}

#[allow(clippy::type_complexity)]
fn draw_chips(
    time: Res<Time>,
    state: Res<ShowState>,
    mut rally: Query<(&mut Node, &mut BackgroundColor, &Children), (With<RallyChip>, Without<DuelChip>)>,
    mut duel: Query<(&mut Node, &Children), (With<DuelChip>, Without<RallyChip>)>,
    mut texts: Query<&mut Text, With<ChipText>>,
) {
    let now_ms = crate::time_ext::now_unix_ms();
    let glow = 0.55 + 0.35 * (time.elapsed_secs() * 4.0).sin().abs();
    let rally_text = state.rallies.first().map(|r| rally_chip(r.until_ms.saturating_sub(now_ms)));
    let duel_text = state.duel.as_ref().map(|d| duel_chip(&d.a, &d.b, d.hits_a, d.hits_b, d.winner.as_deref()));
    let mut set = |kids: &Children, line: &Option<String>| {
        let Some(line) = line else { return };
        for k in kids.iter() {
            if let Ok(mut t) = texts.get_mut(k) {
                if t.0 != *line {
                    t.0.clone_from(line);
                }
            }
        }
    };
    for (mut n, mut bg, kids) in &mut rally {
        let d = if rally_text.is_some() { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
        bg.0 = Color::srgba(0.45 * glow, 0.05, 0.05, 0.9);
        set(kids, &rally_text);
    }
    for (mut n, kids) in &mut duel {
        let d = if duel_text.is_some() { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
        set(kids, &duel_text);
    }
}

fn mark_rallies(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<ShowState>,
    zoom: Res<crate::plugins::camera::CameraZoom>,
    mut marks: Query<(Entity, &RallyMark, &mut Transform)>,
) {
    let size = mark_pulse(time.elapsed_secs()) * crate::net::plugin::live_name_scale(zoom.scale) / INK * 1.3;
    let spot = |at: Vec2| (at + Vec2::Y * crate::player::PLAYER_SIZE * 1.3).extend(crate::world_floor::prop_depth(at.y) + OVER_ALL);
    let mut have = Vec::new();
    for (e, m, mut t) in &mut marks {
        match state.rallies.iter().find(|r| r.id == m.0) {
            Some(r) => {
                t.translation = spot(r.at);
                t.scale = Vec3::splat(size);
                have.push(m.0);
            }
            None => commands.entity(e).despawn(),
        }
    }
    for r in state.rallies.iter().filter(|r| !have.contains(&r.id)) {
        commands
            .spawn((Name::new("live-rally-mark"), RallyMark(r.id), Sprite { color: MARK_PLATE, custom_size: Some(Vec2::ZERO), ..default() }, Anchor::BOTTOM_CENTER, Transform::from_translation(spot(r.at)).with_scale(Vec3::splat(size))))
            .with_child((
                RallyMarkText,
                Text2d::new("CHEFE"),
                TextFont { font: crate::ui::panel::ui_font().into(), font_size: 30.0.into(), ..default() },
                TextColor(theme::TEXT_ON_ACCENT),
                Anchor::BOTTOM_CENTER,
                Transform::from_xyz(0.0, 0.3, 0.1).with_scale(Vec3::splat(INK)),
            ));
    }
}

fn shape_marks(texts: Query<(&TextLayoutInfo, &ChildOf), With<RallyMarkText>>, mut plates: Query<&mut Sprite, With<RallyMark>>) {
    for (info, parent) in &texts {
        let want = Some(info.size * INK + Vec2::new(0.9, 0.6));
        if let Ok(mut s) = plates.get_mut(parent.parent()) {
            if info.size.x > 0.0 && s.custom_size != want {
                s.custom_size = want;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::{SAFE_BOTTOM, SAFE_LEFT, SAFE_RIGHT, SAFE_TOP};

    const SHOW_HEIGHT: f32 = GOAL_HEIGHT + ROW_GAP + CHIP_HEIGHT;
    const TOP_ROW_HEIGHT: f32 = 44.0;
    const TIP_HEIGHT: f32 = 34.0;
    const CARD_HEIGHT: f32 = 130.0;
    const BANNER_HEIGHT: f32 = 96.0;

    impl Spot {
        fn rect(&self) -> Rect {
            Rect::new(self.left, self.top, self.left + self.width, self.top + SHOW_HEIGHT)
        }
    }

    fn taken(width: f32, height: f32) -> Vec<Rect> {
        let f = crate::stream::fit(width, height);
        let row = |x: f32, y: f32, w: f32, h: f32| Rect::new(x, y, x + w, y + h);
        let feed_h = f.feed_lines as f32 * crate::stream::TOAST_ROW;
        let feed_x = if f.feed_left { f.left } else { width - f.left - f.feed_width };
        let card_top = height - f.card_bottom - CARD_HEIGHT;
        vec![
            row(f.left, f.top, f.tip_width.min(width - 2.0 * f.left), TOP_ROW_HEIGHT),
            row(f.left, f.tip_top, f.tip_width, TIP_HEIGHT),
            row(feed_x, f.feed_top, f.feed_width, feed_h),
            row(f.left, card_top, width - 2.0 * f.left, CARD_HEIGHT),
            row(0.0, card_top - crate::stream::CARD_GAP - BANNER_HEIGHT, width, BANNER_HEIGHT),
        ]
    }

    fn clear_of(w: f32, h: f32) {
        let mine = show_spot(w, h).rect();
        for r in taken(w, h) {
            assert!(mine.intersect(r).is_empty(), "{w}x{h}: {mine:?} overlaps {r:?}");
        }
        assert!(mine.min.x >= 0.0 && mine.max.x <= w && mine.min.y >= 0.0 && mine.max.y <= h);
    }

    #[test]
    fn the_show_column_fits_portrait_without_covering_anything_or_the_tiktok_buttons() {
        for (w, h) in [(1080.0, 1920.0), (540.0, 960.0)] {
            clear_of(w, h);
            let r = show_spot(w, h).rect();
            assert!(r.min.y >= h * SAFE_TOP);
            assert!(r.max.y <= h * (1.0 - SAFE_BOTTOM));
            assert!(r.min.x >= w * SAFE_LEFT - 0.5);
            assert!(r.max.x <= w * (1.0 - SAFE_RIGHT));
            assert!(r.max.y <= crate::stream::fit(w, h).clear_bottom);
        }
    }

    #[test]
    fn the_show_column_fits_wide_under_the_top_row() {
        clear_of(1920.0, 1080.0);
        let r = show_spot(1920.0, 1080.0).rect();
        assert!(r.min.y < 120.0, "just under the top row");
        assert!(r.max.x < 1920.0 / 2.0, "on the left, away from the feed");
    }

    #[test]
    fn the_goal_line_reads_naturally() {
        assert_eq!(goal_line(0, 140, 300, 0), "Comunidade: 140/300 pontos de aventura");
        assert_eq!(goal_line(0, 320, 300, 0), "Comunidade: 300/300 pontos de aventura");
        assert_eq!(goal_line(0, 300, 300, 25_000), "Festival da comunidade! 0:25");
        assert_eq!(clock(61_000), "1:01");
        assert_eq!(clock(500), "0:01");
    }

    #[test]
    fn the_bar_fills_smoothly_and_settles() {
        assert_eq!(goal_fraction(150, 300, false), 0.5);
        assert_eq!(goal_fraction(5, 0, false), 0.0);
        assert_eq!(goal_fraction(5, 300, true), 1.0);
        let mut f = 0.0;
        let step = fill_toward(f, 1.0, 1.0 / 60.0);
        assert!(step > 0.0 && step < 0.2);
        for _ in 0..600 {
            f = fill_toward(f, 0.7, 1.0 / 60.0);
        }
        assert_eq!(f, 0.7);
    }

    #[test]
    fn rally_and_duel_chips_say_what_is_happening() {
        assert_eq!(rally_chip(42_000), "CHEFE  0:42");
        assert_eq!(duel_chip("Ana", "Bia", 3, 2, None), "Ana 3  VS  2 Bia");
        assert_eq!(duel_chip("Ana", "Bia", 3, 2, Some("Ana")), "Ana venceu o duelo!");
        assert!(rally_active(1000, 5000, 3000));
        assert!(!rally_active(1000, 5000, 5000));
        assert!(!rally_active(10_000, 20_000, 3000));
        assert!(duel_shown(5000, false, 4000));
        assert!(!duel_shown(5000, false, 5001));
        assert!(duel_shown(5000, true, 5000 + WINNER_SHOWN_MS - 1));
        assert!(!duel_shown(5000, true, 5000 + WINNER_SHOWN_MS));
    }

    #[test]
    fn the_boss_marker_pulses_gently() {
        for i in 0..100 {
            let p = mark_pulse(i as f32 * 0.07);
            assert!((1.0..=1.15).contains(&p));
        }
        assert_eq!(goal_words(0), "pontos de aventura");
    }
}
