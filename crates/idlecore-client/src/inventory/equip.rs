use super::*;

pub(super) fn handle_inventory_input(
    keys: Res<ButtonInput<KeyCode>>,
    panel: Res<CommandPanel>,
    mut inv: ResMut<Inventory>,
) {
    if panel.open {
        return;
    }
    const DIGITS: [KeyCode; 9] = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    for (i, key) in DIGITS.iter().enumerate() {
        if keys.just_pressed(*key) {
            inv.active = i;
        }
    }
}

pub(super) fn sync_inventory_from_panel(
    panel: Res<CommandPanel>,
    mut inv: ResMut<Inventory>,
) {
    let open = panel.is_open(Tab::Inventory);
    if inv.open != open {
        inv.open = open;
    }
    if !open && inv.picked.is_some() {
        inv.picked = None;
    }
}

pub fn is_vehicle_item(name: &str) -> bool {
    idlecore_core::mounts::get(name).is_some()
}

pub fn normalize_item_name(name: &str) -> &str {
    idlecore_core::mounts::get(name).map_or(name, |m| m.name)
}

pub(super) fn toggle_vehicle_equip(name: &str, player_q: &Query<&ClientPlayer, With<PhysicsBody>>, net: &mut crate::net::plugin::Net) {
    if let Ok(player) = player_q.single() {
        crate::mounts::ride(net, player.owned_vehicle.as_ref(), name);
    }
}

pub(super) fn auto_unequip_on_deselect(
    inv: Res<Inventory>,
    player_q: Query<&ClientPlayer, With<PhysicsBody>>,
    mut net: ResMut<crate::net::plugin::Net>,
    mut prev_active: Local<usize>,
) {
    let active = inv.active;
    if *prev_active == active {
        return;
    }
    let prev_was_vehicle = inv.slots[HOTBAR_BASE + *prev_active]
        .as_deref()
        .map(is_vehicle_item)
        .unwrap_or(false);
    let curr_item = inv.slots[HOTBAR_BASE + active].clone();
    let curr_is_vehicle = curr_item.as_deref().map(is_vehicle_item).unwrap_or(false);

    let mount = player_q.single().ok().and_then(|p| p.owned_vehicle);
    match curr_item.filter(|_| curr_is_vehicle) {
        Some(name) if mount != crate::mounts::of_name(&name) && !crate::mounts::sailing(mount.as_ref()) => crate::mounts::ride(&mut net, mount.as_ref(), &name),
        None if prev_was_vehicle && mount == Some(idlecore_core::Vehicle::Bicycle) => crate::mounts::ride(&mut net, mount.as_ref(), idlecore_core::mounts::HORSE),
        _ => {}
    }
    *prev_active = active;
}

pub(super) fn auto_equip_weapon_on_select(
    inv: Res<Inventory>,
    player_q: Query<&ClientPlayer, With<crate::plugins::player::PhysicsBody>>,
    mut net: ResMut<crate::net::plugin::Net>,
    mut prev_active: Local<usize>,
) {
    let active = inv.active;
    if *prev_active == active {
        return;
    }
    *prev_active = active;
    let name = match inv.slots[HOTBAR_BASE + active].as_deref() {
        Some(n) => n,
        None => return,
    };
    if let Some(g) = inv.gear.get(name) {
        if g.slot == ac::SLOT_WEAPON && !g.equipped && net.address.is_some() {
            let (id, tx) = (g.id, net.sender());
            send_reducer(&mut net, |r| r.equip_gear_then(id, reducer_report("equip", tx, 0)));
        }
        return;
    }
    let Some(tier) = idlecore_core::player_combat::weapons()
        .iter()
        .find(|w| w.name == name)
        .map(|w| w.id)
    else {
        return;
    };
    let already = player_q
        .single()
        .ok()
        .map(|p| p.weapon == tier)
        .unwrap_or(true);
    if already || net.address.is_none() {
        return;
    }
    let tx = net.sender();
    send_reducer(
        &mut net,
        |r| r.equip_weapon_then(tier, reducer_report("equip_weapon", tx.clone(), 0)),
    );
}

