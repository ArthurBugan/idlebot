use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use idlecore_core::housing as hs;
use idlecore_core::landmarks::{self as lm, Site, SiteKind};
use spacetimedb_sdk::Table;

use super::{slot_of, HouseMap, Reveal, Slot};
use crate::net::gen::{MobTableAccess, SiteBossTableAccess, SiteStateTableAccess, SiteVisitTableAccess};
use crate::net::plugin::{Net, NetEvent};

pub const RELIC_COLUMN: [(&str, i32, [f32; 3]); 8] = [
    ("FieldAmber", 0, [1.0, 0.62, 0.24]),
    ("ForestEmerald", 6, [0.45, 1.0, 0.4]),
    ("DesertGlass", 2, [1.0, 0.86, 0.4]),
    ("TaigaQuartz", 9, [1.0, 0.72, 0.84]),
    ("AncientIce", 3, [0.72, 0.86, 1.0]),
    ("MountainAmethyst", 4, [0.78, 0.5, 1.0]),
    ("JungleRuby", 5, [1.0, 0.36, 0.42]),
    ("EternalSapphire", 7, [0.4, 0.7, 1.0]),
];

const NEWS_SECS: u64 = 45;
const REFRESH_SECS: f32 = 0.3;
const CAVE_AMBIENT: [f32; 3] = [0.2, 0.2, 0.32];
const CAVE_FADE_PER_SEC: f32 = 2.2;

