use bevy::prelude::*;
use idlecore_core::social as so;
use spacetimedb_sdk::Table;

use super::profile::{self, Profile, Viewing};
use super::{Field, Social, TextEntry};
use crate::market_ui::{button_with, row_node};
use crate::net::gen::befriend_reducer::befriend;
use crate::net::gen::choose_hero_reducer::choose_hero;
use crate::net::gen::party_leave_reducer::party_leave;
use crate::net::gen::silence_reducer::silence;
use crate::net::gen::unfriend_reducer::unfriend;
use crate::net::gen::PlayerTableAccess;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::ui::panel::{self, CommandPanel, Tab, TabContent};
use crate::inventory::ItemIcons;
use crate::ui::kit;
use crate::ui::theme::{self, ButtonKind};

#[derive(Component)]
struct SocialList;

#[derive(Component)]
struct ProfileSide;

#[derive(Component, Clone, Debug, PartialEq)]
enum Btn {
    See(String),
    Type(Field),
    Confirm,
    Hero(i32),
    Invite(String),
    Befriend(String),
    Unfriend(String),
    Mute(String, bool),
    LeaveParty,
}

#[derive(Clone, Debug, PartialEq)]
struct Near {
    address: String,
    name: String,
    level: u32,
    mate: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Look {
    me: String,
    name: Option<(String, u64)>,
    hero: &'static str,
    days: u64,
    friends: Vec<(String, String, u8, bool)>,
    muted: Vec<(String, String)>,
    near: Vec<Near>,
    grouped: bool,
    draft: Option<(Field, String)>,
    viewing: Option<(String, Option<Profile>)>,
}

pub fn register(app: &mut App) {
    app.add_systems(Startup, spawn).add_systems(Update, (clicks, rebuild).chain().after(super::submit));
}

fn spawn(mut commands: Commands) {
    commands.spawn((Name::new("social_tab"), TabContent(Tab::Social), kit::tab_root())).with_children(|tab| {
        tab.spawn(kit::pane_row()).with_children(|row| {
            row.spawn((kit::pane_node(1.0), kit::pane_paint())).with_child((SocialList, panel::scroll_area(), kit::fill_list()));
            row.spawn((kit::pane_node(1.25), kit::pane_paint())).with_child((ProfileSide, kit::fill_column(theme::SPACE_3)));
        });
    });
}

fn gather(net: &Net, social: &Social, entry: &TextEntry, viewing: &Viewing) -> Option<Look> {
    let me = net.address.clone()?;
    let mates = crate::party_hud::party_addresses(net);
    let guard = net.conn.lock().unwrap();
    let conn = guard.as_ref()?;
    let mine = conn.db.player().address().find(&me)?;
    let mut near: Vec<Near> = conn
        .db
        .player()
        .iter()
        .filter(|p| p.address != me && !p.address.starts_with("bot-") && net.players.get(&p.address).is_some_and(|s| s.online))
        .map(|p| Near { name: super::name_of(conn, &p.address), level: p.level, mate: mates.contains(&p.address), address: p.address })
        .collect();
    near.sort_by_key(|n| n.name.to_lowercase());
    Some(Look {
        hero: so::hero_of(&me, &mine.avatar),
        days: social.name.as_ref().map_or(0, |n| so::days(so::rename_wait(n.1, crate::time_ext::now_unix_secs()))),
        me,
        name: social.name.clone(),
        friends: social.friends.iter().map(|f| (f.player.clone(), f.name.clone(), f.state, f.online)).collect(),
        muted: social.muted.iter().map(|m| (m.player.clone(), m.name.clone())).collect(),
        near,
        grouped: social.grouped,
        draft: entry.field.filter(|f| *f != Field::Say).map(|f| (f, entry.buffer.clone())),
        viewing: viewing.who.clone().map(|w| (w, viewing.card.clone())),
    })
}

fn btn(r: &mut ChildSpawnerCommands, text: &str, b: Btn, kind: ButtonKind) {
    r.spawn(button_with(Node { flex_shrink: 0.0, ..theme::button_node() }, text, b, kind, true));
}

fn person(col: &mut ChildSpawnerCommands, name: &str, line: String, tone: Color, buttons: Vec<(&str, Btn, ButtonKind)>) {
    col.spawn(row_node()).with_children(|r| {
        r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: Val::Px(0.0), ..default() }).with_children(|t| {
            t.spawn(theme::text(name, theme::FONT_BODY, panel::HEAD_TEXT));
            t.spawn(theme::text(line, 11.0, tone));
        });
        for (text, b, kind) in buttons {
            btn(r, text, b, kind);
        }
    });
}

