use idlecore_core::crafting as cr;
use bevy::prelude::*;
use bevy::ui_widgets::Button;
use bevy::ui::FocusPolicy;
use bevy::input::mouse::MouseButton;
use spacetimedb_sdk::Table;
use crate::net::gen::player_item_table::PlayerItemTableAccess;
use crate::net::gen::gear_table::GearTableAccess;
use crate::net::gen::gear_upgrade_table::GearUpgradeTableAccess;
use crate::net::gen::equip_gear_reducer::equip_gear;
use crate::net::gen::unequip_gear_reducer::unequip_gear;
use crate::net::gen::salvage_gear_reducer::salvage_gear;
use idlecore_core::action_combat as ac;
use crate::net::gen::player_vehicle_table::PlayerVehicleTableAccess;
use crate::net::gen::defense_structure_table::DefenseStructureTableAccess;
use crate::net::gen::chest_item_table::ChestItemTableAccess;
use crate::net::gen::chest_deposit_reducer::chest_deposit;
use crate::net::gen::chest_withdraw_reducer::chest_withdraw;
use crate::net::hud::{reducer_report, send_reducer};
use crate::net::gen::equip_weapon_reducer::equip_weapon;
use crate::net::gen::place_station_reducer::place_station;
use crate::player::ClientPlayer;
use crate::plugins::player::PhysicsBody;
use crate::ui::panel::{CommandPanel, Tab, TabContent};
use crate::ui::theme;
use bevy::picking::hover::Hovered;
use crate::world_floor::ActionTarget;

mod icons;
mod hotbar;
mod panel;
mod chest;
mod tooltip;
mod compare;
mod equip;
mod layout;
mod near_chests;
mod organize;
mod mobile_bag;
mod interact;
mod drag;
mod toast;
pub use icons::*;
pub use hotbar::*;
use panel::*;
use chest::*;
pub use tooltip::*;
pub use equip::*;
pub use layout::*;
pub use near_chests::*;
pub use organize::*;
use interact::*;
pub use drag::*;
pub use toast::*;

const SLOT_SIZE: f32 = 48.0;
const DESK_SLOT: f32 = 52.0;
const DESK_SLOT_MIN: f32 = 38.0;
const BAR_CELLS: f32 = 13.0;
const BAR_TRIM: f32 = 46.0;
const MAP_SIDE: f32 = 200.0;

pub(crate) fn bar_slot() -> f32 {
    if crate::touch::is_touch_device() { SLOT_SIZE } else { DESK_SLOT }
}

pub(crate) fn fitted_slot(screen: f32) -> f32 {
    ((screen - 2.0 * MAP_SIDE - BAR_TRIM) / BAR_CELLS - 4.0).floor().clamp(DESK_SLOT_MIN, DESK_SLOT)
}

#[derive(Component)]
pub(crate) struct BarCell;

#[derive(Component)]
pub(crate) struct UnderPanel;

const BAR_SPAN: f32 = 172.0;

const CELL_SIZE: f32 = 56.0;
const ICON_SHARE: f32 = 62.0;
const ROW: usize = 9;
const BAG_COLS: usize = 12;
const BAG_CELL: f32 = 41.0;
const PHONE_COLS: usize = 10;
pub(crate) const HOTBAR_BASE: usize = 60;
const TOTAL_SLOTS: usize = HOTBAR_BASE + ROW;

const SLOT_BG: Color = Color::srgba(0.13, 0.095, 0.07, 0.94);
const SLOT_BORDER: Color = Color::srgba(0.0, 0.0, 0.0, 0.85);
const SLOT_HOVER_BORDER: Color = Color::srgb(0.86, 0.70, 0.45);
const ACTIVE_BORDER: Color = Color::srgb(1.0, 0.88, 0.52);
const PICKED_BORDER: Color = Color::srgb(1.0, 0.62, 0.15);
const TEXT_COLOR: Color = Color::srgb(0.9, 0.95, 1.0);

