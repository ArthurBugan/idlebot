use super::*;

pub(super) fn update_chest_near(
    net: Res<crate::net::plugin::Net>,
    player: Query<&ClientPlayer>,
    mut chest: ResMut<ChestNear>,
) {
    let mut next = None;
    if let (Some(addr), Ok(p)) = (&net.address, player.single()) {
        if let Some(cur) = &p.current_hex {
            let token = (cur.x, cur.y);
            let guard = net.conn.lock().unwrap();
            if let Some(conn) = guard.as_ref() {
                for s in conn.db.defense_structure().iter() {
                    if s.kind != "StorageChest" || s.owner != **addr {
                        continue;
                    }
                    let c = idlecore_core::grid::TileCoord::from_id(s.hex_id);
                    if (c.x, c.y) == token {
                        next = Some(s.structure_id);
                        break;
                    }
                }
            }
        }
    }
    if chest.0 != next {
        chest.0 = next;
    }
}

pub(super) fn update_chest_tab(
    mut commands: Commands,
    net: Res<crate::net::plugin::Net>,
    chest: Res<ChestNear>,
    time: Res<Time>,
    mut throttle: Local<f32>,
    mut tabs: Query<&mut Node, With<ChestTabRoot>>,
    lists: Query<Entity, With<ChestRowList>>,
    existing: Query<Entity, With<ChestRow>>,
) {
    *throttle += time.delta_secs();
    if *throttle < 0.25 {
        return;
    }
    *throttle = 0.0;
    let open = chest.0.is_some();
    if let Ok(mut node) = tabs.single_mut() {
        let want = if open { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    for e in &existing {
        commands.entity(e).despawn();
    }
    let Some(chest_id) = chest.0 else { return };
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    let rows: Vec<(String, u64)> = conn
        .db
        .chest_item()
        .iter()
        .filter(|i| i.structure_id == chest_id)
        .map(|i| (i.item.clone(), i.count))
        .collect();
    drop(guard);
    let Ok(list) = lists.single() else { return };
    for (item, count) in rows {
        let row_entity = commands
            .spawn((
                Button,
                Interaction::default(),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(20.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    padding: UiRect::horizontal(Val::Px(6.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(SLOT_BG),
                BorderColor::all(SLOT_BORDER),
                ChestRow {
                    chest_id,
                    item: item.clone(),
                    count,
                },
            ))
            .with_children(|row| {
                row.spawn((
                    Text::new(format!("{item} ×{count}")),
                    TextFont { font_size: 13.0.into(), ..default() },
                    TextColor(TEXT_COLOR),
                ));
                row.spawn((
                    Text::new("TAKE >"),
                    TextFont { font_size: 12.0.into(), ..default() },
                    TextColor(Color::srgb(1.0, 0.85, 0.4)),
                ));
            })
            .id();
        commands.entity(list).add_child(row_entity);
    }
}

pub(super) fn chest_row_clicks(
    mut net: ResMut<crate::net::plugin::Net>,
    rows: Query<(&Interaction, &ChestRow), Changed<Interaction>>,
) {
    for (interaction, row) in &rows {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let chest_id = row.chest_id;
        let item = row.item.clone();
        let count = row.count;
        let tx = net.sender();
        send_reducer(&mut net, |r| {
            r.chest_withdraw_then(
                chest_id,
                item,
                count,
                reducer_report("chest_withdraw", tx.clone(), 0),
            )
        });
    }
}

pub(super) fn chest_deposit_click(
    mut net: ResMut<crate::net::plugin::Net>,
    inv: Res<Inventory>,
    chest: Res<ChestNear>,
    buttons: Query<(&Interaction, &ChestDepositBtn), Changed<Interaction>>,
) {
    for (interaction, _) in &buttons {
        if *interaction != Interaction::Pressed || chest.0.is_none() {
            continue;
        }
        let Some(item) = inv.active_item().cloned() else {
            let _ = net.sender().send(crate::net::plugin::NetEvent::ServerMessage(
                "Chest: select an item in the hotbar first".to_string(),
            ));
            continue;
        };
        let count = inv.counts.get(item.as_str()).copied().unwrap_or(0);
        if count == 0 {
            continue;
        }
        let chest_id = chest.0.unwrap();
        let tx = net.sender();
        send_reducer(&mut net, |r| {
            r.chest_deposit_then(
                chest_id,
                item,
                count,
                reducer_report("chest_deposit", tx.clone(), 0),
            )
        });
    }
}
