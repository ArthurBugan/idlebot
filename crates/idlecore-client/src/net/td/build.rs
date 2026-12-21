use super::*;

#[derive(Component)]
pub struct TdHint;

#[derive(Resource, Default)]
pub struct TdBuildMode {
    pub kind: Option<&'static str>,
}

pub const BUILDABLES: [&str; 12] = [
    cfg::ITEM_BONE_BARRICADE,
    cfg::ITEM_WOOD_WALL,
    cfg::ITEM_IRON_WALL,
    cfg::ITEM_ARROW_TOWER,
    cfg::ITEM_BALLISTA,
    cfg::ITEM_LANTERN_TOWER,
    cfg::ITEM_COCONUT_TOWER,
    cfg::ITEM_FROST_TOWER,
    cfg::ITEM_SPIKE_TRAP,
    cfg::ITEM_WEB_TRAP,
    cfg::ITEM_FIRE_TRAP,
    cfg::ITEM_STORAGE_CHEST,
];

pub const BUILD_GROUPS: [(&str, &[&str]); 3] = [
    (
        "Muros",
        &[
            cfg::ITEM_BONE_BARRICADE,
            cfg::ITEM_WOOD_WALL,
            cfg::ITEM_IRON_WALL,
        ],
    ),
    (
        "Torres",
        &[
            cfg::ITEM_ARROW_TOWER,
            cfg::ITEM_BALLISTA,
            cfg::ITEM_LANTERN_TOWER,
            cfg::ITEM_COCONUT_TOWER,
            cfg::ITEM_FROST_TOWER,
        ],
    ),
    (
        "Armadilhas",
        &[
            cfg::ITEM_SPIKE_TRAP,
            cfg::ITEM_WEB_TRAP,
            cfg::ITEM_FIRE_TRAP,
            cfg::ITEM_STORAGE_CHEST,
        ],
    ),
];

#[derive(Resource, Default)]
pub struct TdSelect {
    pub sid: Option<u64>,
    pub confirm_remove: bool,
}

#[derive(Resource, Default)]
pub struct TdStructRows {
    pub rows: Vec<StructRow>,
}

pub(super) fn hint_color(held: &str, claim_ready: bool) -> Option<Color> {
    match held {
        cfg::ITEM_ARROW_TOWER | cfg::ITEM_BALLISTA | cfg::ITEM_BONE_BARRICADE => {
            Some(Color::srgba(0.25, 0.95, 0.65, 0.9))
        }
        cfg::ITEM_STORAGE_CHEST
        | cfg::ITEM_WOOD_WALL
        | cfg::ITEM_IRON_WALL
        | cfg::ITEM_LANTERN_TOWER
        | cfg::ITEM_COCONUT_TOWER
        | cfg::ITEM_FROST_TOWER
        | cfg::ITEM_SPIKE_TRAP
        | cfg::ITEM_WEB_TRAP
        | cfg::ITEM_FIRE_TRAP => {
            Some(Color::srgba(0.25, 0.95, 0.65, 0.9))
        }
        "" if claim_ready => {
            Some(Color::srgba(0.35, 0.72, 1.0, 0.85))
        }
        _ => None,
    }
}

#[derive(Resource, Default)]
pub(super) struct TdHexTex {
    pub(super) ready: bool,
    pub(super) hex: Handle<Image>,
}