pub fn relic_art(relic: &str) -> usize {
    RELIC_COLUMN.iter().position(|r| r.0 == relic).unwrap_or(0)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Progress {
    pub found: bool,
    pub opened_at: u64,
}

#[derive(Resource, Default)]
pub struct SiteLog {
    falls: HashSet<(i32, i32)>,
    pub visits: HashMap<(i32, i32), Progress>,
    pub line: Option<String>,
    pub gloom: f32,
    primed: Option<String>,
    wait: f32,
}

impl SiteLog {
    pub fn of(&self, s: &Site) -> Progress {
        self.visits.get(&s.cell).copied().unwrap_or_default()
    }
}

pub fn chest_open(p: Progress, now: u64) -> bool {
    !lm::chest_ready(p.opened_at, now)
}

pub fn wait_text(secs: u64) -> String {
    if secs >= 3600 { format!("{} h", secs.div_ceil(3600)) } else { format!("{} min", secs.div_ceil(60).max(1)) }
}

pub fn site_line(s: &Site, p: Progress, guards: usize, cleared: bool, now: u64) -> String {
    let title = s.title();
    if chest_open(p, now) {
        return format!("{title} · baú vazio, volta em {}", wait_text(p.opened_at + lm::CHEST_REFRESH_SECS - now));
    }
    if cleared {
        return format!("{title} · [T] perto do baú abre");
    }
    match guards {
        0 => format!("{title} · os guardiões estão chegando"),
        1 => format!("{title} · falta 1 guardião"),
        n => format!("{title} · faltam {n} guardiões"),
    }
}

pub fn chest_near(me: Vec2) -> bool {
    let here = crate::floating_origin::local_to_server(me);
    let slot = hs::slot_at_global(here.0, here.1);
    lm::site_at(slot.0, slot.1, 1).is_some_and(|s| {
        let c = s.chest();
        let at = hs::slot_center_global(c.0, c.1);
        (at.0 - here.0).hypot(at.1 - here.1) < lm::CHEST_REACH - 0.5
    })
}

pub fn is_news(at: u64, now: u64) -> bool {
    now.saturating_sub(at) < NEWS_SECS
}

pub fn read_sites(time: Res<Time>, me: Res<crate::player::PlayerTransform>, mut net: ResMut<Net>, mut log: ResMut<SiteLog>) {
    log.wait -= time.delta_secs();
    if log.wait > 0.0 {
        return;
    }
    log.wait = REFRESH_SECS;
    let Some(address) = net.address.clone() else { return };
    let now = crate::time_ext::now_unix_secs();
    let slot = slot_of(me.translation.truncate());
    let here = lm::site_at(slot.0, slot.1, 1);
    let (visits, fresh, falls, line) = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let visits: HashMap<(i32, i32), Progress> = conn
            .db
            .site_visit()
            .iter()
            .filter(|v| v.player == address && v.kind != idlecore_core::falls::KIND)
            .map(|v| ((v.cell_x, v.cell_y), Progress { found: true, opened_at: v.opened_at }))
            .collect();
        let line = here.and_then(|s| {
            let pack = s.pack();
            if conn.db.site_boss().iter().any(|b| conn.db.mob().mob_id().find(&b.mob_id).is_some_and(|m| m.pack_id == pack)) {
                return None;
            }
            let guards = conn.db.mob().iter().filter(|m| m.pack_id == pack && m.hp > 0).count();
            let cleared = conn.db.site_state().key().find(&s.key()).is_some_and(|t| t.cleared_until > now);
            Some(site_line(&s, visits.get(&s.cell).copied().unwrap_or_default(), guards, cleared, now))
        });
        let news: Vec<_> = conn.db.site_visit().iter().filter(|v| v.player == address && is_news(v.found_at, now)).collect();
        let (falls, sites): (Vec<_>, Vec<_>) = news.iter().partition(|v| v.kind == idlecore_core::falls::KIND);
        let fresh: HashSet<(i32, i32)> = sites.iter().map(|v| (v.cell_x, v.cell_y)).collect();
        let falls: Vec<(i32, i32)> = falls.iter().map(|v| (v.cell_x, v.cell_y)).collect();
        (visits, fresh, falls, line)
    };
    for area in falls {
        let told = log.falls.insert(area);
        if let Some(f) = idlecore_core::falls::in_area(area).filter(|_| told) {
            let xp = lm::discovery_xp(idlecore_core::zones::zone_level(f.q, f.r));
            net.push(NetEvent::Notice(format!("Descoberta: {} (+{xp} XP)", f.name())));
        }
    }
    if log.primed.as_ref() == Some(&address) {
        for (cell, p) in &visits {
            let old = log.visits.get(cell).copied().unwrap_or_default();
            let Some(s) = (old != *p).then(|| lm::site_in(*cell)).flatten() else { continue };
            if !old.found && fresh.contains(cell) {
                net.push(NetEvent::Notice(format!("Descoberta: {} (+{} XP)", s.title(), lm::discovery_xp(s.level))));
            }
            if p.opened_at > old.opened_at && is_news(p.opened_at, now) {
                net.push(NetEvent::Notice(format!("Baú aberto: {} {}", s.kind.relics(), s.region.relic_label)));
                super::mark_changed();
            }
        }
    } else if !visits.is_empty() {
        log.primed = Some(address);
        super::mark_changed();
    } else if here.is_none() {
        log.primed = Some(address);
    }
    if log.visits != visits {
        log.visits = visits;
    }
    if log.line != line {
        log.line = line;
    }
}

pub fn in_cave(map: &HouseMap, reveal: &Reveal) -> bool {
    reveal.roofs.iter().next().is_some_and(|s| map.get(*s, hs::Layer::Roof).is_some_and(|p| p.id == hs::CAVE_ROOF))
}

pub fn cave_gloom(time: Res<Time>, map: Res<HouseMap>, reveal: Res<Reveal>, mut log: ResMut<SiteLog>) {
    let want = if map.arena.is_some() || in_cave(&map, &reveal) { 1.0 } else { 0.0 };
    if log.gloom != want {
        let step = time.delta_secs() * CAVE_FADE_PER_SEC;
        log.gloom += (want - log.gloom).clamp(-step, step);
    }
}

pub fn dim_for_cave(ambient: [f32; 3], darkness: f32, gloom: f32) -> ([f32; 3], f32) {
    let mut out = ambient;
    for (c, cave) in out.iter_mut().zip(CAVE_AMBIENT) {
        *c += (c.min(cave) - *c) * gloom;
    }
    (out, darkness.max(gloom))
}

