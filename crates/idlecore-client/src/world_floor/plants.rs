use super::*;

#[derive(Resource, Default)]
pub struct FloorPlantState {
    pub visuals: HashMap<u64, Entity>,
    pub stage: HashMap<u64, (bool, bool, i8)>,
    pub raw: HashMap<u64, String>,
    pub parsed: HashMap<u64, ParsedPlant>,
}

#[derive(Clone)]
pub struct ParsedPlant {
    pub(super) kind_name: String,
    pub(super) mature_at: u64,
}

#[derive(Component)]
pub struct HexPlantVisual;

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

pub(super) fn fnv_hash(s: &str) -> u64 {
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
            Some((h, c.frame_h as f32 / 16.0))
        }
        None if stage >= 0 => Some((props.crop_stages[stage as usize].clone(), 1.0)),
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

pub fn plant_type_color(plant_type: &str, mature: bool) -> Option<Color> {
    let (young, mature_c) = match plant_type {
        "Wheat" => ((0.35, 0.85, 0.4), (0.85, 0.9, 0.45)),
        "Corn" => ((0.3, 0.8, 0.25), (0.9, 0.85, 0.35)),
        "Sunflower" => ((0.55, 0.85, 0.25), (1.0, 0.85, 0.2)),
        "Tree" => ((0.15, 0.6, 0.2), (0.1, 0.5, 0.18)),
        "RareHerb" => ((0.45, 0.3, 0.9), (0.65, 0.5, 1.0)),
        _ => return None,
    };
    let (r, g, b) = if mature { mature_c } else { young };
    Some(Color::srgb(r, g, b))
}

pub(super) fn eco_band(rating: i32) -> i8 {
    if rating >= 80 {
        1
    } else if rating < 25 {
        -1
    } else {
        0
    }
}

pub(super) fn plant_sprite(kind_name: &str, mature: bool) -> Sprite {
    let color = plant_type_color(kind_name, mature).unwrap_or(Color::srgb(0.4, 0.85, 0.3));
    let tall = matches!(kind_name, "Tree" | "Corn" | "RareHerb");
    Sprite {
        color,
        custom_size: Some(Vec2::splat(if tall { 2.8 } else { 2.0 })),
        ..default()
    }
}

