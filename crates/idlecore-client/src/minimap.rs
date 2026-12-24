use bevy::asset::RenderAssetUsages;
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::collections::HashMap;

use crate::fps_counter::FpsText;
use crate::nature_art::TreeStyle;
use crate::player::Player;
use crate::plugins::world::StreamingWorldResource;
use idlecore_core::grid::TileCoord;
use idlecore_core::slots::{slot_center, slot_tile, world_pos_to_slot};
use idlecore_core::terrain::TerrainType;
use idlecore_core::world_gen::{WaterClass, WorldGenConfig};

const COMPACT_SIZE: f32 = 180.0;
pub const HEADER_TEXT_WIDTH: f32 = COMPACT_SIZE - 4.0 - 16.0 - 18.0;
const EXPANDED_SIZE: f32 = 340.0;
const MINIMAP_PADDING: f32 = 10.0;
const PIXEL: f32 = 2.0;
const EXPANDED_BOTTOM: f32 = 150.0;
const ZOOMS: [f32; 4] = [1.5, 2.5, 4.0, 7.0];
const DEFAULT_ZOOM: usize = 1;
const OVERLAY_SECS: f32 = 0.15;
const VOID: [f32; 3] = [0.08, 0.07, 0.06];

#[derive(Resource)]
pub struct MinimapState {
    pub expanded: bool,
    pub zoom: usize,
    pub player_pos: Option<Vec2>,
    pub facing_angle: f32,
    pub selected_hex: Option<(i32, i32)>,
    pub selected_px: Option<(f32, f32)>,
}

impl Default for MinimapState {
    fn default() -> Self {
        Self { expanded: false, zoom: DEFAULT_ZOOM, player_pos: None, facing_angle: 0.0, selected_hex: None, selected_px: None }
    }
}

impl MinimapState {
    pub fn mm_size(&self) -> f32 {
        if self.expanded { EXPANDED_SIZE } else { COMPACT_SIZE }
    }

    pub fn bottom(&self) -> f32 {
        if self.expanded { EXPANDED_BOTTOM } else { MINIMAP_PADDING }
    }

    pub fn above(&self) -> f32 {
        self.bottom() + self.mm_size() + 14.0
    }

    fn image_size(&self) -> u32 {
        (self.mm_size() / PIXEL) as u32
    }

    fn units_per_pixel(&self) -> f32 {
        ZOOMS[self.zoom.min(ZOOMS.len() - 1)]
    }
}

#[derive(Resource, Default)]
pub struct ChunkLoadState {
    pub last_chunk: Option<(i32, i32)>,
}

#[derive(Component)]
pub struct MinimapRoot;

#[derive(Component)]
pub struct MinimapCanvas;

#[derive(Component)]
pub struct MinimapZoneText;

#[derive(Resource, Default)]
pub struct MinimapCanvasData {
    handle: Handle<Image>,
    size: u32,
    base: Vec<u8>,
    base_key: Option<(i64, i64, usize, u32, usize, u64)>,
    terrain: HashMap<u64, (TerrainType, WaterClass)>,
    terrain_sig: usize,
    overlay_left: f32,
}

pub fn shift_origin_caches(
    mut shifted: MessageReader<crate::floating_origin::OriginShifted>,
    mut state: ResMut<MinimapState>,
    mut data: ResMut<MinimapCanvasData>,
) {
    for crate::floating_origin::OriginShifted { delta } in shifted.read().copied() {
        if let Some(p) = state.player_pos.as_mut() {
            *p += delta;
        }
        data.base_key = None;
    }
}

