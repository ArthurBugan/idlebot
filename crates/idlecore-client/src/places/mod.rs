use bevy::prelude::*;
use idlecore_core::folk::{self as fk, Folk};
use idlecore_core::villages as vl;

use crate::floating_origin::local_to_server;
use crate::ui::panel::{CommandPanel, Tab};

mod compass;
pub mod explored;
pub mod friends;
pub mod icons;
pub mod map;
pub mod marks;
mod store;
pub mod travel;
pub mod voyage;

pub use marks::Places;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Market,
    Quests,
    Bench,
    Fire,
    Shrine,
    Folk(Folk),
}

pub fn spot_near(me: Vec2) -> Option<Spot> {
    let (x, y) = local_to_server(me);
    spot_at(x, y)
}

fn spot_at(x: f64, y: f64) -> Option<Spot> {
    let spots: Vec<&'static str> = [vl::MARKET, vl::QUESTS, vl::BENCH, vl::FIRE, vl::SHRINE].into_iter().chain(fk::ALL.map(Folk::spot)).collect();
    let near = vl::nearest(x, y, &spots);
    if let Some(f) = near.and_then(Folk::of_spot) {
        return Some(Spot::Folk(f));
    }
    match near {
        Some(vl::MARKET) => Some(Spot::Market),
        Some(vl::QUESTS) => Some(Spot::Quests),
        Some(vl::BENCH) => Some(Spot::Bench),
        Some(vl::FIRE) => Some(Spot::Fire),
        Some(_) => Some(Spot::Shrine),
        None => idlecore_core::shrines::near(x, y).map(|_| Spot::Shrine),
    }
}

pub fn quest_board_near(me: Vec2) -> bool {
    spot_near(me) == Some(Spot::Quests)
}

pub fn open_quest_board(panel: &mut CommandPanel) {
    crate::quests::open_journal(panel);
}

pub fn stations_near(x: f64, y: f64) -> Vec<idlecore_core::crafting::Station> {
    use idlecore_core::crafting::Station;
    [(vl::BENCH, Station::Workbench), (vl::FIRE, Station::Campfire)].into_iter().filter(|(id, _)| vl::reaches(x, y, id).is_some()).map(|(_, s)| s).collect()
}

pub fn hint(me: Vec2) -> Option<String> {
    let (x, y) = local_to_server(me);
    let slot = idlecore_core::housing::slot_at_global(x, y);
    let Some(spot) = spot_near(me) else {
        return vl::piece_at(slot.0, slot.1, idlecore_core::housing::Layer::Roof).map(|_| "Casa da vila".to_string());
    };
    let line = match spot {
        Spot::Market => "Quadro do mercado · [T] abre",
        Spot::Quests => "Quadro de missões · [T] abre",
        Spot::Bench => "Bancada da vila · [T] cria itens",
        Spot::Fire => "Fogueira da vila · [T] cozinha",
        Spot::Shrine => "Santuário · [T] viaja",
        Spot::Folk(f) => {
            let v = vl::at(slot.0, slot.1, vl::SAFE_GROW).map_or(0, |v| v.id);
            return Some(format!("{} · {} · [T] conversa", f.name(v), f.title()));
        }
    };
    Some(line.to_string())
}

pub fn ground_rgb(sx: i32, sy: i32) -> Option<[f32; 3]> {
    use idlecore_core::housing::{Layer, Role};
    if let Some(roof) = vl::piece_at(sx, sy, Layer::Roof) {
        return Some(if roof.id == "roof_thatch" { [0.80, 0.62, 0.30] } else if roof.id == "roof_slate" { [0.42, 0.47, 0.60] } else { [0.62, 0.28, 0.18] });
    }
    if vl::piece_at(sx, sy, Layer::Solid).is_some_and(|p| p.role == Role::Fence) {
        return Some([0.42, 0.26, 0.16]);
    }
    let floor = vl::piece_at(sx, sy, Layer::Floor)?;
    Some(if floor.id == vl::PLAZA { [0.72, 0.67, 0.60] } else { [0.74, 0.58, 0.40] })
}

pub fn minimap_pixels(places: &Places, to_img: impl Fn(f64, f64) -> (i64, i64), n: i64) -> Vec<(i64, i64, [u8; 4])> {
    let half = icons::SIZE as i64 / 2;
    let mut out = Vec::new();
    let mut marks: Vec<marks::Mark> = places.all().collect();
    marks.reverse();
    for m in marks {
        let (mut x, mut y) = to_img(m.at.0, m.at.1);
        if m.icon == icons::Icon::Personal {
            (x, y) = (x.clamp(half, n - 1 - half), y.clamp(half + 11, n - 1 - half));
        } else if x < -half || y < -half || x > n + half || y > n + half {
            continue;
        }
        for py in 0..icons::SIZE {
            for px in 0..icons::SIZE {
                if let Some(c) = icons::badged(m.icon, m.spent, m.badge(), px, py) {
                    out.push((x - half + px as i64, y - half + py as i64, [c[0], c[1], c[2], 255]));
                }
            }
        }
    }
    out
}

