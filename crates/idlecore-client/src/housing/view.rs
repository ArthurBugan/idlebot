use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use bevy::sprite::Anchor;
use idlecore_core::folk::Folk;
use idlecore_core::housing::{self as hs, Layer, Piece, Role};
use idlecore_core::slots::{slot_center, SLOT_SIZE};
use idlecore_core::villages as vl;

use super::art::{self, ArtKey, HouseArt, Mat, FENCE_BASE, LAMP_FRAMES, PX, WALL_PX};
use super::{HouseBuild, HouseMap, Reveal, Slot};
use crate::lighting::GameLight;
use crate::world_floor::prop_depth;

pub const UNIT: f32 = SLOT_SIZE / PX as f32;
const FLOOR_Z: f32 = -35_000.0;
const SEAM: f32 = 0.05;
const REFRESH_SECS: f32 = 0.1;
const DOOR_RANGE: f32 = 5.2;
const FADE_PER_SEC: f32 = 6.0;

#[derive(Resource, Default)]
pub struct HouseSprites {
    shown: HashMap<(Slot, u8), (Entity, Look)>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Look {
    art: ArtKey,
    lit: bool,
    depth_row: i32,
}

#[derive(Component)]
pub struct RoofTile(Slot);

#[derive(Component)]
pub struct LampFlame(f32, &'static str, u8);

pub fn load_art(assets: Res<AssetServer>, mut art: ResMut<HouseArt>) {
    art.load(&assets);
}

fn neighbours(s: Slot, joined: impl Fn(Slot) -> bool) -> u8 {
    [(art::N, (0, 1)), (art::E, (1, 0)), (art::S, (0, -1)), (art::W, (-1, 0))]
        .into_iter()
        .filter(|(_, d)| joined((s.0 + d.0, s.1 + d.1)))
        .map(|(b, _)| b)
        .sum()
}

pub fn art_key(map: &HouseMap, s: Slot, piece: &'static Piece, low: bool, open: bool) -> ArtKey {
    let solid = |n: Slot| map.get(n, Layer::Solid);
    let mut k = ArtKey::plain(piece);
    match piece.role {
        Role::Wall | Role::Window | Role::Door => {
            k.mask = neighbours(s, |n| map.encloses(n));
            k.flags = if low { art::LOW } else { 0 };
            if piece.role == Role::Door {
                k.flags |= if open { art::OPEN } else { 0 };
                k.mat = [(-1, 0), (1, 0), (0, 1), (0, -1)]
                    .into_iter()
                    .filter_map(|d| solid((s.0 + d.0, s.1 + d.1)))
                    .find(|p| p.encloses() && p.role != Role::Door)
                    .map_or(Mat::Wood, |p| Mat::of(p.id));
            }
        }
        Role::Fence => k.mask = neighbours(s, |n| solid(n).is_some_and(|p| p.role == Role::Fence || p.encloses())),
        Role::Floor => {
            if piece.comfort > 0 {
                k.mask = neighbours(s, |n| map.get(n, Layer::Floor).is_some_and(|p| p.id == piece.id));
            } else if [vl::PATH, vl::PLAZA].contains(&piece.id) {
                k.mask = neighbours(s, |n| map.get(n, Layer::Floor).is_some());
            }
        }
        Role::Roof => {
            k.mask = neighbours(s, |n| map.roofed(n));
            let (below, above) = (run(map, s, -1), run(map, s, 1));
            let (index, len) = (below, below + above + 1);
            if index * 2 >= len {
                k.flags |= art::NORTH_SLOPE;
                if (index - 1) * 2 < len && index > 0 {
                    k.flags |= art::RIDGE;
                }
            }
        }
        Role::Furniture if piece.id == hs::OLD_CHEST => k.flags = if open { art::OPEN } else { 0 },
        Role::Furniture if piece.id == hs::CRYSTAL => k.frame = super::sites::site_slot_tint(s) as u8,
        Role::Furniture if Folk::of_spot(piece.id).is_some() => k.mask = village_variant(s),
        Role::Furniture => {}
    }
    k
}

fn village_variant(s: Slot) -> u8 {
    vl::at(s.0, s.1, 0).map_or(0, |v| v.id % 2)
}

fn with_stage(k: ArtKey, themes: &crate::themes::Themes, s: Slot) -> ArtKey {
    if idlecore_core::works::Work::of_spot(k.id).is_some() { ArtKey { frame: themes.work_stage_at(s, k.id), ..k } } else { k }
}

fn run(map: &HouseMap, s: Slot, step: i32) -> i32 {
    (1..64).take_while(|i| map.roofed((s.0, s.1 + step * i))).count() as i32
}

pub fn place_sprite(piece: &Piece, s: Slot, depth_row: i32) -> Vec3 {
    let (cx, cy) = slot_center(s.0, s.1);
    let bottom = cy - SLOT_SIZE * 0.5;
    match piece.role {
        Role::Floor => Vec3::new(cx, bottom, FLOOR_Z),
        Role::Roof => {
            let front = slot_center(s.0, depth_row).1 - SLOT_SIZE * 0.5;
            Vec3::new(cx, bottom + (WALL_PX - 4) as f32 * UNIT, prop_depth(front) + 0.3)
        }
        Role::Fence => Vec3::new(cx, bottom, prop_depth(bottom + FENCE_BASE as f32 * UNIT)),
        Role::Furniture => Vec3::new(cx, bottom + UNIT, prop_depth(bottom + UNIT)),
        _ => Vec3::new(cx, bottom, prop_depth(bottom)),
    }
}

fn light_of(piece: &Piece, frame: u8) -> Option<GameLight> {
    match piece.id {
        hs::CRYSTAL => Some(GameLight { color: super::sites::RELIC_COLUMN[frame as usize % 8].2, radius: 8.0, intensity: 0.7, ..GameLight::lamp(2.0) }),
        idlecore_core::depths::STAIRS => Some(GameLight { color: [0.55, 0.8, 1.0], radius: 14.0, intensity: 0.9, ..GameLight::lamp(3.0) }),
        idlecore_core::works::FORGE_SPOT if frame > 0 => Some(GameLight::forge()),
        idlecore_core::works::MONUMENT_SPOT if frame > 0 => Some(GameLight::lamp(4.0)),
        hs::FIREPLACE => Some(GameLight { offset: Vec2::new(0.0, 1.5), ..GameLight::fire() }),
        hs::LAMP => Some(GameLight { flicker: true, ..GameLight::lamp(4.0) }),
        vl::LIGHT => Some(GameLight { radius: 16.0, ..GameLight::lamp(9.0) }),
        vl::FIRE => Some(GameLight { radius: 18.0, offset: Vec2::new(0.0, 1.5), ..GameLight::fire() }),
        vl::SHRINE => Some(GameLight { color: [0.45, 0.85, 1.0], radius: 12.0, intensity: 0.8, day: 0.25, ..GameLight::lamp(4.0) }),
        _ if piece.role == Role::Window => Some(GameLight::window(6.0)),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn sync_sprites(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<HouseMap>,
    reveal: Res<Reveal>,
    me: Res<crate::player::PlayerTransform>,
    net: Res<crate::net::plugin::Net>,
    log: Res<super::sites::SiteLog>,
    themes: Res<crate::themes::Themes>,
    mut art: ResMut<HouseArt>,
    mut images: ResMut<Assets<Image>>,
    mut state: ResMut<HouseSprites>,
    mut wait: Local<f32>,
    mut seen: Local<(u64, u64, HashSet<Slot>)>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 && seen.0 == map.version && seen.1 == reveal.version {
        return;
    }
    *wait = REFRESH_SECS;
    let far_from_origin = me.translation.truncate().abs().max_element() > crate::floating_origin::RECENTER_DISTANCE;
    if far_from_origin || !art.prepare(&images) {
        return;
    }
    let mut people = vec![me.translation.truncate()];
    {
        use crate::net::gen::PlayerTableAccess;
        use spacetimedb_sdk::Table;
        let guard = net.conn.lock().unwrap();
        if let Some(conn) = guard.as_ref().filter(|_| map.version > 0) {
            people.extend(
                conn.db
                    .player()
                    .iter()
                    .filter(|p| p.status == idlecore_core::combat_event::STATUS_ONLINE && Some(&p.address) != net.address.as_ref())
                    .map(|p| crate::floating_origin::server_to_local(p.position_x, p.position_y)),
            );
        }
    }
    let open: HashSet<Slot> = map
        .iter()
        .filter(|(s, p)| p.role == Role::Door && people.iter().any(|h| h.distance(Vec2::from(slot_center(s.0, s.1))) < DOOR_RANGE))
        .map(|(s, _)| s)
        .collect();
    let now = (map.version, reveal.version, open);
    if *seen == now {
        return;
    }
    let clock = crate::time_ext::now_unix_secs();
    let emptied: HashSet<Slot> = map.sites.iter().filter(|s| super::sites::chest_open(log.of(s), clock)).map(|s| s.chest()).collect();
    let mut alive: HashSet<(Slot, u8)> = HashSet::new();
    for (s, piece) in map.iter() {
        let key = (s, piece.layer() as u8);
        alive.insert(key);
        let look = Look {
            art: with_stage(art_key(&map, s, piece, reveal.lowers(s), now.2.contains(&s) || emptied.contains(&s)), &themes, s),
            lit: piece.role == Role::Window && !reveal.lowers(s) || !map.roofed(s) || reveal.roofs.contains(&s),
            depth_row: if piece.role == Role::Roof { s.1 - run(&map, s, -1) } else { s.1 },
        };
        let old = state.shown.get(&key).copied();
        if old.is_some_and(|o| o.1 == look) {
            continue;
        }
        let Some((image, size)) = art.get(look.art, &mut images) else { continue };
        if let Some((e, _)) = old {
            commands.entity(e).despawn();
        }
        let mut e = commands.spawn((
            Name::new("house-block"),
            Sprite { image, custom_size: Some(size * UNIT + if piece.role == Role::Furniture { 0.0 } else { SEAM }), ..default() },
            Anchor::BOTTOM_CENTER,
            Transform::from_translation(place_sprite(piece, s, look.depth_row)),
        ));
        if piece.role == Role::Roof {
            e.insert(RoofTile(s));
        }
        if [hs::LAMP, vl::FIRE].contains(&piece.id) || Folk::of_spot(piece.id).is_some() {
            e.insert(LampFlame((s.0.rem_euclid(5)) as f32 * 0.21, piece.id, look.art.mask));
        }
        if let Some(light) = light_of(piece, look.art.frame).filter(|_| look.lit) {
            e.insert(light);
        }
        state.shown.insert(key, (e.id(), look));
    }
    state.shown.retain(|k, (e, _)| {
        let keep = alive.contains(k);
        if !keep {
            commands.entity(*e).despawn();
        }
        keep
    });
    *seen = now;
}

pub fn roof_alpha(s: Slot, reveal: &Reveal, building_below: bool) -> f32 {
    if reveal.roofs.contains(&s) {
        0.0
    } else if building_below {
        0.25
    } else if reveal.behind.contains(&s) {
        0.5
    } else {
        1.0
    }
}

pub fn fade_roofs(time: Res<Time>, reveal: Res<Reveal>, build: Res<HouseBuild>, mut roofs: Query<(&RoofTile, &mut Sprite, Ref<RoofTile>)>) {
    let step = time.delta_secs() * FADE_PER_SEC;
    let below = build.active && build.piece().role != Role::Roof;
    for (tile, mut sprite, fresh) in &mut roofs {
        let mut want = roof_alpha(tile.0, &reveal, below);
        if build.active && !below {
            want = want.max(0.6);
        }
        let now = sprite.color.alpha();
        let next = if fresh.is_added() { want } else { now + (want - now).clamp(-step, step) };
        if (next - now).abs() > 0.001 {
            sprite.color.set_alpha(next);
        }
    }
}

pub fn flicker_lamps(time: Res<Time>, mut art: ResMut<HouseArt>, mut images: ResMut<Assets<Image>>, me: Res<crate::player::PlayerTransform>, mut lamps: Query<(&LampFlame, &Transform, &mut Sprite)>) {
    for (flame, at, mut sprite) in &mut lamps {
        let Some(piece) = hs::get(flame.1) else { return };
        let folk = Folk::of_spot(flame.1).is_some();
        let (fps, frames) = if folk { (4.0, u32::from(crate::folk_art::FRAMES)) } else { (8.0, u32::from(LAMP_FRAMES)) };
        let turned = if folk { crate::folk_art::turn((me.translation - at.translation).truncate()) * crate::folk_art::FRAMES } else { 0 };
        let frame = ((time.elapsed_secs() + flame.0) * fps) as u32 % frames + u32::from(turned);
        let Some((image, _)) = art.get(ArtKey { frame: frame as u8, mask: flame.2, ..ArtKey::plain(piece) }, &mut images) else { return };
        if sprite.image != image {
            sprite.image = image;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::house;
    use super::*;

    #[test]
    fn doors_take_the_material_of_the_wall_beside_them() {
        let mut m = house(6, 5);
        m.put((1, 0), hs::get("wall_stone").unwrap());
        let k = art_key(&m, (2, 0), hs::get("door_wood").unwrap(), false, true);
        assert_eq!(k.mat, Mat::Stone);
        assert_eq!(k.mask, art::E | art::W);
        assert_eq!(k.flags, art::OPEN);
    }

    #[test]
    fn roof_has_one_ridge_per_column() {
        let m = house(6, 5);
        let p = hs::get("roof_wood").unwrap();
        for x in 0..6 {
            let ridges = (0..5).filter(|y| art_key(&m, (x, *y), p, false, false).flags & art::RIDGE != 0).count();
            assert_eq!(ridges, 1);
        }
    }

    #[test]
    fn roof_is_in_front_of_the_room_and_behind_who_stands_south() {
        let roof = place_sprite(hs::get("roof_wood").unwrap(), (0, 4), 0).z;
        let wall = place_sprite(hs::get("wall_wood").unwrap(), (0, 0), 0).z;
        let (_, y) = slot_center(0, -1);
        assert!(roof > wall);
        assert!(prop_depth(y) > roof);
    }

    #[test]
    fn roof_fades_for_the_room_being_visited() {
        let m = house(6, 5);
        let mut r = Reveal::default();
        r.update(&m, (2, 2));
        assert_eq!(roof_alpha((2, 2), &r, false), 0.0);
        assert_eq!(roof_alpha((50, 2), &r, false), 1.0);
        r.update(&m, (2, 5));
        assert_eq!(roof_alpha((2, 2), &r, false), 0.5);
    }
}
