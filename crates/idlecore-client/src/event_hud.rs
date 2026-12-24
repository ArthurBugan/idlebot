use std::collections::HashSet;

use bevy::prelude::*;
use idlecore_core::region_events::Kind;
use spacetimedb_sdk::Table;

use crate::net::gen::{EventDeedTableAccess, RegionEventTableAccess};
use crate::net::plugin::{Net, NetEvent};
use crate::ui::{panel, theme};

pub const SHOW_RANGE: f64 = 320.0;
const BLUE_TOP: Color = Color::srgb(0.45, 0.80, 1.0);
const BLUE_BOTTOM: Color = Color::srgb(0.16, 0.42, 0.80);

#[derive(Clone, Debug, PartialEq)]
pub struct EventView {
    pub id: u64,
    pub kind: Kind,
    pub title: String,
    pub level: u32,
    pub at: (f64, f64),
    pub need: u32,
    pub done: u32,
    pub left_secs: u64,
    pub mine: u32,
}

#[derive(Component)]
pub struct EventPlate;

#[derive(Component)]
struct EventTitle;

#[derive(Component)]
struct EventInfo;

#[derive(Component)]
struct EventFill;

pub struct EventHudPlugin;

impl Plugin for EventHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn).add_systems(Update, (announce, update));
    }
}

pub fn events(net: &Net) -> Vec<EventView> {
    let me = net.address.clone().unwrap_or_default();
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return Vec::new() };
    let now = crate::time_ext::now_unix_secs();
    conn.db
        .region_event()
        .iter()
        .map(|e| EventView {
            mine: conn.db.event_deed().key().find(&format!("{}|{me}", e.event_id)).map_or(0, |d| d.deeds),
            id: e.event_id,
            kind: Kind::from_u8(e.kind),
            title: e.title,
            level: e.level,
            at: (e.x, e.y),
            need: e.need,
            done: e.done,
            left_secs: e.ends_at.saturating_sub(now),
        })
        .collect()
}

pub fn heading(from: (f64, f64), to: (f64, f64)) -> &'static str {
    let turn = (to.1 - from.1).atan2(to.0 - from.0).to_degrees().rem_euclid(360.0);
    ["leste", "nordeste", "norte", "noroeste", "oeste", "sudoeste", "sul", "sudeste"][((turn + 22.5) / 45.0) as usize % 8]
}

pub fn info_line(e: &EventView, me: (f64, f64)) -> String {
    let d = (me.0 - e.at.0).hypot(me.1 - e.at.1);
    let place = if d <= idlecore_core::region_events::RADIUS * 1.3 {
        e.kind.call().to_string()
    } else {
        format!("{} a {}", crate::places::marks::distance_text(me, e.at), heading(me, e.at))
    };
    format!("{}/{} · {place} · {} · você: {}", e.done, e.need, crate::boss_hud::fmt_left(e.left_secs), e.mine)
}

fn nearest(all: Vec<EventView>, me: (f64, f64)) -> Option<EventView> {
    let far = |e: &EventView| (me.0 - e.at.0).hypot(me.1 - e.at.1);
    all.into_iter().filter(|e| far(e) <= SHOW_RANGE).min_by(|a, b| far(a).total_cmp(&far(b)))
}

fn announce(time: Res<Time>, mut wait: Local<f32>, mut told: Local<HashSet<u64>>, places: Res<crate::places::Places>, net: Res<Net>) {
    *wait -= time.delta_secs();
    if *wait > 0.0 || places.me == (0.0, 0.0) {
        return;
    }
    *wait = 1.0;
    if let Some(e) = nearest(events(&net), places.me) {
        if told.insert(e.id) {
            net.push(NetEvent::Notice(format!("Evento perto de você: {} (Nv {}). {}!", e.title, e.level, e.kind.call())));
        }
    }
}