fn heading(text: impl Into<String>) -> impl Bundle {
    theme::section_header_in(Node { margin: UiRect::top(Val::Px(theme::SPACE_3)), ..theme::section_header_node() }, text)
}

fn field(r: &mut ChildSpawnerCommands, which: Field, look: &Look, hint: &str) {
    let draft = look.draft.as_ref().filter(|d| d.0 == which).map(|d| d.1.as_str());
    let (text, tone) = match draft {
        Some(d) => (format!("{d}_"), panel::HEAD_TEXT),
        None => (hint.to_string(), panel::MUTED_TEXT),
    };
    r.spawn((
        Interaction::default(),
        Btn::Type(which),
        Node { flex_grow: 1.0, min_height: Val::Px(30.0), align_items: AlignItems::Center, padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(panel::ROW_RADIUS)), ..default() },
        theme::vgrad(Color::srgba(0.0, 0.0, 0.0, 0.85), Color::srgba(0.07, 0.05, 0.04, 0.95)),
        BorderColor::all(theme::GOLD.with_alpha(if draft.is_some() { 0.9 } else { 0.4 })),
    ))
    .with_child(theme::text(text, theme::FONT_BODY, tone));
}

fn mine(col: &mut ChildSpawnerCommands, look: &Look) {
    let name = look.name.as_ref().map_or(look.me.clone(), |n| n.0.clone());
    let renaming = look.draft.as_ref().is_some_and(|d| d.0 == Field::Rename);
    col.spawn(row_node()).with_children(|r| {
        if renaming {
            field(r, Field::Rename, look, "");
            btn(r, "Confirmar", Btn::Confirm, ButtonKind::Primary);
        } else {
            r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, ..default() }).with_children(|t| {
                t.spawn(theme::text(name, theme::FONT_TITLE, panel::GOLD_TEXT));
                t.spawn(theme::text(format!("Personagem: {}", look.hero), 11.0, panel::MUTED_TEXT));
            });
            btn(r, "<", Btn::Hero(-1), ButtonKind::Secondary);
            btn(r, ">", Btn::Hero(1), ButtonKind::Secondary);
            if look.days == 0 {
                btn(r, "Trocar nome", Btn::Type(Field::Rename), ButtonKind::Secondary);
            }
            if look.viewing.as_ref().is_some_and(|v| v.0 != look.me) {
                btn(r, "Meu perfil", Btn::See(look.me.clone()), ButtonKind::Primary);
            }
        }
    });
    let note = if renaming {
        "De 3 a 20 letras, números ou _. Depois da troca, só dá para mudar de novo em 30 dias.".to_string()
    } else if look.days > 0 {
        format!("Você poderá trocar de nome em {} dias.", look.days)
    } else {
        String::new()
    };
    if !note.is_empty() {
        col.spawn(theme::text(note, 11.0, panel::MUTED_TEXT));
    }
}

