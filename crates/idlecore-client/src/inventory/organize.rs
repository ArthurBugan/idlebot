use super::*;
use idlecore_core::bag::{self, Entry};

use crate::net::gen::ground_item_table::GroundItemTableAccess;
use crate::net::gen::set_item_lock_reducer::set_item_lock;
use crate::net::gen::toss_item_reducer::toss_item;
use idlecore_core::notices as nt;

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum BagMode {
    #[default]
    Normal,
    Lock,
    Toss,
}

#[derive(Component)]
pub(super) struct GearLoad;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum BagButton {
    Organize,
    Lock,
    Toss,
}

impl BagButton {
    fn mode(self) -> Option<BagMode> {
        match self {
            BagButton::Organize => None,
            BagButton::Lock => Some(BagMode::Lock),
            BagButton::Toss => Some(BagMode::Toss),
        }
    }
}

#[derive(Component)]
pub(super) struct SlotLock;

#[derive(Component)]
pub(super) struct BagHint;

const LOCK_GOLD: Color = Color::srgb(1.0, 0.84, 0.38);

pub fn entry_of(inv: &Inventory, key: &str) -> Entry {
    match inv.gear.get(key) {
        Some(g) => Entry::gear(key, &g.name, g.slot, g.rarity, g.item_level, g.plus),
        None => Entry::item(key, &crate::net::forge::display_label(normalize_item_name(key))),
    }
}

impl Inventory {
    pub fn organize(&mut self) {
        let mut slots = std::mem::replace(&mut self.slots, std::array::from_fn(|_| None));
        bag::organize(&mut slots, HOTBAR_BASE, |k| entry_of(self, k));
        self.slots = slots;
        self.picked = None;
    }

    pub fn without_slot(&self) -> usize {
        self.counts.keys().filter(|k| !self.gear.get(*k).is_some_and(|g| g.equipped) && !self.slots.iter().flatten().any(|s| s == *k)).count()
    }

    pub fn gear_held(&self) -> usize {
        self.gear.values().filter(|g| !g.equipped).count()
    }

    pub fn toss(&self, key: &str) -> Drop {
        if is_vehicle_item(key) {
            return Drop::Refuse("Montarias não podem ser jogadas fora");
        }
        if self.locked.contains(key) {
            return Drop::Refuse(nt::TOSS_LOCKED.text);
        }
        match self.gear.get(key) {
            Some(g) if g.equipped => Drop::Refuse(nt::TOSS_WORN.text),
            Some(g) if g.plus > 0 || g.progress > 0 => Drop::Refuse(nt::TOSS_UPGRADED.text),
            Some(_) => Drop::Toss(key.to_string(), 1),
            None => match self.counts.get(key) {
                Some(n) if *n > 0 => Drop::Toss(key.to_string(), *n),
                _ => Drop::Nothing,
            },
        }
    }

    pub fn lockable(&self, key: &str) -> bool {
        !is_vehicle_item(key) && self.counts.contains_key(key)
    }
}

pub(super) fn alt_held(keys: &ButtonInput<KeyCode>) -> bool {
    keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight)
}

pub(super) fn spawn_bag_header(panel: &mut ChildSpawnerCommands) {
    panel
        .spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), height: Val::Px(22.0), flex_shrink: 0.0, ..default() })
        .with_children(|h| {
            h.spawn(theme::section_header_in(Node { flex_grow: 1.0, margin: UiRect::ZERO, ..theme::section_header_node() }, "Mochila"));
            h.spawn((GearLoad, theme::text("", theme::FONT_LABEL, theme::TEXT_MUTED)));
            for (button, label) in [(BagButton::Organize, "Organizar"), (BagButton::Lock, "Travar"), (BagButton::Toss, "Jogar fora")] {
                let kind = theme::ButtonKind::Secondary;
                h.spawn((
                    button,
                    Interaction::default(),
                    Node { padding: UiRect::horizontal(Val::Px(theme::SPACE_3)), ..theme::button_node() },
                    theme::button_paint(kind, true),
                    children![theme::button_label(label, kind, true)],
                ));
            }
        });
}

