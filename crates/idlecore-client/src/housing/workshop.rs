use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use idlecore_core::housing as hs;
use idlecore_core::livestock::Trough;
use idlecore_core::makers::{self as mk, Maker, State};
use spacetimedb_sdk::Table;

use super::Slot;
use crate::beasts::Bubble;
use crate::floating_origin::server_to_local;
use crate::net::forge::item_label;
use crate::net::gen::MakerTableAccess;
use crate::net::plugin::Net;
use crate::world_floor::prop_depth;

const LOOK_SECS: f32 = 0.4;
const BUBBLE_UP: f32 = 3.8;
const BUBBLE_UP_BIG: f32 = 14.0;

#[derive(Resource, Default)]
pub struct Workshop {
    pub near: Option<Slot>,
    pub line: Option<String>,
    shown: HashMap<Slot, (Entity, &'static str)>,
    wait: f32,
}

pub fn wanted(m: &Maker, s: State) -> Option<&'static str> {
    match s {
        State::Ready(_) => Some(m.output),
        State::Empty => m.wants(),
        State::Busy(_) => None,
    }
}

pub fn line(m: &Maker, t: Trough, now: u64) -> String {
    let name = hs::get(m.piece).map_or("", |p| p.label);
    let low = |i: &str| item_label(i).to_lowercase();
    match m.state(t, now) {
        State::Ready(n) => format!("{name} · [T] coleta {} {}", u64::from(n) * m.gives, low(m.output)),
        State::Empty => {
            let list: Vec<String> = m.input.iter().map(|i| low(i)).collect();
            format!("{name} · [T] coloca {} {}", m.need, list.join(" ou "))
        }
        State::Busy(secs) if m.input.is_empty() => format!("{name} · {} em {} min", low(m.output), secs.div_ceil(60)),
        State::Busy(secs) => format!("{name} · carga {}/{} · {} em {} min", t.feed, mk::LOAD, low(m.output), secs.div_ceil(60)),
    }
}

pub fn watch(mut commands: Commands, time: Res<Time>, net: Res<Net>, me: Res<crate::player::PlayerTransform>, icons: Option<Res<crate::inventory::ItemIcons>>, mut shop: ResMut<Workshop>) {
    shop.wait -= time.delta_secs();
    if shop.wait > 0.0 {
        return;
    }
    shop.wait = LOOK_SECS;
    let Some(icons) = icons else { return };
    let rows: Vec<_> = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        conn.db.maker().iter().collect()
    };
    let now = crate::time_ext::now_unix_secs();
    let here = crate::floating_origin::local_to_server(me.translation.truncate());
    let mut best: Option<(f64, Slot, String)> = None;
    let mut alive: HashSet<Slot> = HashSet::new();
    for row in rows.iter().filter(|r| Some(&r.owner) == net.address.as_ref()) {
        let (Some(m), Some(piece)) = (mk::maker(&row.kind), hs::get(&row.kind)) else { continue };
        let s = (row.slot_x, row.slot_y);
        let t = Trough { feed: row.load, since: row.since };
        let at = hs::slot_center_global(s.0, s.1);
        let middle = (at.0 + f64::from(piece.size.0 - 1) * 0.5 * f64::from(idlecore_core::slots::SLOT_SIZE), at.1);
        let gap = (middle.0 - here.0).hypot(middle.1 - here.1);
        if gap < mk::REACH && best.as_ref().is_none_or(|b| gap < b.0) {
            best = Some((gap, s, line(m, t, now)));
        }
        let Some(item) = wanted(m, m.state(t, now)) else { continue };
        alive.insert(s);
        if shop.shown.get(&s).is_some_and(|b| b.1 == item) {
            continue;
        }
        let Some(image) = icons.by_item.get(item).cloned() else { continue };
        if let Some((e, _)) = shop.shown.remove(&s) {
            commands.entity(e).try_despawn();
        }
        let p = server_to_local(middle.0, middle.1);
        let up = if piece.big() { BUBBLE_UP_BIG } else { BUBBLE_UP };
        let e = commands.spawn((Bubble, Sprite { image, custom_size: Some(Vec2::splat(2.0)), ..default() }, Transform::from_xyz(p.x, p.y + up, prop_depth(p.y) + 0.5))).id();
        shop.shown.insert(s, (e, item));
    }
    shop.shown.retain(|s, (e, _)| {
        let keep = alive.contains(s);
        if !keep {
            commands.entity(*e).try_despawn();
        }
        keep
    });
    (shop.near, shop.line) = best.map_or((None, None), |(_, s, l)| (Some(s), Some(l)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_machine_says_what_it_needs() {
        let press = mk::maker(mk::PRESS).unwrap();
        assert_eq!(line(press, Trough { feed: 0, since: 0 }, 5), "Prensa de queijo · [T] coloca 1 leite");
        assert_eq!(line(press, Trough { feed: 2, since: 0 }, 60), "Prensa de queijo · carga 2/3 · queijo em 39 min");
        assert_eq!(line(press, Trough { feed: 2, since: 0 }, 90_000), "Prensa de queijo · [T] coleta 2 queijo");
        let mill = mk::maker(mk::MILL).unwrap();
        assert!(line(mill, Trough { feed: 1, since: 0 }, 90_000).contains("coleta 5 ração"));
        assert!(line(mk::maker(mk::BEEHIVE).unwrap(), Trough { feed: 3, since: 0 }, 0).ends_with("mel em 45 min"));
    }

    #[test]
    fn the_bubble_shows_the_product_or_the_missing_material() {
        let loom = mk::maker(mk::LOOM).unwrap();
        assert_eq!(wanted(loom, State::Ready(1)), Some(mk::CLOTH));
        assert_eq!(wanted(loom, State::Empty), Some("Wool"));
        assert_eq!(wanted(loom, State::Busy(9)), None);
    }
}