fn list(col: &mut ChildSpawnerCommands, look: &Look, icons: Option<&ItemIcons>) {
    mine(col, look);
    col.spawn(heading("Amigos"));
    col.spawn(Node { column_gap: Val::Px(theme::SPACE_2 + 2.0), align_items: AlignItems::Center, ..default() }).with_children(|r| {
        field(r, Field::Friend, look, "Nome do jogador");
        let typing = look.draft.as_ref().is_some_and(|d| d.0 == Field::Friend);
        btn(r, "Adicionar", if typing { Btn::Confirm } else { Btn::Type(Field::Friend) }, ButtonKind::Primary);
    });
    for (who, name, _, _) in look.friends.iter().filter(|f| f.2 == so::WAITING) {
        person(col, name, "Quer ser seu amigo".into(), panel::GOLD_TEXT, vec![("Aceitar", Btn::Befriend(who.clone()), ButtonKind::Primary), ("Recusar", Btn::Unfriend(who.clone()), ButtonKind::Secondary)]);
    }
    for (who, name, _, online) in look.friends.iter().filter(|f| f.2 == so::FRIENDS) {
        let mut b = Vec::new();
        if *online {
            b.push(("Convidar", Btn::Invite(who.clone()), ButtonKind::Primary));
        }
        b.push(("Perfil", Btn::See(who.clone()), ButtonKind::Secondary));
        let (line, tone) = if *online { ("No jogo", panel::GOOD) } else { ("Fora do jogo", panel::MUTED_TEXT) };
        person(col, name, line.into(), tone, b);
    }
    for (who, name, _, _) in look.friends.iter().filter(|f| f.2 == so::ASKED) {
        person(col, name, "Pedido enviado".into(), panel::MUTED_TEXT, vec![("Cancelar", Btn::Unfriend(who.clone()), ButtonKind::Secondary)]);
    }
    if look.friends.is_empty() {
        col.spawn(theme::text("Escreva o nome de um jogador ou adicione alguém que está por perto.", 12.0, panel::MUTED_TEXT));
    }
    col.spawn(heading("Por perto"));
    if look.near.is_empty() {
        col.spawn(theme::text("Ninguém por perto agora.", 12.0, panel::MUTED_TEXT));
    }
    for n in &look.near {
        let mut b = Vec::new();
        if !n.mate {
            b.push(("Convidar", Btn::Invite(n.address.clone()), ButtonKind::Primary));
        }
        b.push(("Perfil", Btn::See(n.address.clone()), ButtonKind::Secondary));
        let line = if n.mate { format!("Nível {} · no seu grupo", n.level) } else { format!("Nível {}", n.level) };
        person(col, &n.name, line, panel::MUTED_TEXT, b);
    }
    if look.friends.len() + look.near.len() + look.muted.len() <= 3 {
        group_tips(col, icons);
    }
    if look.grouped {
        col.spawn(Node::default()).with_children(|r| btn(r, "Sair do grupo", Btn::LeaveParty, ButtonKind::Danger));
    }
    if !look.muted.is_empty() {
        col.spawn(heading("Silenciados"));
        for (who, name) in &look.muted {
            person(col, name, "Você não recebe mensagens, pedidos nem convites".into(), panel::MUTED_TEXT, vec![("Voltar a ouvir", Btn::Mute(who.clone(), false), ButtonKind::Secondary)]);
        }
    }
}

fn group_tips(col: &mut ChildSpawnerCommands, icons: Option<&ItemIcons>) {
    use idlecore_core::{crafting as cr, party as pt};
    col.spawn(kit::title("Jogar em grupo"));
    let tips = [
        ("Iron Sword", "Mais XP juntos".to_string(), format!("+{}% por aliado perto, até {} no grupo.", pt::BONUS_PCT_PER_EXTRA, pt::MAX_MEMBERS)),
        (cr::BANDAGE, "Levante quem caiu".to_string(), format!("Você tem {} s para chegar e reanimar.", pt::DOWNED_SECS)),
    ];
    for (item, head, line) in tips {
        col.spawn((Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_4), flex_grow: 1.0, flex_shrink: 0.0, max_height: Val::Px(110.0), ..theme::card_node() }, theme::card_paint())).with_children(|r| {
            r.spawn(kit::well(36.0)).with_children(|w| kit::icon(w, icons, item, 26.0, true));
            r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_1), flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), ..default() }).with_children(|t| {
                t.spawn(theme::text(head, theme::FONT_BODY, panel::HEAD_TEXT));
                t.spawn(theme::text(line, theme::FONT_CAPTION, panel::MUTED_TEXT));
            });
        });
    }
}

