use bevy::prelude::*;
use idlecore_core::tales as tl;
use idlecore_core::quests as q;

use super::{reward_line, wait_line, Daily, Line, QuestLog, Track};
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::ui::kit;
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};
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
    commands.spawn((Name::new("journal_tab"), TabContent(Tab::Journal), kit::tab_root())).with_child((Body, kit::pane_row()));
}

pub(super) fn button(parent: &mut ChildSpawnerCommands, label: &str, kind: ButtonKind, enabled: bool, click: impl Bundle) {
    let mut b = parent.spawn((theme::button_node(), theme::button_paint(kind, enabled), children![theme::button_label(label, kind, enabled)]));
    if enabled {
        b.insert((Interaction::default(), click));
    }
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
            Node { flex_grow: 1.0, flex_shrink: 0.0, max_height: Val::Px(140.0), overflow: Overflow::clip(), justify_content: JustifyContent::Center, row_gap: Val::Px(theme::SPACE_1), padding: UiRect::axes(Val::Px(theme::SPACE_4 - 2.0), Val::Px(theme::SPACE_2)), ..theme::card_node() },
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
                c.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), min_height: Val::Px(26.0), ..default() }).with_children(|b| {
                    b.spawn((theme::text(reward, theme::FONT_LABEL, theme::TEXT_GOLD), Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), ..default() }));
                    extra(b);
                });
            }
        });
}

fn tale_card(parent: &mut ChildSpawnerCommands, log: &QuestLog) {
    let Some(s) = log.tale else { return };
    let (title, line, count) = match (s.tale(), super::tale::next_line(&s, log.level)) {
        (Some(t), Some(line)) => {
            let busy = s.stage(log.level) == Some(super::tale::Stage::Busy) && t.need() > 1;
            (t.title, line, busy.then(|| format!("{}/{}", t.have(&s.bag), t.need())))
        }
        _ => ("Até logo", tl::ENDING.to_string(), None),
    };
    parent
        .spawn((Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), flex_shrink: 0.0, ..theme::card_node() }, theme::vgrad(Color::srgba(0.20, 0.16, 0.36, 0.6), Color::srgba(0.11, 0.09, 0.22, 0.6)), BorderColor::all(Color::srgba(0.66, 0.56, 1.0, 0.45))))
        .with_children(|r| {
            r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: Val::Px(0.0), row_gap: Val::Px(theme::SPACE_1), ..default() }).with_children(|c| {
                c.spawn(theme::text(format!("{} · {title}", tl::STORY), theme::FONT_LABEL, Color::srgb(0.82, 0.76, 1.0)));
                c.spawn(theme::text(line, theme::FONT_BODY, theme::TEXT_TITLE));
                if let Some(known) = s.known() {
                    c.spawn(theme::text(known, theme::FONT_CAPTION, theme::TEXT_BODY));
                }
            });
            if let Some(n) = count {
                r.spawn(kit::pill(n, theme::GOLD_BRIGHT));
            }
        });
}

fn sea_card(parent: &mut ChildSpawnerCommands, log: &QuestLog) {
    use idlecore_core::crossing as cx;
    let Some((v, stage)) = log.sea.and_then(|(id, s)| Some((idlecore_core::villages::get(id)?, s))) else { return };
    parent
        .spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_1), flex_shrink: 0.0, ..theme::card_node() }, theme::vgrad(Color::srgba(0.12, 0.26, 0.38, 0.6), Color::srgba(0.07, 0.15, 0.23, 0.6)), BorderColor::all(Color::srgba(0.50, 0.80, 1.0, 0.45))))
        .with_children(|c| {
            c.spawn(theme::text(cx::QUEST, theme::FONT_LABEL, Color::srgb(0.70, 0.90, 1.0)));
            c.spawn(theme::text(cx::step(v, stage), theme::FONT_BODY, theme::TEXT_TITLE));
            c.spawn(theme::text(cx::hint(v, stage), theme::FONT_CAPTION, theme::TEXT_BODY));
        });
}

