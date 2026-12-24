use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use bevy::sprite::Anchor;
use idlecore_core::makers::Shelter;
use idlecore_core::livestock::{self as ls, Trough};
use idlecore_core::scenery::slot_noise;
use idlecore_core::slots::SLOT_SIZE;
use spacetimedb_sdk::Table;

use crate::floating_origin::{local_to_server, server_to_local};
use crate::net::gen::{HouseBlockTableAccess, FarmAnimalTableAccess, GroundItemTableAccess, PetTableAccess, PlayerTableAccess};
use crate::net::plugin::Net;
use crate::player::PlayerTransform;
use crate::world_floor::prop_depth;

const UNITS_PER_PX: f32 = SLOT_SIZE / 25.0;
const LEG_SECS: f64 = 7.0;
const STROLL_SPEED: f32 = 2.2;
const FLEE_SPEED: f32 = 13.0;
const CALM_SPEED: f32 = 1.5;
const FLEE_FAR: f32 = 18.0;
const GONE_FAR: f32 = 34.0;
const WILD_SHY: f32 = 11.0;
const SIGHTING_ONE_IN: u32 = 900;
const SIGHTING_SECS: u64 = 600;
const BIRD_ONE_IN: u32 = 60;
const FARM_ROAM: f32 = SLOT_SIZE * 1.6;
const WILD_ROAM: f32 = SLOT_SIZE * 2.2;
const LEAP_SECS: f64 = 11.0;
const LEAP_LASTS: f64 = 1.1;
const SEA_REACH: i32 = 6;
const PET_NEAR: f32 = 4.2;
const PET_CROWD: f32 = 2.4;
const PET_SPEED: f32 = 17.0;
const HEART_SECS: f32 = 1.4;
pub const TEND_REACH: f32 = 6.0;
pub const TAKE_FLAG: u64 = 1 << 63;

type Row = (u8, u8);

#[derive(Debug)]
pub struct Look {
    pub path: &'static str,
    pub cell: f32,
    pub faces_left: bool,
    pub walk: [Row; 3],
    pub stand: Option<Row>,
    pub rest: Row,
    pub eat: Row,
    pub sleep: Row,
    pub flee: Option<Row>,
    pub shy: f32,
}

const BASE: Look = Look { path: "", cell: 32.0, faces_left: true, walk: [(0, 4), (1, 4), (2, 4)], stand: None, rest: (3, 4), eat: (3, 4), sleep: (3, 4), flee: None, shy: 7.0 };

pub const WILD: [(&str, Look); 12] = [
    ("rabbit", Look { path: "models/Animals/Forest/Rabbit/Rabbit_Brown.png", cell: 16.0, rest: (6, 4), eat: (6, 4), sleep: (6, 4), flee: Some((3, 4)), shy: 10.0, ..BASE }),
    ("fox", Look { path: "models/Animals/Forest/Fox/Red_Fox.png", sleep: (5, 4), shy: 9.0, ..BASE }),
    ("deer", Look { path: "models/Animals/Forest/Deer/Female/Walk.png", rest: (0, 1), eat: (0, 1), sleep: (0, 1), shy: 12.0, ..BASE }),
    ("frog", Look { path: "models/Animals/Forest/Frog/Yellow.png", cell: 16.0, walk: [(1, 8), (0, 8), (2, 8)], stand: Some((1, 1)), rest: (4, 4), eat: (4, 4), sleep: (1, 1), shy: 5.0, ..BASE }),
    ("turtle", Look { path: "models/Animals/Forest/Turttle/Green/Sleep,_hide.png", faces_left: false, walk: [(0, 2), (1, 2), (2, 2)], stand: Some((0, 1)), rest: (0, 4), eat: (0, 2), sleep: (0, 4), shy: 0.0, ..BASE }),
    ("penguin", Look { path: "models/Animals/Forest/Penguin/Penguin.png", cell: 16.0, walk: [(1, 4), (0, 4), (2, 4)], stand: Some((0, 1)), rest: (0, 4), eat: (0, 4), sleep: (0, 1), shy: 5.0, ..BASE }),
    ("goat", Look { path: "models/Animals/Farm/Goat/Goat_Female_Brown.png", eat: (7, 4), shy: 6.0, ..BASE }),
    ("crow", Look { path: "models/Animals/Forest/Crow/Crow.png", walk: [(2, 5), (2, 5), (2, 5)], stand: Some((1, 1)), rest: (1, 1), eat: (0, 5), sleep: (1, 1), flee: Some((2, 5)), shy: 9.0, ..BASE }),
    ("duck", Look { path: "models/Animals/Farm/Ducks/Duck_White_2.png", cell: 16.0, eat: (6, 4), shy: 5.0, ..BASE }),
    ("capybara", Look { path: "models/Animals/Forest/Capybara/Brown_Capybara.png", eat: (7, 4), sleep: (7, 2), shy: 0.0, ..BASE }),
    ("seagull", Look { path: "models/Animals/Forest/Beach/seagull.png", cell: 16.0, faces_left: true, walk: [(2, 4), (3, 4), (3, 4)], stand: Some((0, 4)), rest: (0, 4), eat: (4, 3), sleep: (0, 1), flee: Some((1, 4)), shy: 9.0, ..BASE }),
    ("swimming_duck", Look { path: "models/Animals/Farm/Ducks/Duck_White_2.png", cell: 16.0, walk: [(7, 4), (8, 4), (9, 4)], rest: (10, 4), eat: (13, 4), sleep: (11, 4), shy: 6.0, ..BASE }),
];

