use super::*;

pub(super) fn handle_slot_clicks(
    mut inv: ResMut<Inventory>,
    mut net: ResMut<crate::net::plugin::Net>,
    player_q: Query<&ClientPlayer, With<PhysicsBody>>,
    target: Res<ActionTarget>,
    mut drag: ResMut<DragState>,
    mut commands: Commands,
    hotbar_q: Query<(&Interaction, &HotbarSlot), Changed<Interaction>>,
    inv_q: Query<(&Interaction, &InvSlot), Changed<Interaction>>,
    lock_mode: Res<LockMode>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    for (interaction, slot) in &hotbar_q {
        if *interaction == Interaction::Pressed {
            inv.active = slot.0;
        }
    }
    if !inv.open {
        if let Some(g) = drag.ghost.take() {
            commands.entity(g).despawn();
        }
        drag.item = None;
        return;
    }
    for (interaction, slot) in &inv_q {
        if *interaction != Interaction::Pressed || lock_mode.0 || alt_held(&keys) {
            continue;
        }
        let idx = slot.0;
        if let Some(name) = inv.slots[idx].clone() {
            if idlecore_core::crafting::Station::of_item(&name).is_some() {
                try_place_station(&mut net, &target, &name);
                inv.picked = None;
                inv.held = None;
                continue;
            }
            if is_vehicle_item(&name) {
                toggle_vehicle_equip(&name, &player_q, &mut net);
                inv.picked = None;
                continue;
            }
        }
        inv.held = inv.slots[idx].clone();
        if let Some(name) = inv.slots[idx].clone() {
            if drag.item.is_none() {
                drag.item = Some(name.clone());
                let ghost = commands
                    .spawn((
                        DragGhost,
                        Node {
                            position_type: PositionType::Absolute,
                            width: Val::Px(CELL_SIZE),
                            height: Val::Px(CELL_SIZE),
                            ..default()
                        },
                        ImageNode::default(),
                        Visibility::Hidden,
                        GlobalZIndex(9_000),
                        Pickable::IGNORE,
                    ))
                    .id();
                drag.ghost = Some(ghost);
            }
        } else {
            drag.item = None;
            if let Some(g) = drag.ghost.take() {
                commands.entity(g).despawn();
            }
        }
        match inv.picked {
            None => {
                if inv.slots[idx].is_some() {
                    inv.picked = Some(idx);
                }
            }
            Some(from) => {
                if from == idx {
                    inv.picked = None;
                } else {
                    inv.slots.swap(from, idx);
                    inv.picked = None;
                }
            }
        }
    }
}

pub(super) fn try_place_station(net: &mut ResMut<crate::net::plugin::Net>, target: &ActionTarget, item: &str) {
    let hex_id = idlecore_core::grid::TileCoord::new(target.x, target.y).to_id();
    let (slot_x, slot_y) = (target.slot_x, target.slot_y);
    let tx = net.sender();
    let item = item.to_string();
    send_reducer(net, |r| {
        r.place_station_then(hex_id, slot_x, slot_y, item.clone(), reducer_report("place_station", tx.clone(), hex_id))
    });
}

pub(super) fn update_drag_ghost(
    windows: Query<&Window>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut drag: ResMut<DragState>,
    mut commands: Commands,
    mut ghost_q: Query<(&mut Node, &mut ImageNode, &mut Visibility), With<DragGhost>>,
    icons: Option<Res<ItemIcons>>,
) {
    let Some(item) = drag.item.clone() else {
        return;
    };
    if let Ok(window) = windows.single() {
        if let Some(cursor) = window.cursor_position().map(|c| c / crate::settings::ui_scale()) {
            if let Some(g) = drag.ghost {
                if let Ok((mut node, mut image, mut vis)) = ghost_q.get_mut(g) {
                    if node.left != Val::Px(cursor.x - CELL_SIZE / 2.0) {
                        node.left = Val::Px(cursor.x - CELL_SIZE / 2.0);
                    }
                    if node.top != Val::Px(cursor.y - CELL_SIZE / 2.0) {
                        node.top = Val::Px(cursor.y - CELL_SIZE / 2.0);
                    }
                    if let Some(icons) = icons.as_ref() {
                        if let Some(h) = icons.by_item.get(&item) {
                            if image.image.id() != h.id() {
                                image.image = h.clone();
                            }
                        }
                    }
                    vis.set_if_neq(Visibility::Visible);
                }
            }
        }
    }
    if mouse.just_released(MouseButton::Left) {
        if let Some(g) = drag.ghost.take() {
            commands.entity(g).despawn();
        }
        drag.item = None;
    }
}