fn story(parent: &mut ChildSpawnerCommands, log: &QuestLog, line: &Line) {
    tale_card(parent, log);
    sea_card(parent, log);
    let Some(c) = q::chapter(line.chapter) else {
        parent.spawn(kit::title("História completa"));
        parent.spawn(theme::text("Você venceu todas as regiões. As tarefas do dia e a Coleção [L] continuam.", theme::FONT_BODY, theme::TEXT_BODY));
        return;
    };
    let (lo, hi) = c.band();
    let done = c.goals.iter().enumerate().filter(|(i, g)| line.have(*i) >= g.need).count();
    parent.spawn(kit::title(c.title));
    parent.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|r| {
        r.spawn(theme::text(format!("Capítulo {} de {} · {} · nível {lo}–{hi}", line.chapter + 1, q::CHAPTERS.len(), c.place), theme::FONT_LABEL, theme::TEXT_MUTED));
        r.spawn(kit::pill(format!("{done} de {} prontos", c.goals.len()), if done == c.goals.len() { theme::GOOD } else { theme::GOLD_BRIGHT }));
    });
    parent.spawn(theme::text(c.intro, theme::FONT_BODY, theme::TEXT_BODY));
    parent.spawn((panel::scroll_area(), kit::fill_list())).with_children(|parent| {
        for (i, g) in c.goals.iter().enumerate() {
            let track = Track::Goal(i);
            let row = Row { label: g.label(c), hint: Some(g.hint(c)), have: line.have(i), need: g.need, pinned: log.pins.contains(&track), track, reward: None };
            objective(parent, row, |_| {});
        }
    });
    let ready = line.ready();
    parent.spawn((Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_4), flex_shrink: 0.0, ..theme::card_node() }, theme::vgrad(Color::srgba(0.32, 0.24, 0.10, 0.5), Color::srgba(0.18, 0.13, 0.06, 0.5)), BorderColor::all(theme::GOLD.with_alpha(0.45)))).with_children(|r| {
        r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), row_gap: Val::Px(theme::SPACE_1), ..default() }).with_children(|t| {
            t.spawn(theme::text("Recompensa do capítulo", theme::FONT_CAPTION, theme::TEXT_MUTED));
            t.spawn(theme::text(reward_line(&c.reward()), theme::FONT_LABEL, theme::TEXT_GOLD));
        });
        button(r, if ready { "Receber" } else { "Em andamento" }, ButtonKind::Primary, ready, Click::Chapter(line.chapter));
    });
}

fn dailies(parent: &mut ChildSpawnerCommands, log: &QuestLog, d: &Daily, reset: u64) {
    parent.spawn(kit::title("Tarefas do dia"));
    parent.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|r| {
        r.spawn(theme::text(if d.rerolled { "Troca de hoje já usada" } else { "Você pode trocar 1 tarefa por dia" }, theme::FONT_LABEL, theme::TEXT_MUTED));
        r.spawn(kit::pill(format!("Renovam em {}", wait_line(reset)), theme::GOLD_BRIGHT));
    });
    parent.spawn((panel::scroll_area(), kit::fill_list())).with_children(|parent| {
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
    });
    let label = if log.hidden { "Mostrar objetivos na tela" } else { "Esconder objetivos da tela" };
    parent.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), flex_shrink: 0.0, ..default() }).with_children(|r| {
        r.spawn((theme::text("Clique num objetivo para fixar (até 3).", theme::FONT_CAPTION, theme::TEXT_MUTED), Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), ..default() }));
        button(r, label, ButtonKind::Secondary, true, Click::Tracker);
    });
}

type Shown = (Option<super::tale::TaleState>, Option<(u8, idlecore_core::crossing::Stage)>, Option<Line>, Option<Daily>, Vec<Track>, bool, u64);

pub(super) fn rebuild(mut commands: Commands, panel: Res<CommandPanel>, log: Res<QuestLog>, body: Query<Entity, With<Body>>, mut shown: Local<Option<Shown>>) {
    if !panel.is_open(Tab::Journal) {
        *shown = None;
        return;
    }
    let reset = q::secs_to_reset(crate::time_ext::now_unix_secs());
    let key: Shown = (log.tale, log.sea, log.line.clone(), log.daily.clone(), log.pins.clone(), log.hidden, reset / 60);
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
        b.spawn((kit::pane_node(1.25), kit::pane_paint())).with_children(|c| story(c, &log, line));
        b.spawn((kit::pane_node(1.0), kit::pane_paint())).with_children(|c| dailies(c, &log, daily, reset));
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
