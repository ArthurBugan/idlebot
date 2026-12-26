use super::*;
use crate::net::gen::read_scroll_reducer::read_scroll;
use crate::net::gen::set_item_lock_reducer::set_item_lock;
use crate::net::gen::use_item_reducer::use_item;

const CELL: f32 = 46.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Pick {
    Slot(usize),
    Worn(u8),
}

#[derive(Resource, Default)]
pub(super) struct BagFocus {
    pick: Option<Pick>,
    moving: bool,
    sure: bool,
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum BagAct {
    Equip,
    Unequip,
    Use,
    Learn,
    Place,
    Ride,
    ToBar,
    ToBag,
    Move,
    Lock,
    Unlock,
    Store,
    Salvage,
    Toss,
}

#[derive(Component)]
pub(super) struct DetailText;

#[derive(Component)]
pub(super) struct ActionRow;

fn key_of(inv: &Inventory, pick: Pick) -> Option<String> {
    match pick {
        Pick::Slot(i) => inv.slots[i].clone(),
        Pick::Worn(s) => inv.equipped_in(s).map(|g| gear_key(g.id)),
    }
}

fn actions(inv: &Inventory, pick: Pick, chest: bool) -> Vec<BagAct> {
    let Some(key) = key_of(inv, pick) else { return Vec::new() };
    let locked = inv.locked.contains(&key);
    let gear = inv.gear.get(&key);
    let mut out = Vec::new();
    if let Some(g) = gear {
        out.push(if g.equipped { BagAct::Unequip } else { BagAct::Equip });
    } else if cr::usable(&key) {
        out.push(BagAct::Use);
    } else if idlecore_core::blueprints::scroll_of(&key).is_some() {
        out.push(BagAct::Learn);
    } else if cr::Station::of_item(&key).is_some() {
        out.push(BagAct::Place);
    } else if is_vehicle_item(&key) {
        out.push(BagAct::Ride);
    }
    if let Pick::Slot(i) = pick {
        out.push(if i < HOTBAR_BASE { BagAct::ToBar } else { BagAct::ToBag });
        out.push(BagAct::Move);
    }
    if inv.lockable(&key) {
        out.push(if locked { BagAct::Unlock } else { BagAct::Lock });
    }
    if chest && gear.is_none() && !is_vehicle_item(&key) {
        out.push(BagAct::Store);
    }
    if gear.is_some_and(|g| !g.equipped) && !locked {
        out.push(BagAct::Salvage);
    }
    if matches!(inv.toss(&key), Drop::Toss(..)) {
        out.push(BagAct::Toss);
    }
    out
}

fn caption(act: BagAct, sure: bool) -> &'static str {
    match act {
        BagAct::Equip => "Equipar",
        BagAct::Unequip => "Tirar",
        BagAct::Use => "Usar",
        BagAct::Learn => "Aprender receita",
        BagAct::Place => "Colocar no chão",
        BagAct::Ride => "Montar ou descer",
        BagAct::ToBar => "Pôr na barra",
        BagAct::ToBag => "Tirar da barra",
        BagAct::Move => "Mover",
        BagAct::Lock => "Travar",
        BagAct::Unlock => "Destravar",
        BagAct::Store => "Guardar no baú",
        BagAct::Salvage if sure => "Confirmar: desmontar",
        BagAct::Salvage => "Desmontar",
        BagAct::Toss => "Jogar fora",
    }
}

fn swap_side(slots: &mut [Option<String>; TOTAL_SLOTS], from: usize, active: usize) -> usize {
    let to_bar = from < HOTBAR_BASE;
    let mut side = if to_bar { HOTBAR_BASE..TOTAL_SLOTS } else { 0..HOTBAR_BASE };
    let to = side.find(|i| slots[*i].is_none()).unwrap_or(if to_bar { HOTBAR_BASE + active } else { 0 });
    slots.swap(from, to);
    to
}

