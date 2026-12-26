use super::*;

#[derive(Resource, Default)]
pub struct PlotFloorState {
    pub visuals: HashMap<(i32, i32), Entity>,
    pub crops: HashMap<(i32, i32), Entity>,
    pub stage: HashMap<(i32, i32), PlotVis>,
    pub hex_raw: HashMap<u64, u64>,
    pub parsed: HashMap<u64, std::collections::HashMap<String, ClientPlot>>,
}

#[derive(Component)]
pub struct PlotVisual;

pub type PlotVis = (bool, i8, Option<(usize, u32)>);

#[derive(serde::Deserialize, Clone)]
pub(crate) struct ClientPlot {
    #[serde(default)]
    pub(super) tilled: bool,
    pub(super) kind: Option<String>,
    pub(super) watered_at: Option<u64>,
    #[serde(default)]
    pub(super) growth_time: u64,
}

pub fn update_plot_visuals(
    mut commands: Commands,
    net: Res<crate::net::plugin::Net>,
    player_transform: Res<crate::player::PlayerTransform>,
    time: Res<Time>,
    props: Option<Res<PropTextures>>,
    sliced: Res<crate::slice::SlicedAtlas>,
    mut state: ResMut<PlotFloorState>,
    mut next_scan: Local<f64>,
    mut last_px: Local<f32>,
    mut last_py: Local<f32>,
) {
    let Some(props) = props.as_ref() else { return };
    if !props.ready {
        return;
    }
    let px = player_transform.translation.x;
    let py = player_transform.translation.y;
    let moved = ((px - *last_px).powi(2) + (py - *last_py).powi(2)).sqrt();
    let interval = if moved > 2.0 { 0.15 } else { 1.0 };
    if time.elapsed_secs_f64() < *next_scan {
        return;
    }
    *next_scan = time.elapsed_secs_f64() + interval;
    *last_px = px;
    *last_py = py;

    let now = now_unix_secs();
    let conn_guard = net.conn.lock().unwrap();
    let Some(conn) = conn_guard.as_ref() else { return };
    let (hq, hr) = world_pos_to_tile(px, py, WorldGenConfig::TILE_SIZE);
    const MAX_DIST: f32 = 8.0;

    let mut seen: std::collections::HashSet<(i32, i32)> = std::collections::HashSet::new();

    for row in crate::net::gen::HexTileTableAccess::hex_tile(&conn.db).iter() {
        let dq = (row.hex_q - hq).abs() as f32;
        let dr = (row.hex_r - hr).abs() as f32;
        let ds = ((row.hex_q + row.hex_r) - (hq + hr)).abs() as f32;
        if dq.max(dr).max(ds) > MAX_DIST {
            continue;
        }
        let plots_json = row.plots.as_deref();
        let empty = plots_json.map_or(true, str::is_empty);
        if empty {
            state.hex_raw.remove(&row.hex_id);
            state.parsed.remove(&row.hex_id);
            continue;
        }
        let raw_hash = fnv_hash(plots_json.unwrap_or(""));
        if state.hex_raw.get(&row.hex_id) != Some(&raw_hash) {
            match serde_json::from_str::<std::collections::HashMap<String, ClientPlot>>(plots_json.unwrap_or("")) {
                Ok(map) => {
                    state.hex_raw.insert(row.hex_id, raw_hash);
                    state.parsed.insert(row.hex_id, map);
                }
                Err(_) => {
                    state.hex_raw.remove(&row.hex_id);
                    state.parsed.remove(&row.hex_id);
                    continue;
                }
            }
        }
        let mut desired: Vec<(i32, i32, PlotVis)> = Vec::new();
        if let Some(map) = state.parsed.get(&row.hex_id) {
            for (key, plot) in map {
                if let Some((sx, sy)) = parse_slot_key(key) {
                    if let Some(vis) = plot_stage(plot, now) {
                        desired.push((sx, sy, vis));
                    }
                }
            }
        }

        for (sx, sy, vis) in desired {
            seen.insert((sx, sy));
            if state.stage.get(&(sx, sy)) == Some(&vis) {
                continue;
            }
            let (cx, cy) = slot_center(sx, sy);
            if let Some(root) = state.visuals.remove(&(sx, sy)) {
                commands.entity(root).despawn();
            }
            if let Some(crop) = state.crops.remove(&(sx, sy)) {
                commands.entity(crop).despawn();
            }
            if let Some((entity, crop)) = spawn_slot_plot(&mut commands, props, &sliced, &vis, cx, cy) {
                state.visuals.insert((sx, sy), entity);
                if let Some(c) = crop {
                    state.crops.insert((sx, sy), c);
                }
                state.stage.insert((sx, sy), vis);
            }
        }
    }

    let stale: Vec<(i32, i32)> = state
        .visuals
        .keys()
        .chain(state.stage.keys())
        .filter(|k| !seen.contains(k))
        .copied()
        .collect();
    for k in stale {
        if let Some(e) = state.visuals.remove(&k) {
            commands.entity(e).despawn();
        }
        if let Some(e) = state.crops.remove(&k) {
            commands.entity(e).despawn();
        }
        state.stage.remove(&k);
    }
}