pub fn marker(s: &Site, p: Progress, now: u64) -> [u8; 4] {
    if !p.found {
        return [245, 245, 245, 255];
    }
    if chest_open(p, now) {
        return [130, 130, 130, 255];
    }
    match s.kind {
        SiteKind::Cave => [96, 220, 210, 255],
        SiteKind::Ruin => [232, 178, 92, 255],
        SiteKind::Lair => [255, 90, 160, 255],
    }
}

pub fn site_slot_tint(s: Slot) -> usize {
    if let Some((a, x, y)) = idlecore_core::depths::arena_at(s.0, s.1) {
        return (a.layout + x + y).rem_euclid(RELIC_COLUMN.len() as i32) as usize;
    }
    lm::site_at(s.0, s.1, 0).map_or(0, |s| relic_art(s.region.relic))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_discovery_is_not_announced_again() {
        assert!(is_news(1_000, 1_010));
        assert!(!is_news(1_000, 1_000 + NEWS_SECS));
        assert!(!is_news(0, 1_798_000_000));
    }

    fn any(kind: SiteKind) -> Site {
        let s = idlecore_core::earth::spawn_tile();
        let c = lm::cell_of(s.0 * 4, s.1 * 4);
        (-20..20).flat_map(|x| (-20..20).map(move |y| (c.0 + x, c.1 + y))).filter_map(lm::site_in).find(|s| s.kind == kind).unwrap()
    }

    #[test]
    fn every_relic_has_its_own_crystal() {
        let mut cols: Vec<i32> = lm::REGIONS.iter().map(|r| RELIC_COLUMN.iter().find(|c| c.0 == r.relic).unwrap().1).collect();
        cols.sort();
        cols.dedup();
        assert_eq!(cols.len(), lm::REGIONS.len());
    }

    #[test]
    fn the_hint_follows_the_state_of_the_site() {
        let (cave, lair) = (any(SiteKind::Cave), any(SiteKind::Lair));
        let new = Progress { found: true, opened_at: 0 };
        assert!(site_line(&cave, new, 3, false, 50).ends_with("faltam 3 guardiões"));
        assert!(site_line(&cave, new, 1, false, 50).ends_with("falta 1 guardião"));
        assert!(site_line(&lair, new, 2, false, 50).starts_with("Covil"));
        assert!(site_line(&cave, new, 0, true, 50).contains("[T]"));
        let opened = Progress { found: true, opened_at: 100 };
        assert!(site_line(&cave, opened, 3, false, 100).ends_with("volta em 20 h"));
        assert!(!chest_open(opened, 100 + lm::CHEST_REFRESH_SECS));
    }

    #[test]
    fn caves_are_dark_even_at_noon() {
        let (a, d) = dim_for_cave([1.0; 3], 0.0, 1.0);
        assert!(a.iter().zip(CAVE_AMBIENT).all(|(x, y)| (x - y).abs() < 1e-5));
        assert_eq!(d, 1.0);
        assert_eq!(dim_for_cave([0.9, 0.8, 0.7], 0.3, 0.0), ([0.9, 0.8, 0.7], 0.3));
        let night = [0.1, 0.1, 0.2];
        assert_eq!(dim_for_cave(night, 1.0, 1.0).0, night);
    }

    #[test]
    fn markers_tell_new_known_and_emptied_places_apart() {
        let s = any(SiteKind::Ruin);
        let new = marker(&s, Progress::default(), 10);
        let known = marker(&s, Progress { found: true, opened_at: 0 }, 10);
        let empty = marker(&s, Progress { found: true, opened_at: 5 }, 10);
        assert!(new != known && known != empty && new != empty);
    }

    #[test]
    fn waits_are_rounded_up() {
        assert_eq!(wait_text(3601), "2 h");
        assert_eq!(wait_text(61), "2 min");
        assert_eq!(wait_text(1), "1 min");
    }
}
