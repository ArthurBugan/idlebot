use bevy::prelude::*;
use bevy::ui::FocusPolicy;
use idlecore_core::idle_config as ic;

use crate::audio::{emit, Cue};
use crate::net::gen::claim_idle_gains_reducer::claim_idle_gains;
use crate::net::gen::IdleGainTableAccess;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::plugins::camera::WheelBlocker;
use crate::ui::theme::{self, ButtonKind};
use crate::ui::{kit, panel};

const CARD_W: f32 = 420.0;
const CALM_SECS: f32 = 1.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gain {
    xp: u64,
    gold: u64,
    away: u64,
    cut: u32,
}

#[derive(Resource, Default)]
pub struct Welcome {
    open: Option<Gain>,
    passed: Option<(String, u64)>,
    calm: f32,
}

impl Welcome {
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    fn offer(&mut self, who: &str, g: Gain) -> bool {
        let total = g.xp + g.gold;
        let passed = self.passed.as_ref().filter(|p| p.0 == who).map(|p| p.1);
        if passed.is_some_and(|p| total < p) {
            self.passed = Some((who.to_string(), total));
        }
        if !ic::worth_showing(g.xp, g.gold, g.away) || passed.is_some_and(|p| total <= p) {
            return false;
        }
        self.passed = Some((who.to_string(), total));
        self.open = Some(g);
        true
    }
}

#[derive(Component)]
pub struct WelcomeRoot;

#[derive(Component)]
pub struct FirstChoice;

#[derive(Component, Clone, Copy, PartialEq)]
enum Click {
    Collect,
    Later,
}

pub struct WelcomePlugin;

impl Plugin for WelcomePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Welcome>()
            .add_systems(PreUpdate, keys.after(crate::settings::KeysReady))
            .add_systems(Update, (watch, clicks, draw).chain());
    }
}

fn collect(net: &mut Net) {
    let tx = net.sender();
    send_reducer(net, |r| r.claim_idle_gains_then(reducer_report("claim_idle_gains", tx, 0)));
    emit(Cue::Coins, 0.5);
}

fn answer(click: Click, welcome: &mut Welcome, net: &mut Net) {
    welcome.open = None;
    match click {
        Click::Collect => collect(net),
        Click::Later => emit(Cue::UiClose, 0.4),
    }
}

fn keys(mut keys: ResMut<ButtonInput<KeyCode>>, mut welcome: ResMut<Welcome>, mut net: ResMut<Net>) {
    if !welcome.is_open() {
        return;
    }
    let click = if [KeyCode::KeyT, KeyCode::Enter].iter().any(|k| keys.just_pressed(*k)) {
        Click::Collect
    } else if keys.just_pressed(KeyCode::Escape) {
        Click::Later
    } else {
        return;
    };
    for k in [KeyCode::KeyT, KeyCode::Enter, KeyCode::Escape] {
        keys.clear_just_pressed(k);
    }
    answer(click, &mut welcome, &mut net);
}

fn clicks(q: Query<(&Interaction, &Click), Changed<Interaction>>, mut welcome: ResMut<Welcome>, mut net: ResMut<Net>) {
    let Some(click) = q.iter().find(|(i, _)| **i == Interaction::Pressed).map(|(_, c)| *c) else { return };
    if welcome.is_open() {
        answer(click, &mut welcome, &mut net);
    }
}

#[allow(clippy::too_many_arguments)]
fn watch(
    time: Res<Time>,
    net: Res<Net>,
    view: Res<crate::status_hud::HudView>,
    tips: Res<crate::onboarding::Onboarding>,
    log: Res<crate::quests::QuestLog>,
    house: Res<crate::housing::HouseBuild>,
    entry: Res<crate::social::TextEntry>,
    mut welcome: ResMut<Welcome>,
) {
    let Some(me) = net.address.as_ref() else {
        if welcome.open.is_some() || welcome.passed.is_some() {
            *welcome = Welcome::default();
        }
        return;
    };
    if welcome.is_open() {
        return;
    }
    let calm = view.hud() && !house.active && !entry.editing() && (tips.done() || log.past_tips());
    let waited = if calm { welcome.calm + time.delta_secs() } else { 0.0 };
    welcome.bypass_change_detection().calm = waited;
    if waited < CALM_SECS {
        return;
    }
    let row = net.conn.lock().unwrap().as_ref().and_then(|c| c.db.idle_gain().player().find(me));
    let Some(row) = row else { return };
    let gain = Gain { xp: row.pending_xp, gold: row.pending_gold, away: row.away_secs, cut: row.cut_pct };
    if welcome.bypass_change_detection().offer(me, gain) {
        welcome.set_changed();
        emit(Cue::UiOpen, 0.4);
    }
}

pub fn collect_label(touch: bool) -> &'static str {
    if touch { "Coletar" } else { "Coletar [T]" }
}

