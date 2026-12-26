use super::*;

const START_PX: f32 = 6.0;
const GHOST: f32 = 42.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Slot(usize),
    Worn(u8),
    Chest,
    Ground,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hold {
    pub item: String,
    pub from: Place,
    pub at: Vec2,
    pub clickable: bool,
}

#[derive(Resource, Default)]
pub struct DragState {
    pub item: Option<String>,
    pub hold: Option<Hold>,
    pub ghost: Option<Entity>,
}

impl DragState {
    pub fn moving(&self, slot: usize) -> bool {
        self.item.is_some() && self.hold.as_ref().is_some_and(|h| h.from == Place::Slot(slot))
    }
}

#[derive(Component)]
pub(super) struct DragGhost;

#[derive(Clone, Debug, PartialEq)]
pub enum Drop {
    Nothing,
    Swap(usize, usize),
    Equip(u64),
    Unequip(u64, usize),
    Store(String, u64),
    Toss(String, u64),
    Refuse(&'static str),
}

pub fn drop_on(inv: &Inventory, item: &str, from: Place, to: Option<Place>) -> Drop {
    let Some(to) = to.filter(|t| *t != from) else { return Drop::Nothing };
    let gear = inv.gear.get(item);
    match (from, to) {
        (Place::Worn(_), Place::Ground) => Drop::Refuse("Tire a peça antes de jogar fora"),
        (_, Place::Ground) => inv.toss(item),
        (Place::Slot(a), Place::Slot(b)) => match inv.slots[a].as_deref() == Some(item) {
            true => Drop::Swap(a, b),
            false => Drop::Nothing,
        },
        (Place::Slot(_), Place::Worn(slot)) => match gear {
            Some(g) if g.slot == slot => Drop::Equip(g.id),
            _ => Drop::Refuse("Essa peça não encaixa aqui"),
        },
        (Place::Worn(slot), Place::Slot(b)) => match inv.slots[b].as_ref().and_then(|k| inv.gear.get(k)).filter(|g| g.slot == slot) {
            Some(other) => Drop::Equip(other.id),
            None => gear.map_or(Drop::Nothing, |g| Drop::Unequip(g.id, b)),
        },
        (_, Place::Chest) if gear.is_some() || is_vehicle_item(item) => Drop::Refuse("Só itens e materiais vão para o baú"),
        (_, Place::Chest) => Drop::Store(item.to_string(), inv.counts.get(item).copied().unwrap_or(0)),
        _ => Drop::Nothing,
    }
}

pub fn started(from: Vec2, now: Vec2) -> bool {
    from.distance(now) > START_PX
}

impl Inventory {
    pub fn choose(&mut self, idx: usize) {
        if let Some(bar) = idx.checked_sub(HOTBAR_BASE) {
            self.active = bar;
            self.chosen = true;
        }
    }

    pub fn click_slot(&mut self, idx: usize) {
        self.choose(idx);
        match self.picked.take() {
            None if self.slots[idx].is_some() => self.picked = Some(idx),
            Some(from) if from != idx => self.slots.swap(from, idx),
            _ => {}
        }
    }