pub(super) fn make_td_hex_image() -> Image {
    let w = 128u32;
    let h = 148u32;
    let cx = w as f32 / 2.0;
    let cy = h as f32 / 2.0;
    let rpx = h as f32 / 2.0;
    let corner = |i: usize, shrink: f32| {
        let angle = std::f32::consts::FRAC_PI_6 + std::f32::consts::FRAC_PI_3 * i as f32;
        (cx + (rpx - shrink) * angle.cos(), cy + (rpx - shrink) * angle.sin())
    };
    let outer: [_; 6] = std::array::from_fn(|i| corner(i, 0.0));
    let inner: [_; 6] = std::array::from_fn(|i| corner(i, 8.0));
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let (tx, ty) = (x as f32 + 0.5, y as f32 + 0.5);
            if !point_in_hex(tx, ty, &outer) {
                continue;
            }
            let idx = ((y * w + x) * 4) as usize;
            let a = if point_in_hex(tx, ty, &inner) { 78 } else { 242 };
            pixels[idx] = 255;
            pixels[idx + 1] = 255;
            pixels[idx + 2] = 255;
            pixels[idx + 3] = a;
        }
    }
    Image::new(
        Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

pub(super) fn point_in_hex(tx: f32, ty: f32, corners: &[(f32, f32); 6]) -> bool {
    let mut inside = false;
    let mut j = 5;
    for i in 0..6 {
        let (xi, yi) = corners[i];
        let (xj, yj) = corners[j];
        if (yi > ty) != (yj > ty) && tx < (xj - xi) * (ty - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub(super) fn init_td_hex_tex(mut td: ResMut<TdHexTex>, mut images: ResMut<Assets<Image>>) {
    if td.ready {
        return;
    }
    td.hex = images.add(make_td_hex_image());
    td.ready = true;
    info!("TD hex hint texture ready");
}

pub(super) fn td_place_hints(
    mut commands: Commands,
    time: Res<Time>,
    mut acc: Local<f32>,
    net: Res<Net>,
    td: Res<TdTerritory>,
    extent: Res<crate::plugins::camera::ViewExtent>,
    hex_tex: Res<TdHexTex>,
    build_mode: Res<TdBuildMode>,
    inventory: Res<crate::inventory::Inventory>,
    player_xf: Res<PlayerTransform>,
    hints: Query<Entity, With<TdHint>>,
) {
    if !hex_tex.ready {
        return;
    }
    *acc += time.delta_secs();
    if *acc < 0.25 {
        return;
    }
    *acc = 0.0;

    for e in hints.iter() {
        commands.entity(e).despawn();
    }
    let Some(address) = net.address.clone() else { return };
    let mine = |owner: &str| owner == address.as_str();
    let held = inventory
        .active_item()
        .map(|s| s.to_string())
        .unwrap_or_default();
    let building = build_mode
        .kind
        .filter(|k| BUILDABLES.contains(k));

    let claim_ready = !building.is_some()
        && held.is_empty()
        && inventory
            .counts
            .get(cfg::ITEM_WOOD)
            .copied()
            .unwrap_or(0) >= cfg::CLAIM_WOOD_COST
        && inventory.counts.get(cfg::ITEM_STONE).copied().unwrap_or(0)
            >= cfg::CLAIM_STONE_COST;

    let color = if building.is_some() {
        Some(Color::srgba(0.3, 1.0, 0.55, 0.30))
    } else {
        hint_color(&held, claim_ready)
    };
    let Some(color) = color else { return };
    let (px, py) = (player_xf.translation.x, player_xf.translation.y);
    let (_, terr_r2) = cull_radii(&extent);
    let (phq, phr) = idlecore_core::grid::world_pos_to_tile(
        px,
        py,
        idlecore_core::world_gen::WorldGenConfig::TILE_SIZE,
    );
    let player_hex = TileCoord::new(phq, phr);

    let spawn_hint = |commands: &mut Commands, q: i32, r: i32| {
        let (cx, cy) = WorldGrid::tile_center_local(q, r);
        commands.spawn((
            TdHint,
            Sprite {
                color,
                custom_size: Some(Vec2::splat(WorldGenConfig::TILE_SIZE)),
                ..default()
            },
            Transform::from_xyz(cx, cy, prop_depth(cy) + 0.04),
        ));
    };

    match held.as_str() {
        _ if building.is_some() => {
            for (&hex_id, owner) in &td.owners {
                if !mine(owner) {
                    continue;
                }
                let c = TileCoord::from_id(hex_id);
                let (cx, cy) = WorldGrid::tile_center_local(c.x, c.y);
                if (cx - px).powi(2) + (cy - py).powi(2) > terr_r2 {
                    continue;
                }
                spawn_hint(&mut commands, c.x, c.y);
            }
        }
        cfg::ITEM_CAPITAL_CORE => {
            for dq in -9..=9 {
                for dr in -9..=9 {
                    let coord = TileCoord::new(player_hex.x + dq, player_hex.y + dr);
                    let dist = player_hex.distance(&coord);
                    if dist == 0 || dist > 9 {
                        continue;
                    }
                    let (cx, cy) = WorldGrid::tile_center_local(coord.x, coord.y);
                    if !idlecore_core::earth::is_land_at(cx, cy) {
                        continue;
                    }
                    let id = coord.to_id();
                    if td.owners.contains_key(&id) {
                        continue;
                    }
                    if td.capitals.iter().any(|&cap| {
                        TileCoord::from_id(cap).distance(&coord) < cfg::MIN_CAPITAL_SPACING
                    }) {
                        continue;
                    }
                    spawn_hint(&mut commands, coord.x, coord.y);
                }
            }
        }
        cfg::ITEM_ARROW_TOWER | cfg::ITEM_BALLISTA | cfg::ITEM_BONE_BARRICADE => {
            for (&hex_id, owner) in &td.owners {
                if !mine(owner) {
                    continue;
                }
                let c = TileCoord::from_id(hex_id);
                let (cx, cy) = WorldGrid::tile_center_local(c.x, c.y);
                if (cx - px).powi(2) + (cy - py).powi(2) > terr_r2 {
                    continue;
                }
                spawn_hint(&mut commands, c.x, c.y);
            }
        }
        "" if claim_ready => {
            let owned: Vec<TileCoord> = td
                .owners
                .iter()
                .filter(|(_, o)| mine(o))
                .map(|(&h, _)| TileCoord::from_id(h))
                .collect();
            for mine_hex in owned {
                for (nq, nr) in mine_hex.neighbors() {
                    let id = TileCoord::new(nq, nr).to_id();
                    if td.owners.contains_key(&id) {
                        continue;
                    }
                    let (cx, cy) = WorldGrid::tile_center_local(nq, nr);
                    if !idlecore_core::earth::is_land_at(cx, cy) {
                        continue;
                    }
                    spawn_hint(&mut commands, nq, nr);
                }
            }
        }
        _ => {}
    }
}

pub(super) fn td_build_keys(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut mode: ResMut<TdBuildMode>,
    panel: Res<CommandPanel>,
    mut net: ResMut<Net>,
    mut was_build_open: Local<bool>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        if mode.kind.take().is_some() {
            net.push(NetEvent::ServerMessage("build mode off".to_string()));
        }
    }
    let build_open = panel.is_open(Tab::Build);
    if build_open != *was_build_open {
        *was_build_open = build_open;
        net.mark_td_dirty();
    }
}

pub(super) fn choose_upgrade_target(
    owner: &str,
    player_hex: TileCoord,
    rows: &[(u64, String, i32, i32)],
) -> Option<u64> {
    rows.iter()
        .filter(|(_, o, _, _)| o == owner)
        .map(|&(id, _, q, r)| (TileCoord::new(q, r).distance(&player_hex), id))
        .filter(|(d, _)| *d <= 1)
        .min_by_key(|&(d, id)| (d, id))
        .map(|(_, id)| id)
}

pub(super) fn td_upgrade_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut net: ResMut<Net>,
    player: Query<&ClientPlayer>,
) {
    if !keys.just_pressed(KeyCode::KeyU) {
        return;
    }
    let Some(address) = net.address.clone() else {
        net.push(NetEvent::ServerMessage("U: connect first".to_string()));
        return;
    };
    let Ok(p) = player.single() else { return };
    let Some(cur) = &p.current_hex else {
        net.push(NetEvent::ServerMessage("U: you are not on a hex".to_string()));
        return;
    };
    let player_hex = TileCoord::new(cur.x, cur.y);
    let rows: Vec<(u64, String, i32, i32)> = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else {
            net.push(NetEvent::ServerMessage("U: not connected".to_string()));
            return;
        };
        conn.db
            .defense_structure()
            .iter()
            .map(|s| (s.structure_id, s.owner.clone(), TileCoord::from_id(s.hex_id).x, TileCoord::from_id(s.hex_id).y))
            .collect()
    };
    let Some(target) = choose_upgrade_target(&address, player_hex, &rows) else {
        net.push(NetEvent::ServerMessage(
            "U: stand next to one of your structures to invest XP".to_string(),
        ));
        return;
    };
    let tx = net.sender();
    send_reducer(&mut net, |r| {
        r.transfer_building_xp_then(
            target,
            reducer_report("transfer_building_xp", tx.clone(), 0),
        )
    });
}

pub(super) fn td_build_row_clicks(
    rows: Query<(&Interaction, &TdBuildRow), Changed<Interaction>>,
    mut mode: ResMut<TdBuildMode>,
    mut panel: ResMut<CommandPanel>,
    mut net: ResMut<Net>,
) {
    for (interaction, row) in &rows {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let kind = row.0;
        mode.kind = Some(kind);
        let cost = cfg::defense_kind(kind)
            .map(|d| d.cost.iter().map(|(i, q)| format!("{q}× {}", crate::net::forge::display_label(i))).collect::<Vec<_>>().join(", "))
            .unwrap_or_default();
        net.push(NetEvent::ServerMessage(format!(
            "Construindo {} ({cost}): [T] no espaço iluminado, [Esc] cancela",
            idlecore_core::blueprints::build_label(kind).unwrap_or(kind)
        )));
        panel.close();
        net.mark_td_dirty();
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn td_build_row_known(
    view: Res<crate::net::forge::CraftView>,
    mut rows: Query<(&TdBuildRow, &mut Node), (Without<super::TdBuildGroupHeader>, Without<super::TdBuildEmpty>)>,
    mut headers: Query<(&super::TdBuildGroupHeader, &mut Node), (Without<TdBuildRow>, Without<super::TdBuildEmpty>)>,
    mut empty: Query<&mut Node, (With<super::TdBuildEmpty>, Without<TdBuildRow>, Without<super::TdBuildGroupHeader>)>,
) {
    if !view.is_changed() {
        return;
    }
    let known = |kind: &str| idlecore_core::blueprints::build_id(kind).is_none_or(|id| view.recipes.contains(id));
    for (row, mut node) in &mut rows {
        let want = if known(row.0) { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    let mut any = false;
    for (h, mut node) in &mut headers {
        let show = BUILD_GROUPS[h.0].1.iter().any(|k| known(k));
        any |= show;
        let want = if show { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    if let Ok(mut node) = empty.single_mut() {
        let want = if any { Display::None } else { Display::Flex };
        if node.display != want {
            node.display = want;
        }
    }
}

pub(super) fn td_build_row_tint(
    mode: Res<TdBuildMode>,
    inventory: Res<crate::inventory::Inventory>,
    time: Res<Time>,
    mut throttle: Local<f32>,
    mut rows: Query<(
        &TdBuildRow,
        &Children,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut cost_color: Query<&mut TextColor, With<TdBuildCost>>,
) {
    let inv_changed = mode.is_changed() || inventory.is_changed();
    if !inv_changed {
        *throttle += time.delta_secs();
        if *throttle < 0.25 {
            return;
        }
    }
    *throttle = 0.0;
    for (row, children, mut bg, mut border) in &mut rows {
        let armed = mode.kind == Some(row.0);
        let can_afford = cfg::defense_kind(row.0)
            .map(|d| {
                d.cost
                    .iter()
                    .all(|(item, qty)| inventory.counts.get(*item).copied().unwrap_or(0) >= *qty)
            })
            .unwrap_or(true);
        let want_bg = if armed {
            Color::srgba(0.16, 0.36, 0.24, 0.85)
        } else if can_afford {
            crate::ui::panel::ROW_BG
        } else {
            Color::srgba(0.08, 0.06, 0.05, 0.7)
        };
        if bg.0 != want_bg {
            bg.0 = want_bg;
        }
        let want_border = if armed {
            crate::ui::panel::GOOD
        } else {
            crate::ui::theme::CARD_BORDER
        };
        if border.top != want_border {
            *border = BorderColor::all(want_border);
        }
        for child in children.iter() {
            if let Ok(mut color) = cost_color.get_mut(child) {
                let want = if can_afford {
                    Color::srgb(1.0, 0.85, 0.4)
                } else {
                    Color::srgb(1.0, 0.35, 0.3)
                };
                if **color != want {
                    **color = want;
                }
            }
        }
    }
}

pub(super) fn td_build_icons(td: Res<TdTextures>, mut rows: Query<(&TdBuildRow, &mut ImageNode, &mut Node)>) {
    if !td.ready {
        return;
    }
    for (row_entry, mut icon, mut node) in &mut rows {
        let kind = row_entry.0;
        let handle: &Handle<Image> = match kind {
            cfg::ITEM_BONE_BARRICADE => &td.icon_barricade,
            cfg::ITEM_ARROW_TOWER => &td.icon_arrow,
            cfg::ITEM_BALLISTA => &td.icon_ballista,
            cfg::ITEM_STORAGE_CHEST => &td.icon_part,
            cfg::ITEM_WOOD_WALL => &td.icon_wood_wall,
            cfg::ITEM_IRON_WALL => &td.icon_iron_wall,
            cfg::ITEM_LANTERN_TOWER => &td.icon_lantern,
            cfg::ITEM_COCONUT_TOWER => &td.icon_coconut,
            cfg::ITEM_FROST_TOWER => &td.icon_snowman,
            cfg::ITEM_SPIKE_TRAP => &td.icon_spike,
            cfg::ITEM_WEB_TRAP => &td.icon_web,
            cfg::ITEM_FIRE_TRAP => &td.icon_fire,
            _ => continue,
        };
        if icon.image != *handle {
            icon.image = handle.clone();
            let (w, h) = match kind {
                cfg::ITEM_BONE_BARRICADE => (26.0, 26.0 * 18.0 / 32.0),
                cfg::ITEM_ARROW_TOWER => (26.0 * 24.0 / 32.0, 26.0),
                cfg::ITEM_WOOD_WALL => (26.0, 26.0),
                cfg::ITEM_IRON_WALL => (26.0 * 0.5, 26.0),
                cfg::ITEM_LANTERN_TOWER => (26.0 * 32.0 / 48.0, 26.0),
                cfg::ITEM_COCONUT_TOWER => (26.0, 26.0),
                cfg::ITEM_FROST_TOWER => (26.0 * 2.0 / 3.0, 26.0),
                cfg::ITEM_SPIKE_TRAP => (26.0 * 0.5, 26.0),
                cfg::ITEM_WEB_TRAP => (26.0, 26.0),
                cfg::ITEM_FIRE_TRAP => (26.0 * 0.5, 26.0),
                _ => (26.0, 26.0),
            };
            if node.width != Val::Px(w) {
                node.width = Val::Px(w);
            }
            if node.height != Val::Px(h) {
                node.height = Val::Px(h);
            }
        }
    }
}
