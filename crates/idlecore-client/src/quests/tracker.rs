use bevy::prelude::*;

use super::{open_journal, QuestLog, Tracked};
use crate::ui::panel::{self, CommandPanel};
use crate::ui::theme;

pub const WIDTH: f32 = 236.0;
pub const TOP: f32 = 56.0;
pub const TOP_NARROW: f32 = 150.0;
pub const NARROW: f32 = 1010.0;

#[derive(Component)]
pub(super) struct Root;

#[derive(Component)]
pub(super) struct List;

#[derive(Component, Clone, Copy)]
pub(super) enum Click {
    Open,
    Hide,
}

pub fn top_for(width: f32) -> f32 {
    if width < NARROW { TOP_NARROW } else { TOP }
}

pub(super) fn spawn(mut commands: Commands) {
    let font = panel::ui_font();
    commands
        .spawn((
            Name::new("quest-tracker"),
            Root,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(if crate::touch::is_touch_device() { 90.0 } else { 12.0 }),
                top: Val::Px(TOP),
                width: Val::Px(WIDTH),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(theme::SPACE_2),
                padding: UiRect::axes(Val::Px(theme::SPACE_3 + 2.0), Val::Px(theme::SPACE_3)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                display: Display::None,
                ..default()
            },
            theme::vgrad(theme::HUD_PLATE_TOP, theme::HUD_PLATE_BOTTOM),
            BorderColor::all(theme::GOLD.with_alpha(0.3)),
            Pickable::IGNORE,
        ))
        .with_children(|c| {
            c.spawn((Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }, Pickable::IGNORE)).with_children(|h| {
                h.spawn((Interaction::default(), Click::Open, Node { align_items: AlignItems::Center, column_gap: Val::Px(6.0), ..default() })).with_children(|t| {
                    t.spawn(theme::text("Diário", theme::FONT_LABEL, theme::TEXT_TITLE));
                    t.spawn(panel::key_badge(&font, "N"));
                });
                h.spawn((
                    Interaction::default(),
                    Click::Hide,
                    Node { padding: UiRect::axes(Val::Px(6.0), Val::Px(1.0)), ..default() },
                    children![theme::text("Esconder", theme::FONT_CAPTION, theme::TEXT_MUTED)],
                ));
            });
            c.spawn((List, Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2), ..default() }, Pickable::IGNORE));
        });
}

pub(super) fn clicks(q: Query<(&Interaction, &Click), Changed<Interaction>>, mut panel: ResMut<CommandPanel>, mut log: ResMut<QuestLog>, net: Res<crate::net::plugin::Net>) {
    for (i, c) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        match c {
            Click::Open => open_journal(&mut panel),
            Click::Hide => {
                log.hidden = true;
                net.push(crate::net::plugin::NetEvent::Notice("Para mostrar de novo, abra o Diário [N]".into()));
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update(
    mut commands: Commands,
    net: Res<crate::net::plugin::Net>,
    log: Res<QuestLog>,
    tips: Res<crate::onboarding::Onboarding>,
    panel: Res<CommandPanel>,
    build: Res<crate::housing::HouseBuild>,
    windows: Query<&Window>,
    mut root: Query<&mut Node, (With<Root>, Without<crate::boss_hud::BossBar>, Without<crate::event_hud::EventPlate>)>,
    boss: Query<&Node, Or<(With<crate::boss_hud::BossBar>, With<crate::event_hud::EventPlate>)>>,
    list: Query<Entity, With<List>>,
    mut shown: Local<Option<(Vec<Tracked>, usize)>>,
) {
    let (Ok(mut node), Ok(list)) = (root.single_mut(), list.single()) else { return };
    let ready = log.rewards_ready();
    let rows = log.tracked();
    let on = net.address.is_some() && !log.hidden && tips.done() && !panel.open && !build.active && (ready > 0 || !rows.is_empty());
    let phone = crate::touch::is_touch_device();
    let on = on && !(phone && boss.iter().any(|b| b.display != Display::None));
    let want = if on { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
    if !on {
        return;
    }
    let top = Val::Px(if phone { TOP } else { top_for(windows.single().map_or(1280.0, |w| w.width())) });
    if node.top != top {
        node.top = top;
    }
    let key = (rows, ready);
    if shown.as_ref() == Some(&key) {
        return;
    }
    commands.entity(list).despawn_children();
    commands.entity(list).with_children(|l| {
        if ready > 0 {
            let s = if ready == 1 { "1 recompensa para receber".to_string() } else { format!("{ready} recompensas para receber") };
            l.spawn((theme::text(s, theme::FONT_LABEL, theme::GOOD), Pickable::IGNORE));
        }
        for t in &key.0 {
            l.spawn((Node { justify_content: JustifyContent::SpaceBetween, column_gap: Val::Px(theme::SPACE_3), ..default() }, Pickable::IGNORE)).with_children(|r| {
                let color = if t.daily { theme::TEXT_BODY } else { theme::TEXT_TITLE };
                r.spawn((theme::text(t.label.clone(), theme::FONT_LABEL, color), Node { flex_shrink: 1.0, ..default() }, Pickable::IGNORE));
                r.spawn((theme::text(format!("{}/{}", t.have, t.need), theme::FONT_LABEL, theme::TEXT_GOLD), Node { flex_shrink: 0.0, ..default() }, Pickable::IGNORE));
            });
        }
    });
    *shown = Some(key);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tracker_stays_clear_of_the_centre_bars() {
        let boss_half = 240.0;
        for w in [640.0, 800.0, 1009.0, 1010.0, 1280.0, 1920.0f32] {
            let left = w - 12.0 - WIDTH;
            assert!(left > w / 2.0 + boss_half || top_for(w) >= TOP_NARROW, "{w}");
        }
    }
}
