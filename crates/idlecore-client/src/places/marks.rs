use std::collections::HashMap;

use bevy::prelude::*;
use idlecore_core::grid::tile_center_global;
use idlecore_core::landmarks::{self as lm, Site, SiteKind};
use idlecore_core::shrines::{self as sh, Shrine};
use idlecore_core::villages::VILLAGES;

use super::icons::{Badge, Icon};
use super::store;
use crate::net::gen::{PlayerHomeTableAccess, PlayerTableAccess, RegionEventTableAccess, RespawnPointTableAccess, SiteVisitTableAccess, VillageLogTableAccess, WorldObjectTableAccess};
use crate::net::plugin::Net;

const REFRESH_SECS: f32 = 0.5;

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub icon: Icon,
    pub at: (f64, f64),
    pub title: String,
    pub detail: String,
    pub spent: bool,
    pub shrine: Option<u64>,
    pub locked: bool,
}

impl Mark {
    pub fn badge(&self) -> Badge {
        match (self.shrine, self.locked) {
            (Some(_), _) => Badge::Open,
            (None, true) => Badge::Locked,
            _ => Badge::None,
        }
    }
}

#[derive(Resource, Default)]
pub struct Places {
    pub marks: Vec<Mark>,
    pub personal: Option<(f64, f64)>,
    pub friends: Vec<Mark>,
    pub chosen: Option<Mark>,
    pub open_map: bool,
    pub talk: Option<(idlecore_core::folk::Folk, u8)>,
    pub chats: usize,
    pub arrived: bool,
    pub me: (f64, f64),
    pub level: u32,
    pub gold: u64,
    pub back_zoom: Option<f32>,
    owner: Option<String>,
    sites: HashMap<(i32, i32), Option<Site>>,
    wait: f32,
}

impl Places {
    pub fn set_personal(&mut self, at: Option<(f64, f64)>) {
        self.personal = at;
        if let Some(who) = &self.owner {
            store::save(who, at);
        }
    }

    pub fn personal_mark(&self) -> Option<Mark> {
        self.personal.map(|at| Mark {
            icon: Icon::Personal,
            at,
            title: "Seu marcador".to_string(),
            detail: format!("A {} · clique para tirar", distance_text(self.me, at)),
            spent: false,
            shrine: None,
            locked: false,
        })
    }

    pub fn all(&self) -> impl Iterator<Item = Mark> + '_ {
        self.personal_mark().into_iter().chain(self.marks.iter().cloned())
    }
}

pub fn distance_text(a: (f64, f64), b: (f64, f64)) -> String {
    let km = sh::distance_km(a, b);
    match km {
        k if k < 1.0 => format!("{:.0} m", k * 1000.0),
        k if k < 10.0 => format!("{k:.1} km").replace('.', ","),
        k => format!("{k:.0} km"),
    }
}

pub fn site_mark(s: &Site, opened_at: u64, cleared_at: u64, now: u64) -> Mark {
    let ready = lm::chest_ready(opened_at, now);
    let open = sh::unlocked(opened_at, cleared_at);
    let chest = match (ready, opened_at) {
        (true, 0) => "baú fechado".to_string(),
        (true, _) => "baú cheio de novo".to_string(),
        (false, _) => format!("baú volta em {}", crate::housing::sites::wait_text(opened_at + lm::CHEST_REFRESH_SECS - now)),
    };
    Mark {
        icon: match s.kind {
            SiteKind::Cave => Icon::Cave,
            SiteKind::Ruin => Icon::Ruin,
            SiteKind::Lair => Icon::Lair,
        },
        at: Shrine::Site(*s).position(),
        title: s.title(),
        detail: format!("Nível {} · {chest}{}", s.level, if open { "" } else { " · vença os guardiões para liberar o santuário" }),
        spent: !ready,
        shrine: open.then(|| Shrine::Site(*s).id()),
        locked: false,
    }
}

pub fn plain(icon: Icon, at: (f64, f64), title: &str, detail: String) -> Mark {
    Mark { icon, at, title: title.to_string(), detail, spent: false, shrine: None, locked: false }
}

pub fn village_marks(open: Option<&[u8]>) -> Vec<Mark> {
    VILLAGES
        .iter()
        .map(|v| {
            let s = Shrine::Village(v);
            let known = open.is_none_or(|o| sh::village_open(o, v.id));
            let detail = if known { format!("Vila segura · {}", v.land) } else { format!("{} · {}", v.land, sh::village_locked(v)) };
            Mark { shrine: known.then(|| s.id()), spent: !known, locked: !known, ..plain(Icon::Village, s.position(), v.name, detail) }
        })
        .collect()
}

