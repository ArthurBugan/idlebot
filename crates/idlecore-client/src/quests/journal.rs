use bevy::prelude::*;
use idlecore_core::quests as q;

use super::{reward_line, wait_line, Daily, Line, QuestLog, Track, WheelList};
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::ui::panel::{CommandPanel, Tab, TabContent};
use crate::ui::theme::{self, ButtonKind};

#[derive(Component)]
pub(super) struct Body;

#[derive(Component, Clone, Copy)]
pub(super) enum Click {
    Pin(Track),
    Chapter(u8),
    Daily(u8),
    Swap(u8),
    Tracker,
}

pub(super) fn spawn_tab(mut commands: Commands) {
    commands.spawn((
        Name::new("journal_tab"),
        TabContent(Tab::Journal),
        Node { flex_direction: FlexDirection::Column, display: Display::None, ..default() },
        children![(
            Body,
            WheelList(Tab::Journal),
            crate::plugins::camera::WheelBlocker,
            Interaction::default(),
            Node { column_gap: Val::Px(theme::SPACE_5), max_height: Val::Vh(crate::ui::panel::list_height(62.0)), overflow: Overflow::scroll_y(), ..default() },
            ScrollPosition::default(),
        )],
    ));
}

pub(super) fn button(parent: &mut ChildSpawnerCommands, label: &str, kind: ButtonKind, enabled: bool, click: impl Bundle) {
    let mut b = parent.spawn((theme::button_node(), theme::button_paint(kind, enabled), children![theme::button_label(label, kind, enabled)]));
    if enabled {
        b.insert((Interaction::default(), click));
    }
}

fn column(width: f32) -> Node {
    Node { width: Val::Px(width), flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_3), ..default() }
}

fn meter(parent: &mut ChildSpawnerCommands, have: u32, need: u32) {
    let done = have >= need;
    let (top, bottom) = if done { (Color::srgb(0.70, 0.95, 0.40), Color::srgb(0.30, 0.62, 0.16)) } else { (Color::srgb(1.0, 0.82, 0.42), Color::srgb(0.70, 0.45, 0.14)) };
    parent.spawn(theme::bar_track(6.0)).with_child(theme::bar_fill(top, bottom, have as f32 / need.max(1) as f32));
}

struct Row<'a> {
    label: String,
    hint: Option<String>,
    have: u32,
    need: u32,
    pinned: bool,
    track: Track,
    reward: Option<&'a str>,
}

