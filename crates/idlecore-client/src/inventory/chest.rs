use super::*;
use crate::net::gen::chest_quick_stack_reducer::chest_quick_stack;
use crate::net::gen::chest_store_materials_reducer::chest_store_materials;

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
                use crate::net::gen::player_table::PlayerTableAccess;
                let me = conn.db.player().address().find(addr).map_or((0.0, 0.0), |p| (p.position_x, p.position_y));
                let mut nearest = f64::INFINITY;
                for s in conn.db.defense_structure().iter() {
                    if s.kind != idlecore_core::housing::CHEST || s.owner != **addr {
                        continue;
                    }
                    let c = idlecore_core::grid::TileCoord::from_id(s.hex_id);
                    let at = chest_center(s.hex_id, (s.offset_x, s.offset_y));
                    let gap = (me.0 - at.0).hypot(me.1 - at.1);
                    if (c.x, c.y) == token && gap < nearest {
                        nearest = gap;
                        next = Some(s.structure_id);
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
    icons: Option<Res<ItemIcons>>,
    mut away: Query<&mut Node, (With<ChestAway>, Without<ChestTabRoot>)>,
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
    if let Ok(mut node) = away.single_mut() {
        let want = if open { Display::None } else { Display::Flex };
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
    let mut rows: Vec<(String, u64)> = conn
        .db
        .chest_item()
        .iter()
        .filter(|i| i.structure_id == chest_id)
        .map(|i| (i.item.clone(), i.count))
        .collect();
    drop(guard);
    rows.sort();
    let Ok(list) = lists.single() else { return };
    for (item, count) in rows {
        let row_entity = commands
            .spawn((
                Button,
                Interaction::default(),
                Node {
                    width: Val::Px(164.0),
                    height: Val::Px(26.0),
                    column_gap: Val::Px(theme::SPACE_2 + 1.0),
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
                crate::ui::kit::icon(row, icons.as_deref(), &item, 18.0, true);
                row.spawn((
                    Text::new(crate::net::forge::display_label(&item)),
                    TextFont { font_size: theme::FONT_LABEL.into(), ..default() },
                    TextColor(TEXT_COLOR),
                    TextLayout::new(Justify::Left, bevy::text::LineBreak::NoWrap),
                    Node { flex_grow: 1.0, flex_shrink: 1.0, overflow: Overflow::clip(), ..default() },
                ));
                row.spawn((
                    Text::new(count.to_string()),
                    TextFont { font_size: theme::FONT_LABEL.into(), ..default() },
                    TextColor(theme::TEXT_GOLD),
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
    for (interaction, action) in &buttons {
        let Some(chest_id) = chest.0.filter(|_| *interaction == Interaction::Pressed) else { continue };
        let tx = net.sender();
        match action {
            ChestDepositBtn::Matching => {
                send_reducer(&mut net, |r| r.chest_quick_stack_then(chest_id, reducer_report("chest_deposit", tx, 0)));
                continue;
            }
            ChestDepositBtn::Materials => {
                send_reducer(&mut net, |r| r.chest_store_materials_then(chest_id, reducer_report("chest_deposit", tx, 0)));
                continue;
            }
            ChestDepositBtn::Active => {}
        }
        let Some(item) = inv.active_item().cloned() else {
            let _ = net.sender().send(crate::net::plugin::NetEvent::ServerMessage(
                "Escolha um item na barra rápida primeiro".to_string(),
            ));
            continue;
        };
        let count = inv.counts.get(item.as_str()).copied().unwrap_or(0);
        if count == 0 {
            continue;
        }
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

pub(super) fn chest_scroll(
    chest: Res<ChestNear>,
    inv: Res<Inventory>,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    mut list: Query<&mut ScrollPosition, With<ChestRowList>>,
) {
    if !inv.open || chest.0.is_none() {
        wheel.clear();
        return;
    }
    let Ok(mut pos) = list.single_mut() else { return };
    for ev in wheel.read() {
        pos.y = (pos.y - ev.y * 24.0).max(0.0);
    }
}
