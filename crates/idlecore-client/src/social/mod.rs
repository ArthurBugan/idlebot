use std::collections::{HashMap, VecDeque};

use bevy::prelude::*;
use bevy::text::TextLayoutInfo;
use idlecore_core::news as nw;
use idlecore_core::social as so;
use spacetimedb_sdk::Table;

use crate::audio::{emit, Cue};
use crate::net::gen::befriend_reducer::befriend;
use crate::net::gen::rename_hero_reducer::rename_hero;
use crate::net::gen::say_reducer::say;
use crate::net::gen::{DbConnection, FriendCard, MutedCard, MyChatTableAccess, MyFriendsTableAccess, MyMutedTableAccess, MyNameTableAccess, PartyMemberTableAccess, PlayerTableAccess};
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::Net;
use crate::ui::panel::{self, CommandPanel, Tab};

mod chat;
mod entry;
mod profile;
mod tab;

pub use entry::{Field, TextEntry};

pub const CHAT_KEY: KeyCode = KeyCode::Enter;
pub const FRIENDS_KEY: KeyCode = KeyCode::KeyV;
pub const INK: f32 = 0.034;
const KEEP: usize = 40;
const BUBBLE_MS: u64 = 7_000;
const REPEAT_SECS: f64 = 4.0;

pub fn fit_plates<T: Component, P: Component>(texts: Query<(&TextLayoutInfo, &ChildOf), With<T>>, mut plates: Query<&mut Sprite, With<P>>) {
    for (info, parent) in &texts {
        let want = Some(info.size * INK + Vec2::new(0.9, 0.6));
        if let Ok(mut s) = plates.get_mut(parent.parent()) {
            if info.size.x > 0.0 && s.custom_size != want {
                s.custom_size = want;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Near,
    Party,
    News,
    Note,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub from: String,
    pub name: String,
    pub voice: Voice,
    pub text: String,
    pub born: f64,
}

#[derive(Resource, Default)]
pub struct Social {
    pub friends: Vec<FriendCard>,
    pub muted: Vec<MutedCard>,
    pub name: Option<(String, u64)>,
    pub lines: VecDeque<Line>,
    pub bubbles: HashMap<String, (String, f64)>,
    pub grouped: bool,
    pub party: bool,
    last_id: u64,
    owner: Option<String>,
    ready: bool,
}

impl Social {
    pub fn note(&mut self, text: impl Into<String>, now: f64) {
        let text = text.into();
        if self.lines.back().is_some_and(|l| l.voice == Voice::Note && l.text == text && now - l.born < REPEAT_SECS) {
            return;
        }
        self.add(Line { from: String::new(), name: String::new(), voice: Voice::Note, text, born: now });
    }

    fn add(&mut self, line: Line) {
        self.lines.push_back(line);
        while self.lines.len() > KEEP {
            self.lines.pop_front();
        }
    }

    fn hear(&mut self, mut rows: Vec<crate::net::gen::ChatLine>, now: f64, now_ms: u64) -> usize {
        rows.retain(|r| r.id > self.last_id);
        rows.sort_by_key(|r| r.id);
        let mut heard = 0;
        for r in rows {
            self.last_id = r.id;
            let age = if self.ready { 0 } else { now_ms.saturating_sub(r.at_ms) };
            let voice = match r.channel {
                so::PARTY => Voice::Party,
                nw::CHANNEL => Voice::News,
                _ => Voice::Near,
            };
            let text = if voice == Voice::News { nw::fill(&r.text, crate::net::forge::gear_label) } else { r.text };
            if voice == Voice::Near && age < BUBBLE_MS {
                self.bubbles.insert(r.from.clone(), (text.clone(), now + (BUBBLE_MS - age) as f64 / 1000.0));
            }
            heard += usize::from(self.owner.as_deref() != Some(r.from.as_str()) && age == 0);
            self.add(Line { from: r.from, name: r.name, voice, text, born: now - age as f64 / 1000.0 });
        }
        heard
    }
}

pub fn friend_news(old: &[FriendCard], new: &[FriendCard]) -> Vec<String> {
    let before = |p: &str| old.iter().find(|o| o.player == p);
    new.iter()
        .filter_map(|n| match (before(&n.player), n.state) {
            (o, so::WAITING) if o.is_none_or(|o| o.state != so::WAITING) => Some(format!("{} quer ser seu amigo. Responda em Amigos", n.name)),
            (Some(o), so::FRIENDS) if o.state == so::ASKED => Some(format!("{} aceitou seu pedido de amizade", n.name)),
            (Some(o), so::FRIENDS) if o.state == so::FRIENDS && n.online && !o.online => Some(format!("{} entrou no jogo", n.name)),
            _ => None,
        })
        .collect()
}

pub fn name_of(conn: &DbConnection, address: &str) -> String {
    let shown = conn.db.player().address().find(&address.to_string()).and_then(|p| p.display_name).filter(|n| !n.is_empty());
    shown.or_else(|| conn.db.my_friends().iter().find(|f| f.player == address).map(|f| f.name)).unwrap_or_else(|| address.to_string())
}

pub struct SocialPlugin;

impl Plugin for SocialPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TextEntry>().init_resource::<Social>().add_systems(Update, (entry::typing, open_keys, sync, submit).chain());
        #[cfg(target_arch = "wasm32")]
        app.add_systems(Update, entry::web::phone_keyboard.before(submit).after(entry::typing));
        chat::register(app);
        profile::register(app);
        tab::register(app);
    }
}

fn open_keys(keys: Res<ButtonInput<KeyCode>>, net: Res<Net>, zoom: Res<crate::plugins::camera::CameraZoom>, mut entry: ResMut<TextEntry>, mut panel: ResMut<CommandPanel>) {
    if net.address.is_none() {
        if entry.editing() {
            entry.close();
        }
        return;
    }
    if entry.editing() {
        let hidden = entry.writing() && !entry.is(Field::Say) && !entry.is(Field::Erase) && !panel.is_open(Tab::Social);
        if hidden {
            entry.close();
        }
        return;
    }
    if keys.just_pressed(FRIENDS_KEY) {
        panel::on_key(&mut panel, Tab::Social);
    }
    if keys.just_pressed(CHAT_KEY) && !panel.open && zoom.scale >= crate::world_map::SHOW_BELOW_ZOOM {
        entry.open(Field::Say);
    }
}

fn sync(time: Res<Time<Real>>, mut net: ResMut<Net>, mut social: ResMut<Social>, mut wait: Local<f32>) {
    let now = time.elapsed_secs_f64();
    for text in std::mem::take(&mut net.bypass_change_detection().notes) {
        social.note(text, now);
    }
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = 0.2;
    if social.owner != net.address {
        *social = Social { owner: net.address.clone(), ..default() };
    }
    let Some(me) = net.address.clone() else { return };
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    let Some(card) = conn.db.my_name().iter().next() else { return };
    let name = Some((card.shown, card.changed_at));
    let mut friends: Vec<FriendCard> = conn.db.my_friends().iter().collect();
    friends.sort_by_key(|f| (!f.online, f.name.to_lowercase()));
    let mut muted: Vec<MutedCard> = conn.db.my_muted().iter().collect();
    muted.sort_by_key(|m| m.name.to_lowercase());
    let grouped = conn.db.party_member().player().find(&me).is_some();
    let rows: Vec<_> = conn.db.my_chat().iter().collect();
    drop(guard);
    let mut news = if social.ready { friend_news(&social.friends, &friends) } else { Vec::new() };
    let waiting = friends.iter().filter(|f| f.state == so::WAITING).count();
    if !social.ready && waiting > 0 {
        let what = if waiting == 1 { "1 pedido".to_string() } else { format!("{waiting} pedidos") };
        news.push(format!("Você tem {what} de amizade. Responda em Amigos"));
    }
    let heard = social.hear(rows, now, crate::time_ext::now_unix_ms());
    let hushed: Vec<String> = muted.iter().map(|m| m.player.clone()).collect();
    social.lines.retain(|l| !hushed.contains(&l.from));
    social.bubbles.retain(|who, b| b.1 > now && !hushed.contains(who));
    if heard > 0 || !news.is_empty() {
        emit(Cue::UiClick, 0.35);
    }
    news.into_iter().for_each(|n| social.note(n, now));
    (social.name, social.friends, social.muted, social.grouped) = (name, friends, muted, grouped);
    social.party &= grouped;
    social.ready = true;
}

fn submit(mut entry: ResMut<TextEntry>, mut farewell: ResMut<crate::settings::Farewell>, mut social: ResMut<Social>, mut net: ResMut<Net>) {
    if entry.switch {
        entry.switch = false;
        social.party = !social.party && social.grouped;
    }
    let Some((field, text)) = entry.sent.take() else { return };
    let tx = net.sender();
    match field {
        Field::Say => {
            let channel = if social.party { so::PARTY } else { so::NEAR };
            send_reducer(&mut net, |r| r.say_then(channel, text, reducer_report("say", tx, 0)));
        }
        Field::Friend => send_reducer(&mut net, |r| r.befriend_then(text, reducer_report("befriend", tx, 0))),
        Field::Erase => farewell.typed = text,
        Field::Rename => send_reducer(&mut net, |r| r.rename_hero_then(text, reducer_report("rename_hero", tx, 0))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::gen::ChatLine;

    fn card(player: &str, state: u8, online: bool) -> FriendCard {
        FriendCard { player: player.into(), name: player.to_uppercase(), state, online }
    }

    fn row(id: u64, from: &str, channel: u8, at_ms: u64) -> ChatLine {
        ChatLine { id, to: "ana".into(), from: from.into(), name: from.into(), channel, text: format!("t{id}"), at_ms }
    }

    #[test]
    fn news_tell_only_what_changed() {
        let old = [card("a", so::ASKED, false), card("b", so::FRIENDS, false), card("c", so::FRIENDS, true)];
        assert!(friend_news(&old, &old).is_empty());
        let new = [card("a", so::FRIENDS, true), card("b", so::FRIENDS, true), card("c", so::FRIENDS, false), card("d", so::WAITING, false)];
        let news = friend_news(&old, &new);
        assert_eq!(news.len(), 3);
        assert!(news[0].contains("aceitou") && news[1].contains("entrou") && news[2].contains("quer ser"));
    }

    #[test]
    fn each_line_is_heard_once_and_in_order() {
        let mut s = Social { owner: Some("ana".into()), ready: true, ..default() };
        let rows = vec![row(3, "beto", so::NEAR, 0), row(2, "ana", so::NEAR, 0)];
        assert_eq!(s.hear(rows.clone(), 10.0, 0), 1);
        assert_eq!(s.hear(rows, 11.0, 0), 0);
        assert_eq!(s.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["t2", "t3"]);
        assert!(s.bubbles.contains_key("beto") && s.bubbles.contains_key("ana"));
    }

    #[test]
    fn old_talk_comes_back_quietly_and_the_party_has_no_bubble() {
        let mut s = Social { owner: Some("ana".into()), ..default() };
        assert_eq!(s.hear(vec![row(1, "beto", so::NEAR, 1_000), row(2, "caio", so::PARTY, 99_999)], 50.0, 100_000), 0);
        assert!(s.bubbles.is_empty());
        assert!(s.lines[0].born < 0.0 && s.lines[1].voice == Voice::Party);
    }

    #[test]
    fn news_have_their_own_voice_and_no_bubble() {
        let mut s = Social { owner: Some("ana".into()), ready: true, ..default() };
        let line = nw::upgrade_line("Beto", "Wood Helmet", 12);
        assert_eq!(s.hear(vec![ChatLine { text: line, ..row(1, "beto", nw::CHANNEL, 0) }], 1.0, 0), 1);
        assert!(s.bubbles.is_empty());
        assert_eq!((s.lines[0].voice, s.lines[0].text.as_str()), (Voice::News, "Beto aprimorou Elmo de madeira para +12!"));
    }

    #[test]
    fn the_same_notice_is_not_repeated_right_away() {
        let mut s = Social::default();
        s.note("Faltam materiais", 1.0);
        s.note("Faltam materiais", 2.0);
        assert_eq!(s.lines.len(), 1);
        s.note("Faltam materiais", 9.0);
        assert_eq!(s.lines.len(), 2);
    }

    #[test]
    fn the_window_forgets_the_oldest_lines() {
        let mut s = Social::default();
        (0..100).for_each(|i| s.note(format!("{i}"), 0.0));
        assert_eq!((s.lines.len(), s.lines[0].text.as_str()), (KEEP, "60"));
    }
}