const DOLPHINS: [&str; 2] = ["models/Animals/Forest/Beach/Blue_Dolphin.png", "models/Animals/Forest/Beach/Pink_Dolphin.png"];

const FARM: [(&str, Look); 3] = [
    ("Chicken", Look { path: "models/Animals/Farm/Chicken/Chicken_White.png", cell: 16.0, eat: (6, 4), shy: 0.0, ..BASE }),
    ("Sheep", Look { path: "models/Animals/Farm/Sheep/Sheep_Female.png", eat: (7, 4), shy: 0.0, ..BASE }),
    ("Cow", Look { path: "models/Animals/Farm/Cow/Common_Cow/Female_Cow_Black.png", eat: (7, 4), shy: 0.0, ..BASE }),
];

const CAT: Look = Look { sleep: (9, 4), ..BASE };
const DOG: Look = Look { sleep: (8, 4), ..BASE };

pub fn wild(kind: &str) -> Option<&'static Look> {
    WILD.iter().find(|w| w.0 == kind).map(|w| &w.1)
}

fn farm(kind: &str) -> Option<&'static Look> {
    FARM.iter().find(|w| w.0 == kind).map(|w| &w.1)
}

fn pet_look(id: u8) -> (&'static str, &'static Look) {
    let i = usize::from(id).min(crate::food_art::PET_SHEETS.len() - 1);
    (crate::food_art::PET_SHEETS[i], if idlecore_core::pets::get(id).is_some_and(|l| l.cat) { &CAT } else { &DOG })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Walk,
    Stand,
    Rest,
    Eat,
    Sleep,
    Flee,
}

fn unit(id: i32, leg: i64, salt: u32) -> f32 {
    (slot_noise(id, leg as i32, salt) % 10_000) as f32 / 10_000.0
}

fn goal(id: i32, leg: i64, reach: f32) -> Vec2 {
    let (a, d) = (unit(id, leg, 0x51) * std::f32::consts::TAU, unit(id, leg, 0x77).sqrt() * reach);
    Vec2::new(a.cos() * d, a.sin() * d * 0.7)
}

pub fn stroll(id: i32, now: f64, reach: f32, night: bool) -> (Vec2, Vec2, Act) {
    let t = now + f64::from(id.rem_euclid(97)) * 0.37;
    let leg = (t / LEG_SECS).floor() as i64;
    let into = (t - leg as f64 * LEG_SECS) as f32;
    let (from, to) = (goal(id, leg - 1, reach), goal(id, leg, reach));
    if night && unit(id, leg / 40, 0x99) < 0.8 {
        return (goal(id, leg / 40, reach), Vec2::ZERO, Act::Sleep);
    }
    let walk = (from.distance(to) / STROLL_SPEED).min(LEG_SECS as f32 * 0.85);
    if into < walk {
        return (from.lerp(to, into / walk), to - from, Act::Walk);
    }
    let act = match (unit(id, leg, 0x33) * 10.0) as u32 {
        0..=4 => Act::Eat,
        5..=6 => Act::Rest,
        _ => Act::Stand,
    };
    (to, Vec2::ZERO, act)
}

pub fn pose(look: &Look, act: Act, dir: Vec2) -> Row {
    let walk = if dir.x.abs() >= dir.y.abs() { look.walk[0] } else if dir.y < 0.0 { look.walk[1] } else { look.walk[2] };
    match act {
        Act::Walk => walk,
        Act::Flee => look.flee.unwrap_or(walk),
        Act::Stand => look.stand.unwrap_or((look.walk[0].0, 1)),
        Act::Rest => look.rest,
        Act::Eat => look.eat,
        Act::Sleep => look.sleep,
    }
}

fn frame_of(row: Row, act: Act, time: f32) -> u8 {
    let fps = match act {
        Act::Flee => 12.0,
        Act::Walk => 7.0,
        Act::Eat => 4.0,
        Act::Rest => return if row.1 > 1 { ((time * 3.0) as u8).min(row.1 - 1) } else { 0 },
        Act::Stand | Act::Sleep => 2.0,
    };
    ((time * fps) as u32 % u32::from(row.1.max(1))) as u8
}

pub fn cell_rect(look: &Look, row: Row, frame: u8) -> Rect {
    let min = Vec2::new(f32::from(frame), f32::from(row.0)) * look.cell;
    Rect::from_corners(min, min + Vec2::splat(look.cell))
}

#[derive(Component)]
pub struct Beast {
    look: &'static Look,
    id: i32,
    home: (f64, f64),
    reach: f32,
    away: Vec2,
    off: Option<Vec2>,
    act: Act,
    since: f32,
    left: bool,
    runs_off: bool,
    scared: bool,
}