pub(super) fn handle_world_click(
    mouse: Res<ButtonInput<MouseButton>>,
    mut net: Option<ResMut<crate::net::plugin::Net>>,
    inv: Res<Inventory>,
    panel: Res<CommandPanel>,
    target: Res<ActionTarget>,
    widgets: Query<&Interaction>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(net) = net.as_deref_mut() else { return };
    if net.address.is_none() || inv.open || panel.open {
        return;
    }
    if widgets
        .iter()
        .any(|i| matches!(i, Interaction::Hovered | Interaction::Pressed))
    {
        return;
    }

    let hex_id = idlecore_core::grid::TileCoord::new(target.x, target.y).to_id();
    let (hex_cx, hex_cy) = idlecore_core::grid::WorldGrid::tile_center(
        target.x,
        target.y,
        idlecore_core::world_gen::WorldGenConfig::TILE_SIZE,
    );
    let slot_dx = idlecore_core::slots::slot_center(target.slot_x, target.slot_y).0 - hex_cx;
    let slot_dy = idlecore_core::slots::slot_center(target.slot_x, target.slot_y).1 - hex_cy;
    let half_slot = idlecore_core::slots::SLOT_SIZE * 0.5;

    let object_id = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else {
            return;
        };
        let mut found: Option<u64> = None;
        for obj in spacetimedb_sdk::__codegen::TableLike::iter(&conn.db.world_object())
            .filter(|o| o.hex_id == hex_id)
        {
            let dx = obj.offset_x - slot_dx;
            let dy = obj.offset_y - slot_dy;
            if dx * dx + dy * dy < half_slot * half_slot && obj.kind == idlecore_core::world_object::OBJ_CRAFT_BENCH {
                found = Some(obj.object_id);
                break;
            }
        }
        found
    };
    if let Some(id) = object_id {
        let tx = net.sender();
        send_reducer(net, |r| {
            r.gather_object_then(id, reducer_report("pickup_bench", tx.clone(), hex_id))
        });
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn update_slot_uis(
    inv: Res<Inventory>,
    icons: Option<Res<ItemIcons>>,
    hotbar_q: Query<(Entity, &HotbarSlot, &Children, &Hovered)>,
    inv_q: Query<(Entity, &InvSlot, &Children, &Hovered)>,
    mut icon_q: Query<(&mut ImageNode, &mut Visibility), With<SlotIcon>>,
    mut count_texts: Query<&mut Text, (With<SlotCount>, Without<ActiveItemLabel>)>,
    mut colors: Query<&mut BackgroundColor, With<Button>>,
    mut borders: Query<&mut BorderColor, With<Button>>,
    mut glows: Query<&mut BoxShadow, Or<(With<HotbarSlot>, With<InvSlot>)>>,
    mut active_label: Query<&mut Text, With<ActiveItemLabel>>,
) {
    if let Ok(mut label) = active_label.single_mut() {
        let raw = inv.active_item().cloned().unwrap_or_default();
        let want = if raw.is_empty() { String::new() } else { crate::net::forge::display_label(normalize_item_name(&raw)) };
        if label.0 != want {
            label.0 = want;
        }
    }

    let write_slot =
        |entity: Entity,
         children: &Children,
         idx: usize,
         hovered: bool,
         glows: &mut Query<&mut BoxShadow, Or<(With<HotbarSlot>, With<InvSlot>)>>,
         colors: &mut Query<&mut BackgroundColor, With<Button>>,
         borders: &mut Query<&mut BorderColor, With<Button>>,
         icons: &Option<Res<ItemIcons>>,
         icon_q: &mut Query<(&mut ImageNode, &mut Visibility), With<SlotIcon>>,
         count_texts: &mut Query<
             &mut Text,
             (With<SlotCount>, Without<ActiveItemLabel>),
         >| {
            let item = inv.slots[idx].clone();
            let count = item
                .as_ref()
                .and_then(|n| inv.counts.get(n))
                .copied()
                .unwrap_or(0);
            let piece = item.as_ref().and_then(|n| inv.gear.get(n));
            let icon = match (&item, icons.as_ref()) {
                (Some(n), Some(ic)) => inv.icon(ic, n).cloned(),
                _ => None,
            };

            let rarity = piece.map(|g| g.rarity);
            let picked = inv.picked == Some(idx);
            let active = idx >= HOTBAR_BASE && inv.active == idx - HOTBAR_BASE;
            if let Ok(mut bg) = colors.get_mut(entity) {
                let want = match rarity {
                    Some(r) if r != ac::RARITY_COMMON => {
                        let c = theme::rarity_frame(r).to_srgba();
                        Color::srgba(0.10 + c.red * 0.16, 0.07 + c.green * 0.16, 0.05 + c.blue * 0.16, 0.95)
                    }
                    _ if active => Color::srgba(0.24, 0.18, 0.11, 0.95),
                    _ if hovered => Color::srgba(0.19, 0.14, 0.10, 0.95),
                    _ => SLOT_BG,
                };
                if bg.0 != want {
                    bg.0 = want;
                }
            }
            if let Ok(mut border) = borders.get_mut(entity) {
                let want = slot_border(picked, active, hovered, rarity);
                if border.top != want {
                    *border = BorderColor::all(want);
                }
            }
            if let Ok(mut shadow) = glows.get_mut(entity) {
                let want = slot_glow(picked, active, rarity);
                if shadow.0.first().map(|g| g.color) != Some(want) {
                    *shadow = theme::glow(want, 1.0, if active || picked { 10.0 } else { 7.0 });
                }
            }
            for child in children.iter() {
                if let Ok((mut image, mut vis)) = icon_q.get_mut(child) {
                    let want_visible = item.is_some() && icon.is_some();
                    if *vis != (if want_visible { Visibility::Visible } else { Visibility::Hidden })
                    {
                        *vis = if want_visible {
                            Visibility::Visible
                        } else {
                            Visibility::Hidden
                        };
                    }
                    if let Some(name) = &item {
                        let want_color = item_tint(name);
                        if image.color != want_color {
                            image.color = want_color;
                        }
                        let _ = name;
                        if let Some(handle) = icon.as_ref() {
                            if image.image.id() != handle.id() {
                                image.image = handle.clone();
                            }
                        }
                    }
                    continue;
                }
                if let Ok(mut text) = count_texts.get_mut(child) {
                    let label = match (&item, piece) {
                        (_, Some(g)) => plus_badge(g),
                        (Some(n), None) if icon.is_none() => item_badge(n).1.to_string(),
                        _ if count > 1 || (count == 1 && piece.is_none()) => count.to_string(),
                        _ => String::new(),
                    };
                    if text.0 != label {
                        text.set_if_neq(Text(label));
                    }
                }
            }
        };

    for (entity, slot, children, hovered) in &hotbar_q {
        write_slot(entity, children, HOTBAR_BASE + slot.0, hovered.get(), &mut glows, &mut colors, &mut borders, &icons, &mut icon_q, &mut count_texts);
    }
    for (entity, slot, children, hovered) in &inv_q {
        write_slot(entity, children, slot.0, hovered.get(), &mut glows, &mut colors, &mut borders, &icons, &mut icon_q, &mut count_texts);
    }
}
