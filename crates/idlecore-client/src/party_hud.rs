use bevy::prelude::*;
use idlecore_core::party as pt;
use spacetimedb_sdk::Table;

use crate::net::gen::party_accept_reducer::party_accept;
use crate::net::gen::party_decline_reducer::party_decline;
use crate::net::gen::party_invite_reducer::party_invite;
use crate::net::gen::party_leave_reducer::party_leave;
use crate::net::gen::{PartyInvitationTableAccess, PartyMemberTableAccess, PlayerTableAccess};
use crate::net::plugin::{Net, NetEvent};
use crate::ui::panel;

#[derive(Component)]
pub struct PartyFrame;

#[derive(Component)]
struct InviteCard;

#[derive(Component)]
struct InviteText;

pub struct PartyHudPlugin;

impl Plugin for PartyHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_party_hud)
            .add_systems(Update, (party_keys, update_party_frame, update_invite_card));
    }
}

#[derive(Clone, PartialEq)]
struct Mate {
    address: String,
    name: String,
    level: u32,
    hp: u32,
    max: u32,
    down: bool,
    pos: Vec2,
}

fn mate_of(p: &crate::net::gen::Player, name: String, now: u64) -> Mate {
    let max = idlecore_core::player_combat::player_max_hp(p.level) + p.gear_hp;
    let down = p.death_until > now;
    let hp = if down { 0 } else if p.player_hp == 0 { max } else { p.player_hp.min(max) };
    Mate {
        address: p.address.clone(),
        name,
        level: p.level,
        hp,
        max,
        down,
        pos: crate::floating_origin::server_to_local(p.position_x, p.position_y),
    }
}

fn my_mates(net: &Net) -> Vec<Mate> {
    let Some(me) = net.address.clone() else { return Vec::new() };
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return Vec::new() };
    let Some(pid) = conn.db.party_member().player().find(&me).map(|m| m.party_id) else { return Vec::new() };
    let now = crate::time_ext::now_unix_secs();
    let mut out: Vec<Mate> = conn
        .db
        .party_member()
        .iter()
        .filter(|m| m.party_id == pid && m.player != me)
        .filter_map(|m| conn.db.player().address().find(&m.player))
        .map(|p| mate_of(&p, crate::social::name_of(conn, &p.address), now))
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn party_addresses(net: &Net) -> Vec<String> {
    my_mates(net).into_iter().map(|m| m.address).collect()
}

pub fn revive_target(net: &Net, at: Vec2) -> Option<String> {
    my_mates(net)
        .into_iter()
        .filter(|m| m.down && m.pos.distance(at) <= pt::REVIVE_REACH as f32)
        .min_by(|a, b| a.pos.distance(at).total_cmp(&b.pos.distance(at)))
        .map(|m| m.address)
}

fn spawn_party_hud(mut commands: Commands) {
    commands.spawn((
        Name::new("party-frame"),
        PartyFrame,
        crate::status_hud::GameHud,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(if crate::touch::is_touch_device() { 202.0 } else { 12.0 }),
            top: Val::Px(if crate::touch::is_touch_device() { 5.0 } else { 12.0 }),
            flex_direction: if crate::touch::is_touch_device() { FlexDirection::Row } else { FlexDirection::Column },
            column_gap: Val::Px(6.0),
            row_gap: Val::Px(6.0),
            ..default()
        },
        Pickable::IGNORE,
    ));
    let font = panel::ui_font();
    commands
        .spawn((
            Name::new("party-invite"),
            InviteCard,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(84.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-200.0)),
                width: Val::Px(400.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                padding: UiRect::axes(Val::Px(crate::ui::theme::SPACE_5), Val::Px(crate::ui::theme::SPACE_4 + 2.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(panel::FRAME_RADIUS)),
                display: Display::None,
                ..default()
            },
            crate::ui::theme::surface(),
            GlobalZIndex(30),
        ))
        .with_children(|c| {
            c.spawn((
                InviteText,
                Text::new(""),
                TextFont { font: font.clone().into(), font_size: 15.0.into(), ..default() },
                TextColor(panel::HEAD_TEXT),
                TextLayout::new(Justify::Center, bevy::text::LineBreak::WordBoundary),
            ));
            c.spawn(Node { column_gap: Val::Px(14.0), align_items: AlignItems::Center, ..default() }).with_children(|row| {
                for (key, label) in [("Y", "Aceitar"), ("Shift+Y", "Recusar")] {
                    row.spawn(Node { column_gap: Val::Px(5.0), align_items: AlignItems::Center, ..default() }).with_children(|b| {
                        b.spawn(panel::key_badge(&font, key));
                        b.spawn((
                            Text::new(label),
                            TextFont { font: font.clone().into(), font_size: 14.0.into(), ..default() },
                            TextColor(panel::BODY_TEXT),
                        ));
                    });
                }
            });
        });
}