fn blank_image(size: u32) -> Image {
    Image::new(
        Extent3d { width: size, height: size, depth_or_array_layers: 1 },
        TextureDimension::D2,
        vec![0u8; (size * size * 4) as usize],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

pub fn spawn_minimap_ui(mut commands: Commands, asset_server: Res<AssetServer>, mut images: ResMut<Assets<Image>>) {
    let font: Handle<Font> = crate::ui::panel::ui_font();
    let state = MinimapState::default();
    let size = state.image_size();
    let handle = images.add(blank_image(size));
    commands.insert_resource(MinimapCanvasData { handle: handle.clone(), size, ..default() });
    let touch = crate::touch::is_touch_device();
    commands
        .spawn((
            Name::new("minimap-ui"),
            MinimapRoot,
            crate::status_hud::GameHud,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(MINIMAP_PADDING),
                top: if touch { Val::Px(MINIMAP_PADDING) } else { Val::Auto },
                bottom: if touch { Val::Auto } else { Val::Px(MINIMAP_PADDING) },
                width: Val::Px(COMPACT_SIZE),
                height: Val::Px(COMPACT_SIZE),
                overflow: Overflow::clip(),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(crate::ui::theme::RADIUS_LG)),
                ..default()
            },
            BackgroundColor(Color::srgb(VOID[0], VOID[1], VOID[2])),
            BorderColor::all(crate::ui::theme::GOLD),
            Outline::new(Val::Px(2.0), Val::ZERO, crate::ui::theme::INK),
            BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.45), Val::Px(0.0), Val::Px(4.0), Val::Px(0.0), Val::Px(14.0)),
        ))
        .with_children(|parent| {
            parent.spawn((
                MinimapCanvas,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                ImageNode::new(handle),
            ));
            parent
                .spawn((
                    Name::new("minimap-header"),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        right: Val::Px(0.0),
                        top: Val::Px(0.0),
                        height: Val::Px(22.0),
                        padding: UiRect::horizontal(Val::Px(8.0)),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        border: UiRect::bottom(Val::Px(1.0)),
                        ..default()
                    },
                    crate::ui::theme::vgrad(Color::srgba(0.12, 0.085, 0.065, 0.94), Color::srgba(0.06, 0.04, 0.03, 0.88)),
                    BorderColor::all(crate::ui::theme::GOLD.with_alpha(0.5)),
                ))
                .with_children(|h| {
                    h.spawn((
                        MinimapZoneText,
                        Node { max_width: Val::Px(HEADER_TEXT_WIDTH), flex_shrink: 1.0, ..default() },
                        Text::new(""),
                        TextFont { font: FontSource::Handle(font.clone()), font_size: crate::ui::theme::FONT_LABEL.into(), ..default() },
                        TextColor(Color::WHITE),
                        crate::ui::panel::text_shadow(),
                    ));
                    h.spawn(crate::sky::sky_icon(&asset_server));
                    h.spawn((
                        Text::new("N"),
                        TextFont { font: FontSource::Handle(font.clone()), font_size: 13.0.into(), ..default() },
                        TextColor(crate::ui::panel::GOLD_TEXT),
                        crate::ui::panel::text_shadow(),
                    ));
                });
            parent.spawn((
                crate::themes::CorruptionPlate,
                Node { position_type: PositionType::Absolute, top: Val::Px(24.0), left: Val::Px(6.0), ..default() },
                Text::new(""),
                TextFont { font: FontSource::Handle(font.clone()), font_size: 11.0.into(), ..default() },
                TextColor(Color::srgb(0.93, 0.74, 1.0)),
                TextShadow { color: Color::srgb(0.12, 0.02, 0.18), offset: Vec2::new(1.0, 1.0) },
                Visibility::Hidden,
            ));
            parent
                .spawn((
                    Name::new("minimap-fps"),
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(4.0),
                        bottom: Val::Px(3.0),
                        padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
                ))
                .with_children(|p| {
                    p.spawn((
                        FpsText,
                        Text::new("FPS: 0"),
                        TextFont { font: FontSource::Handle(font.clone()), font_size: 11.0.into(), ..default() },
                        TextColor(Color::srgb(0.8, 1.0, 0.8)),
                    ));
                });
            parent
                .spawn((
                    Name::new("minimap-ping"),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(4.0),
                        bottom: Val::Px(3.0),
                        padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
                ))
                .with_children(|p| {
                    p.spawn((
                        crate::ping::PingText,
                        Text::new(crate::ping::ping_label(None)),
                        TextFont { font: FontSource::Handle(font), font_size: 11.0.into(), ..default() },
                        TextColor(crate::ping::ping_color(None)),
                    ));
                });
        });
}

pub fn sync_player_state(
    player_query: Query<&Transform, With<Player>>,
    orientation: Res<crate::player::PlayerOrientation>,
    mut state: ResMut<MinimapState>,
) {
    let pos = player_query.iter().next().map(|t| t.translation.truncate());
    if pos != state.player_pos {
        state.player_pos = pos;
    }
    if orientation.facing_angle != state.facing_angle {
        state.facing_angle = orientation.facing_angle;
    }
}