pub(super) fn spawn_lock_mark(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            SlotLock,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(2.0),
                top: Val::Px(2.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            FocusPolicy::Pass,
            Pickable::IGNORE,
        ))
        .with_children(|l| {
            l.spawn((
                Node {
                    width: Val::Px(8.0),
                    height: Val::Px(6.0),
                    border: UiRect::new(Val::Px(2.0), Val::Px(2.0), Val::Px(2.0), Val::ZERO),
                    border_radius: BorderRadius::top(Val::Px(4.0)),
                    ..default()
                },
                BorderColor::all(LOCK_GOLD),
                Outline::new(Val::Px(1.0), Val::ZERO, theme::INK),
                FocusPolicy::Pass,
                Pickable::IGNORE,
            ));
            l.spawn((
                Node { width: Val::Px(12.0), height: Val::Px(8.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() },
                BackgroundColor(LOCK_GOLD),
                Outline::new(Val::Px(1.0), Val::ZERO, theme::INK),
                FocusPolicy::Pass,
                Pickable::IGNORE,
            ));
        });
}

pub(super) fn bag_buttons(buttons: Query<(&Interaction, &BagButton), Changed<Interaction>>, mut inv: ResMut<Inventory>, mut mode: ResMut<BagMode>) {
    for (i, button) in &buttons {
        if *i != Interaction::Pressed {
            continue;
        }
        match button.mode() {
            None => inv.organize(),
            Some(want) => {
                *mode = if *mode == want { BagMode::Normal } else { want };
                inv.picked = None;
            }
        }
        crate::audio::emit(crate::audio::Cue::UiConfirm, 0.25);
    }
}

pub(super) fn lock_gesture(
    keys: Res<ButtonInput<KeyCode>>,
    inv: Res<Inventory>,
    mode: Res<BagMode>,
    mut net: ResMut<crate::net::plugin::Net>,
    bag_q: Query<(&Interaction, &InvSlot), Changed<Interaction>>,
    worn_q: Query<(&Interaction, &EquipSlot), Changed<Interaction>>,
) {
    if !inv.open || !(*mode == BagMode::Lock || alt_held(&keys)) {
        return;
    }
    let bag = bag_q.iter().filter(|(i, _)| **i == Interaction::Pressed).filter_map(|(_, s)| inv.slots[s.0].clone());
    let worn = worn_q.iter().filter(|(i, _)| **i == Interaction::Pressed).filter_map(|(_, s)| inv.equipped_in(s.0).map(|g| gear_key(g.id)));
    let Some(key) = bag.chain(worn).find(|k| inv.lockable(k)) else { return };
    let lock = !inv.locked.contains(&key);
    let tx = net.sender();
    send_reducer(&mut net, |r| r.set_item_lock_then(key, lock, reducer_report("lock", tx, 0)));
}

pub(super) fn send_toss(net: &mut crate::net::plugin::Net, item: String, count: u64) {
    let tx = net.sender();
    let qty = count.min(u64::from(u32::MAX)) as u32;
    send_reducer(net, |r| r.toss_item_then(item, qty, reducer_report("toss", tx, 0)));
}

pub(super) fn toss_gesture(
    keys: Res<ButtonInput<KeyCode>>,
    inv: Res<Inventory>,
    mode: Res<BagMode>,
    mut net: ResMut<crate::net::plugin::Net>,
    bag_q: Query<(&Interaction, &InvSlot), Changed<Interaction>>,
) {
    if !inv.open || *mode != BagMode::Toss || alt_held(&keys) {
        return;
    }
    let Some(key) = bag_q.iter().find(|(i, _)| **i == Interaction::Pressed).and_then(|(_, s)| inv.slots[s.0].clone()) else { return };
    match inv.toss(&key) {
        Drop::Toss(item, count) => send_toss(&mut net, item, count),
        Drop::Refuse(why) => net.push(crate::net::plugin::NetEvent::Notice(why.to_string())),
        _ => {}
    }
}

