use std::collections::HashSet;

use bevy::prelude::*;
use idlecore_core::crossing::{self as cx, Stage};
use idlecore_core::shrines as sh;
use idlecore_core::villages as vl;
use spacetimedb_sdk::Table;

use super::Places;
use crate::net::gen::sail_to_village_reducer::sail_to_village;
use crate::net::gen::{TravelGlowTableAccess, VillageLogTableAccess};
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::plugin::{Net, NetEvent};
use crate::quests::QuestLog;

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Voyage {
    owner: String,
    open: Vec<u8>,
    sailing_to: u8,
    guide: Option<(f64, f64)>,
}

impl Voyage {
    pub fn is_open(&self, village: u8) -> bool {
        sh::village_open(&self.open, village)
    }

    pub fn guide(&self) -> Option<(f64, f64)> {
        self.guide
    }

    fn opened_since<'a>(&'a self, old: &'a Voyage) -> impl Iterator<Item = &'static vl::Village> + 'a {
        let same = !old.open.is_empty() && old.owner == self.owner;
        self.open.iter().filter(move |v| same && !old.is_open(**v)).filter_map(|v| vl::get(*v))
    }
}

pub fn sync(net: Res<Net>, mut voyage: ResMut<Voyage>, places: Res<Places>, mut log: ResMut<QuestLog>) {
    let Some(me) = net.address.clone() else { return };
    let row = net.conn.lock().unwrap().as_ref().and_then(|c| c.db.village_log().player().find(&me));
    let Some(row) = row else { return };
    let mut now = Voyage { owner: me, open: row.open, sailing_to: row.sailing_to, guide: None };
    for v in now.opened_since(&voyage) {
        net.push(NetEvent::Notice(format!("Santuário de {} liberado: agora você pode viajar para cá", v.name)));
        crate::audio::emit(crate::audio::Cue::Respawn, 0.5);
    }
    let sea = cx::quest(&now.open, now.sailing_to, places.me).map(|(v, s)| (v.id, s));
    now.guide = sea.filter(|s| s.1 == Stage::Walk).and_then(|s| vl::get(s.0)).map(|v| v.center());
    if log.sea != sea {
        log.sea = sea;
    }
    voyage.set_if_neq(now);
}

pub fn sail(net: &mut Net) {
    super::travel::hold();
    let tx = net.sender();
    send_reducer(net, |r| r.sail_to_village_then(reducer_report("sail", tx, 0)));
}

const HEARD_AT: f32 = 90.0;
const SEEN_AT: f32 = 600.0;

pub fn fresh_glows(rows: &[(u64, Vec2)], me: Vec2, seen: &mut HashSet<u64>) -> Vec<Vec2> {
    seen.retain(|id| rows.iter().any(|r| r.0 == *id));
    rows.iter().filter(|r| r.1.distance(me) < SEEN_AT && seen.insert(r.0)).map(|r| r.1).collect()
}

pub fn loudness(distance: f32) -> f32 {
    (1.0 - distance / HEARD_AT).clamp(0.0, 1.0) * 0.6
}

pub fn play_glows(net: Res<Net>, me: Res<crate::player::PlayerTransform>, mut seen: Local<HashSet<u64>>) {
    let rows: Vec<(u64, Vec2)> = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        conn.db.travel_glow().iter().map(|g| (g.glow_id, crate::floating_origin::server_to_local(g.x, g.y))).collect()
    };
    let me = me.translation.truncate();
    for at in fresh_glows(&rows, me, &mut seen) {
        crate::particles::request(crate::particles::effects::Effect::Travel, at, None);
        let volume = loudness(at.distance(me));
        if volume > 0.0 {
            crate::audio::emit(crate::audio::Cue::Respawn, volume);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(open: &[u8]) -> Voyage {
        Voyage { owner: "ana".into(), open: open.to_vec(), sailing_to: cx::NOWHERE, guide: None }
    }

    #[test]
    fn a_village_is_announced_only_when_it_opens_during_play() {
        let names = |new: &Voyage, old: &Voyage| new.opened_since(old).map(|v| v.id).collect::<Vec<_>>();
        assert_eq!(names(&with(&[0, 2]), &with(&[0])), vec![2]);
        assert!(names(&with(&[0, 2]), &with(&[0, 2])).is_empty());
        assert!(names(&with(&[0, 2]), &Voyage::default()).is_empty());
        assert!(names(&with(&[0, 2]), &Voyage { owner: "beto".into(), ..with(&[0]) }).is_empty());
        assert!(with(&[0, 2]).is_open(2) && !with(&[0]).is_open(2));
    }

    #[test]
    fn the_arrival_glow_waits_for_the_traveller() {
        let (home, away) = (Vec2::ZERO, Vec2::new(8.0e6, 0.0));
        let mut seen = HashSet::new();
        assert_eq!(fresh_glows(&[(1, home), (2, away)], home, &mut seen), vec![home]);
        assert!(fresh_glows(&[(1, home), (2, away)], home, &mut seen).is_empty());
        assert_eq!(fresh_glows(&[(2, away)], away, &mut seen), vec![away]);
        assert!(fresh_glows(&[(2, away)], away, &mut seen).is_empty());
    }

    #[test]
    fn a_far_glow_is_quiet() {
        assert!(loudness(0.0) > loudness(40.0) && loudness(40.0) > 0.0);
        assert_eq!(loudness(500.0), 0.0);
    }
}