impl Beast {
    fn new(look: &'static Look, id: i32, home: (f64, f64), reach: f32) -> Self {
        Self { look, id, home, reach, away: Vec2::ZERO, off: None, act: Act::Stand, since: 0.0, left: id % 2 == 0, runs_off: false, scared: false }
    }

    fn passing(self) -> Self {
        Self { runs_off: true, ..self }
    }

    fn nerve(&self) -> f32 {
        if self.runs_off { self.look.shy.max(WILD_SHY) } else { self.look.shy }
    }

    fn show(&mut self, act: Act, dir: Vec2, dt: f32, sprite: &mut Sprite) {
        if act != self.act {
            (self.act, self.since) = (act, 0.0);
        }
        self.since += dt;
        if dir.x.abs() > 0.05 {
            self.left = dir.x < 0.0;
        }
        let row = pose(self.look, act, dir);
        sprite.rect = Some(cell_rect(self.look, row, frame_of(row, act, self.since)));
        sprite.flip_x = self.left != self.look.faces_left;
    }
}

fn body(image: Handle<Image>, look: &'static Look, at: Vec2) -> impl Bundle {
    let row = look.stand.unwrap_or((look.walk[0].0, 1));
    (
        Name::new("beast"),
        Sprite { image, rect: Some(cell_rect(look, row, 0)), custom_size: Some(Vec2::splat(look.cell * UNITS_PER_PX)), ..default() },
        Anchor::BOTTOM_CENTER,
        Transform::from_xyz(at.x, at.y, prop_depth(at.y)),
    )
}

pub fn spawn_wild(commands: &mut Commands, assets: &AssetServer, look: &'static Look, id: u64, at: Vec2) -> Entity {
    let home = local_to_server(at);
    commands.spawn((body(assets.load(look.path), look, at), Beast::new(look, (id & 0xFFFF_FFF) as i32, home, WILD_ROAM).passing())).id()
}

fn night() -> bool {
    idlecore_core::daylight::darkness(idlecore_core::daylight::day_phase(crate::time_ext::now_unix_secs() * 1_000)) > 0.6
}

fn keeps_ground(home: (f64, f64), at: Vec2) -> bool {
    let (x, y) = local_to_server(at);
    idlecore_core::earth::is_land_global(home.0, home.1) == idlecore_core::earth::is_land_global(x, y)
}

pub fn escape(at: Vec2, me: Vec2, step: f32, free: impl Fn(Vec2) -> bool) -> Option<Vec2> {
    let away = (at - me).normalize_or(Vec2::X);
    [0.0f32, 0.7, -0.7, 1.4, -1.4].into_iter().map(|a| Vec2::from_angle(a).rotate(away) * step).find(|d| free(at + *d * 4.0))
}

pub fn fading(gap: f32) -> f32 {
    ((GONE_FAR - gap) / (GONE_FAR - FLEE_FAR)).clamp(0.0, 1.0)
}

fn roam(mut commands: Commands, time: Res<Time>, me: Res<PlayerTransform>, mut beasts: Query<(Entity, &mut Beast, &mut Transform, &mut Sprite), Without<Follows>>) {
    let (dt, now, night) = (time.delta_secs(), crate::time_ext::now_unix_ms() as f64 / 1_000.0, night());
    let me = me.translation.truncate();
    for (e, mut b, mut t, mut sprite) in &mut beasts {
        let (off, mut dir, mut act) = stroll(b.id, now, b.reach, night);
        let off = b.off.map_or(off, |o| o + (off - o).clamp_length_max(6.0 * dt));
        b.off = Some(off);
        let base = server_to_local(b.home.0, b.home.1) + off;
        let at = base + b.away;
        let gap = at - me;
        b.scared |= b.runs_off && gap.length() < b.nerve();
        if b.scared {
            let path = escape(at, me, FLEE_SPEED * dt, |p| keeps_ground(b.home, p));
            let fade = fading(gap.length());
            let Some(push) = path.filter(|_| fade > 0.0) else {
                commands.entity(e).try_despawn();
                continue;
            };
            b.away += push;
            sprite.color.set_alpha(fade);
            (dir, act) = (push, Act::Flee);
        } else if b.look.shy > 0.0 && gap.length() < if b.act == Act::Flee { FLEE_FAR } else { b.look.shy } {
            let push = gap.normalize_or(Vec2::X) * FLEE_SPEED * dt;
            if keeps_ground(b.home, at + push * 4.0) {
                b.away += push;
            }
            (dir, act) = (push, Act::Flee);
        } else if b.away.length() > 0.1 {
            let back = -b.away.normalize() * (CALM_SPEED * dt).min(b.away.length());
            b.away += back;
            if act != Act::Walk {
                (dir, act) = (back, Act::Walk);
            }
        }
        let at = base + b.away;
        let at = if keeps_ground(b.home, at) { at } else { server_to_local(b.home.0, b.home.1) };
        t.translation = Vec3::new(at.x, at.y, prop_depth(at.y));
        b.show(act, dir, dt, &mut sprite);
    }
}

#[derive(Component)]
struct Dolphin(i32);