#[derive(Resource)]
pub struct Inventory {
    pub slots: [Option<String>; TOTAL_SLOTS],
    pub active: usize,
    pub open: bool,
    pub picked: Option<usize>,
    pub landing: Option<(String, usize)>,
    pub chosen: bool,
    pub counts: std::collections::HashMap<String, u64>,
    pub gear: std::collections::HashMap<String, GearInfo>,
    pub locked: std::collections::HashSet<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GearInfo {
    pub id: u64,
    pub slot: u8,
    pub weapon_id: u8,
    pub base: String,
    pub name: String,
    pub rarity: u8,
    pub item_level: u32,
    pub dmg: u32,
    pub def: u32,
    pub hp: u32,
    pub crit_pct: u32,
    pub equipped: bool,
    pub plus: u8,
    pub progress: u32,
}

static ARROWS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn ammo_count(item: &str) -> u64 {
    if item == "Arrow" {
        ARROWS.load(std::sync::atomic::Ordering::Relaxed)
    } else {
        0
    }
}

pub fn gear_key(id: u64) -> String {
    format!("gear:{id}")
}

impl Inventory {
    pub fn equipped_in(&self, slot: u8) -> Option<&GearInfo> {
        self.gear.values().find(|g| g.equipped && g.slot == slot)
    }

    pub fn icon<'a>(&self, icons: &'a ItemIcons, name: &str) -> Option<&'a Handle<Image>> {
        match self.gear.get(name) {
            Some(g) if g.slot == ac::SLOT_CHARM => icons.by_item.get("Charm"),
            Some(g) => icons.by_item.get(&g.base),
            None if name.starts_with(idlecore_core::blueprints::SCROLL_PREFIX) => icons.by_item.get(crate::food_art::SCROLL_ICON),
            None if name == idlecore_core::crafting::RETURN_SCROLL => icons.by_item.get(crate::food_art::SCROLL_ICON),
            None if idlecore_core::upgrade::grade_of_item(name).is_some() => icons.by_item.get(crate::food_art::ARCANE_ICON),
            None => icons.by_item.get(name),
        }
    }
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            slots: std::array::from_fn(|_| None),
            active: 0,
            open: false,
            picked: None,
            landing: None,
            chosen: false,
            counts: std::collections::HashMap::new(),
            gear: std::collections::HashMap::new(),
            locked: std::collections::HashSet::new(),
        }
    }
}

impl Inventory {
    pub fn active_item(&self) -> Option<&String> {
        self.slots[HOTBAR_BASE + self.active].as_ref()
    }
}
#[derive(Component)]
pub(crate) struct HotbarSlot(pub(crate) usize);

#[derive(Component)]
pub(crate) struct InvSlot(pub(crate) usize);

#[derive(Component)]
pub(crate) struct EquipSlot(pub u8);

#[derive(Component)]
struct SlotIcon;

#[derive(Component)]
struct SlotCount;

#[derive(Component)]
struct SlotTooltip;

#[derive(Resource, Default)]
struct TooltipRoot(Option<Entity>);

#[derive(Resource, Default)]
pub struct ChestNear(pub Option<u64>);

#[derive(Component)]
struct ChestTabRoot;

#[derive(Component)]
struct ChestAway;

#[derive(Component)]
struct ChestRowList;