fn objective(parent: &mut ChildSpawnerCommands, r: Row, extra: impl FnOnce(&mut ChildSpawnerCommands)) {
    let done = r.have >= r.need;
    let edge = if r.pinned { theme::GOLD_BRIGHT } else { theme::CARD_BORDER };
    parent
        .spawn((
            Interaction::default(),
            Click::Pin(r.track),
            theme::card_node(),
            theme::vgrad(theme::CARD_TOP, theme::CARD_BOTTOM),
            BorderColor::all(edge),
        ))
        .with_children(|c| {
            c.spawn(Node { justify_content: JustifyContent::SpaceBetween, column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|h| {
                h.spawn((theme::text(r.label, theme::FONT_BODY, if done { theme::GOOD } else { theme::TEXT_TITLE }), Node { flex_shrink: 1.0, ..default() }));
                let count = if done { "Feito".to_string() } else { format!("{}/{}", r.have, r.need) };
                h.spawn((theme::text(count, theme::FONT_LABEL, if done { theme::GOOD } else { theme::TEXT_GOLD }), Node { flex_shrink: 0.0, ..default() }));
            });
            if let Some(hint) = r.hint.filter(|_| !done) {
                c.spawn(theme::text(hint, theme::FONT_CAPTION, theme::TEXT_MUTED));
            }
            if r.need > 1 && !done {
                meter(c, r.have, r.need);
            }
            if let Some(reward) = r.reward {
                c.spawn(theme::text(reward, theme::FONT_LABEL, theme::TEXT_GOLD));
            }
            extra(c);
        });
}

fn story(parent: &mut ChildSpawnerCommands, log: &QuestLog, line: &Line) {
    let Some(c) = q::chapter(line.chapter) else {
        parent.spawn(theme::section_header("História completa"));
        parent.spawn(theme::text("Você venceu todas as regiões. As tarefas do dia e a Coleção [L] continuam.", theme::FONT_BODY, theme::TEXT_BODY));
        return;
    };
    let (lo, hi) = c.band();
    parent.spawn(theme::text(format!("Capítulo {} de {} · {} · nível {lo}–{hi}", line.chapter + 1, q::CHAPTERS.len(), c.place), theme::FONT_LABEL, theme::TEXT_MUTED));
    parent.spawn(theme::section_header(c.title));
    parent.spawn(theme::text(c.intro, theme::FONT_BODY, theme::TEXT_BODY));
    parent.spawn(theme::text(format!("Recompensa: {}", reward_line(&c.reward())), theme::FONT_LABEL, theme::TEXT_GOLD));
    let ready = line.ready();
    let label = if ready { "Receber recompensa" } else { "Complete os objetivos" };
    parent.spawn(Node { justify_content: JustifyContent::FlexStart, ..default() }).with_children(|r| button(r, label, ButtonKind::Primary, ready, Click::Chapter(line.chapter)));
    for (i, g) in c.goals.iter().enumerate() {
        let track = Track::Goal(i);
        let row = Row { label: g.label(c), hint: Some(g.hint(c)), have: line.have(i), need: g.need, pinned: log.pins.contains(&track), track, reward: None };
        objective(parent, row, |_| {});
    }
}

fn dailies(parent: &mut ChildSpawnerCommands, log: &QuestLog, d: &Daily, reset: u64) {
    parent.spawn(theme::section_header("Tarefas do dia"));
    parent.spawn(theme::text(format!("Renovam em {} (meia-noite, {})", wait_line(reset), q::DAY_LABEL), theme::FONT_LABEL, theme::TEXT_MUTED));
    for i in 0..d.tasks.len() {
        let Some((t, have, need)) = d.task(i) else { continue };
        let track = Track::Daily(i);
        let reward = reward_line(&t.reward(d.level));
        let row = Row { label: t.label(d.level), hint: None, have, need, pinned: log.pins.contains(&track), track, reward: Some(&reward) };
        objective(parent, row, |c| {
            if d.paid(i) {
                c.spawn(theme::text("Recompensa recebida", theme::FONT_LABEL, theme::GOOD));
                return;
            }
            c.spawn(Node { column_gap: Val::Px(theme::SPACE_3), margin: UiRect::top(Val::Px(theme::SPACE_1)), ..default() }).with_children(|r| {
                if d.ready(i) {
                    button(r, "Receber", ButtonKind::Primary, true, Click::Daily(i as u8));
                } else if !d.rerolled {
                    button(r, "Trocar tarefa", ButtonKind::Secondary, true, Click::Swap(i as u8));
                }
            });
        });
    }
    let swap = if d.rerolled { "Troca de hoje já usada." } else { "Você pode trocar 1 tarefa por dia." };
    parent.spawn(theme::text(swap, theme::FONT_LABEL, theme::TEXT_MUTED));
    parent.spawn(theme::text("Clique num objetivo para fixá-lo na tela (até 3).", theme::FONT_LABEL, theme::TEXT_MUTED));
    let label = if log.hidden { "Mostrar objetivos na tela" } else { "Esconder objetivos da tela" };
    parent.spawn(Node { justify_content: JustifyContent::FlexStart, ..default() }).with_children(|r| button(r, label, ButtonKind::Secondary, true, Click::Tracker));
}

type Shown = (Option<Line>, Option<Daily>, Vec<Track>, bool, u64);

pub(super) fn rebuild(mut commands: Commands, panel: Res<CommandPanel>, log: Res<QuestLog>, body: Query<Entity, With<Body>>, mut shown: Local<Option<Shown>>) {
    if !panel.is_open(Tab::Journal) {
        *shown = None;
        return;
    }
    let reset = q::secs_to_reset(crate::time_ext::now_unix_secs());
    let key: Shown = (log.line.clone(), log.daily.clone(), log.pins.clone(), log.hidden, reset / 60);
    if shown.as_ref() == Some(&key) {
        return;
    }
    *shown = Some(key);
    let Ok(body) = body.single() else { return };
    commands.entity(body).despawn_children();
    commands.entity(body).with_children(|b| {
        let (Some(line), Some(daily)) = (&log.line, &log.daily) else {
            b.spawn(theme::text("Abrindo o diário...", theme::FONT_BODY, theme::TEXT_MUTED));
            return;
        };
        b.spawn(column(560.0)).with_children(|c| story(c, &log, line));
        b.spawn(column(400.0)).with_children(|c| dailies(c, &log, daily, reset));
    });
}

pub(super) fn clicks(q: Query<(&Interaction, &Click), Changed<Interaction>>, mut net: ResMut<Net>, mut log: ResMut<QuestLog>) {
    use crate::net::gen::{claim_chapter_reducer::claim_chapter, claim_daily_reducer::claim_daily, reroll_daily_reducer::reroll_daily};
    let pressed: Vec<Click> = q.iter().filter(|(i, _)| **i == Interaction::Pressed).map(|(_, c)| *c).collect();
    let Some(click) = pressed.iter().find(|c| !matches!(c, Click::Pin(_))).or(pressed.first()) else { return };
    let tx = net.sender();
    match *click {
        Click::Pin(t) => log.toggle_pin(t),
        Click::Tracker => log.hidden = !log.hidden,
        Click::Chapter(n) => send_reducer(&mut net, |r| r.claim_chapter_then(n, reducer_report("claim_chapter", tx, 0))),
        Click::Daily(i) => send_reducer(&mut net, |r| r.claim_daily_then(i, reducer_report("claim_daily", tx, 0))),
        Click::Swap(i) => send_reducer(&mut net, |r| r.reroll_daily_then(i, reducer_report("reroll_daily", tx, 0))),
    }
    crate::audio::emit(crate::audio::Cue::UiConfirm, 0.25);
}