#[derive(Resource, Default)]
struct Wildlife {
    shown: HashMap<(i32, i32), Entity>,
    gone: (u64, HashSet<(i32, i32)>),
    wait: f32,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Life {
    Dolphin,
    Duck,
    Gull,
    Land(&'static str),
}

pub fn sighting(q: i32, r: i32, turn: u64) -> bool {
    slot_noise(q, r, 0x51A7 ^ turn as u32).is_multiple_of(SIGHTING_ONE_IN)
}

pub fn life_at(q: i32, r: i32, turn: u64) -> Option<Life> {
    use idlecore_core::earth::{biome_at_tile, Biome};
    let roll = slot_noise(q, r, 0x5EA1);
    match biome_at_tile(q, r)? {
        Biome::Water => (roll % 34 == 0 && (-1..=1).all(|d| biome_at_tile(q + d, r) == Some(Biome::Water))).then_some(Life::Dolphin),
        Biome::Lake => (roll % BIRD_ONE_IN == 0 && !idlecore_core::earth::is_land_tile(q, r)).then_some(Life::Duck),
        b if ![(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| biome_at_tile(q + d.0, r + d.1) == Some(Biome::Water)) => {
            let kinds = idlecore_core::world_deco::wildlife(b.terrain());
            let slot = |t: i32| t * idlecore_core::slots::SLOTS_PER_TILE + 2;
            let free = !kinds.is_empty() && sighting(q, r, turn) && idlecore_core::earth::is_land_tile(q, r) && !idlecore_core::villages::no_building(slot(q), slot(r));
            free.then(|| Life::Land(kinds[roll as usize % kinds.len()]))
        }
        _ => (roll % BIRD_ONE_IN == 0).then_some(Life::Gull),
    }
}

fn fill_the_wild(mut commands: Commands, time: Res<Time>, me: Res<PlayerTransform>, assets: Res<AssetServer>, zoom: Res<crate::plugins::camera::CameraZoom>, mut sea: ResMut<Wildlife>, alive: Query<(), Or<(With<Beast>, With<Dolphin>)>>) {
    sea.wait -= time.delta_secs();
    if sea.wait > 0.0 {
        return;
    }
    sea.wait = 0.8;
    let turn = crate::time_ext::now_unix_secs() / SIGHTING_SECS;
    if sea.gone.0 != turn {
        sea.gone = (turn, HashSet::new());
    }
    let fled: Vec<_> = sea.shown.iter().filter(|(_, e)| !alive.contains(**e)).map(|(t, _)| *t).collect();
    for t in fled {
        sea.shown.remove(&t);
        sea.gone.1.insert(t);
    }
    let mut seen = HashSet::new();
    if zoom.scale >= crate::world_floor::DECO_MIN_ZOOM {
        let (x, y) = local_to_server(me.translation.truncate());
        let (q, r) = idlecore_core::grid::global_to_tile(x, y);
        for t in (-SEA_REACH..=SEA_REACH).flat_map(|a| (-SEA_REACH..=SEA_REACH).map(move |b| (q + a, r + b))) {
            let Some(life) = life_at(t.0, t.1, turn).filter(|_| !sea.gone.1.contains(&t)) else { continue };
            seen.insert(t);
            if sea.shown.contains_key(&t) {
                continue;
            }
            let home = idlecore_core::grid::tile_center_global(t.0, t.1);
            let at = server_to_local(home.0, home.1);
            let id = slot_noise(t.0, t.1, 0xD01F) as i32 & 0xFFF_FFFF;
            let e = match life {
                Life::Dolphin => commands
                    .spawn((
                        Name::new("dolphin"),
                        Dolphin(id),
                        Sprite { image: assets.load(DOLPHINS[usize::from(id % 5 == 0)]), rect: Some(Rect::new(0.0, 0.0, 32.0, 32.0)), custom_size: Some(Vec2::splat(32.0 * UNITS_PER_PX * 1.3)), ..default() },
                        Transform::from_xyz(at.x, at.y, prop_depth(at.y)),
                        Visibility::Hidden,
                    ))
                    .id(),
                Life::Land(kind) => match wild(kind) {
                    Some(look) => spawn_wild(&mut commands, &assets, look, id as u64, at),
                    None => continue,
                },
                Life::Duck => spawn_wild(&mut commands, &assets, &WILD[11].1, id as u64, at),
                Life::Gull => spawn_wild(&mut commands, &assets, &WILD[10].1, id as u64, at),
            };
            sea.shown.insert(t, e);
        }
    }
    sea.shown.retain(|t, e| {
        let keep = seen.contains(t);
        if !keep {
            commands.entity(*e).try_despawn();
        }
        keep
    });
}

pub fn leap_frame(id: i32, now: f64) -> Option<u8> {
    let into = (now + f64::from(id % 1_000) * 0.013).rem_euclid(LEAP_SECS);
    (into < LEAP_LASTS).then(|| ((into / LEAP_LASTS * 8.0) as u8).min(7))
}

fn leap(mut dolphins: Query<(&Dolphin, &mut Sprite, &mut Visibility)>) {
    let now = crate::time_ext::now_unix_ms() as f64 / 1_000.0;
    for (d, mut sprite, mut vis) in &mut dolphins {
        let frame = leap_frame(d.0, now);
        vis.set_if_neq(if frame.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(f) = frame {
            let x = f32::from(f) * 32.0;
            sprite.rect = Some(Rect::new(x, 0.0, x + 32.0, 32.0));
        }
    }
}

#[derive(Component)]
pub struct Bubble;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    Fine,
    Hungry,
    Ready(u8),
}

pub fn need(kind: &str, t: Trough, now: u64, home: Shelter) -> Need {
    let Some(b) = ls::breed(kind) else { return Need::Fine };
    match b.ready(t, now, home) {
        0 if t.feed == 0 => Need::Hungry,
        0 => Need::Fine,
        n => Need::Ready(n),
    }
}

#[derive(Resource, Default)]
pub struct Herd {
    shown: HashMap<u64, (Entity, Need)>,
    pub line: Option<String>,
    pub near: Option<u64>,
    wait: f32,
}

#[derive(Component)]
struct Kept(u64);

#[allow(clippy::too_many_arguments)]
fn tend_herd(
    mut commands: Commands,
    time: Res<Time>,
    net: Res<Net>,
    me: Res<PlayerTransform>,
    assets: Res<AssetServer>,
    icons: Option<Res<crate::inventory::ItemIcons>>,
    kept: Query<(&Kept, &Transform)>,
    mut herd: ResMut<Herd>,
) {
    herd.wait -= time.delta_secs();
    if herd.wait > 0.0 {
        return;
    }
    herd.wait = 0.4;
    let Some(icons) = icons else { return };
    let now = crate::time_ext::now_unix_secs();
    let (rows, built): (Vec<crate::net::gen::FarmAnimal>, Vec<(String, String, (i32, i32))>) = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let rows: Vec<_> = conn.db.farm_animal().iter().collect();
        let built = if rows.is_empty() { Vec::new() } else { conn.db.house_block().iter().filter(|b| idlecore_core::makers::about(idlecore_core::housing::split(&b.kind).0).is_some()).map(|b| (b.owner, b.kind, (b.slot_x, b.slot_y))).collect() };
        (rows, built)
    };
    let shelter = |a: &crate::net::gen::FarmAnimal| Shelter::around((a.slot_x, a.slot_y), built.iter().filter(|b| b.0 == a.owner).map(|b| (b.1.as_str(), b.2)));
    let me = me.translation.truncate();
    let mine = net.address.clone();
    let spots: HashMap<u64, Vec2> = kept.iter().map(|(k, t)| (k.0, t.translation.truncate())).collect();
    let closest = rows
        .iter()
        .filter(|a| Some(&a.owner) == mine.as_ref())
        .filter_map(|a| Some((spots.get(&a.animal_id)?.distance(me), a)))
        .filter(|(d, _)| *d <= TEND_REACH)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    herd.near = closest.map(|c| c.1.animal_id);
    herd.line = closest.map(|(_, a)| herd_line(&a.kind, Trough { feed: a.feed, since: a.since }, now, shelter(a)));
    for a in &rows {
        let Some(look) = farm(&a.kind) else { continue };
        let state = need(&a.kind, Trough { feed: a.feed, since: a.since }, now, shelter(a));
        let old = herd.shown.get(&a.animal_id).copied();
        if old.is_some_and(|o| o.1 == state) {
            continue;
        }
        let e = old.map(|o| o.0).unwrap_or_else(|| {
            let home = idlecore_core::housing::slot_center_global(a.slot_x, a.slot_y);
            let at = server_to_local(home.0, home.1);
            commands.spawn((body(assets.load(look.path), look, at), Beast::new(look, (a.animal_id & 0xFFF_FFFF) as i32, home, FARM_ROAM), Kept(a.animal_id))).id()
        });
        commands.entity(e).despawn_children();
        let item = match state {
            Need::Fine => None,
            Need::Hungry => Some(ls::FEED),
            Need::Ready(_) => ls::breed(&a.kind).map(|b| b.product),
        };
        if let Some(image) = item.and_then(|i| icons.by_item.get(i)).cloned() {
            let high = look.cell * UNITS_PER_PX;
            commands.entity(e).with_child((Bubble, Sprite { image, custom_size: Some(Vec2::splat(2.0)), ..default() }, Transform::from_xyz(0.0, high + 0.8, 0.5)));
        }
        herd.shown.insert(a.animal_id, (e, state));
    }
    let alive: HashSet<u64> = rows.iter().map(|a| a.animal_id).collect();
    herd.shown.retain(|id, (e, _)| {
        let keep = alive.contains(id);
        if !keep {
            commands.entity(*e).try_despawn();
        }
        keep
    });
}

pub fn herd_line(kind: &str, t: Trough, now: u64, home: Shelter) -> String {
    let Some(b) = ls::breed(kind) else { return String::new() };
    let product = crate::net::forge::item_label(b.product).to_lowercase();
    match need(kind, t, now, home) {
        Need::Hungry => format!("{} com fome · [T] dá ração", b.label),
        Need::Ready(n) => format!("{} · [T] coleta {n} {product}", b.label),
        Need::Fine => format!("{} · ração {}/{} · {product} em {} min", b.label, t.feed, home.max_feed(), b.left_secs(t, now, home).unwrap_or(0).div_ceil(60)),
    }
}

fn float_bubbles(time: Res<Time>, mut q: Query<(&mut Sprite, &Transform), With<Bubble>>) {
    let k = 2.0 + (time.elapsed_secs() * 3.0).sin() * 0.15;
    for (mut s, _) in &mut q {
        s.custom_size = Some(Vec2::splat(k));
    }
}

#[derive(Component)]
struct Follows {
    owner: String,
    look: u8,
    pos: (f64, f64),
    idle: f32,
}

#[derive(Component)]
struct Heart(f32);

#[derive(Resource, Default)]
pub struct Company {
    pets: HashMap<String, (Entity, u8)>,
    pub near: bool,
    pub cuddled: bool,
    wait: f32,
}

fn call_pets(mut commands: Commands, time: Res<Time>, net: Res<Net>, assets: Res<AssetServer>, mut company: ResMut<Company>) {
    company.wait -= time.delta_secs();
    if company.wait > 0.0 {
        return;
    }
    company.wait = 0.5;
    let rows: Vec<(String, u8, (f64, f64))> = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        conn.db
            .pet()
            .iter()
            .filter(|p| p.out)
            .filter_map(|p| conn.db.player().address().find(&p.owner).filter(|o| o.status == idlecore_core::combat_event::STATUS_ONLINE).map(|o| (p.owner, p.look, (o.position_x, o.position_y))))
            .collect()
    };
    for (owner, look, at) in &rows {
        if company.pets.get(owner).is_some_and(|p| p.1 == *look) {
            continue;
        }
        if let Some((e, _)) = company.pets.remove(owner) {
            commands.entity(e).try_despawn();
        }
        let (path, art) = pet_look(*look);
        let id = i32::from(*look) + owner.len() as i32;
        let e = commands
            .spawn((body(assets.load(path), art, server_to_local(at.0, at.1)), Beast::new(art, id, *at, 0.0), Follows { owner: owner.clone(), look: *look, pos: *at, idle: 0.0 }))
            .id();
        company.pets.insert(owner.clone(), (e, *look));
    }
    let out: HashSet<&String> = rows.iter().map(|r| &r.0).collect();
    company.pets.retain(|o, (e, _)| {
        let keep = out.contains(o);
        if !keep {
            commands.entity(*e).try_despawn();
        }
        keep
    });
}

pub fn chase(pos: Vec2, goal: Vec2, stop: f32, speed: f32, dt: f32) -> (Vec2, bool) {
    let gap = goal - pos;
    let d = gap.length();
    if d <= stop {
        return (pos, false);
    }
    if d > 60.0 {
        return (goal, false);
    }
    let pace = speed * (d / 8.0).clamp(0.5, 1.8);
    (pos + gap / d * (pace * dt).min(d - stop), true)
}

pub fn step_aside(pos: Vec2, owner: Vec2) -> Vec2 {
    let side = if pos.x < owner.x { -1.0 } else { 1.0 };
    owner + Vec2::new(side * (PET_CROWD + 1.0), -0.4)
}

fn follow(
    time: Res<Time>,
    net: Res<Net>,
    me: Res<PlayerTransform>,
    mut company: ResMut<Company>,
    mut drops: Local<(f32, Vec<(f64, f64)>)>,
    mut pets: Query<(&mut Follows, &mut Beast, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let dt = time.delta_secs();
    let mine = net.address.clone().unwrap_or_default();
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    drops.0 -= dt;
    if drops.0 <= 0.0 && !pets.is_empty() {
        *drops = (0.3, conn.db.ground_item().iter().map(|g| (g.position_x, g.position_y)).collect());
    }
    company.near = false;
    for (mut f, mut b, mut t, mut sprite, mut vis) in &mut pets {
        let owner = if f.owner == mine {
            me.translation.truncate()
        } else {
            conn.db.player().address().find(&f.owner).map_or(t.translation.truncate(), |p| server_to_local(p.position_x, p.position_y))
        };
        let wet = crate::mounts::afloat(owner);
        vis.set_if_neq(if wet { Visibility::Hidden } else { Visibility::Inherited });
        let pos = server_to_local(f.pos.0, f.pos.1);
        let prey = drops.1.iter().map(|d| server_to_local(d.0, d.1)).filter(|d| d.distance(owner) < idlecore_core::pets::FETCH_RADIUS as f32).min_by(|a, c| a.distance(pos).total_cmp(&c.distance(pos)));
        let (next, moving) = match prey {
            Some(p) => chase(pos, p, 0.4, PET_SPEED * 1.3, dt),
            None if pos.distance(owner) < PET_CROWD => chase(pos, step_aside(pos, owner), 0.1, PET_SPEED, dt),
            None => chase(pos, owner, if f.idle > 0.0 { PET_NEAR + 2.0 } else { PET_NEAR }, PET_SPEED, dt),
        };
        f.idle = if moving { 0.0 } else { f.idle + dt };
        f.pos = local_to_server(next);
        company.near |= f.owner == mine && !wet && next.distance(owner) < PET_NEAR + 2.5 && f.idle > 0.5;
        let act = match f.idle {
            _ if moving => Act::Walk,
            i if i > 25.0 => Act::Sleep,
            i if i > 3.0 => Act::Rest,
            _ => Act::Stand,
        };
        t.translation = Vec3::new(next.x, next.y, prop_depth(next.y));
        b.show(act, next - pos, dt, &mut sprite);
    }
}

pub fn heart_pixels() -> Vec<u8> {
    ["..........", ".kk...kk..", "krrk.krrk.", "kwrrkrrrrk", "krrrrrrrrk", "krrrrrrrrk", ".krrrrrrk.", "..krrrrk..", "...krrk...", "....kk...."]
        .iter()
        .flat_map(|l| l.bytes())
        .flat_map(|c| match c {
            b'k' => [60, 16, 34, 255],
            b'r' => [232, 62, 84, 255],
            b'w' => [255, 210, 214, 255],
            _ => [0, 0, 0, 0],
        })
        .collect()
}

fn hearts(mut commands: Commands, time: Res<Time>, net: Res<Net>, mut company: ResMut<Company>, mut images: ResMut<Assets<Image>>, mut art: Local<Option<Handle<Image>>>, mut q: Query<(Entity, &mut Heart, &mut Transform, &mut Sprite)>, pets: Query<(&Follows, &Transform), Without<Heart>>) {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    for (e, mut h, mut t, mut s) in &mut q {
        h.0 -= time.delta_secs();
        t.translation.y += time.delta_secs() * 2.2;
        s.color.set_alpha((h.0 / HEART_SECS * 2.0).clamp(0.0, 1.0));
        if h.0 <= 0.0 {
            commands.entity(e).despawn();
        }
    }
    if !std::mem::take(&mut company.cuddled) {
        return;
    }
    let image = art
        .get_or_insert_with(|| {
            images.add(Image::new(Extent3d { width: 10, height: 10, depth_or_array_layers: 1 }, TextureDimension::D2, heart_pixels(), TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default()))
        })
        .clone();
    if let Some((f, t)) = pets.iter().find(|(f, _)| Some(&f.owner) == net.address.as_ref()) {
        let _ = f.look;
        for dx in [-1.2, 0.0, 1.2] {
            let at = t.translation + Vec3::new(dx, 4.2 + (1.2 - f32::abs(dx)) * 0.7, 1.0);
            commands.spawn((Name::new("heart"), Heart(HEART_SECS), Sprite { image: image.clone(), custom_size: Some(Vec2::splat(1.5)), ..default() }, Transform::from_translation(at)));
        }
    }
}

pub struct BeastsPlugin;

impl Plugin for BeastsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Wildlife>()
            .init_resource::<Herd>()
            .init_resource::<Company>()
            .add_systems(Update, (fill_the_wild, leap, tend_herd, roam, float_bubbles, call_pets, follow, hearts).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_looks() -> Vec<(String, &'static Look)> {
        let mut out: Vec<(String, &'static Look)> = WILD.iter().chain(&FARM).map(|w| (w.1.path.to_string(), &w.1)).collect();
        out.extend(idlecore_core::pets::LOOKS.iter().map(|l| (pet_look(l.id).0.to_string(), pet_look(l.id).1)));
        out
    }

    fn pixels(path: &str) -> (u32, u32, Vec<u8>) {
        let bytes = std::fs::read(format!("{}/assets/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let img = Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::nearest(), bevy::asset::RenderAssetUsages::default()).unwrap();
        (img.width(), img.height(), img.data.unwrap())
    }

    #[test]
    fn every_pose_exists_on_its_sheet() {
        for (path, look) in all_looks() {
            assert!(crate::skins::exists_exact_case(&path), "{path}");
            let (w, h, img) = pixels(&path);
            for act in [Act::Walk, Act::Stand, Act::Rest, Act::Eat, Act::Sleep, Act::Flee] {
                for dir in [Vec2::X, Vec2::Y, Vec2::NEG_Y] {
                    let row = pose(look, act, dir);
                    for f in 0..row.1 {
                        let r = cell_rect(look, row, f);
                        assert!(r.max.x <= w as f32 && r.max.y <= h as f32, "{path} {act:?} {f}");
                        let drawn = (r.min.y as u32..r.max.y as u32).any(|y| (r.min.x as u32..r.max.x as u32).any(|x| img[((y * w + x) * 4 + 3) as usize] > 0));
                        assert!(drawn, "{path} {act:?} frame {f} is empty");
                    }
                }
            }
        }
    }

    #[test]
    fn every_wild_critter_of_the_world_has_a_moving_look() {
        use idlecore_core::terrain::TerrainType::*;
        for t in [Grass, Grassland, Forest, TropicalRainforest, Desert, Tundra, Taiga, Mountain] {
            for c in idlecore_core::world_deco::critters(t) {
                assert!(["butterfly", "monarch", "bee"].contains(c), "{c}");
            }
            let life = idlecore_core::world_deco::wildlife(t);
            assert!(!life.is_empty());
            for c in life {
                assert!(wild(c).is_some(), "{c}");
            }
        }
    }

    #[test]
    fn strolling_stays_near_home_and_never_jumps() {
        for id in 0..30 {
            let mut last = stroll(id, 0.0, 8.0, false).0;
            for i in 1..2_000 {
                let (at, _, _) = stroll(id, f64::from(i) * 0.05, 8.0, false);
                assert!(at.length() <= 8.01);
                assert!(at.distance(last) <= 0.4, "id {id} jumped {}", at.distance(last));
                last = at;
            }
        }
    }

    #[test]
    fn most_animals_sleep_at_night() {
        let asleep = (0..200).filter(|id| stroll(*id, 5_000.0, 8.0, true).2 == Act::Sleep).count();
        assert!((130..190).contains(&asleep), "{asleep}");
        assert!((0..200).all(|id| stroll(id, 5_000.0, 8.0, false).2 != Act::Sleep));
    }

    #[test]
    fn a_pet_catches_up_and_stops_beside_you() {
        let mut p = Vec2::ZERO;
        for _ in 0..200 {
            p = chase(p, Vec2::new(30.0, 0.0), PET_NEAR, PET_SPEED, 0.05).0;
        }
        assert!((p.distance(Vec2::new(30.0, 0.0)) - PET_NEAR).abs() < 0.1);
        assert_eq!(chase(Vec2::ZERO, Vec2::new(500.0, 0.0), PET_NEAR, PET_SPEED, 0.05).0, Vec2::new(500.0, 0.0));
    }

    #[test]
    fn a_pet_never_hides_behind_its_owner() {
        for from in [Vec2::ZERO, Vec2::new(-1.0, 0.5), Vec2::new(0.5, -1.0)] {
            assert!(step_aside(from, Vec2::ZERO).length() > PET_CROWD);
        }
    }

    #[test]
    fn animals_tell_what_they_need() {
        let housed = Shelter { barn: true, silo: true, ..default() };
        assert!(herd_line("Cow", Trough { feed: 1, since: 0 }, 60, housed).contains("1/6 · leite em 179 min"));
        assert_eq!(need("Chicken", Trough { feed: 0, since: 0 }, 9, Shelter::default()), Need::Hungry);
        assert_eq!(need("Chicken", Trough { feed: 2, since: 0 }, 60, Shelter::default()), Need::Fine);
        assert_eq!(need("Chicken", Trough { feed: 2, since: 0 }, 90_000, Shelter::default()), Need::Ready(2));
        assert!(herd_line("Cow", Trough { feed: 1, since: 0 }, 60, Shelter::default()).contains("leite em 239 min"));
        assert!(herd_line("Sheep", Trough { feed: 0, since: 0 }, 60, Shelter::default()).contains("ração"));
    }

    #[test]
    fn land_animals_live_outside_villages() {
        let v = idlecore_core::villages::VILLAGES[0].center_tile();
        let near = |reach: i32, turn: u64| (-reach..=reach).flat_map(move |a| (-reach..=reach).map(move |b| (v.0 + a, v.1 + b))).filter(|t| matches!(life_at(t.0, t.1, turn), Some(Life::Land(_)))).count();
        assert!((0..200).all(|turn| near(3, turn) == 0));
        assert!(near(60, 1) > 0);
    }

    #[test]
    fn meeting_an_animal_is_rare_and_the_place_changes() {
        let land = idlecore_core::earth::lonlat_to_tile(-98.0, 42.0);
        let on_screen = |i: i32, turn: u64| {
            (-SEA_REACH..=SEA_REACH).flat_map(|a| (-SEA_REACH..=SEA_REACH).map(move |b| (a, b))).filter(|t| matches!(life_at(land.0 + i * 13 + t.0, land.1 + t.1, turn), Some(Life::Land(_)))).count()
        };
        let total: usize = (0..200).map(|i| on_screen(i, 7)).sum();
        assert!((8..=80).contains(&total), "{total} animals in 200 screens");
        let spots = |turn: u64| (0..200).filter(|i| on_screen(*i, turn) > 0).collect::<Vec<_>>();
        assert_ne!(spots(7), spots(8));
    }

    #[test]
    fn a_scared_animal_runs_away_and_disappears() {
        let me = Vec2::ZERO;
        let mut at = Vec2::new(8.0, 0.0);
        for _ in 0..60 {
            at += escape(at, me, FLEE_SPEED * 0.05, |_| true).unwrap();
        }
        assert!(at.length() > GONE_FAR && fading(at.length()) == 0.0);
        assert_eq!(fading(WILD_SHY), 1.0);
        let wall = escape(Vec2::X, me, 1.0, |p| p.x < 4.0).unwrap();
        assert!(wall.y.abs() > 0.0);
        assert!(escape(Vec2::X, me, 1.0, |_| false).is_none());
    }

    #[test]
    fn the_sea_has_dolphins_that_leap_now_and_then() {
        let up = (0..1_100).filter(|i| leap_frame(3, f64::from(*i) * 0.01).is_some()).count();
        assert!((100..=120).contains(&up), "{up}");
        assert_eq!(heart_pixels().len(), 400);
        let far = idlecore_core::earth::lonlat_to_tile(-40.0, 30.0);
        let dolphins = (0..60).flat_map(|a| (0..60).map(move |b| (far.0 + a, far.1 + b))).filter(|t| life_at(t.0, t.1, 0) == Some(Life::Dolphin)).count();
        assert!((60..160).contains(&dolphins), "{dolphins}");
    }
}