    pub fn land(&mut self) {
        let Some((key, at)) = self.landing.clone() else { return };
        if self.gear.get(&key).is_some_and(|g| g.equipped) {
            return;
        }
        self.landing = None;
        if self.slots[at].is_none() && !self.slots.iter().flatten().any(|k| *k == key) {
            self.slots[at] = Some(key);
        }
    }
}

type Spots<'w, 's> = Query<
    'w,
    's,
    (&'static ComputedNode, &'static UiGlobalTransform, &'static InheritedVisibility, Option<&'static InvSlot>, Option<&'static HotbarSlot>, Option<&'static EquipSlot>),
    Or<(With<InvSlot>, With<HotbarSlot>, With<EquipSlot>, With<ChestTabRoot>)>,
>;

fn spot_at(spots: &Spots, at: Vec2) -> Option<(Place, bool)> {
    spots
        .iter()
        .filter(|(n, xf, v, ..)| v.get() && n.size.x > 0.0 && n.contains_point(**xf, at))
        .map(|(_, _, _, bag, bar, worn)| match (bag, bar, worn) {
            (Some(s), ..) => (0, Place::Slot(s.0), true),
            (_, _, Some(s)) => (1, Place::Worn(s.0), false),
            (_, Some(s), _) => (2, Place::Slot(HOTBAR_BASE + s.0), false),
            _ => (3, Place::Chest, false),
        })
        .min_by_key(|s| s.0)
        .map(|(_, place, clickable)| (place, clickable))
}

fn let_go(drag: &mut DragState, commands: &mut Commands) {
    if let Some(g) = drag.ghost.take() {
        commands.entity(g).despawn();
    }
    drag.item = None;
    drag.hold = None;
}

#[allow(clippy::too_many_arguments)]
pub(super) fn drag_items(
    windows: Query<&Window>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mode: Res<BagMode>,
    spots: Spots,
    frame: Query<(&ComputedNode, &UiGlobalTransform), With<crate::ui::panel::PanelFrame>>,
    icons: Option<Res<ItemIcons>>,
    chest: Res<ChestNear>,
    player_q: Query<&ClientPlayer, With<PhysicsBody>>,
    target: Res<ActionTarget>,
    mut inv: ResMut<Inventory>,
    mut net: ResMut<crate::net::plugin::Net>,
    mut drag: ResMut<DragState>,
    mut ghosts: Query<&mut Node, With<DragGhost>>,
    mut commands: Commands,
) {
    if !inv.open {
        if drag.hold.is_some() {
            let_go(&mut drag, &mut commands);
        }
        return;
    }
    let Ok(window) = windows.single() else { return };
    let cursor = window.cursor_position().map(|c| c / crate::settings::ui_scale());
    let under = window.physical_cursor_position().and_then(|at| spot_at(&spots, at));
    if let (true, Some(at), Some((from, clickable))) = (mouse.just_pressed(MouseButton::Left) && *mode == BagMode::Normal && !alt_held(&keys), cursor, under) {
        let item = match from {
            Place::Slot(i) => inv.slots[i].clone(),
            Place::Worn(slot) => inv.equipped_in(slot).map(|g| gear_key(g.id)),
            Place::Chest | Place::Ground => None,
        };
        match (item, from) {
            (Some(item), _) => drag.hold = Some(Hold { item, from, at, clickable }),
            (None, Place::Slot(i)) if clickable && inv.picked.is_some() => inv.click_slot(i),
            _ => {}
        }
    }
    let Some(hold) = drag.hold.clone() else { return };
    if let (true, Some(at)) = (drag.item.is_none(), cursor.filter(|c| started(hold.at, *c))) {
        inv.picked = None;
        drag.item = Some(hold.item.clone());
        let image = icons.as_ref().and_then(|ic| inv.icon(ic, &hold.item)).cloned();
        drag.ghost = Some(
            commands
                .spawn((
                    DragGhost,
                    Node { position_type: PositionType::Absolute, width: Val::Px(GHOST), height: Val::Px(GHOST), left: Val::Px(at.x - GHOST / 2.0), top: Val::Px(at.y - GHOST / 2.0), ..default() },
                    ImageNode { color: item_tint(&hold.item).with_alpha(if image.is_some() { 0.92 } else { 0.0 }), image: image.unwrap_or_default(), ..default() },
                    GlobalZIndex(9_000),
                    FocusPolicy::Pass,
                    Pickable::IGNORE,
                ))
                .id(),
        );
    }
    if let (Some(at), Some(mut node)) = (cursor, drag.ghost.and_then(|g| ghosts.get_mut(g).ok())) {
        let (left, top) = (Val::Px(at.x - GHOST / 2.0), Val::Px(at.y - GHOST / 2.0));
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
    }
    if mouse.pressed(MouseButton::Left) {
        return;
    }
    let dragged = drag.item.is_some();
    let_go(&mut drag, &mut commands);
    let outside = window.physical_cursor_position().is_some_and(|at| frame.iter().all(|(n, xf)| !n.contains_point(*xf, at)));
    let to = under.map(|u| u.0).or(outside.then_some(Place::Ground));
    if !dragged {
        if let (true, Place::Slot(i), true) = (hold.clickable, hold.from, to == Some(hold.from)) {
            let quick = i >= HOTBAR_BASE || inv.picked.is_some();
            if idlecore_core::crafting::Station::of_item(&hold.item).is_some() && !quick {
                try_place_station(&mut net, &target, &hold.item);
            } else if is_vehicle_item(&hold.item) && !quick {
                toggle_vehicle_equip(&hold.item, &player_q, &mut net);
            } else {
                inv.click_slot(i);
            }
        }
        return;
    }
    let tx = net.sender();
    match drop_on(&inv, &hold.item, hold.from, to) {
        Drop::Nothing => {}
        Drop::Swap(a, b) => inv.slots.swap(a, b),
        Drop::Equip(id) => send_reducer(&mut net, |r| r.equip_gear_then(id, reducer_report("equip", tx, 0))),
        Drop::Unequip(id, at) => {
            inv.landing = Some((gear_key(id), at));
            send_reducer(&mut net, |r| r.unequip_gear_then(id, reducer_report("unequip", tx, 0)));
        }
        Drop::Store(item, count) => {
            if let Some(chest_id) = chest.0.filter(|_| count > 0) {
                send_reducer(&mut net, |r| r.chest_deposit_then(chest_id, item, count, reducer_report("chest_deposit", tx, 0)));
            }
        }
        Drop::Toss(item, count) => send_toss(&mut net, item, count),
        Drop::Refuse(why) => net.push(crate::net::plugin::NetEvent::Notice(why.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bag() -> Inventory {
        let mut inv = Inventory::default();
        for (i, key) in [(0, "Wood"), (1, "gear:1"), (2, "gear:2"), (3, "Horse")] {
            inv.slots[i] = Some(key.into());
            inv.counts.insert(key.into(), 5);
        }
        let piece = |id, slot, equipped| GearInfo { id, slot, weapon_id: 0, base: String::new(), name: String::new(), rarity: 0, item_level: 1, dmg: 0, def: 0, hp: 0, crit_pct: 0, equipped, plus: 0, progress: 0 };
        inv.gear.insert("gear:1".into(), piece(1, ac::SLOT_HELMET, false));
        inv.gear.insert("gear:2".into(), piece(2, ac::SLOT_BOOTS, false));
        inv.gear.insert("gear:9".into(), piece(9, ac::SLOT_HELMET, true));
        inv
    }

    #[test]
    fn dropping_on_a_slot_swaps_and_outside_keeps_everything() {
        let inv = bag();
        assert_eq!(drop_on(&inv, "Wood", Place::Slot(0), Some(Place::Slot(30))), Drop::Swap(0, 30));
        assert_eq!(drop_on(&inv, "Wood", Place::Slot(0), Some(Place::Slot(0))), Drop::Nothing);
        assert_eq!(drop_on(&inv, "Wood", Place::Slot(0), None), Drop::Nothing);
        assert_eq!(drop_on(&inv, "Stone", Place::Slot(0), Some(Place::Slot(1))), Drop::Nothing);
    }

    #[test]
    fn gear_is_worn_and_taken_off_by_dragging() {
        let inv = bag();
        assert_eq!(drop_on(&inv, "gear:1", Place::Slot(1), Some(Place::Worn(ac::SLOT_HELMET))), Drop::Equip(1));
        assert!(matches!(drop_on(&inv, "gear:2", Place::Slot(2), Some(Place::Worn(ac::SLOT_HELMET))), Drop::Refuse(_)));
        assert!(matches!(drop_on(&inv, "Wood", Place::Slot(0), Some(Place::Worn(ac::SLOT_HELMET))), Drop::Refuse(_)));
        let worn = Place::Worn(ac::SLOT_HELMET);
        assert_eq!(drop_on(&inv, "gear:9", worn, Some(Place::Slot(8))), Drop::Unequip(9, 8));
        assert_eq!(drop_on(&inv, "gear:9", worn, Some(Place::Slot(1))), Drop::Equip(1));
    }

    #[test]
    fn only_stacks_go_to_the_chest() {
        let inv = bag();
        assert_eq!(drop_on(&inv, "Wood", Place::Slot(0), Some(Place::Chest)), Drop::Store("Wood".into(), 5));
        assert!(matches!(drop_on(&inv, "gear:1", Place::Slot(1), Some(Place::Chest)), Drop::Refuse(_)));
        assert!(matches!(drop_on(&inv, "Horse", Place::Slot(3), Some(Place::Chest)), Drop::Refuse(_)));
    }

    #[test]
    fn dragging_out_of_the_window_tosses_only_what_can_go() {
        let mut inv = bag();
        let out = Some(Place::Ground);
        assert_eq!(drop_on(&inv, "Wood", Place::Slot(0), out), Drop::Toss("Wood".into(), 5));
        assert_eq!(drop_on(&inv, "gear:1", Place::Slot(1), out), Drop::Toss("gear:1".into(), 1));
        assert!(matches!(drop_on(&inv, "Horse", Place::Slot(3), out), Drop::Refuse(_)));
        assert!(matches!(drop_on(&inv, "gear:9", Place::Worn(ac::SLOT_HELMET), out), Drop::Refuse(_)));
        inv.gear.get_mut("gear:1").unwrap().plus = 2;
        assert!(matches!(drop_on(&inv, "gear:1", Place::Slot(1), out), Drop::Refuse(_)));
        inv.locked.insert("Wood".into());
        assert!(matches!(drop_on(&inv, "Wood", Place::Slot(0), out), Drop::Refuse(_)));
    }

    #[test]
    fn a_shaky_click_is_not_a_drag_and_two_clicks_still_swap() {
        assert!(!started(Vec2::ZERO, Vec2::new(4.0, 3.0)));
        assert!(started(Vec2::ZERO, Vec2::new(6.0, 6.0)));
        let mut drag = DragState { hold: Some(Hold { item: "Wood".into(), from: Place::Slot(0), at: Vec2::ZERO, clickable: true }), ..Default::default() };
        assert!(!drag.moving(0));
        drag.item = Some("Wood".into());
        assert!(drag.moving(0) && !drag.moving(1));
        let mut inv = bag();
        inv.click_slot(20);
        assert_eq!(inv.picked, None);
        inv.click_slot(0);
        assert_eq!(inv.picked, Some(0));
        inv.click_slot(20);
        assert_eq!((inv.slots[0].as_deref(), inv.slots[20].as_deref(), inv.picked), (None, Some("Wood"), None));
    }

    #[test]
    fn clicking_the_quick_bar_in_the_bag_selects_that_slot() {
        let mut inv = bag();
        inv.click_slot(0);
        assert!(!inv.chosen && inv.active == 0);
        inv.click_slot(HOTBAR_BASE + 4);
        assert_eq!((inv.active, inv.chosen), (4, true));
        assert_eq!(inv.active_item().map(String::as_str), Some("Wood"));
    }

    #[test]
    fn the_choice_waits_for_the_panel_to_close() {
        assert!(!took_in_hand(true, 0, 4, true));
        assert!(took_in_hand(false, 0, 4, false));
        assert!(took_in_hand(false, 4, 4, true));
        assert!(!took_in_hand(false, 4, 4, false));
    }

    #[test]
    fn taken_off_gear_lands_where_it_was_dropped() {
        let mut inv = bag();
        inv.landing = Some(("gear:9".into(), 8));
        inv.land();
        assert!(inv.slots[8].is_none() && inv.landing.is_some());
        inv.gear.get_mut("gear:9").unwrap().equipped = false;
        inv.land();
        assert_eq!(inv.slots[8].as_deref(), Some("gear:9"));
        assert!(inv.landing.is_none());
    }
}