pub fn refresh_marks(time: Res<Time>, net: Res<Net>, mut places: ResMut<Places>, mut explored: ResMut<super::explored::Explored>) {
    places.wait -= time.delta_secs();
    if places.wait > 0.0 {
        return;
    }
    places.wait = REFRESH_SECS;
    let Some(me) = net.address.clone() else { return };
    if places.owner.as_ref() != Some(&me) {
        places.personal = store::load(&me);
        places.owner = Some(me.clone());
    }
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    use spacetimedb_sdk::Table;
    if let Some(p) = conn.db.player().address().find(&me) {
        places.me = (p.position_x, p.position_y);
        places.level = p.level.max(1);
        places.gold = p.gold;
    }
    let now = crate::time_ext::now_unix_secs();
    let log = conn.db.village_log().player().find(&me);
    let mut marks: Vec<Mark> = village_marks(log.as_ref().map(|l| l.open.as_slice()));
    let friends: Vec<Mark> = super::friends::read(conn, Some(&me), places.me).iter().map(super::friends::Friend::mark).collect();
    if places.friends != friends {
        places.friends = friends;
    }
    let areas = super::explored::read(conn, &me);
    if explored.areas != areas {
        explored.set(areas);
    }
    if let Some(h) = conn.db.player_home().player().find(&me).filter(|h| h.bound) {
        marks.push(plain(Icon::Home, idlecore_core::housing::slot_center_global(h.slot_x, h.slot_y), "Sua casa", "Você acorda nesta cama".to_string()));
    }
    if let Some(r) = conn.db.respawn_point().player().find(&me).filter(|r| r.campfire_id != 0) {
        let near = conn.db.world_object().object_id().find(&r.campfire_id);
        let (x, y) = tile_center_global(r.hex_q, r.hex_r);
        let at = near.map_or((x, y), |o| (x + f64::from(o.offset_x), y + f64::from(o.offset_y)));
        marks.push(plain(Icon::Camp, at, "Sua fogueira", "Você volta aqui quando cai".to_string()));
    }
    for v in conn.db.site_visit().iter().filter(|v| v.player == me) {
        if v.kind == idlecore_core::falls::KIND {
            marks.extend(idlecore_core::falls::in_area((v.cell_x, v.cell_y)).map(|f| plain(Icon::Fall, f.center(), f.name(), "Cachoeira".to_string())));
            continue;
        }
        let cell = (v.cell_x, v.cell_y);
        if let Some(s) = *places.sites.entry(cell).or_insert_with(|| lm::site_in(cell)) {
            marks.push(site_mark(&s, v.opened_at, v.cleared_at, now));
        }
    }
    for e in conn.db.region_event().iter() {
        marks.push(plain(Icon::Lair, (e.x, e.y), &e.title, format!("Evento · nível {} · {}/{} · termina em {}", e.level, e.done, e.need, crate::boss_hud::fmt_left(e.ends_at.saturating_sub(now)))));
    }
    if places.marks != marks {
        places.marks = marks;
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn cave() -> Site {
        let s = idlecore_core::earth::spawn_tile();
        lm::sites_near(s.0 * 4, s.1 * 4, 12).find(|s| s.kind == SiteKind::Cave).unwrap()
    }

    pub fn places(me: (f64, f64), personal: Option<(f64, f64)>) -> Places {
        Places { me, personal, marks: village_marks(None), ..default() }
    }

    #[test]
    fn a_site_tells_its_level_chest_and_shrine() {
        let s = cave();
        let fresh = site_mark(&s, 0, 0, 1_000);
        assert!(fresh.detail.contains(&format!("Nível {}", s.level)) && fresh.detail.contains("baú fechado") && fresh.detail.contains("guardiões"));
        assert!(fresh.shrine.is_none() && !fresh.spent);
        let cleared = site_mark(&s, 0, 900, 1_000);
        assert_eq!(cleared.shrine, Some(Shrine::Site(s).id()));
        let opened = site_mark(&s, 1_000, 900, 1_000);
        assert!(opened.spent && opened.detail.contains("20 h"));
        let again = site_mark(&s, 1_000, 900, 1_000 + lm::CHEST_REFRESH_SECS);
        assert!(!again.spent && again.detail.contains("cheio de novo"));
    }

    #[test]
    fn every_village_is_on_the_map_with_an_open_shrine() {
        assert_eq!(village_marks(None).iter().filter(|m| m.shrine.is_some() && m.icon == Icon::Village).count(), VILLAGES.len());
    }

    #[test]
    fn a_village_never_reached_shows_a_lock_and_how_to_open_it() {
        let all = village_marks(Some(&[0, 3]));
        for (i, m) in all.iter().enumerate() {
            let open = i == 0 || i == 3;
            assert_eq!((m.shrine.is_some(), m.locked, m.badge()), (open, !open, if open { Badge::Open } else { Badge::Locked }));
            assert_eq!(m.spent, !open);
            assert!(open || m.detail.contains("a pé"));
        }
    }

    #[test]
    fn distances_read_naturally() {
        let u = |m: f64| (m / idlecore_core::earth::METERS_PER_UNIT, 0.0);
        assert_eq!(distance_text((0.0, 0.0), u(350.0)), "350 m");
        assert_eq!(distance_text((0.0, 0.0), u(2_500.0)), "2,5 km");
        assert_eq!(distance_text((0.0, 0.0), u(45_000.0)), "45 km");
    }
}