fn card(col: &mut ChildSpawnerCommands, look: &Look, who: &str, p: Option<&Profile>, icons: Option<&ItemIcons>) {
    let Some(p) = p else {
        col.spawn(theme::text("Carregando...", theme::FONT_TITLE, panel::MUTED_TEXT));
        return;
    };
    col.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_4), flex_shrink: 0.0, ..default() }).with_children(|r| {
        r.spawn(kit::well(84.0)).with_children(|w| crate::skins::portrait::spawn(w, Some(p.hero.to_string()), 100.0));
        r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_2 + 1.0), flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), ..default() }).with_children(|t| {
            t.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|h| {
                h.spawn(theme::text(p.name.clone(), 20.0, panel::GOLD_TEXT));
                h.spawn(kit::pill(format!("Nível {}", p.level), theme::GOLD_BRIGHT));
                h.spawn(kit::pill(if p.online { "No jogo" } else { "Fora do jogo" }, if p.online { panel::GOOD } else { panel::MUTED_TEXT }));
            });
            t.spawn(theme::text(format!("Personagem: {}", p.hero), theme::FONT_LABEL, panel::MUTED_TEXT));
            if who != look.me {
                relation(t, look, who, p);
            }
        });
    });
    col.spawn(kit::title("Aventura"));
    for three in profile::lines(p).chunks(3) {
        col.spawn(Node { column_gap: Val::Px(theme::SPACE_3 - 2.0), flex_grow: 1.0, max_height: Val::Px(110.0), ..default() }).with_children(|r| {
            for (what, how) in three {
                kit::fact(r, what, how.clone(), panel::GOLD_TEXT);
            }
        });
    }
    col.spawn(kit::title("Ofícios"));
    for three in idlecore_core::professions::ALL.chunks(3) {
        col.spawn(Node { column_gap: Val::Px(theme::SPACE_3 - 2.0), flex_grow: 1.0, max_height: Val::Px(110.0), ..default() }).with_children(|r| {
            for prof in three {
                let xp = p.profs[*prof as usize];
                r.spawn((Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), ..theme::card_node() }, theme::card_paint())).with_children(|c| {
                    kit::icon(c, icons, crate::professions_ui::face(*prof).0, 28.0, true);
                    c.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), row_gap: Val::Px(theme::SPACE_2), ..default() }).with_children(|t| {
                        t.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|h| {
                            h.spawn(theme::text(prof.label(), theme::FONT_LABEL, panel::BODY_TEXT));
                            h.spawn(theme::text(idlecore_core::professions::level_for(xp).to_string(), theme::FONT_LABEL, panel::GOLD_TEXT));
                        });
                        t.spawn(theme::bar_track(6.0)).with_child(theme::bar_fill(Color::srgb(0.70, 0.95, 0.40), Color::srgb(0.30, 0.62, 0.16), crate::professions_ui::bar_fraction(xp)));
                    });
                });
            }
        });
    }
}