pub(super) fn spawn_mobile_bag(mut commands: Commands) {
    let font: Handle<Font> = crate::ui::panel::ui_font();
    let text = |size: f32, color: Color| (Text::new(""), TextFont { font: FontSource::Handle(font.clone()), font_size: size.into(), ..default() }, TextColor(color), theme::shadow());
    commands
        .spawn((Name::new("mobile-bag"), TabContent(Tab::Inventory), Node { column_gap: Val::Px(theme::SPACE_5), align_items: AlignItems::FlexStart, display: Display::None, ..default() }))
        .with_children(|bag| {
            bag.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), flex_shrink: 0.0, ..default() }).with_children(|left| {
                left.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|h| {
                    h.spawn(theme::section_header_in(Node { flex_grow: 1.0, ..theme::section_header_node() }, "Mochila"));
                    h.spawn((BagButton::Organize, Interaction::default(), touch_button(), theme::button_paint(theme::ButtonKind::Secondary, true), children![theme::button_label("Organizar", theme::ButtonKind::Secondary, true)]));
                });
                let line = |left: &mut ChildSpawnerCommands, slots: std::ops::Range<usize>, size: f32| {
                    left.spawn(Node::default()).with_children(|r| {
                        for idx in slots {
                            r.spawn(slot_bundle(InvSlot(idx), size)).with_children(|cell| spawn_texts(cell, &font, idx));
                        }
                    });
                };
                for from in (0..HOTBAR_BASE).step_by(PHONE_COLS) {
                    line(left, from..from + PHONE_COLS, BAG_CELL);
                }
                left.spawn(theme::section_header_in(Node { margin: UiRect::top(Val::Px(6.0)), ..theme::section_header_node() }, "Barra rápida"));
                line(left, HOTBAR_BASE..TOTAL_SLOTS, CELL);
            });
            bag.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(theme::SPACE_3), flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), ..default() }).with_children(|right| {
                right.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|row| {
                    for slot in ac::EQUIP_SLOTS {
                        row.spawn(slot_bundle(EquipSlot(slot), CELL)).with_children(|cell| spawn_texts(cell, &font, 0));
                    }
                });
                right.spawn((GearStatsText(GEAR_STATS.len()), text(theme::FONT_LABEL, theme::TEXT_GOLD)));
                right.spawn((theme::card_paint(), theme::card_node())).with_children(|card| {
                    card.spawn((DetailText, text(theme::FONT_HEADING, theme::TEXT_BODY), TextLayout::new(Justify::Left, bevy::text::LineBreak::WordBoundary)));
                    card.spawn((ActionRow, Node { flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(theme::SPACE_2), row_gap: Val::Px(theme::SPACE_2), ..default() }));
                });
                spawn_chest_tab(right);
                crate::upgrade_ui::spawn_box(right);
            });
        });
}

fn touch_button() -> Node {
    Node { min_height: Val::Px(36.0), padding: UiRect::horizontal(Val::Px(theme::SPACE_4)), ..theme::button_node() }
}

pub(super) fn mobile_picks(slots: Query<(&Interaction, &InvSlot), Changed<Interaction>>, worn: Query<(&Interaction, &EquipSlot), Changed<Interaction>>, mut inv: ResMut<Inventory>, mut focus: ResMut<BagFocus>) {
    if !inv.open {
        if focus.pick.is_some() {
            *focus = BagFocus::default();
        }
        return;
    }
    let pressed = |i: &Interaction| *i == Interaction::Pressed;
    let tap = slots.iter().find(|(i, _)| pressed(i)).map(|(_, s)| Pick::Slot(s.0)).or_else(|| worn.iter().find(|(i, _)| pressed(i)).map(|(_, s)| Pick::Worn(s.0)));
    let Some(tap) = tap else { return };
    if let (true, Some(Pick::Slot(from)), Pick::Slot(to)) = (focus.moving, focus.pick, tap) {
        inv.slots.swap(from, to);
    }
    if let Pick::Slot(i) = tap {
        inv.choose(i);
    }
    *focus = BagFocus { pick: Some(tap), ..default() };
    inv.picked = if let Pick::Slot(i) = tap { inv.slots[i].is_some().then_some(i) } else { None };
}