fn button(p: &mut ChildSpawnerCommands, label: &'static str, kind: ButtonKind, click: Click) {
    let node = Node { min_height: Val::Px(if crate::touch::is_touch_device() { 40.0 } else { 30.0 }), min_width: Val::Px(96.0), ..theme::button_node() };
    let mut b = p.spawn((Interaction::default(), click, node, theme::button_paint(kind, true), children![(crate::settings::HintText(label), theme::button_label(crate::settings::hint(label), kind, true))]));
    if click == Click::Collect {
        b.insert(FirstChoice);
    }
}

fn draw(mut commands: Commands, welcome: Res<Welcome>, icons: Option<Res<crate::inventory::ItemIcons>>, old: Query<Entity, With<WelcomeRoot>>, mut shown: Local<Option<Gain>>) {
    if *shown == welcome.open {
        return;
    }
    *shown = welcome.open;
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some(g) = welcome.open else { return };
    commands
        .spawn((
            Name::new("welcome-back"),
            WelcomeRoot,
            Interaction::default(),
            FocusPolicy::Block,
            WheelBlocker,
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
            GlobalZIndex(37),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(CARD_W),
                    max_width: Val::Percent(94.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(theme::SPACE_4),
                    padding: UiRect::all(Val::Px(theme::SPACE_5 + 4.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(panel::FRAME_RADIUS)),
                    ..default()
                },
                theme::surface(),
            ))
            .with_children(|c| card(c, icons.as_deref(), g));
        });
}

fn card(c: &mut ChildSpawnerCommands, icons: Option<&crate::inventory::ItemIcons>, g: Gain) {
    c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_4), ..default() }).with_children(|r| {
        r.spawn(kit::well(48.0)).with_children(|w| kit::icon(w, icons, idlecore_core::crafting::CAMPFIRE, 36.0, true));
        r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: Val::Px(0.0), row_gap: Val::Px(theme::SPACE_2), ..default() }).with_children(|t| {
            t.spawn(theme::text("Bem-vindo de volta", theme::FONT_TITLE + 3.0, theme::GOLD_BRIGHT));
            t.spawn(theme::text(away_line(g.away), theme::FONT_BODY, theme::TEXT_BODY));
        });
    });
    c.spawn(Node { column_gap: Val::Px(theme::SPACE_3), min_height: Val::Px(48.0), ..default() }).with_children(|r| {
        kit::fact(r, "Experiência", format!("+{} XP", g.xp), theme::GOOD);
        kit::fact(r, "Ouro", format!("+{}", g.gold), theme::TEXT_GOLD);
    });
    if let Some(why) = ic::cut_reason(g.cut) {
        c.spawn(theme::text(why, theme::FONT_LABEL, theme::TEXT_BODY));
    }
    c.spawn(Node { justify_content: JustifyContent::FlexEnd, column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|r| {
        button(r, "Depois", ButtonKind::Secondary, Click::Later);
        button(r, collect_label(crate::touch::is_touch_device()), ButtonKind::Primary, Click::Collect);
    });
}

fn away_line(secs: u64) -> String {
    if secs == 0 {
        return "Seu herói descansou enquanto você estava fora.".to_string();
    }
    format!("Seu herói descansou por {} enquanto você estava fora.", ic::away_text(secs))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    fn gain(xp: u64, away: u64) -> Gain {
        Gain { xp, gold: xp / 2, away, cut: 0 }
    }

    #[test]
    fn the_window_comes_once_per_absence_and_never_for_nothing() {
        let mut w = Welcome::default();
        assert!(!w.offer("ana", gain(0, 9_000)) && !w.offer("ana", gain(10, 200)));
        assert!(w.offer("ana", gain(100, 9_000)) && w.is_open());
        w.open = None;
        assert!(!w.offer("ana", gain(100, 9_000)));
        assert!(!w.offer("ana", gain(0, 0)));
        assert!(w.offer("ana", gain(60, 7_200)));
        assert!(w.offer("beto", gain(30, 3_600)));
    }

    #[test]
    fn a_finger_needs_no_key_name() {
        assert!(!collect_label(true).contains('[') && collect_label(false).contains("[T]"));
    }

    fn press(key: KeyCode) -> World {
        let mut w = World::new();
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(key);
        w.insert_resource(keys);
        w.insert_resource(Net::default());
        w.insert_resource(Welcome { open: Some(gain(100, 9_000)), ..default() });
        w.run_system_once(super::keys).unwrap();
        w
    }

    #[test]
    fn collecting_and_leaving_for_later_do_not_leak_the_key_to_the_game() {
        for k in [KeyCode::KeyT, KeyCode::Enter, KeyCode::Escape] {
            let w = press(k);
            assert!(!w.resource::<Welcome>().is_open());
            assert!(!w.resource::<ButtonInput<KeyCode>>().just_pressed(k));
        }
        assert!(press(KeyCode::KeyW).resource::<Welcome>().is_open());
    }
}