pub fn update_plant_visuals(
    mut commands: Commands,
    net: Res<crate::net::plugin::Net>,
    player_transform: Res<crate::player::PlayerTransform>,
    _streaming_world: Res<StreamingWorldResource>,
    time: Res<Time>,
    mut next_scan: Local<f64>,
    mut last_px: Local<f32>,
    mut last_py: Local<f32>,
    mut state: ResMut<FloorPlantState>,
) {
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
    let conn_guard = net.conn.lock().unwrap();
    let Some(conn) = conn_guard.as_ref() else { return };

    let (hq, hr) = world_pos_to_tile(px, py, WorldGenConfig::TILE_SIZE);
    let max_dist = 8.0f32;

    let mut seen: std::collections::HashSet<u64> = std::collections::HashSet::new();
    let mut plant_pending: Vec<(f32, u64)> = Vec::new();
    let now = now_unix_secs();
    for row in crate::net::gen::HexTileTableAccess::hex_tile(&conn.db).iter() {
        let dq = (row.hex_q - hq).abs() as f32;
        let dr = (row.hex_r - hr).abs() as f32;
        let ds = ((row.hex_q + row.hex_r) - (hq + hr)).abs() as f32;
        if dq.max(dr).max(ds) > max_dist {
            continue;
        }
        seen.insert(row.hex_id);

        let is_polluted = row.is_polluted;

        let raw_changed = state.raw.get(&row.hex_id).map(String::as_str) != row.plant.as_deref();
        if raw_changed {
            let parsed = row.plant.as_deref().and_then(|json| {
                serde_json::from_str::<serde_json::Value>(json).ok().map(|v| {
                    let planted_at = v.get("planted_at").and_then(|x| x.as_u64()).unwrap_or(0);
                    let growth = v.get("growth_time").and_then(|x| x.as_u64()).unwrap_or(3600);
                    let kind_name = v.get("plant_type").and_then(|x| x.as_str()).unwrap_or("").to_string();
                    ParsedPlant { kind_name, mature_at: planted_at + growth }
                })
            });
            match parsed {
                Some(p) => {
                    state.raw.insert(row.hex_id, row.plant.clone().unwrap_or_default());
                    state.parsed.insert(row.hex_id, p);
                }
                None => {
                    state.raw.remove(&row.hex_id);
                    state.parsed.remove(&row.hex_id);
                }
            }
        }
        let mature = state
            .parsed
            .get(&row.hex_id)
            .map(|p| now >= p.mature_at)
            .unwrap_or(false);

        let cached = state.stage.get(&row.hex_id).cloned();
        let band = eco_band(row.eco_rating);
        if cached == Some((is_polluted, mature, band)) {
            continue;
        }

        plant_pending.push((0.0f32, row.hex_id));
    }

    if plant_pending.len() > SPRITE_SPAWNS_PER_PASS {
        plant_pending.truncate(SPRITE_SPAWNS_PER_PASS);
    }
    for (_, hex_id) in plant_pending {
        let Some(row) = crate::net::gen::HexTileTableAccess::hex_tile(&conn.db)
            .hex_id()
            .find(&hex_id)
        else {
            continue;
        };
        let is_polluted = row.is_polluted;

        let kind: Option<Sprite> = state
            .parsed
            .get(&hex_id)
            .map(|p| plant_sprite(&p.kind_name, now >= p.mature_at))
            .or_else(|| is_polluted.then(|| Sprite {
                color: Color::srgb(0.18, 0.2, 0.16),
                custom_size: Some(Vec2::splat(2.4)),
                ..default()
            }));
        let mature = state
            .parsed
            .get(&hex_id)
            .map(|p| now >= p.mature_at)
            .unwrap_or(false);
        let band = eco_band(row.eco_rating);

        let (wx, wy) = idlecore_core::grid::WorldGrid::tile_center_local(row.hex_q, row.hex_r);
        let existing = state.visuals.get(&row.hex_id).copied();
        match kind {
            Some(mut sprite) => {
                if let Some(entity) = existing {
                    commands.entity(entity).despawn();
                }
                if band != 0 {
                    sprite.color = match band {
                        1 => Color::srgba(0.2, 0.9, 0.35, 0.4),
                        _ => Color::srgba(0.55, 0.35, 0.15, 0.35),
                    };
                    sprite.custom_size = Some(Vec2::splat(2.2));
                }
                let root = commands.spawn((
                    Name::new(format!("hex-visual-{}", row.hex_id)),
                    HexPlantVisual,
                    Sprite {
                        color: sprite.color,
                        custom_size: sprite.custom_size,
                        ..default()
                    },
                    Transform::from_xyz(wx, wy, prop_depth(wy) + 1.0)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
                    Visibility::Visible,
                ));
                state.visuals.insert(row.hex_id, root.id());
                state.stage.insert(row.hex_id, (is_polluted, mature, band));
            }
            None => {
                if let Some(entity) = existing {
                    commands.entity(entity).despawn();
                    state.visuals.remove(&row.hex_id);
                    state.stage.remove(&row.hex_id);
                }
            }
        }
    }

    let stale: Vec<u64> = state
        .visuals
        .keys()
        .filter(|k| !seen.contains(k))
        .copied()
        .collect();
    let stale_parsed: Vec<u64> = state
        .parsed
        .keys()
        .filter(|k| !seen.contains(k))
        .copied()
        .collect();
    for hex_id in stale {
        if let Some(entity) = state.visuals.remove(&hex_id) {
            commands.entity(entity).despawn();
        }
        state.stage.remove(&hex_id);
        state.raw.remove(&hex_id);
        state.parsed.remove(&hex_id);
    }
    for hex_id in stale_parsed {
        state.raw.remove(&hex_id);
        state.parsed.remove(&hex_id);
    }
}
#[cfg(test)]
mod tests_plants {
    use super::*;
    use crate::plugins::player::aura_config;

    const PLANT_TYPES: [&str; 5] = ["Wheat", "Corn", "Sunflower", "Tree", "RareHerb"];

    #[test]
    fn every_plant_type_has_young_and_mature_color() {
        for plant_type in PLANT_TYPES {
            let young = plant_type_color(plant_type, false).expect("young color");
            let mature = plant_type_color(plant_type, true).expect("mature color");
            assert_ne!(young, mature, "{plant_type} mature should differ from young");
        }
    }

    #[test]
    fn plant_type_colors_are_distinct() {
        let mut colors: Vec<(u16, u16, u16, u16)> = PLANT_TYPES
            .iter()
            .map(|t| {
                let c = plant_type_color(t, true).unwrap().to_srgba().to_f32_array();
                (
                    (c[0] * 255.0) as u16,
                    (c[1] * 255.0) as u16,
                    (c[2] * 255.0) as u16,
                    (c[3] * 255.0) as u16,
                )
            })
            .collect();
        colors.sort();
        colors.dedup();
        assert_eq!(
            colors.len(),
            PLANT_TYPES.len(),
            "mature colors must differ per type"
        );
    }

    #[test]
    fn unknown_plant_type_falls_back() {
        assert!(plant_type_color("Mushroom", false).is_none());
        assert!(!PLANT_TYPES.iter().any(|t| *t == "Mushroom"));
    }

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