#[allow(clippy::too_many_arguments)]
pub(super) fn mobile_acts(
    buttons: Query<(&Interaction, &BagAct), Changed<Interaction>>,
    player: Query<&ClientPlayer, With<PhysicsBody>>,
    target: Res<ActionTarget>,
    chest: Res<ChestNear>,
    mut panel: ResMut<CommandPanel>,
    mut inv: ResMut<Inventory>,
    mut focus: ResMut<BagFocus>,
    mut net: ResMut<crate::net::plugin::Net>,
) {
    let Some(act) = buttons.iter().find(|(i, _)| **i == Interaction::Pressed).map(|(_, a)| *a) else { return };
    let Some(pick) = focus.pick else { return };
    let Some(key) = key_of(&inv, pick) else { return };
    let sure = std::mem::take(&mut focus.sure);
    let id = inv.gear.get(&key).map_or(0, |g| g.id);
    let tx = net.sender();
    match act {
        BagAct::Equip => send_reducer(&mut net, |r| r.equip_gear_then(id, reducer_report("equip", tx, 0))),
        BagAct::Unequip => send_reducer(&mut net, |r| r.unequip_gear_then(id, reducer_report("unequip", tx, 0))),
        BagAct::Use => {
            let cue = crate::audio::use_cue(&key);
            crate::audio::expect_ok("use", cue);
            crate::places::travel::hold_for(&key);
            send_reducer(&mut net, |r| r.use_item_then(key, reducer_report("use", tx, 0)));
        }
        BagAct::Learn => send_reducer(&mut net, |r| r.read_scroll_then(key, reducer_report("read_scroll", tx, 0))),
        BagAct::Place => {
            try_place_station(&mut net, &target, &key);
            panel.close();
        }
        BagAct::Ride => toggle_vehicle_equip(&key, &player, &mut net),
        BagAct::ToBar | BagAct::ToBag => {
            let Pick::Slot(from) = pick else { return };
            let active = inv.active;
            let to = swap_side(&mut inv.slots, from, active);
            focus.pick = Some(Pick::Slot(to));
            inv.picked = Some(to);
        }
        BagAct::Move => focus.moving = !focus.moving,
        BagAct::Lock | BagAct::Unlock => send_reducer(&mut net, |r| r.set_item_lock_then(key, act == BagAct::Lock, reducer_report("lock", tx, 0))),
        BagAct::Store => {
            let (Some(chest), Some(count)) = (chest.0, inv.counts.get(&key).copied()) else { return };
            send_reducer(&mut net, |r| r.chest_deposit_then(chest, key, count, reducer_report("chest_deposit", tx, 0)));
        }
        BagAct::Salvage if sure => send_reducer(&mut net, |r| r.salvage_gear_then(id, reducer_report("salvage", tx, 0))),
        BagAct::Salvage => focus.sure = true,
        BagAct::Toss => {
            if let Drop::Toss(item, count) = inv.toss(&key) {
                send_toss(&mut net, item, count);
            }
        }
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn mobile_details(
    mut commands: Commands,
    inv: Res<Inventory>,
    focus: Res<BagFocus>,
    chest: Res<ChestNear>,
    view: Res<crate::net::forge::CraftView>,
    mut text: Query<&mut Text, With<DetailText>>,
    row: Query<Entity, With<ActionRow>>,
    mut shown: Local<Option<(Vec<BagAct>, bool)>>,
) {
    if !inv.open {
        return;
    }
    let (Ok(mut text), Ok(row)) = (text.single_mut(), row.single()) else { return };
    let key = focus.pick.and_then(|p| key_of(&inv, p));
    let want = match (&key, focus.moving, focus.pick) {
        (Some(_), true, _) => "Toque no lugar para onde o item vai.".to_string(),
        (Some(k), ..) => {
            let mut text = describe(&inv, &view, k).0;
            if let Some(g) = inv.gear.get(k).filter(|g| !g.equipped) {
                let list = compare::changes(g, inv.equipped_in(g.slot));
                let lines = if list.is_empty() { "mesmos atributos".to_string() } else { list.into_iter().map(|c| c.text).collect::<Vec<_>>().join("\n") };
                text.push_str(&format!("\n\nComparado ao equipado:\n{lines}"));
            }
            text
        }
        (None, _, Some(Pick::Worn(s))) => format!("{}: vazio", ac::slot_name(s)),
        _ => match inv.without_slot() {
            0 => "Toque em um item para ver o que ele faz.".to_string(),
            n => hint_text(BagMode::Normal, n),
        },
    };
    if text.0 != want {
        text.0 = want;
    }
    let acts = focus.pick.map(|p| actions(&inv, p, chest.0.is_some())).unwrap_or_default();
    let now = (acts, focus.sure);
    if shown.as_ref() == Some(&now) {
        return;
    }
    commands.entity(row).despawn_related::<Children>().with_children(|r| {
        for act in &now.0 {
            let kind = match act {
                BagAct::Salvage | BagAct::Toss => theme::ButtonKind::Danger,
                BagAct::Equip | BagAct::Use | BagAct::Learn | BagAct::Place | BagAct::Ride => theme::ButtonKind::Primary,
                _ => theme::ButtonKind::Secondary,
            };
            r.spawn((*act, Interaction::default(), touch_button(), theme::button_paint(kind, true), children![theme::button_label(caption(*act, now.1), kind, true)]));
        }
    });
    *shown = Some(now);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bag() -> Inventory {
        let mut inv = Inventory::default();
        for (i, k) in [(0, "gear:4"), (1, "Bandage"), (2, "Wood"), (HOTBAR_BASE, "Horse")] {
            inv.slots[i] = Some(k.into());
            inv.counts.insert(k.into(), 1);
        }
        let g = GearInfo { id: 4, slot: ac::SLOT_WEAPON, weapon_id: 1, base: "Wood Sword".into(), name: "Wood Sword".into(), rarity: 0, item_level: 1, dmg: 1, def: 0, hp: 0, crit_pct: 0, equipped: false, plus: 0, progress: 0 };
        inv.counts.insert("gear:5".into(), 1);
        inv.gear.insert("gear:5".into(), GearInfo { id: 5, slot: ac::SLOT_HELMET, equipped: true, ..g.clone() });
        inv.gear.insert("gear:4".into(), g);
        inv
    }

    #[test]
    fn each_item_offers_what_it_can_do() {
        let mut inv = bag();
        assert_eq!(actions(&inv, Pick::Slot(0), true), [BagAct::Equip, BagAct::ToBar, BagAct::Move, BagAct::Lock, BagAct::Salvage, BagAct::Toss]);
        assert_eq!(actions(&inv, Pick::Worn(ac::SLOT_HELMET), true), [BagAct::Unequip, BagAct::Lock]);
        assert_eq!(actions(&inv, Pick::Slot(1), false)[0], BagAct::Use);
        assert_eq!(actions(&inv, Pick::Slot(2), true), [BagAct::ToBar, BagAct::Move, BagAct::Lock, BagAct::Store, BagAct::Toss]);
        assert_eq!(actions(&inv, Pick::Slot(HOTBAR_BASE), true), [BagAct::Ride, BagAct::ToBag, BagAct::Move]);
        assert!(actions(&inv, Pick::Slot(9), true).is_empty());
        inv.locked.insert("gear:4".into());
        let locked = actions(&inv, Pick::Slot(0), true);
        assert!(locked.contains(&BagAct::Unlock) && !locked.contains(&BagAct::Salvage));
    }

    #[test]
    fn moving_to_the_bar_uses_a_free_place_and_never_loses_an_item() {
        let mut inv = bag();
        assert_eq!(swap_side(&mut inv.slots, 2, 0), HOTBAR_BASE + 1);
        assert_eq!(inv.slots[HOTBAR_BASE + 1].as_deref(), Some("Wood"));
        for i in HOTBAR_BASE..TOTAL_SLOTS {
            inv.slots[i].get_or_insert(format!("x{i}"));
        }
        assert_eq!(swap_side(&mut inv.slots, 1, 3), HOTBAR_BASE + 3);
        assert_eq!(inv.slots[1].as_deref(), Some(format!("x{}", HOTBAR_BASE + 3).as_str()));
        assert_eq!(swap_side(&mut inv.slots, HOTBAR_BASE + 3, 0), 2);
    }

    #[test]
    fn dismantling_asks_twice() {
        assert_ne!(caption(BagAct::Salvage, false), caption(BagAct::Salvage, true));
    }
}