pub(crate) fn pending_invite(net: &Net) -> Option<(String, String)> {
    let me = net.address.clone()?;
    let guard = net.conn.lock().unwrap();
    let conn = guard.as_ref()?;
    let now = crate::time_ext::now_unix_secs();
    conn.db
        .party_invitation()
        .iter()
        .filter(|i| i.to == me && i.sent_at + pt::INVITE_TTL_SECS > now)
        .max_by_key(|i| i.sent_at)
        .map(|i| (i.from_name.unwrap_or_else(|| i.from.clone()), i.from))
}

fn nearest_stranger(net: &Net, at: Vec2) -> Option<String> {
    let me = net.address.clone()?;
    let mates = party_addresses(net);
    let guard = net.conn.lock().unwrap();
    let conn = guard.as_ref()?;
    let now = crate::time_ext::now_unix_secs();
    conn.db
        .player()
        .iter()
        .filter(|p| p.address != me && idlecore_core::combat_event::PlayerStatus::is_online(&p.status) && p.death_until <= now && !mates.contains(&p.address))
        .map(|p| (crate::floating_origin::server_to_local(p.position_x, p.position_y).distance(at), p.address))
        .filter(|(d, _)| *d <= pt::INVITE_REACH as f32)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, a)| a)
}

pub fn invite(net: &mut Net, who: String) {
    let tx = net.sender();
    let name = net.conn.lock().unwrap().as_ref().map_or_else(|| who.clone(), |c| crate::social::name_of(c, &who));
    crate::net::hud::send_reducer(net, |r| {
        r.party_invite_then(who, move |_ctx, res| {
            let text = match res {
                Ok(Ok(())) => format!("Convite enviado para {name}"),
                Ok(Err(e)) => e,
                Err(e) => format!("Problema de conexão: {e}"),
            };
            let _ = tx.send(NetEvent::Notice(text));
        })
    });
}

fn party_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut net: ResMut<Net>,
    player: Query<&crate::player::ClientPlayer>,
    panel_state: Res<panel::CommandPanel>,
) {
    if net.address.is_none() || panel_state.open {
        return;
    }
    let tx = net.sender();
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    if keys.just_pressed(KeyCode::KeyP) && !shift {
        let Ok(me) = player.single() else { return };
        match nearest_stranger(&net, me.position.truncate()) {
            Some(who) => invite(&mut net, who),
            None => net.push(NetEvent::Notice("Chegue perto de outro jogador e aperte [P] para convidar".into())),
        }
    }
    if let Some((name, from)) = pending_invite(&net) {
        if keys.just_pressed(KeyCode::KeyY) && !shift {
            net.push(NetEvent::Notice(format!("Você entrou no grupo de {name}")));
            crate::net::hud::send_reducer(&mut net, |r| r.party_accept_then(from, crate::net::hud::reducer_report("party_accept", tx.clone(), 0)));
        } else if keys.just_pressed(KeyCode::KeyY) {
            crate::net::hud::send_reducer(&mut net, |r| r.party_decline_then(from, crate::net::hud::reducer_report("party_decline", tx.clone(), 0)));
        }
    }
    if shift && keys.just_pressed(KeyCode::KeyP) && !party_addresses(&net).is_empty() {
        net.push(NetEvent::Notice("Você saiu do grupo".into()));
        crate::net::hud::send_reducer(&mut net, |r| r.party_leave_then(crate::net::hud::reducer_report("party_leave", tx.clone(), 0)));
    }
}