fn relation(col: &mut ChildSpawnerCommands, look: &Look, who: &str, p: &Profile) {
    let state = look.friends.iter().find(|f| f.0 == who).map(|f| f.2);
    let muted = look.muted.iter().any(|m| m.0 == who);
    let near = look.near.iter().find(|n| n.address == who);
    col.spawn(Node { column_gap: Val::Px(theme::SPACE_2 + 2.0), row_gap: Val::Px(theme::SPACE_2), flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|r| {
        if p.online && near.map_or(state == Some(so::FRIENDS), |n| !n.mate) {
            btn(r, "Convidar", Btn::Invite(who.into()), ButtonKind::Primary);
        }
        match state {
            Some(so::FRIENDS) => btn(r, "Desfazer amizade", Btn::Unfriend(who.into()), ButtonKind::Danger),
            Some(so::ASKED) => btn(r, "Cancelar pedido", Btn::Unfriend(who.into()), ButtonKind::Secondary),
            Some(_) => btn(r, "Aceitar amizade", Btn::Befriend(who.into()), ButtonKind::Primary),
            None if !muted => btn(r, "Adicionar amigo", Btn::Befriend(who.into()), ButtonKind::Primary),
            None => {}
        }
        btn(r, if muted { "Voltar a ouvir" } else { "Silenciar" }, Btn::Mute(who.into(), !muted), ButtonKind::Secondary);
    });
}

#[allow(clippy::too_many_arguments)]
fn rebuild(
    mut commands: Commands,
    time: Res<Time<Real>>,
    state: Res<CommandPanel>,
    net: Res<Net>,
    social: Res<Social>,
    entry: Res<TextEntry>,
    viewing: Res<Viewing>,
    icons: Option<Res<ItemIcons>>,
    root: Query<Entity, With<SocialList>>,
    side: Query<Entity, With<ProfileSide>>,
    mut wait: Local<f32>,
    mut last: Local<Option<Look>>,
) {
    if !state.is_open(Tab::Social) {
        *last = None;
        return;
    }
    *wait -= time.delta_secs();
    if last.is_some() && *wait > 0.0 && !entry.is_changed() && !viewing.is_changed() {
        return;
    }
    *wait = 0.3;
    let Some(look) = gather(&net, &social, &entry, &viewing) else { return };
    if last.as_ref() == Some(&look) {
        return;
    }
    let (Ok(root), Ok(side)) = (root.single(), side.single()) else { return };
    commands.entity(root).despawn_children().with_children(|col| list(col, &look, icons.as_deref()));
    commands.entity(side).despawn_children().with_children(|col| {
        let (who, p) = look.viewing.as_ref().map_or((look.me.as_str(), None), |(w, p)| (w.as_str(), p.as_ref()));
        card(col, &look, who, p, icons.as_deref());
    });
    *last = Some(look);
}

fn clicks(q: Query<(&Interaction, &Btn), Changed<Interaction>>, mut net: ResMut<Net>, mut entry: ResMut<TextEntry>, mut viewing: ResMut<Viewing>, mut skins: ResMut<crate::skins::PlayerSkins>) {
    for (_, b) in q.iter().filter(|(i, _)| **i == Interaction::Pressed) {
        let tx = net.sender();
        match b.clone() {
            Btn::See(who) => viewing.who = Some(who),
            Btn::Type(f) => {
                if !entry.is(f) {
                    entry.open(f);
                }
            }
            Btn::Confirm => entry.submit(),
            Btn::Hero(step) => {
                if let Some(hero) = crate::skins::cycle_skin_dir(&mut skins, step) {
                    send_reducer(&mut net, |r| r.choose_hero_then(hero, reducer_report("choose_hero", tx, 0)));
                }
            }
            Btn::Invite(who) => crate::party_hud::invite(&mut net, who),
            Btn::Befriend(who) => send_reducer(&mut net, |r| r.befriend_then(who, reducer_report("befriend", tx, 0))),
            Btn::Unfriend(who) => send_reducer(&mut net, |r| r.unfriend_then(who, reducer_report("unfriend", tx, 0))),
            Btn::Mute(who, on) => send_reducer(&mut net, |r| r.silence_then(who, on, reducer_report("silence", tx, 0))),
            Btn::LeaveParty => send_reducer(&mut net, |r| r.party_leave_then(reducer_report("party_leave", tx, 0))),
        }
    }
}
