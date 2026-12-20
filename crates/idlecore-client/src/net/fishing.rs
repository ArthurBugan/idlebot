use bevy::prelude::*;
use std::collections::HashMap;

use super::gen::FishingCastTableAccess;
use super::plugin::Net;
use spacetimedb_sdk::__codegen::TableLike;
use idlecore_core::fishing as fi;

const CAST_RANGE: f32 = 5.5;

fn global_tile_water(local: Vec2) -> bool {
    let (gx, gy) = idlecore_core::grid::local_to_global(local.x, local.y);
    let (q, r) = idlecore_core::grid::global_to_tile(gx, gy);
    fi::water_at_tile(q, r).is_some()
}

pub fn water_spot(me: Vec2, prefer: Vec2) -> Option<Vec2> {
    if prefer.distance(me) <= CAST_RANGE && global_tile_water(prefer) {
        return Some(prefer);
    }
    let mut best: Option<(f32, Vec2)> = None;
    for ring in [1.5f32, 2.5, 3.5, 4.5, CAST_RANGE] {
        for step in 0..24 {
            let a = step as f32 / 24.0 * std::f32::consts::TAU;
            let p = me + Vec2::from_angle(a) * ring;
            if global_tile_water(p) {
                let score = ring + p.distance(prefer) * 0.15;
                if best.is_none_or(|b| score < b.0) {
                    best = Some((score, p));
                }
            }
        }
        if best.is_some() {
            break;
        }
    }
    best.map(|(_, p)| p)
}

#[derive(Resource, Default)]
pub struct FishingSeen {
    first_seen: HashMap<String, (u64, f64)>,
}

impl FishingSeen {
    pub fn local_bite_at(&self, address: &str) -> Option<f64> {
        self.first_seen.get(address).map(|(_, t)| *t)
    }
}

pub enum RodAction {
    Cast(f64, f64),
    Reel(bool),
    NoWater,
}

pub fn update_player_pose(
    net: Res<Net>,
    mut skins: ResMut<crate::skins::PlayerSkins>,
) {
    let Some(me) = net.address.as_deref().map(str::to_lowercase) else { return };
    let (dead, fishing) = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        use super::gen::PlayerTableAccess;
        let dead = conn
            .db
            .player()
            .address()
            .find(&me)
            .is_some_and(|p| p.death_until > crate::time_ext::now_unix_secs());
        (dead, conn.db.fishing_cast().address().find(&me).is_some())
    };
    let pose = if dead {
        Some(crate::skins::AttackAnim::Dead)
    } else if fishing {
        Some(crate::skins::AttackAnim::FishWait)
    } else {
        None
    };
    crate::skins::set_pose(&mut skins, pose);
}

pub fn rod_action(net: &Net, seen: &FishingSeen, me: Vec2, prefer: Vec2, now: f64) -> RodAction {
    let mine = net.address.as_deref().and_then(|a| {
        let guard = net.conn.lock().unwrap();
        guard.as_ref().and_then(|c| c.db.fishing_cast().address().find(&a.to_lowercase()))
    });
    if let Some(row) = mine {
        let bite = seen.local_bite_at(&row.address).unwrap_or(0.0);
        if now <= bite + fi::REEL_WINDOW_MS as f64 / 1000.0 {
            return RodAction::Reel(now >= bite);
        }
    }
    match water_spot(me, prefer) {
        Some(p) => {
            let (gx, gy) = idlecore_core::grid::local_to_global(p.x, p.y);
            RodAction::Cast(gx, gy)
        }
        None => RodAction::NoWater,
    }
}

#[derive(Component)]
pub struct Bobber {
    address: String,
    base: Vec2,
}

#[derive(Component)]
pub struct BiteMark(String);

pub fn update_fishing_visuals(
    mut commands: Commands,
    time: Res<Time>,
    net: Res<Net>,
    assets: Res<AssetServer>,
    sliced: Res<crate::slice::SlicedAtlas>,
    mut seen: ResMut<FishingSeen>,
    mut bobbers: Query<(Entity, &Bobber, &mut Transform), Without<BiteMark>>,
    mut marks: Query<(Entity, &BiteMark, &mut Transform), Without<Bobber>>,
) {
    let now = time.elapsed_secs_f64();
    let rows: Vec<(String, f64, f64, u64, u64)> = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        conn.db.fishing_cast().iter().map(|r| (r.address, r.x, r.y, r.cast_at_ms, r.bite_at_ms)).collect()
    };
    let mine = net.address.as_deref().map(str::to_lowercase);
    let live: HashMap<String, Vec2> = rows
        .iter()
        .map(|(a, x, y, cast, bite)| {
            let entry = seen.first_seen.entry(a.clone()).or_insert((*cast, now + (bite - cast) as f64 / 1000.0));
            if entry.0 != *cast {
                *entry = (*cast, now + (bite - cast) as f64 / 1000.0);
            }
            (a.clone(), crate::floating_origin::server_to_local(*x, *y))
        })
        .collect();
    seen.first_seen.retain(|a, _| live.contains_key(a));
    let biting = |a: &str| {
        seen.local_bite_at(a)
            .is_some_and(|b| now >= b && now <= b + fi::REEL_WINDOW_MS as f64 / 1000.0)
    };

    let mut have: Vec<String> = Vec::new();
    for (e, b, mut tf) in &mut bobbers {
        match live.get(&b.address) {
            Some(p) if *p == b.base || p.distance(b.base) < 0.01 => {
                let dip = if biting(&b.address) { -0.25 + (now as f32 * 30.0).sin() * 0.08 } else { (now as f32 * 3.0).sin() * 0.06 };
                tf.translation.y = b.base.y + dip;
                have.push(b.address.clone());
            }
            _ => commands.entity(e).despawn(),
        }
    }
    let bait = sliced.items.get(crate::food_art::BOBBER_KEY).cloned();
    for (a, p) in &live {
        if have.contains(a) {
            continue;
        }
        let Some(img) = bait.clone() else { continue };
        commands.spawn((
            Name::new("bobber"),
            Bobber { address: a.clone(), base: *p },
            Sprite { image: img, custom_size: Some(Vec2::splat(crate::nature_art::TEXEL * 12.0)), ..default() },
            Transform::from_xyz(p.x, p.y, crate::world_floor::prop_depth(p.y) + 0.2),
        ));
    }

    let mut mark_alive = false;
    for (e, m, mut tf) in &mut marks {
        match (live.get(&m.0), biting(&m.0)) {
            (Some(p), true) => {
                tf.translation = Vec3::new(p.x, p.y + 1.6 + (now as f32 * 12.0).sin().abs() * 0.3, crate::world_floor::prop_depth(p.y) + 60.0);
                mark_alive = true;
            }
            _ => commands.entity(e).despawn(),
        }
    }
    if let Some(addr) = mine {
        if !mark_alive && biting(&addr) {
            if let Some(p) = live.get(&addr) {
                commands.spawn((
                    Name::new("bite-mark"),
                    BiteMark(addr.clone()),
                    Text2d::new("!"),
                    TextFont { font: FontSource::Handle(assets.load("fonts/PixelifySans.ttf")), font_size: 42.0.into(), ..default() },
                    TextColor(Color::srgb(1.0, 0.85, 0.2)),
                    Transform::from_xyz(p.x, p.y + 1.6, crate::world_floor::prop_depth(p.y) + 60.0).with_scale(Vec3::splat(0.05)),
                ));
            }
        }
    }
}