fn update_invite_card(
    net: Res<Net>,
    time: Res<Time>,
    mut t: Local<f32>,
    mut card: Query<&mut Node, With<InviteCard>>,
    mut text: Query<&mut Text, With<InviteText>>,
) {
    *t += time.delta_secs();
    if *t < 0.25 {
        return;
    }
    *t = 0.0;
    let invite = pending_invite(&net);
    if let Ok(mut node) = card.single_mut() {
        let want = if invite.is_some() { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    if let (Some((name, _)), Ok(mut text)) = (invite, text.single_mut()) {
        let want = format!("{name} convidou você para o grupo");
        if text.0 != want {
            text.0 = want;
        }
    }
}

fn update_party_frame(
    mut commands: Commands,
    net: Res<Net>,
    time: Res<Time>,
    mut t: Local<f32>,
    mut shown: Local<Vec<(String, u32, u32, bool)>>,
    frame: Query<Entity, With<PartyFrame>>,
) {
    *t += time.delta_secs();
    if *t < 0.25 {
        return;
    }
    *t = 0.0;
    let mates = my_mates(&net);
    let sig: Vec<(String, u32, u32, bool)> = mates
        .iter()
        .map(|m| (m.name.clone(), m.level, if m.max == 0 { 0 } else { m.hp * 40 / m.max }, m.down))
        .collect();
    if sig == *shown {
        return;
    }
    *shown = sig;
    let Ok(root) = frame.single() else { return };
    commands.entity(root).despawn_children();
    if mates.is_empty() {
        return;
    }
    let font = panel::ui_font();
    let phone = crate::touch::is_touch_device();
    commands.entity(root).with_children(|col| {
        for m in &mates {
            col.spawn((
                Node {
                    width: Val::Px(if phone { 108.0 } else { 190.0 }),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(crate::ui::theme::SPACE_2 + 1.0),
                    padding: UiRect::new(Val::Px(10.0), Val::Px(10.0), Val::Px(7.0), Val::Px(8.0)),
                    border: UiRect::new(Val::Px(3.0), Val::Px(1.0), Val::Px(1.0), Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(crate::ui::theme::RADIUS_MD)),
                    ..default()
                },
                crate::ui::theme::vgrad(Color::srgba(0.14, 0.10, 0.075, 0.9), Color::srgba(0.07, 0.05, 0.04, 0.9)),
                BorderColor {
                    left: if m.down { crate::ui::theme::BAD } else { crate::ui::theme::GOLD },
                    top: crate::ui::theme::GOLD.with_alpha(0.3),
                    right: crate::ui::theme::GOLD.with_alpha(0.3),
                    bottom: crate::ui::theme::GOLD.with_alpha(0.3),
                },
                BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.4), Val::Px(0.0), Val::Px(3.0), Val::Px(0.0), Val::Px(8.0)),
            ))
            .with_children(|card| {
                card.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|r| {
                    r.spawn((
                        Text::new(m.name.clone()),
                        TextFont { font: font.clone().into(), font_size: 14.0.into(), ..default() },
                        TextColor(panel::HEAD_TEXT),
                        panel::text_shadow(),
                        TextLayout::new(Justify::Left, bevy::text::LineBreak::NoWrap),
                    ));
                    if phone {
                        return;
                    }
                    r.spawn((
                        Text::new(format!("Nv {}", m.level)),
                        TextFont { font: font.clone().into(), font_size: 12.0.into(), ..default() },
                        TextColor(panel::MUTED_TEXT),
                    ));
                });
                if m.down {
                    card.spawn((
                        crate::settings::HintText(if phone { "Caído: levante" } else { "Caído · chegue perto e aperte [T]" }),
            Text::new(if phone { "Caído: levante" } else { "Caído · chegue perto e aperte [T]" }),
                        TextFont { font: font.clone().into(), font_size: 12.0.into(), ..default() },
                        TextColor(Color::srgb(1.0, 0.55, 0.5)),
                    ));
                } else {
                    let ratio = if m.max == 0 { 0.0 } else { m.hp as f32 / m.max as f32 };
                    card.spawn(crate::ui::theme::bar_track(7.0))
                        .with_child(crate::ui::theme::bar_fill(Color::srgb(1.0, 0.42, 0.42), Color::srgb(0.66, 0.12, 0.16), ratio));
                }
            });
        }
        if phone {
            return;
        }
        col.spawn((
            crate::settings::HintText("[P] convidar · [Shift]+[P] sair"),
            Text::new("[P] convidar · [Shift]+[P] sair"),
            TextFont { font: font.clone().into(), font_size: 11.0.into(), ..default() },
            TextColor(panel::BODY_TEXT),
            panel::text_shadow(),
            Node { align_self: AlignSelf::Start, padding: UiRect::axes(Val::Px(7.0), Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(crate::ui::theme::RADIUS_SM)), ..default() },
            BackgroundColor(Color::srgba(0.05, 0.035, 0.03, 0.72)),
        ));
    });
}