pub fn load_nearby_chunks(
    mut streaming_world: ResMut<StreamingWorldResource>,
    state: Res<MinimapState>,
    mut chunk_state: ResMut<ChunkLoadState>,
) {
    let Some(p) = state.player_pos else { return };
    let (q, r) = idlecore_core::grid::world_pos_to_tile(p.x, p.y, WorldGenConfig::TILE_SIZE);
    let half = WorldGenConfig::CHUNK_SIZE / 2;
    let restream = chunk_state.last_chunk.is_none_or(|(cq, cr)| (q - cq).abs() >= half || (r - cr).abs() >= half);
    if !restream {
        return;
    }
    let config = streaming_world.config;
    streaming_world.chunks.stream_around(&config, q, r);
    chunk_state.last_chunk = Some((q, r));
}

pub fn cursor_on_minimap(windows: &Query<&Window>, state: &MinimapState) -> bool {
    let Ok(w) = windows.single() else { return false };
    let Some(c) = w.cursor_position() else { return false };
    cursor_over_rect(w, c, state)
}

pub fn cursor_over_rect(w: &Window, c: Vec2, state: &MinimapState) -> bool {
    let size = state.mm_size();
    let ui = crate::settings::ui_scale();
    let c = c / ui;
    let top = if crate::touch::is_touch_device() { MINIMAP_PADDING } else { w.height() / ui - state.bottom() - size };
    c.x >= MINIMAP_PADDING && c.x < MINIMAP_PADDING + size && c.y >= top && c.y < top + size
}

fn zoom_in(state: &mut MinimapState) {
    state.zoom = state.zoom.saturating_sub(1);
}

fn zoom_out(state: &mut MinimapState) {
    state.zoom = (state.zoom + 1).min(ZOOMS.len() - 1);
}

pub fn handle_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut scroll: MessageReader<MouseWheel>,
    windows: Query<&Window>,
    mut state: ResMut<MinimapState>,
    mut root: Query<&mut Node, With<MinimapRoot>>,
    zoom: Res<crate::plugins::camera::CameraZoom>,
) {
    if keyboard.just_pressed(KeyCode::KeyM) && zoom.scale >= crate::world_map::SHOW_BELOW_ZOOM {
        state.expanded = !state.expanded;
    }
    if keyboard.just_pressed(KeyCode::Equal) || keyboard.just_pressed(KeyCode::NumpadAdd) {
        zoom_in(&mut state);
    }
    if keyboard.just_pressed(KeyCode::Minus) || keyboard.just_pressed(KeyCode::NumpadSubtract) {
        zoom_out(&mut state);
    }
    if cursor_on_minimap(&windows, &state) {
        for ev in scroll.read() {
            let dy = match ev.unit {
                MouseScrollUnit::Line => ev.y,
                MouseScrollUnit::Pixel => ev.y / 40.0,
            };
            if dy > 0.0 {
                zoom_in(&mut state);
            } else if dy < 0.0 {
                zoom_out(&mut state);
            }
        }
    } else {
        scroll.clear();
    }
    if let Ok(mut node) = root.single_mut() {
        let want = Val::Px(state.mm_size());
        if node.width != want {
            node.width = want;
            node.height = want;
            if !crate::touch::is_touch_device() {
                node.bottom = Val::Px(state.bottom());
            }
        }
    }
}

fn terrain_rgb(t: TerrainType, water: WaterClass) -> [f32; 3] {
    match t {
        TerrainType::Water => match water {
            WaterClass::Lake | WaterClass::River => [0.30, 0.55, 0.78],
            _ => [0.20, 0.42, 0.70],
        },
        TerrainType::Grass => [0.62, 0.66, 0.34],
        TerrainType::Grassland => [0.70, 0.70, 0.38],
        TerrainType::Forest => [0.44, 0.55, 0.28],
        TerrainType::Taiga => [0.40, 0.50, 0.36],
        TerrainType::TropicalRainforest => [0.34, 0.52, 0.24],
        TerrainType::Desert => [0.86, 0.76, 0.50],
        TerrainType::Tundra => [0.86, 0.89, 0.92],
        TerrainType::Mountain => [0.56, 0.54, 0.50],
        TerrainType::City => [0.72, 0.60, 0.44],
        TerrainType::Polluted => [0.44, 0.38, 0.46],
    }
}