#[derive(Component)]
struct ChestRow {
    chest_id: u64,
    item: String,
    count: u64,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum ChestDepositBtn {
    Active,
    Matching,
    Materials,
}

#[derive(Component)]
struct ActiveItemLabel;

#[derive(Component)]
struct ToastText;

#[derive(Component)]
struct ToastCard;

pub struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Inventory>()
            .init_resource::<TooltipRoot>()
            .init_resource::<crate::skill_art::SkillGlyphs>()
            .init_resource::<ChestNear>()
            .init_resource::<DragState>()
            .init_resource::<NearChests>()
            .init_resource::<BagMode>()
            .add_systems(Startup, spawn_hotbar)
            .add_systems(Update, (crate::status_hud::announce_rest, clear_for_panel))
            .add_systems(
                Update,
                (
                    load_item_icons,
                    sync_inventory,
                    update_slot_uis,
                    update_chest_near,
                    update_chest_tab,
                    chest_row_clicks,
                    chest_deposit_click,
                    handle_inventory_input,
                    sync_inventory_from_panel,
                    (auto_unequip_on_deselect, auto_equip_weapon_on_select).chain(),
                    update_toast,
                    cycle_weapon,
                    update_hotbar_xp_bar,
                    update_hotbar_cooldown,
                    (crate::status_hud::update_life, crate::status_hud::update_chips, crate::status_hud::update_dodge),
                    crate::status_hud::hide_hud_until_login,
                ),
            )
            .add_systems(Update, (update_equip_slots, gear_right_click, update_gear_stats))
            .add_systems(Update, (update_near_chests, bag_buttons, chest_scroll, lock_gesture, toss_gesture, update_lock_marks, update_bag_hint, warn_full_bag));
        if crate::touch::is_touch_device() {
            app.init_resource::<mobile_bag::BagFocus>()
                .add_systems(Startup, mobile_bag::spawn_mobile_bag)
                .add_systems(Update, (mobile_bag::mobile_picks, mobile_bag::mobile_acts, mobile_bag::mobile_details).chain());
        } else {
            app.add_systems(Startup, spawn_inventory_panel).add_systems(Update, fit_bar).add_systems(Update, (update_slot_tooltip, handle_slot_clicks, drag_items));
        }
    }
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    #[test]
    fn tooltip_stays_on_screen() {
        let screen = Vec2::new(1280.0, 720.0);
        let size = Vec2::new(200.0, 80.0);
        assert_eq!(tooltip_anchor(Vec2::new(100.0, 100.0), size, screen), Vec2::new(116.0, 112.0));
        let right = tooltip_anchor(Vec2::new(1250.0, 100.0), size, screen);
        assert!(right.x + size.x <= screen.x);
        let bottom = tooltip_anchor(Vec2::new(100.0, 700.0), size, screen);
        assert!(bottom.y + size.y <= screen.y);
    }

    #[test]
    fn slot_border_priority_and_rarity() {
        assert_eq!(slot_border(true, true, true, Some(ac::RARITY_EPIC)), PICKED_BORDER);
        assert_eq!(slot_border(false, true, true, None), ACTIVE_BORDER);
        assert_eq!(slot_border(false, false, true, None), SLOT_HOVER_BORDER);
        assert_eq!(slot_border(false, false, false, Some(ac::RARITY_RARE)), theme::rarity_frame(ac::RARITY_RARE));
        assert_eq!(slot_border(false, false, false, Some(ac::RARITY_COMMON)), SLOT_BORDER);
        assert_eq!(slot_glow(false, false, None), Color::NONE);
        assert_eq!(slot_glow(false, false, Some(ac::RARITY_COMMON)), Color::NONE);
        assert_ne!(slot_glow(false, false, Some(ac::RARITY_LEGENDARY)), Color::NONE);
        assert_ne!(slot_glow(false, true, None), Color::NONE);
    }

    fn piece(plus: u8, equipped: bool, slot: u8) -> GearInfo {
        GearInfo {
            id: 3,
            slot,
            weapon_id: 0,
            base: "Iron Helmet".into(),
            name: "Iron Helmet".into(),
            rarity: 0,
            item_level: 3,
            dmg: 0,
            def: 10,
            hp: 0,
            crit_pct: 0,
            equipped,
            plus,
            progress: 0,
        }
    }

    #[test]
    fn plus_badges_and_tooltips() {
        assert_eq!(plus_badge(&piece(0, true, ac::SLOT_HELMET)), "E");
        assert_eq!(plus_badge(&piece(0, false, ac::SLOT_HELMET)), "");
        assert_eq!(plus_badge(&piece(7, false, ac::SLOT_HELMET)), "+7");
        let tip = gear_tooltip(&piece(3, true, ac::SLOT_HELMET));
        assert!(tip.starts_with(&format!("{} +3", crate::net::forge::gear_label("Iron Helmet"))), "{tip}");
        assert!(tip.contains(&format!("Aprimoramento +3: +{} defesa", idlecore_core::upgrade::stat_bonus(10, 3))));
        assert!(upgrade_line(&piece(0, true, ac::SLOT_HELMET)).is_none());
    }

    #[test]
    fn special_weapons_explain_their_effect_and_upgrades_count_the_base() {
        let frost = GearInfo { weapon_id: 7, base: "Frost Sword".into(), dmg: 10, def: 0, ..piece(5, false, ac::SLOT_WEAPON) };
        let tip = gear_tooltip(&frost);
        assert!(tip.contains("Gelo: deixa o inimigo lento"), "{tip}");
        assert!(tip.contains(&format!("+{} dano", idlecore_core::upgrade::damage_bonus(20, 10, 5))), "{tip}");
        assert!(!gear_tooltip(&GearInfo { weapon_id: 2, ..frost }).contains("Gelo"));
    }

    #[test]
    fn arcane_items_are_tinted_by_grade() {
        assert_ne!(item_tint("Arcane:baixo"), item_tint("Arcane:altissimo"));
        assert_eq!(item_tint("Wood"), Color::WHITE);
    }

    #[test]
    fn the_weapon_key_walks_the_quick_bar() {
        let mut inv = Inventory::default();
        for (slot, id) in [(1, 11), (4, 14)] {
            inv.slots[HOTBAR_BASE + slot] = Some(gear_key(id));
            inv.gear.insert(gear_key(id), GearInfo { id, ..piece(0, false, ac::SLOT_WEAPON) });
        }
        inv.slots[HOTBAR_BASE + 2] = Some("Bread".into());
        inv.slots[HOTBAR_BASE + 3] = Some(gear_key(13));
        inv.gear.insert(gear_key(13), GearInfo { id: 13, ..piece(0, false, ac::SLOT_HELMET) });
        inv.slots[0] = Some(gear_key(20));
        inv.gear.insert(gear_key(20), GearInfo { id: 20, ..piece(0, false, ac::SLOT_WEAPON) });
        assert_eq!(next_weapon(&inv, None), Some((1, 11)));
        assert_eq!(next_weapon(&inv, Some(1)), Some((4, 14)));
        assert_eq!(next_weapon(&inv, Some(4)), Some((1, 11)));
        assert_eq!(next_weapon(&Inventory::default(), None), None);
    }

    #[test]
    fn layout_round_trips_and_drops_duplicates() {
        let mut slots: [Option<String>; TOTAL_SLOTS] = std::array::from_fn(|_| None);
        slots[3] = Some("Rope".into());
        slots[HOTBAR_BASE] = Some("gear:7".into());
        let back = decode_layout(&encode_layout(&slots)).unwrap();
        assert_eq!(back, slots);
        let dup = decode_layout(r#"["Rope","Rope",null]"#).unwrap();
        assert_eq!(dup[0].as_deref(), Some("Rope"));
        assert!(dup[1].is_none());
        assert!(decode_layout("not json").is_none());
    }

    #[test]
    fn the_bag_grid_has_no_loose_cells() {
        assert_eq!((HOTBAR_BASE % BAG_COLS, HOTBAR_BASE % PHONE_COLS), (0, 0));
        assert!(TOTAL_SLOTS > ac::GEAR_BAG_CAP + ROW);
    }

    #[test]
    fn a_layout_from_the_smaller_bag_keeps_its_quick_bar() {
        let mut old: Vec<Option<String>> = vec![None; OLD_TOTAL];
        old[2] = Some("Wood".into());
        old[OLD_TOTAL - ROW] = Some("gear:7".into());
        old[OLD_TOTAL - 1] = Some("Bread".into());
        let now = decode_layout(&encode_layout(&old)).unwrap();
        assert_eq!(now[2].as_deref(), Some("Wood"));
        assert_eq!(now[HOTBAR_BASE].as_deref(), Some("gear:7"));
        assert_eq!(now[TOTAL_SLOTS - 1].as_deref(), Some("Bread"));
        assert_eq!(now.iter().flatten().count(), 3);
    }
}
