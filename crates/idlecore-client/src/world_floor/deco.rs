use super::*;

pub const DECO_MIN_ZOOM: f32 = 12.0;
pub(super) const DECO_SPAWNS_PER_PASS: usize = 400;

pub(super) struct DecoArt {
    pub(super) key: &'static str,
    pub(super) height: f32,
    pub(super) aspect: f32,
    pub(super) tint: [f32; 3],
    pub(super) anim: Option<(&'static str, usize)>,
}

pub(super) fn art(key: &'static str, tint: [f32; 3]) -> DecoArt {
    let size = crate::art::size(key);
    DecoArt { key, height: size.y * crate::nature_art::TEXEL, aspect: size.x / size.y, tint, anim: None }
}

pub(super) const WHITE: [f32; 3] = [1.0, 1.0, 1.0];

pub(super) fn deco_art(kind: &str) -> Option<DecoArt> {
    Some(match kind {
        "flowers_pink" => art(atlas::G_FLOWERS_PINK, WHITE),
        "flowers_purple" => art(atlas::G_FLOWERS_PURPLE, WHITE),
        "flower_white" => art(atlas::G_FLOWER_WHITE, WHITE),
        "flower_white_dry" => art(atlas::G_FLOWER_WHITE, [1.15, 1.05, 0.8]),
        "blue_bush" => art(atlas::G_BLUE_BUSH, [1.0, 1.05, 1.1]),
        "bush" => art(atlas::G_BUSH, WHITE),
        "bush_dry" => art(atlas::G_BUSH, [1.15, 1.05, 0.75]),
        "bush_forest" => art(atlas::G_BUSH, [0.85, 1.0, 0.92]),
        "bush_jungle" => art(atlas::G_BUSH, [0.8, 1.15, 0.9]),
        "mush_tan" => art(atlas::G_MUSH_TAN, [1.05, 1.0, 0.95]),
        "mush_tan_forest" => art(atlas::G_MUSH_TAN, [0.92, 0.95, 1.0]),
        "mush_tan2_forest" => art(atlas::G_MUSH_TAN2, [0.9, 0.95, 1.0]),
        "mush_tan2_jungle" => art(atlas::G_MUSH_TAN2, [0.85, 1.05, 0.95]),
        "mush_blue" => art(atlas::G_MUSH_BLUE, [1.0, 1.05, 1.1]),
        "mush_baby" => art(atlas::G_MUSH_BABY, WHITE),
        "mush_baby2" => art(atlas::G_MUSH_BABY2, [0.95, 1.05, 1.15]),
        "tuft" => art(atlas::G_TUFT, WHITE),
        "tuft_dry" => art(atlas::G_TUFT, [1.2, 1.05, 0.72]),
        "pebbles" => art(atlas::G_PEBBLES, WHITE),
        "pebbles_forest" => art(atlas::G_PEBBLES, [0.8, 0.85, 0.9]),
        "pebbles_desert" => art(atlas::G_PEBBLES, [1.05, 1.0, 0.95]),
        "pebbles_frost" => art(atlas::G_PEBBLES, [1.05, 1.2, 1.3]),
        "pebbles_toxic" => art(atlas::G_PEBBLES, [0.72, 0.95, 0.78]),
        "pebbles_stone" => art(atlas::G_PEBBLES_STONE, [1.0, 1.0, 1.05]),
        "pebbles_stone_desert" => art(atlas::G_PEBBLES_STONE, [1.1, 1.0, 0.9]),
        "pebbles_burnt" => art(atlas::G_PEBBLES_BURNT, [0.75, 1.0, 0.8]),
        "leaf_spray_forest" => art(atlas::G_LEAF_SPRAY, [0.9, 1.0, 0.95]),
        "leaf_spray_jungle" => art(atlas::G_LEAF_SPRAY, [0.85, 1.1, 0.9]),
        "driftwood" => art(atlas::G_DRIFTWOOD, [1.1, 1.05, 0.95]),
        "sparkle_frost" => art(atlas::G_SPARKLE, [1.0, 1.0, 1.15]),
        "sparkle_taiga" => art(atlas::G_SPARKLE, [0.95, 1.0, 1.1]),
        "droplet_toxic" => art(atlas::G_DROPLET, [0.6, 1.1, 0.7]),
        "butterfly" => DecoArt { anim: Some(("crit_butterfly_", 2)), ..art(atlas::CRIT_BUTTERFLY, WHITE) },
        "monarch" => DecoArt { anim: Some(("crit_monarch_", 2)), ..art(atlas::CRIT_MONARCH, WHITE) },
        "bee" => DecoArt { anim: Some(("crit_bee_", 4)), ..art(atlas::CRIT_BEE, WHITE) },
        _ => return None,
    })
}

#[derive(Component)]
pub struct DecoAnim {
    pub(super) frames: Vec<Handle<Image>>,
    pub(super) index: usize,
    pub(super) timer: Timer,
}

#[derive(Resource, Default)]
pub struct GroundDecoState {
    pub visuals: HashMap<u64, (Entity, (i32, i32))>,
}

const CRITTER_SHOWN_ONE_IN: u64 = 8;

pub fn hidden_critter(kind: &str, id: u64) -> bool {
    deco_art(kind).is_none() || (["butterfly", "monarch", "bee"].contains(&kind) && !id.is_multiple_of(CRITTER_SHOWN_ONE_IN))
}

pub fn update_ground_deco(
    mut commands: Commands,
    net: Res<crate::net::plugin::Net>,
    player_transform: Res<PlayerTransform>,
    extent: Res<crate::plugins::camera::ViewExtent>,
    zoom: Res<crate::plugins::camera::CameraZoom>,
    atlas: Res<crate::slice::SlicedAtlas>,
    time: Res<Time>,
    assets: Res<AssetServer>,
    mut next_scan: Local<f64>,
    mut last: Local<(f32, f32, f32)>,
    mut state: ResMut<GroundDecoState>,
    mut moved_q: Query<&mut Transform>,
) {
    if zoom.scale < DECO_MIN_ZOOM {
        if !state.visuals.is_empty() {
            info!("GROUND-DECO culled at zoom {:.1}", zoom.scale);
        }
        for (_, (e, _)) in state.visuals.drain() {
            commands.entity(e).try_despawn();
        }
        return;
    }
    let px = player_transform.translation.x;
    let py = player_transform.translation.y;
    let radius = (extent.half_diagonal * 1.15).clamp(30.0, 110.0);
    let now = time.elapsed_secs_f64();
    let moved = ((px - last.0).powi(2) + (py - last.1).powi(2)).sqrt();
    let interval = if moved > 2.0 || (radius - last.2).abs() > 1.0 { 0.12 } else { 1.0 };
    if now < *next_scan {
        return;
    }
    *next_scan = now + interval;
    *last = (px, py, radius);

    let conn_guard = net.conn.lock().unwrap();
    let Some(conn) = conn_guard.as_ref() else { return };
    use crate::net::gen::GroundDecoTableAccess;

    let mut seen: std::collections::HashSet<u64> = std::collections::HashSet::new();
    let mut pending: Vec<(f32, u64, f32, f32, String)> = Vec::new();
    for row in conn.db.ground_deco().iter().filter(|d| !hidden_critter(&d.kind, d.deco_id)) {
        let coord = idlecore_core::grid::TileCoord::from_id(row.hex_id);
        let (hx, hy) = idlecore_core::grid::WorldGrid::tile_center_local(coord.x, coord.y);
        let (wx, wy) = (hx + row.offset_x, hy + row.offset_y);
        let d2 = (wx - px).powi(2) + (wy - py).powi(2);
        if d2 > radius * radius {
            continue;
        }
        seen.insert(row.deco_id);
        let key = ((wx * 16.0) as i32, (wy * 16.0) as i32);
        match state.visuals.get_mut(&row.deco_id) {
            Some((_, k)) if *k == key => {}
            Some((e, k)) => {
                if let Ok(mut t) = moved_q.get_mut(*e) {
                    t.translation = Vec3::new(wx, wy, prop_depth(wy));
                }
                *k = key;
            }
            None => pending.push((d2, row.deco_id, wx, wy, row.kind.clone())),
        }
    }
    drop(conn_guard);

    if pending.len() > DECO_SPAWNS_PER_PASS {
        pending.sort_by(|a, b| a.0.total_cmp(&b.0));
        pending.truncate(DECO_SPAWNS_PER_PASS);
    }
    for (_, id, wx, wy, kind) in pending {
        let Some(a) = deco_art(&kind) else { continue };
        let Some(image) = atlas.items.get(a.key).cloned() else {
            *next_scan = now + 0.12;
            continue;
        };
        let (size, tint) = (Vec2::new(a.height * a.aspect, a.height), Color::srgb(a.tint[0], a.tint[1], a.tint[2]));
        let mut e = commands.spawn((
            Name::new("ground-deco"),
            Sprite {
                image,
                custom_size: Some(size),
                color: tint,
                flip_x: id % 2 == 0,
                ..default()
            },
            bevy::sprite::Anchor::BOTTOM_CENTER,
            Transform::from_xyz(wx, wy, prop_depth(wy)),
        ));
        if let Some((prefix, n)) = a.anim {
            let frames: Vec<Handle<Image>> = (0..n)
                .filter_map(|i| atlas.items.get(&format!("{prefix}{i}")).cloned())
                .collect();
            if frames.len() == n {
                e.insert(DecoAnim {
                    index: (id as usize) % n,
                    frames,
                    timer: Timer::from_seconds(0.14, TimerMode::Repeating),
                });
            }
        }
        state.visuals.insert(id, (e.id(), ((wx * 16.0) as i32, (wy * 16.0) as i32)));
    }

    debug!(
        "GROUND-DECO zoom {:.1} radius {:.0} near {} drawn {} at ({px:.0},{py:.0})",
        zoom.scale, radius, seen.len(), state.visuals.len()
    );
    let stale: Vec<u64> = state.visuals.keys().filter(|id| !seen.contains(id)).copied().collect();
    for id in stale {
        if let Some((e, _)) = state.visuals.remove(&id) {
            commands.entity(e).try_despawn();
        }
    }
}

pub fn animate_ground_deco(time: Res<Time>, mut q: Query<(&mut Sprite, &mut DecoAnim)>) {
    for (mut sprite, mut anim) in &mut q {
        anim.timer.tick(time.delta());
        if anim.timer.just_finished() {
            anim.index = (anim.index + 1) % anim.frames.len();
            sprite.image = anim.frames[anim.index].clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_plant_the_world_grows_is_drawn_in_its_own_shape() {
        use idlecore_core::terrain::TerrainType::*;
        for t in [Grass, Grassland, Forest, TropicalRainforest, Desert, Tundra, Taiga, Mountain, Polluted] {
            for kind in idlecore_core::world_deco::garnish(t).iter().chain(idlecore_core::world_deco::critters(t)) {
                let a = deco_art(kind).unwrap_or_else(|| panic!("{kind}"));
                assert!(crate::art::find(a.key).is_some(), "{kind}");
                assert!((0.2..5.0).contains(&a.aspect), "{kind} {}", a.aspect);
                for i in 0..a.anim.map_or(0, |x| x.1) {
                    assert!(crate::art::find(&format!("{}{i}", a.anim.unwrap().0)).is_some());
                }
            }
        }
    }

    #[test]
    fn only_a_few_small_critters_are_drawn() {
        let shown = (0..800).filter(|id| !hidden_critter("bee", *id)).count();
        assert_eq!(shown, 100);
        assert!((0..50).all(|id| hidden_critter("rabbit", id) && hidden_critter("penguin", id) && !hidden_critter("bush", id)));
    }
}