fn spawn(mut commands: Commands) {
    commands
        .spawn((
            Name::new("event-plate"),
            EventPlate,
            crate::status_hud::GameHud,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(64.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-210.0)),
                width: Val::Px(420.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: Val::Px(theme::SPACE_2),
                padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_3)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_LG)),
                display: Display::None,
                ..default()
            },
            theme::vgrad(theme::HUD_PLATE_TOP, theme::HUD_PLATE_BOTTOM),
            BorderColor::all(BLUE_TOP.with_alpha(0.45)),
            Outline::new(Val::Px(1.0), Val::ZERO, theme::INK),
            theme::drop_shadow(),
            Pickable::IGNORE,
        ))
        .with_children(|c| {
            c.spawn((EventTitle, theme::text("", theme::FONT_BODY, theme::TEXT_TITLE), TextLayout::justify(Justify::Center)));
            c.spawn(theme::bar_track(10.0)).with_child((EventFill, theme::bar_fill(BLUE_TOP, BLUE_BOTTOM, 0.0)));
            c.spawn((EventInfo, theme::text("", theme::FONT_LABEL, theme::TEXT_BODY), TextLayout::justify(Justify::Center)));
        });
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn update(
    net: Res<Net>,
    time: Res<Time>,
    mut wait: Local<f32>,
    places: Res<crate::places::Places>,
    panel: Res<panel::CommandPanel>,
    mut plate: Query<&mut Node, (With<EventPlate>, Without<crate::boss_hud::BossBar>)>,
    boss: Query<&Node, With<crate::boss_hud::BossBar>>,
    mut fill: Query<&mut theme::SmoothFill, With<EventFill>>,
    mut title: Query<&mut Text, (With<EventTitle>, Without<EventInfo>)>,
    mut info: Query<&mut Text, (With<EventInfo>, Without<EventTitle>)>,
    party: Query<(), (With<crate::party_hud::PartyFrame>, With<Children>)>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 0.2;
    let Ok(mut node) = plate.single_mut() else { return };
    let hidden = panel.open || boss.iter().any(|b| b.display != Display::None);
    let near = if hidden { None } else { nearest(events(&net), places.me) };
    let want = if near.is_some() { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
    let top = Val::Px(crate::status_hud::plate_top(crate::touch::is_touch_device(), !party.is_empty()));
    if node.top != top {
        node.top = top;
    }
    let Some(e) = near else { return };
    if let Ok(mut f) = fill.single_mut() {
        f.set(e.done as f32 / e.need.max(1) as f32);
    }
    if let Ok(mut t) = title.single_mut() {
        t.set_if_neq(Text(format!("{} · Nv {}", e.title, e.level)));
    }
    if let Ok(mut t) = info.single_mut() {
        t.set_if_neq(Text(info_line(&e, places.me)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(at: (f64, f64)) -> EventView {
        EventView { id: 1, kind: Kind::Horde, title: "Horda".into(), level: 9, at, need: 20, done: 4, left_secs: 125, mine: 2 }
    }

    #[test]
    fn far_players_are_told_where_to_go_and_near_ones_what_to_do() {
        assert!(info_line(&view((200.0, 0.0)), (0.0, 0.0)).contains("a leste"));
        let near = info_line(&view((10.0, 0.0)), (0.0, 0.0));
        assert!(near.contains(Kind::Horde.call()) && near.contains("4/20") && near.contains("2:05") && near.contains("você: 2"));
    }

    #[test]
    fn headings_follow_the_compass() {
        let o = (0.0, 0.0);
        assert_eq!([(0.0, 9.0), (9.0, 9.0), (-9.0, 0.0), (0.0, -9.0)].map(|t| heading(o, t)), ["norte", "nordeste", "oeste", "sul"]);
    }

    #[test]
    fn events_on_the_other_side_of_the_world_stay_quiet() {
        assert!(nearest(vec![view((SHOW_RANGE + 1.0, 0.0))], (0.0, 0.0)).is_none());
        assert!(nearest(vec![view((SHOW_RANGE - 1.0, 0.0))], (0.0, 0.0)).is_some());
    }
}