#[allow(clippy::type_complexity)]
pub(super) fn equip_placeholder(slot: u8) -> &'static str {
    match slot {
        ac::SLOT_WEAPON => "models/Icons/RPG_icons/Weapons_and_Armor/1._Wood/Sword.png",
        ac::SLOT_HELMET => "models/Icons/RPG_icons/Weapons_and_Armor/1._Wood/Helmet.png",
        ac::SLOT_ARMOR => "models/Icons/RPG_icons/Weapons_and_Armor/1._Wood/Chestplate.png",
        ac::SLOT_LEGS => "models/Icons/RPG_icons/Weapons_and_Armor/1._Wood/Leggings.png",
        ac::SLOT_BOOTS => "models/Icons/RPG_icons/Weapons_and_Armor/1._Wood/Boots.png",
        _ => "models/Icons/RPG_icons/Extras/Amulet.png",
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update_equip_slots(
    asset_server: Res<AssetServer>,
    mut primed: Local<bool>,
    inv: Res<Inventory>,
    icons: Option<Res<ItemIcons>>,
    slots: Query<(&EquipSlot, &Children, Entity)>,
    mut colors: Query<&mut BackgroundColor, With<Button>>,
    mut borders: Query<&mut BorderColor, With<Button>>,
    mut icon_q: Query<(&mut ImageNode, &mut Visibility), With<SlotIcon>>,
    mut count_q: Query<&mut Text, With<SlotCount>>,
    mut glows: Query<&mut BoxShadow, With<EquipSlot>>,
) {
    if *primed && !inv.is_changed() && icons.as_ref().is_none_or(|i| !i.is_changed()) {
        return;
    }
    *primed = true;
    for (slot, children, ent) in &slots {
        let worn = inv.equipped_in(slot.0);
        let (bg, border) = match worn {
            Some(g) => {
                let c = theme::rarity_frame(g.rarity).to_srgba();
                (Color::srgba(0.10 + c.red * 0.16, 0.07 + c.green * 0.16, 0.05 + c.blue * 0.16, 0.95), theme::rarity_frame(g.rarity))
            }
            None => (SLOT_BG, SLOT_BORDER),
        };
        if let Ok(mut glow) = glows.get_mut(ent) {
            *glow = theme::glow(worn.and_then(|g| theme::rarity_glow(g.rarity)).unwrap_or(Color::NONE), 1.0, 7.0);
        }
        if let Ok(mut b) = colors.get_mut(ent) {
            b.0 = bg;
        }
        if let Ok(mut b) = borders.get_mut(ent) {
            *b = BorderColor::all(border);
        }
        let icon = match (worn, icons.as_ref()) {
            (Some(g), Some(ic)) => inv.icon(ic, &gear_key(g.id)).cloned(),
            _ => None,
        };
        for child in children.iter() {
            if let Ok(mut text) = count_q.get_mut(child) {
                let want = worn.filter(|g| g.plus > 0).map(|g| format!("+{}", g.plus)).unwrap_or_default();
                text.set_if_neq(Text(want));
            }
            if let Ok((mut image, mut vis)) = icon_q.get_mut(child) {
                *vis = Visibility::Inherited;
                match &icon {
                    Some(h) => {
                        if image.image.id() != h.id() {
                            image.image = h.clone();
                        }
                        image.rect = None;
                        image.color = Color::WHITE;
                    }
                    None => {
                        image.image = asset_server.load(equip_placeholder(slot.0));
                        image.rect = Some(Rect::new(0.0, 0.0, 16.0, 16.0));
                        image.color = Color::srgba(0.0, 0.0, 0.0, 0.45);
                    }
                }
            }
        }
    }
}

pub(super) fn gear_right_click(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    inv: Res<Inventory>,
    mut net: ResMut<crate::net::plugin::Net>,
    hot_q: Query<(&Interaction, &HotbarSlot)>,
    inv_q: Query<(&Interaction, &InvSlot)>,
    equip_q: Query<(&Interaction, &EquipSlot)>,
) {
    if !mouse.just_pressed(MouseButton::Right) || net.address.is_none() {
        return;
    }
    let hovered = |i: &Interaction| *i == Interaction::Hovered || *i == Interaction::Pressed;
    let key = equip_q
        .iter()
        .find(|(i, _)| hovered(i))
        .and_then(|(_, s)| inv.equipped_in(s.0).map(|g| gear_key(g.id)))
        .or_else(|| hot_q.iter().find(|(i, _)| hovered(i)).and_then(|(_, s)| inv.slots[HOTBAR_BASE + s.0].clone()))
        .or_else(|| {
            if !inv.open {
                return None;
            }
            inv_q.iter().find(|(i, _)| hovered(i)).and_then(|(_, s)| inv.slots[s.0].clone())
        });
    let Some(g) = key.and_then(|k| inv.gear.get(&k)) else { return };
    let (id, tx) = (g.id, net.sender());
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if shift && inv.locked.contains(&gear_key(id)) {
        net.push(crate::net::plugin::NetEvent::Notice("Item travado: destrave antes de desmontar".to_string()));
    } else if shift {
        send_reducer(&mut net, |r| r.salvage_gear_then(id, reducer_report("salvage", tx, 0)));
    } else if g.equipped {
        send_reducer(&mut net, |r| r.unequip_gear_then(id, reducer_report("unequip", tx, 0)));
    } else {
        send_reducer(&mut net, |r| r.equip_gear_then(id, reducer_report("equip", tx, 0)));
    }
}

pub fn next_weapon(inv: &Inventory, last: Option<usize>) -> Option<(usize, u64)> {
    let first = last.map_or(0, |l| l + 1);
    (0..9).map(|i| (first + i) % 9).find_map(|i| {
        let g = inv.gear.get(inv.slots[HOTBAR_BASE + i].as_deref()?)?;
        (g.slot == ac::SLOT_WEAPON && !g.equipped).then_some((i, g.id))
    })
}

pub(super) fn cycle_weapon(
    keys: Res<ButtonInput<KeyCode>>,
    inv: Res<Inventory>,
    panel: Res<CommandPanel>,
    mut net: ResMut<crate::net::plugin::Net>,
    mut last: Local<Option<usize>>,
) {
    if panel.open || !keys.just_pressed(KeyCode::KeyC) || net.address.is_none() {
        return;
    }
    let Some((slot, id)) = next_weapon(&inv, *last) else {
        net.push(crate::net::plugin::NetEvent::Notice("Ponha outra arma na barra rápida para trocar".to_string()));
        return;
    };
    *last = Some(slot);
    let tx = net.sender();
    send_reducer(&mut net, |r| r.equip_gear_then(id, reducer_report("equip", tx, 0)));
}
