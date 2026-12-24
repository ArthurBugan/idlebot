use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};

use bevy::prelude::*;
use idlecore_core::housing::{self as hs, Cell, Layer, Piece, Room};
use idlecore_core::land::{Hold, Plot};
use idlecore_core::landmarks::{self as lm, Site};

pub(crate) mod art;
mod ask;
mod build;
mod ground;
mod label;
mod land;
mod looks;
pub mod workshop;
pub mod sites;
mod view;

pub use build::{HouseBuild, BUILD_HINT, PANEL_SPAN};
pub use land::LAND_HINT;
pub use view::Villager;

static CHANGES: AtomicU64 = AtomicU64::new(0);

pub fn mark_changed() {
    CHANGES.fetch_add(1, Ordering::Relaxed);
}

type Slot = (i32, i32);

#[derive(Clone, Debug, PartialEq)]
pub struct Lot {
    pub owner: String,
    pub paid: u64,
}

#[derive(Resource, Default)]
pub struct HouseMap {
    cells: HashMap<Slot, [Option<(&'static Piece, u8)>; 4]>,
    pub version: u64,
    pub sites: Vec<Site>,
    pub arena: Option<idlecore_core::depths::Arena>,
    pub me: String,
    pub friends: HashSet<String>,
    pub lots: HashMap<Plot, Lot>,
    pub placed: usize,
    owners: HashMap<(Slot, u8), String>,
    seen: Option<(u64, Slot, Option<idlecore_core::depths::Arena>)>,
}

impl HouseMap {
    pub fn owner(&self, s: Slot, layer: Layer) -> Option<&str> {
        self.owners.get(&(s, layer as u8)).map(String::as_str)
    }

    pub fn hold(&self, owner: &str) -> Hold {
        Hold::of(owner, &self.me, self.friends.contains(owner))
    }

    pub fn own_plots(&self) -> Vec<Plot> {
        self.lots.iter().filter(|(_, l)| l.owner == self.me).map(|(p, _)| *p).collect()
    }

    pub fn built_on(&self, plot: Plot) -> bool {
        idlecore_core::slots::tile_slots(plot.0, plot.1).any(|s| Layer::ALL.iter().any(|l| self.owner(s, *l).is_some()))
    }

    pub fn put_owned(&mut self, s: Slot, piece: &'static Piece, look: u8, owner: &str) {
        self.put_look(s, piece, look);
        self.placed += usize::from(owner == self.me);
        self.owners.insert((s, piece.layer() as u8), owner.to_string());
    }

    pub fn put_site(&mut self, s: Site) {
        for (at, p) in s.cells() {
            self.put(at, p);
        }
        self.sites.push(s);
    }

    pub fn get(&self, s: Slot, layer: Layer) -> Option<&'static Piece> {
        self.cells.get(&s).and_then(|c| c[layer as usize]).map(|p| p.0)
    }

    pub fn look(&self, s: Slot, layer: Layer) -> u8 {
        self.cells.get(&s).and_then(|c| c[layer as usize]).map_or(0, |p| p.1)
    }

    pub fn put_look(&mut self, s: Slot, piece: &'static Piece, look: u8) {
        self.cells.entry(s).or_default()[piece.layer() as usize] = Some((piece, look));
    }

    pub fn put(&mut self, s: Slot, piece: &'static Piece) {
        self.put_look(s, piece, 0);
    }

    pub fn iter(&self) -> impl Iterator<Item = (Slot, &'static Piece)> + '_ {
        self.cells.iter().flat_map(|(s, c)| c.iter().flatten().map(|p| (*s, p.0)))
    }

    pub fn encloses(&self, s: Slot) -> bool {
        self.get(s, Layer::Solid).is_some_and(Piece::encloses)
    }

    pub fn roofed(&self, s: Slot) -> bool {
        self.get(s, Layer::Roof).is_some()
    }

    pub fn room(&self, s: Slot) -> Option<Room> {
        hs::survey(s, |x, y| {
            let c = self.cells.get(&(x, y)).copied().unwrap_or_default().map(|p| p.map(|p| p.0));
            Cell { floor: c[Layer::Floor as usize], solid: c[Layer::Solid as usize], roof: c[Layer::Roof as usize].is_some() }
        })
    }

    pub fn open_for_player(&self, x: f32, y: f32) -> bool {
        if self.cells.is_empty() {
            return true;
        }
        let (gx, gy) = crate::floating_origin::local_to_server(Vec2::new(x, y));
        hs::body_free(gx, gy, |sx, sy| self.get((sx, sy), Layer::Solid).is_some_and(Piece::blocks_player))
    }
}

pub fn slot_of(p: Vec2) -> Slot {
    idlecore_core::slots::world_pos_to_slot(p.x, p.y)
}

#[derive(Resource, Default)]
pub struct Reveal {
    pub room: Option<Room>,
    pub cells: HashSet<Slot>,
    pub roofs: HashSet<Slot>,
    pub behind: HashSet<Slot>,
    pub version: u64,
    at: Option<(Slot, u64)>,
}

impl Reveal {
    pub fn update(&mut self, map: &HouseMap, me: Slot) {
        if self.at == Some((me, map.version)) {
            return;
        }
        let same_map = self.at.is_some_and(|a| a.1 == map.version);
        self.at = Some((me, map.version));
        self.version += 1;
        if map.encloses(me) && same_map {
            return;
        }
        self.roofs = hs::roof_patch(me, |x, y| map.roofed((x, y)));
        let south = (me.0, me.1 - 1);
        self.behind = if self.roofs.is_empty() { hs::roof_patch(south, |x, y| map.roofed((x, y))) } else { HashSet::new() };
        self.room = if map.cells.is_empty() { None } else { map.room(me) };
        self.cells = match &self.room {
            Some(r) if r.sealed => r.cells.iter().copied().collect(),
            _ => self.roofs.iter().copied().filter(|s| !map.encloses(*s)).collect(),
        };
    }

    pub fn lowers(&self, s: Slot) -> bool {
        let inside = |dx: i32, dy: i32| self.cells.contains(&(s.0 + dx, s.1 + dy));
        !self.cells.is_empty() && !inside(0, 0) && (inside(0, 1) || [-1, 1].into_iter().any(|dx| inside(dx, 1) && !inside(dx, 0)))
    }
}

fn sync_blocks(net: Res<crate::net::plugin::Net>, me: Res<crate::player::PlayerTransform>, mut map: ResMut<HouseMap>) {
    let here = slot_of(me.translation.truncate());
    let arena = idlecore_core::depths::arena_at(here.0, here.1).map(|a| a.0);
    let now = (CHANGES.load(Ordering::Relaxed), lm::cell_of(here.0, here.1), arena);
    if map.seen == Some(now) {
        return;
    }
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    use crate::net::gen::{HouseBlockTableAccess, LandPlotTableAccess};
    use spacetimedb_sdk::Table;
    map.seen = Some(now);
    map.version += 1;
    map.cells.clear();
    map.sites.clear();
    map.owners.clear();
    map.lots.clear();
    map.placed = 0;
    map.me = net.address.clone().unwrap_or_default();
    map.friends = ground::party_of(conn, &map.me);
    map.arena = arena;
    if let Some(a) = arena {
        for (at, p) in a.cells() {
            map.put(at, p);
        }
        return;
    }
    for s in lm::sites_near(here.0, here.1, 1) {
        map.put_site(s);
    }
    for v in idlecore_core::villages::VILLAGES.iter().filter(|v| v.contains(here.0, here.1, lm::CELL_SLOTS * 2)) {
        for (at, p) in v.cells() {
            map.put(at, p);
        }
    }
    for b in conn.db.house_block().iter() {
        if let Some(p) = hs::get(&b.kind) {
            map.put_owned((b.slot_x, b.slot_y), p, hs::split(&b.kind).1, &b.owner);
        }
    }
    map.lots = conn.db.land_plot().iter().map(|l| ((l.hex_q, l.hex_r), Lot { owner: l.owner, paid: l.paid })).collect();
}

fn update_reveal(map: Res<HouseMap>, me: Res<crate::player::PlayerTransform>, mut reveal: ResMut<Reveal>) {
    reveal.update(&map, slot_of(me.translation.truncate()));
}

pub fn bed_near(net: &crate::net::plugin::Net, me: Vec2) -> Option<Slot> {
    let guard = net.conn.lock().unwrap();
    let conn = guard.as_ref()?;
    use crate::net::gen::HouseBlockTableAccess;
    use spacetimedb_sdk::Table;
    let here = crate::floating_origin::local_to_server(me);
    conn.db
        .house_block()
        .iter()
        .filter(|b| hs::get(&b.kind).is_some_and(Piece::is_bed))
        .map(|b| {
            let (x, y) = hs::slot_center_global(b.slot_x, b.slot_y);
            ((x - here.0).hypot(y - here.1), (b.slot_x, b.slot_y))
        })
        .filter(|(d, _)| *d < hs::BED_REACH - 0.5)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, s)| s)
}