pub(super) fn plot_stage(plot: &ClientPlot, now: u64) -> Option<PlotVis> {
    if !plot.tilled {
        return None;
    }
    let wet = plot.watered_at.is_some();
    let mut stage: i8 = -1;
    let mut progress = 0.0;
    if let Some(wa) = plot.watered_at {
        if plot.kind.is_some() {
            let growth = plot.growth_time.max(1) as f64;
            progress = now.saturating_sub(wa) as f64 / growth;
            stage = if progress >= 1.0 {
                2
            } else if progress >= 0.5 {
                1
            } else {
                0
            };
        }
    }
    let crop = plot.kind.as_deref().and_then(|k| {
        let i = idlecore_core::farming::CROPS.iter().position(|c| c.name == k)?;
        Some((i, idlecore_core::farming::stage_of(&idlecore_core::farming::CROPS[i], progress)))
    });
    Some((wet, stage, crop))
}

pub(super) fn parse_slot_key(key: &str) -> Option<(i32, i32)> {
    let (a, b) = key.split_once(':')?;
    let sx = a.parse::<i32>().ok()?;
    let sy = b.parse::<i32>().ok()?;
    Some((sx, sy))
}

pub fn fnv_hash(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub(super) fn spawn_slot_plot(
    commands: &mut Commands,
    props: &PropTextures,
    sliced: &crate::slice::SlicedAtlas,
    vis: &PlotVis,
    cx: f32,
    cy: f32,
) -> Option<(Entity, Option<Entity>)> {
    let (wet, stage, crop) = *vis;
    let dirt = if wet {
        props.plot_wet.clone()
    } else {
        props.plot_tilled.clone()
    };
    let crop_art: Option<(Handle<Image>, f32)> = match crop {
        Some((i, frame)) => {
            let c = &idlecore_core::farming::CROPS[i];
            let h = sliced.items.get(&crate::food_art::crop_frame_key(c, frame))?.clone();
            Some((h, crate::food_art::CROP_TALL))
        }
        None if stage >= 0 => Some((props.crop_stages[stage as usize].clone(), crate::food_art::CROP_TALL)),
        None => None,
    };

    let root = commands
        .spawn((
            Name::new(format!("plot-{cx:.0}-{cy:.0}")),
            PlotVisual,
            Sprite {
                image: dirt,
                custom_size: Some(Vec2::splat(SLOT_SIZE)),
                ..default()
            },
            Transform::from_xyz(cx, cy, floor_depth(cy)),
            Visibility::Visible,
        ))
        .id();

    let crop_entity = crop_art.map(|(image, tall)| {
        let w = SLOT_SIZE * 0.9;
        let base = cy - SLOT_SIZE * 0.4;
        commands
            .spawn((
                Name::new("plot-crop"),
                Sprite {
                    image,
                    custom_size: Some(Vec2::new(w, w * tall)),
                    ..default()
                },
                bevy::sprite::Anchor::BOTTOM_CENTER,
                Transform::from_xyz(cx, base, prop_depth(base) + 0.05),
                Visibility::Visible,
            ))
            .id()
    });
    Some((root, crop_entity))
}

#[cfg(test)]
mod tests_plants {
    use super::*;
    use crate::plugins::player::aura_config;

    #[test]
    fn eco_aura_gates_by_rank() {
        assert!(aura_config(0).is_none());
        assert!(aura_config(99).is_none());
        let e = aura_config(100).unwrap();
        assert_eq!(e.1, 0.25);
        let w = aura_config(500).unwrap();
        assert_eq!(w.1, 0.3);
        let l = aura_config(1000).unwrap();
        assert_eq!(l.1, 0.35);
        assert_eq!(aura_config(9999).unwrap().1, 0.35);
    }

    #[test]
    fn water_colors_are_distinct() {
        let classes = [
            WaterClass::Ocean,
            WaterClass::Sea,
            WaterClass::Coast,
            WaterClass::Lake,
            WaterClass::River,
            WaterClass::Wetland,
            WaterClass::None,
        ];
        let colors: Vec<[f32; 3]> = classes.into_iter().map(water_color).collect();
        for i in 0..colors.len() {
            for j in (i + 1)..colors.len() {
                assert_ne!(colors[i], colors[j], "water classes must be distinct");
            }
            let c = colors[i];
            assert!(c[2] > c[0] && c[2] > c[1], "water must be blue-ish: {c:?}");
        }
    }

    #[test]
    fn slot_outline_alpha_is_a_hollow_square_ring() {
        let img = slot_outline_image(18, 20, [1.0, 1.0, 0.0], 2.0);
        let data = img.data.expect("has pixels");
        let w = 18u32;
        let alpha = |x: u32, y: u32| data[((y * w + x) * 4 + 3) as usize];
        assert_eq!(alpha(9, 10), 0);
        assert!(alpha(0, 10) > 200 || alpha(1, 10) > 200);
        assert!(alpha(9, 0) > 200);
        assert!(alpha(0, 0) > 200);
    }
}