fn tree_rgb(style: TreeStyle) -> [f32; 3] {
    match style {
        TreeStyle::Broadleaf | TreeStyle::Palm => [0.16, 0.42, 0.16],
        TreeStyle::DarkBroadleaf => [0.10, 0.30, 0.14],
        TreeStyle::Pine => [0.10, 0.34, 0.26],
        TreeStyle::SnowPine => [0.62, 0.74, 0.70],
        TreeStyle::Autumn => [0.56, 0.38, 0.18],
        TreeStyle::Dead => [0.42, 0.30, 0.20],
        TreeStyle::Deep => [0.22, 0.18, 0.34],
    }
}

fn to_px(c: [f32; 3]) -> [u8; 4] {
    let ch = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
    [ch(c[0]), ch(c[1]), ch(c[2]), 255]
}

fn slot_noise(sx: i32, sy: i32) -> f32 {
    let mut h = (sx as u32).wrapping_mul(0x9E37_79B9) ^ (sy as u32).wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    0.95 + (h % 1000) as f32 / 1000.0 * 0.08
}

fn refresh_terrain(data: &mut MinimapCanvasData, world: &StreamingWorldResource) {
    let sig = world.chunks.chunks.keys().fold(world.chunks.chunks.len(), |acc, &(q, r)| {
        acc ^ ((q as usize).wrapping_mul(0x9E37_79B9) ^ (r as usize).wrapping_mul(0x85EB_CA6B)).rotate_left(7)
    });
    if sig == data.terrain_sig && !data.terrain.is_empty() {
        return;
    }
    data.terrain_sig = sig;
    data.terrain.clear();
    for chunk in world.chunks.chunks.values() {
        for cell in &chunk.cells {
            data.terrain.insert(TileCoord::new(cell.x, cell.y).to_id(), (cell.terrain, cell.water));
        }
    }
}

fn put(buf: &mut [u8], n: usize, x: i64, y: i64, c: [u8; 4]) {
    if x < 0 || y < 0 || x >= n as i64 || y >= n as i64 {
        return;
    }
    let i = (y as usize * n + x as usize) * 4;
    buf[i..i + 4].copy_from_slice(&c);
}

fn depth_rgb(sx: i32, sy: i32) -> [f32; 3] {
    use idlecore_core::depths::{piece_at, STAIRS};
    use idlecore_core::housing::Layer;
    match (piece_at(sx, sy, Layer::Solid), piece_at(sx, sy, Layer::Floor)) {
        (Some(p), _) if p.id == STAIRS => [0.55, 0.85, 1.0],
        (Some(_), _) => [0.13, 0.12, 0.18],
        (None, Some(_)) => [0.36, 0.33, 0.44],
        _ => VOID,
    }
}

fn paint_base(data: &mut MinimapCanvasData, center: Vec2, upp: f32, themes: &crate::themes::Themes) {
    let n = data.size as usize;
    data.base.resize(n * n * 4, 0);
    let half = n as f32 / 2.0;
    let mut slots: Vec<(i32, i32, TerrainType)> = Vec::new();
    let mut seen: std::collections::HashSet<(i32, i32)> = std::collections::HashSet::new();
    for iy in 0..n {
        let wy = center.y + (half - iy as f32 - 0.5) * upp;
        for ix in 0..n {
            let wx = center.x + (ix as f32 + 0.5 - half) * upp;
            let (sx, sy) = world_pos_to_slot(wx, wy);
            let (q, r) = slot_tile(sx, sy);
            let rgb = match data.terrain.get(&TileCoord::new(q, r).to_id()) {
                _ if themes.dive.is_some() => depth_rgb(sx, sy),
                Some(&(t, w)) => {
                    if seen.insert((sx, sy)) {
                        slots.push((sx, sy, t));
                    }
                    let planks = (t == TerrainType::Water && idlecore_core::bridges::at_tile(q, r).is_some()).then_some([0.62, 0.40, 0.22]);
                    let base = planks.or_else(|| crate::places::ground_rgb(sx, sy)).unwrap_or_else(|| terrain_rgb(t, w));
                    let base = crate::themes::corrupt_ground(base, themes.area_level(q, r));
                    let k = slot_noise(sx, sy);
                    [base[0] * k, base[1] * k, base[2] * k]
                }
                None => VOID,
            };
            let i = (iy * n + ix) * 4;
            data.base[i..i + 4].copy_from_slice(&to_px(rgb));
        }
    }
    let r = if upp <= 2.5 { 1 } else { 0 };
    for (sx, sy, t) in slots {
        let Some(tree) = crate::nature_art::scenery_tree(sx, sy, t) else { continue };
        let (cx, cy) = slot_center(sx, sy);
        let ix = ((cx + tree.offset.x - center.x) / upp + half).floor() as i64;
        let iy = (half - (cy + tree.offset.y - center.y) / upp).floor() as i64;
        let c = to_px(tree_rgb(tree.style));
        for dy in -r..=r {
            for dx in -r..=r {
                put(&mut data.base, n, ix + dx, iy + dy, c);
            }
        }
    }
}