pub fn full_bag_blocks(held: usize, gaps: impl Iterator<Item = f64>) -> bool {
    held >= ac::GEAR_BAG_CAP && gaps.into_iter().any(|g| g <= ac::PICKUP_RADIUS)
}

const FULL_NOTICE_SECS: f64 = 20.0;

pub(super) fn warn_full_bag(time: Res<Time>, inv: Res<Inventory>, mut net: ResMut<crate::net::plugin::Net>, mut next: Local<f64>, mut quiet: Local<f64>) {
    let now = time.elapsed_secs_f64();
    if now < *next || now < *quiet {
        return;
    }
    *next = now + 0.5;
    if inv.gear_held() < ac::GEAR_BAG_CAP {
        return;
    }
    let Some(me) = net.address.clone() else { return };
    let blocked = {
        use crate::net::gen::player_table::PlayerTableAccess;
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let Some(p) = conn.db.player().address().find(&me) else { return };
        let secs = crate::time_ext::now_unix_ms() / 1000;
        let gaps: Vec<f64> = conn.db.ground_item().iter().filter(|d| d.kind == "gear" && bag::may_take(&d.owner_lock, d.lock_until, secs, &me, |o| o == me)).map(|d| (d.position_x - p.position_x).hypot(d.position_y - p.position_y)).collect();
        full_bag_blocks(inv.gear_held(), gaps.into_iter())
    };
    if blocked {
        *quiet = now + FULL_NOTICE_SECS;
        net.push(crate::net::plugin::NetEvent::Notice(crate::settings::hint("Sem espaço para equipamentos: abra a mochila [Tab] e jogue fora ou desmonte peças")));
    }
}

pub(super) fn update_lock_marks(
    inv: Res<Inventory>,
    bag_q: Query<&InvSlot>,
    hot_q: Query<&HotbarSlot>,
    worn_q: Query<&EquipSlot>,
    mut marks: Query<(&ChildOf, &mut Visibility), With<SlotLock>>,
) {
    for (parent, mut vis) in &mut marks {
        let slot = parent.parent();
        let holds = |key: Option<&String>| key.is_some_and(|k| inv.locked.contains(k));
        let locked = if let Ok(s) = bag_q.get(slot) {
            holds(inv.slots[s.0].as_ref())
        } else if let Ok(s) = hot_q.get(slot) {
            holds(inv.slots[HOTBAR_BASE + s.0].as_ref())
        } else if let Ok(s) = worn_q.get(slot) {
            holds(inv.equipped_in(s.0).map(|g| gear_key(g.id)).as_ref())
        } else {
            false
        };
        vis.set_if_neq(if locked { Visibility::Inherited } else { Visibility::Hidden });
    }
}

pub fn hint_text(mode: BagMode, hidden: usize) -> String {
    match (mode, hidden) {
        (BagMode::Toss, _) => "Toque no item para jogar no chão. Ele some em 10 min. Toque em Jogar fora para sair.".to_string(),
        (BagMode::Lock, _) => "Toque nos itens para travar ou destravar. Toque em Travar para sair.".to_string(),
        (_, 0) => "Arraste para mover, ou para fora da janela para jogar no chão · Botão direito equipa".to_string(),
        (_, 1) => "1 item não cabe na mochila: guarde num baú ou jogue algo fora".to_string(),
        (_, n) => format!("{n} itens não cabem na mochila: guarde num baú ou jogue algo fora"),
    }
}