pub struct HousingPlugin;

impl Plugin for HousingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HouseMap>()
            .init_resource::<Reveal>()
            .init_resource::<art::HouseArt>()
            .init_resource::<HouseBuild>()
            .init_resource::<sites::SiteLog>()
            .init_resource::<workshop::Workshop>()
            .init_resource::<view::HouseSprites>()
            .init_resource::<ask::Asking>()
            .init_resource::<label::Pointed>()
            .init_resource::<land::LandPick>()
            .add_systems(Startup, (view::load_art, build::spawn_house_ui, label::spawn_label))
            .add_systems(
                Update,
                (
                    sites::read_sites,
                    sync_blocks,
                    update_reveal,
                    sites::cave_gloom,
                    (ask::answer, build::house_keys, build::house_clicks).chain(),
                    (build::house_cursor, land::land_cursor, land::draw_land, label::draw_label, ask::draw_ask).chain(),
                    build::rebuild_house_ui,
                    build::keep_pick_in_view,
                    build::update_house_status,
                    view::sync_sprites,
                    view::fade_roofs,
                    view::flicker_lamps,
                    workshop::watch,
                )
                    .chain(),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn house(w: i32, h: i32) -> HouseMap {
        let mut m = HouseMap { version: 1, me: "ana".into(), ..default() };
        m.lots = (-4..14).flat_map(|q| (-4..8).map(move |r| ((q, r), Lot { owner: "ana".into(), paid: 0 }))).collect();
        for x in 0..w {
            for y in 0..h {
                m.put_owned((x, y), hs::get("roof_wood").unwrap(), 0, "ana");
                let edge = x == 0 || y == 0 || x == w - 1 || y == h - 1;
                m.put_owned((x, y), hs::get(if !edge { "floor_wood" } else if (x, y) == (2, 0) { "door_wood" } else { "wall_wood" }).unwrap(), 0, "ana");
            }
        }
        m
    }

    #[test]
    fn stepping_inside_hides_the_roof_and_lowers_only_the_front_wall() {
        let m = house(6, 5);
        let mut r = Reveal::default();
        r.update(&m, (20, 20));
        assert!(r.roofs.is_empty() && r.cells.is_empty());
        r.update(&m, (2, 2));
        assert_eq!(r.roofs.len(), 30);
        assert_eq!(r.cells.len(), 12);
        assert!(r.lowers((2, 0)) && r.lowers((0, 0)));
        assert!(!r.lowers((2, 4)) && !r.lowers((3, 2)) && !r.lowers((0, 2)) && !r.lowers((5, 3)));
    }

    #[test]
    fn standing_on_the_doorstep_keeps_the_last_view() {
        let m = house(6, 5);
        let mut r = Reveal::default();
        r.update(&m, (2, 1));
        r.update(&m, (2, 0));
        assert_eq!(r.roofs.len(), 30);
        r.update(&m, (2, -1));
        assert!(r.roofs.is_empty());
        r.update(&m, (2, 0));
        assert!(r.roofs.is_empty());
    }

    #[test]
    fn standing_behind_the_house_marks_the_roof_as_covering_the_player() {
        let m = house(6, 5);
        let mut r = Reveal::default();
        r.update(&m, (2, 5));
        assert_eq!(r.behind.len(), 30);
        assert!(r.roofs.is_empty());
        r.update(&m, (2, 7));
        assert!(r.behind.is_empty());
    }

    #[test]
    fn a_cave_opens_up_when_you_walk_in() {
        let s = idlecore_core::earth::spawn_tile();
        let site = lm::sites_near(s.0 * 4, s.1 * 4, 12).find(|s| s.kind == lm::SiteKind::Cave).unwrap();
        let mut m = HouseMap { version: 1, ..default() };
        m.put_site(site);
        let chest = site.chest();
        let mut r = Reveal::default();
        r.update(&m, (chest.0, chest.1 - 1));
        assert!(sites::in_cave(&m, &r));
        assert!(r.cells.contains(&chest) && r.roofs.len() > r.cells.len());
        r.update(&m, (site.origin.0 - 4, site.origin.1 - 4));
        assert!(!sites::in_cave(&m, &r) && r.cells.is_empty());
    }

    #[test]
    fn walls_stop_the_player_and_doors_do_not() {
        let m = house(6, 5);
        let at = |s: Slot| {
            let (x, y) = idlecore_core::slots::slot_center(s.0, s.1);
            m.open_for_player(x, y)
        };
        assert!(!at((0, 2)) && at((2, 0)) && at((2, 2)) && at((9, 9)));
    }
}