pub fn clamp_to_edge(x: i64, y: i64, n: i64) -> (i64, i64) {
    (x.clamp(3, n - 4), y.clamp(3, n - 4))
}

fn dot(buf: &mut [u8], n: usize, x: i64, y: i64, r: i64, c: [u8; 4]) {
    for dy in -r - 1..=r + 1 {
        for dx in -r - 1..=r + 1 {
            put(buf, n, x + dx, y + dy, [10, 6, 4, 255]);
        }
    }
    for dy in -r..=r {
        for dx in -r..=r {
            put(buf, n, x + dx, y + dy, c);
        }
    }
}

fn in_triangle(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let s = |p1: Vec2, p2: Vec2, p3: Vec2| (p1.x - p3.x) * (p2.y - p3.y) - (p2.x - p3.x) * (p1.y - p3.y);
    let (d1, d2, d3) = (s(p, a, b), s(p, b, c), s(p, c, a));
    !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
}

fn arrow(buf: &mut [u8], n: usize, cx: f32, cy: f32, angle: f32) {
    let o = Vec2::new(cx, cy);
    let dir = Vec2::new(angle.cos(), -angle.sin());
    let side = Vec2::new(-dir.y, dir.x);
    let tip = o + dir * 5.5;
    let left = o - dir * 3.5 + side * 3.5;
    let right = o - dir * 3.5 - side * 3.5;
    let back = o - dir * 1.5;
    let fill = |p: Vec2| in_triangle(p, tip, left, back) || in_triangle(p, tip, back, right);
    for y in (cy as i64 - 8)..=(cy as i64 + 8) {
        for x in (cx as i64 - 8)..=(cx as i64 + 8) {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            if fill(p) {
                put(buf, n, x, y, [255, 250, 235, 255]);
            } else if [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().any(|(dx, dy)| fill(p + Vec2::new(*dx, *dy))) {
                put(buf, n, x, y, [30, 22, 14, 255]);
            }
        }
    }
}

pub fn redraw_minimap(
    time: Res<Time>,
    state: Res<MinimapState>,
    world: Res<StreamingWorldResource>,
    net: Res<crate::net::plugin::Net>,
    houses: Res<crate::housing::HouseMap>,
    sites: Res<crate::housing::sites::SiteLog>,
    places: Res<crate::places::Places>,
    themes: Res<crate::themes::Themes>,
    mut data: ResMut<MinimapCanvasData>,
    mut images: ResMut<Assets<Image>>,
    mut canvas: Query<&mut ImageNode, With<MinimapCanvas>>,
) {
    let Some(center) = state.player_pos else { return };
    let size = state.image_size();
    if size != data.size {
        data.size = size;
        data.base_key = None;
        let handle = images.add(blank_image(size));
        data.handle = handle.clone();
        if let Ok(mut img) = canvas.single_mut() {
            img.image = handle;
        }
    }
    let upp = state.units_per_pixel();
    refresh_terrain(&mut data, &world);
    let key = ((center.x / upp).floor() as i64, (center.y / upp).floor() as i64, state.zoom, size, data.terrain_sig, themes.tint_version * 2 + u64::from(themes.dive.is_some()));
    let base_dirty = data.base_key != Some(key);
    data.overlay_left -= time.delta_secs();
    if data.overlay_left > 0.0 && data.base_key.is_some() {
        return;
    }
    data.overlay_left = OVERLAY_SECS;
    if base_dirty {
        paint_base(&mut data, center, upp, &themes);
        data.base_key = Some(key);
    }
    let n = size as usize;
    let mut buf = data.base.clone();
    let half = n as f32 / 2.0;
    let to_img = |x: f64, y: f64| -> (i64, i64) {
        let p = crate::floating_origin::server_to_local(x, y);
        (((p.x - center.x) / upp + half).floor() as i64, (half - (p.y - center.y) / upp).floor() as i64)
    };
    let clock = crate::time_ext::now_unix_secs();
    let mut hidden: Option<(f64, i64, i64)> = None;
    for s in &houses.sites {
        let (wx, wy) = s.center();
        let (x, y) = to_img(wx, wy);
        let seen = sites.of(s);
        if !seen.found {
            dot(&mut buf, n, x, y, 2, crate::housing::sites::marker(s, seen, clock));
        }
        let far = crate::floating_origin::server_to_local(wx, wy).distance(center) as f64;
        if !seen.found && hidden.is_none_or(|h| far < h.0) {
            hidden = Some((far, x, y));
        }
    }
    if let Some((_, x, y)) = hidden {
        let (x, y) = clamp_to_edge(x, y, n as i64);
        dot(&mut buf, n, x, y, 2, [245, 245, 245, 255]);
    }
    for r in &themes.rifts {
        let (x, y) = to_img(r.at.0, r.at.1);
        let (x, y) = clamp_to_edge(x, y, n as i64);
        dot(&mut buf, n, x, y, 2, [214, 110, 255, 255]);
    }
    for (x, y, c) in crate::places::minimap_pixels(&places, to_img, n as i64) {
        put(&mut buf, n, x, y, c);
    }
    if let Some(conn) = &*net.conn.lock().unwrap() {
        use crate::net::gen::{GroundItemTableAccess, MobTableAccess, PlayerTableAccess};
        use spacetimedb_sdk::Table;
        let me = net.address.clone();
        let my_level = me.as_ref().and_then(|a| conn.db.player().address().find(a)).map(|p| p.level).unwrap_or(1);
        for g in conn.db.ground_item().iter() {
            let (x, y) = to_img(g.position_x, g.position_y);
            put(&mut buf, n, x, y, [250, 214, 80, 255]);
        }
        for m in conn.db.mob().iter().filter(|m| m.hp > 0) {
            let (x, y) = to_img(m.position_x, m.position_y);
            let c = if m.elite {
                [255, 196, 0, 255]
            } else if m.mob_level > my_level + 4 {
                [236, 48, 255, 255]
            } else {
                [255, 30, 50, 255]
            };
            dot(&mut buf, n, x, y, if m.elite { 2 } else { 1 }, c);
        }
        {
            use crate::net::gen::WorldBossTableAccess;
            for b in conn.db.world_boss().iter() {
                let (bx, by) = conn.db.mob().mob_id().find(&b.mob_id).map(|m| (m.position_x, m.position_y)).unwrap_or((b.x, b.y));
                let (x, y) = to_img(bx, by);
                let (x, y) = clamp_to_edge(x, y, n as i64);
                dot(&mut buf, n, x, y, 2, [200, 70, 255, 255]);
            }
        }
        let now = crate::time_ext::now_unix_secs();
        let mates: Vec<String> = me
            .as_ref()
            .and_then(|a| {
                use crate::net::gen::PartyMemberTableAccess;
                let pid = conn.db.party_member().player().find(a)?.party_id;
                Some(conn.db.party_member().iter().filter(|m| m.party_id == pid).map(|m| m.player).collect())
            })
            .unwrap_or_default();
        for p in conn.db.player().iter() {
            if Some(&p.address) == me.as_ref() || p.death_until > now {
                continue;
            }
            let (x, y) = to_img(p.position_x, p.position_y);
            let c = if mates.contains(&p.address) { [90, 255, 120, 255] } else { [90, 200, 255, 255] };
            dot(&mut buf, n, x, y, 1, c);
        }
    }
    arrow(&mut buf, n, half, half, state.facing_angle);
    if let Some(mut img) = images.get_mut(&data.handle) {
        img.data = Some(buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_depths_draw_walls_floor_and_stairs() {
        use idlecore_core::depths::{entry_local, Arena, STAIRS};
        let a = Arena::of_floor(2, 3);
        let shade = |id: &str| a.cells().find(|c| c.1.id == id).map(|c| depth_rgb(c.0 .0, c.0 .1)).unwrap();
        let door = a.slot(entry_local());
        let (floor, wall, stairs) = (depth_rgb(door.0, door.1), shade("cave_wall"), shade(STAIRS));
        assert!(floor[0] > wall[0] && stairs[2] > floor[2]);
        assert_eq!(depth_rgb(0, 0), VOID);
    }
}