pub(super) fn update_bag_hint(
    inv: Res<Inventory>,
    mut mode: ResMut<BagMode>,
    mut hint: Query<(&mut Text, &mut TextColor), With<BagHint>>,
    mut load: Query<(&mut Text, &mut TextColor), (With<GearLoad>, Without<BagHint>)>,
    mut buttons: Query<(&BagButton, &mut theme::ThemedButton)>,
) {
    if !inv.open {
        mode.set_if_neq(BagMode::Normal);
        return;
    }
    if !inv.is_changed() && !mode.is_changed() {
        return;
    }
    let hidden = inv.without_slot();
    if let Ok((mut t, mut c)) = hint.single_mut() {
        t.set_if_neq(Text(crate::settings::hint(&hint_text(*mode, hidden))));
        c.set_if_neq(TextColor(if *mode != BagMode::Normal || hidden > 0 { theme::TEXT_GOLD } else { theme::TEXT_MUTED }));
    }
    let held = inv.gear_held();
    for (mut t, mut c) in &mut load {
        t.set_if_neq(Text(format!("Equipamentos {held}/{}", ac::GEAR_BAG_CAP)));
        c.set_if_neq(TextColor(if held >= ac::GEAR_BAG_CAP { theme::TEXT_GOLD } else { theme::TEXT_MUTED }));
    }
    for (b, mut themed) in &mut buttons {
        let want = if b.mode() == Some(*mode) { theme::ButtonKind::Primary } else { theme::ButtonKind::Secondary };
        if themed.kind != want {
            themed.kind = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full() -> Inventory {
        let mut inv = Inventory::default();
        for (i, k) in [(0, "Wood"), (5, "Bread"), (9, "gear:4"), (20, "Stone"), (HOTBAR_BASE, "Rope"), (HOTBAR_BASE + 3, "Arrow")] {
            inv.slots[i] = Some(k.to_string());
            inv.counts.insert(k.to_string(), 2);
        }
        inv.gear.insert(
            "gear:4".into(),
            GearInfo { id: 4, slot: ac::SLOT_WEAPON, weapon_id: 1, base: "Wood Sword".into(), name: "Wood Sword".into(), rarity: 1, item_level: 2, dmg: 1, def: 0, hp: 0, crit_pct: 0, equipped: false, plus: 0, progress: 0 },
        );
        inv
    }

    #[test]
    fn sorted_order_survives_a_restart_and_spares_the_hotbar() {
        let mut inv = full();
        inv.picked = Some(5);
        let hotbar = inv.slots[HOTBAR_BASE..].to_vec();
        inv.organize();
        let bag: Vec<&str> = inv.slots[..HOTBAR_BASE].iter().flatten().map(String::as_str).collect();
        assert_eq!(bag, ["gear:4", "Bread", "Wood", "Stone"]);
        assert_eq!(inv.slots[HOTBAR_BASE..].to_vec(), hotbar);
        assert!(inv.picked.is_none());
        let mut back = decode_layout(&encode_layout(&inv.slots)).unwrap();
        settle_slots(&mut back, &inv.counts, &inv.gear);
        assert_eq!(back, inv.slots);
    }

    #[test]
    fn counts_what_has_no_slot() {
        let mut inv = full();
        assert_eq!(inv.without_slot(), 0);
        inv.counts.insert("Coal".into(), 1);
        assert_eq!(inv.without_slot(), 1);
        assert!(hint_text(BagMode::Normal, 1).contains("1 item"));
        assert!(hint_text(BagMode::Lock, 3).contains("travar"));
        assert!(hint_text(BagMode::Toss, 0).contains("chão"));
    }

    #[test]
    fn the_full_bag_notice_needs_gear_within_reach() {
        let near = || [9.0, 1.0].into_iter();
        assert!(full_bag_blocks(ac::GEAR_BAG_CAP, near()));
        assert!(!full_bag_blocks(ac::GEAR_BAG_CAP - 1, near()));
        assert!(!full_bag_blocks(ac::GEAR_BAG_CAP, [9.0].into_iter()));
    }

    #[test]
    fn worn_gear_does_not_count_as_held() {
        let mut inv = full();
        assert_eq!(inv.gear_held(), 1);
        inv.gear.get_mut("gear:4").unwrap().equipped = true;
        assert_eq!(inv.gear_held(), 0);
    }

    #[test]
    fn vehicles_and_missing_items_cannot_be_locked() {
        let mut inv = full();
        inv.counts.insert("Horse".into(), 1);
        assert!(inv.lockable("Wood") && inv.lockable("gear:4"));
        assert!(!inv.lockable("Horse") && !inv.lockable("Coal"));
    }
}