impl Places {
    pub fn interact(&mut self, me: Vec2, panel: &mut CommandPanel) -> bool {
        let Some(spot) = spot_near(me) else { return false };
        let open = |panel: &mut CommandPanel, tab| {
            panel.open = true;
            panel.tab = tab;
        };
        match spot {
            Spot::Market => open(panel, Tab::Market),
            Spot::Quests => open_quest_board(panel),
            Spot::Bench | Spot::Fire => open(panel, Tab::Forge),
            Spot::Shrine => self.open_map = true,
            Spot::Folk(f) => {
                let (x, y) = local_to_server(me);
                let slot = idlecore_core::housing::slot_at_global(x, y);
                self.talk = Some((f, vl::at(slot.0, slot.1, vl::SAFE_GROW).map_or(0, |v| v.id)));
                self.chats = self.chats.wrapping_add(1);
                open(panel, Tab::Shop);
            }
        }
        true
    }
}

#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct MapUiSet;

pub struct PlacesPlugin;

impl Plugin for PlacesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Places>()
            .init_resource::<explored::Explored>()
            .init_resource::<voyage::Voyage>()
            .init_resource::<icons::IconSet>()
            .add_systems(Startup, (icons::paint_icons, (map::spawn_map_ui, compass::spawn_compass)).chain().in_set(MapUiSet))
            .add_systems(
                Update,
                (
                    voyage::sync,
                    voyage::play_glows,
                    marks::refresh_marks,
                    travel::snap_after_jump,
                    map::open_from_shrine,
                    map::map_buttons,
                    map::map_clicks,
                    map::place_icons,
                    explored::draw_explored,
                    map::update_card,
                    compass::update_compass,
                )
                    .chain(),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use idlecore_core::housing::slot_center_global;

    #[test]
    fn standing_in_front_of_each_village_piece_offers_it() {
        for v in &vl::VILLAGES {
            for (id, spot) in [(vl::MARKET, Spot::Market), (vl::QUESTS, Spot::Quests), (vl::BENCH, Spot::Bench), (vl::FIRE, Spot::Fire), (vl::SHRINE, Spot::Shrine), (vl::VENDOR, Spot::Folk(Folk::Merchant)), (Folk::Cook.spot(), Spot::Folk(Folk::Cook))] {
                let s = v.slot_of(id);
                let (x, y) = slot_center_global(s.0, s.1 - 1);
                assert_eq!(spot_at(x, y), Some(spot), "{}", v.name);
            }
            let (x, y) = slot_center_global(v.origin.0 + 2, v.origin.1 + 2);
            assert_eq!(spot_at(x, y), None);
        }
    }

    #[test]
    fn the_minimap_keeps_only_the_personal_marker_at_the_edge() {
        let far = marks::tests::places((0.0, 0.0), Some((9_000.0, 0.0)));
        let to_img = |x: f64, y: f64| (x as i64 + 45, 45 - y as i64);
        let px = minimap_pixels(&far, to_img, 90);
        assert!(!px.is_empty() && px.iter().all(|p| (79..90).contains(&p.0)));
        assert!(minimap_pixels(&Places::default(), to_img, 90).is_empty());
        let v = &vl::VILLAGES[0];
        assert!(ground_rgb(v.origin.0 + 5, v.origin.1 + 22).is_some());
        assert!(ground_rgb(v.origin.0 - 3, v.origin.1).is_none());
    }

    #[test]
    fn boards_open_their_panels() {
        let s = vl::VILLAGES[0].slot_of(vl::MARKET);
        let (x, y) = slot_center_global(s.0, s.1 - 1);
        let mut places = Places::default();
        let mut panel = CommandPanel::default();
        let me = crate::floating_origin::server_to_local(x, y);
        if me.length() < 1.0e6 {
            assert!(places.interact(me, &mut panel));
            assert!(panel.is_open(Tab::Market));
        }
        assert_eq!(stations_near(x, y), vec![]);
    }

    #[test]
    fn the_village_bench_and_fire_count_as_stations() {
        use idlecore_core::crafting::Station;
        let v = &vl::VILLAGES[1];
        for (id, st) in [(vl::BENCH, Station::Workbench), (vl::FIRE, Station::Campfire)] {
            let s = v.slot_of(id);
            let (x, y) = slot_center_global(s.0, s.1 - 1);
            assert!(stations_near(x, y).contains(&st));
        }
    }
}
