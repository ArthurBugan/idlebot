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
use crate::net::gen::equip_vehicle_reducer::equip_vehicle;
use crate::net::gen::equip_weapon_reducer::equip_weapon;
use crate::net::gen::place_station_reducer::place_station;
use crate::net::gen::gather_object_reducer::gather_object;
use crate::net::gen::world_object_table::WorldObjectTableAccess;
use crate::player::ClientPlayer;
use crate::plugins::player::PhysicsBody;
use crate::ui::panel::{CommandPanel, Tab, TabContent};
use crate::ui::theme;
use bevy::picking::hover::Hovered;
use crate::world_floor::ActionTarget;

#[derive(Resource, Default)]
pub struct ItemIcons {
    pub by_item: std::collections::HashMap<String, Handle<Image>>,
}

pub fn load_item_icons(
    mut commands: Commands,
    props: Option<Res<crate::world_floor::PropTextures>>,
    td: Option<Res<crate::net::td::TdTextures>>,
    sliced: Res<crate::slice::SlicedAtlas>,
    mut done: Local<bool>,
) {
    if *done {
        return;
    }
    let Some(props) = props.as_ref() else { return };
    if !props.ready {
        return;
    }
    let Some(td) = td.filter(|t| t.ready) else {
        return;
    };
    let mut by_item = std::collections::HashMap::new();
    by_item.insert("Seed".to_string(), props.icon_seed.clone());
    by_item.insert("Wood".to_string(), props.icon_wood.clone());
    by_item.insert("Stone".to_string(), props.icon_stone.clone());
    by_item.insert("Grass".to_string(), props.icon_grass.clone());
    by_item.insert("Log".to_string(), props.icon_log.clone());
    by_item.insert("Pickaxe".to_string(), props.icon_pickaxe.clone());
    by_item.insert("Axe".to_string(), props.icon_axe.clone());
    by_item.insert("Shovel".to_string(), props.icon_shovel.clone());
    by_item.insert("Hoe".to_string(), props.icon_hoe.clone());
    by_item.insert("WateringCan".to_string(), props.icon_watering_can.clone());
    by_item.insert("Workbench".to_string(), props.bench.clone());
    by_item.insert("CapitalCore".to_string(), td.icon_core.clone());
    by_item.insert("MetalPart".to_string(), td.icon_part.clone());
    by_item.insert("Bone".to_string(), td.icon_bone.clone());
    by_item.insert("SlimeGel".to_string(), td.icon_gel.clone());
    by_item.insert("Arrow".to_string(), props.icon_arrow_item.clone());
    for w in idlecore_core::player_combat::weapons() {
        if let Some(icon) = props.weapon_icons.get(&w.name) {
            by_item.insert(w.name.clone(), icon.clone());
        }
    }
    for a in idlecore_core::player_combat::armors() {
        if let Some(icon) = props.armor_icons.get(&a.name) {
            by_item.insert(a.name.clone(), icon.clone());
        }
    }
    by_item.insert("Charm".to_string(), td.icon_part.clone());
    by_item.insert("BoneBarricade".to_string(), td.icon_barricade.clone());
    by_item.insert("ArrowTower".to_string(), td.icon_arrow.clone());
    by_item.insert("Ballista".to_string(), td.icon_ballista.clone());
    by_item.insert("Horse".to_string(), props.icon_horse.clone());
    for v in ["Bicycle", "Car", "Scooter", "Motorcycle", "Boat", "Airplane"] {
        by_item.insert(v.to_string(), props.icon_car.clone());
    }
    use crate::world_floor::atlas as a;
    use idlecore_core::crafting as cr;
    let extra = [
        (cr::STICK, a::ICON_STICK),
        (cr::FIBER, a::G_TUFT),
        (cr::PEBBLE, a::ICON_PEBBLE),
        (cr::ROPE, a::ICON_ROPE),
        (cr::LEATHER, a::ICON_LEATHER),
        (cr::FEATHER, a::ICON_FEATHER),
        (cr::SPORE, a::ICON_SPORE),
        (cr::MUSHROOM, a::G_MUSH_TAN),
        (cr::COAL, a::ICON_COAL),
        (cr::COPPER_ORE, a::ICON_COPPER_ORE),
        (cr::IRON_ORE, a::ICON_IRON_ORE),
        (cr::COPPER_INGOT, a::ICON_COPPER_INGOT),
        (cr::IRON_INGOT, a::ICON_IRON_INGOT),
        (cr::GOLD_ORE, a::ICON_GOLD_ORE),
        (cr::GOLD_INGOT, a::ICON_GOLD_INGOT),
        (cr::BANDAGE, a::ICON_BANDAGE),
        (cr::POTION, a::ICON_POTION),
        (cr::FURNACE, a::FURNACE),
        (cr::ANVIL, a::ANVIL),
    ];
    for (item, key) in extra {
        let Some(h) = sliced.items.get(key) else { return };
        by_item.insert(item.to_string(), h.clone());
    }
    for item in crate::food_art::icon_items() {
        let Some(h) = sliced.items.get(&crate::food_art::item_key(&item)) else { return };
        by_item.insert(item, h.clone());
    }
    for (piece, wood_name) in [("Helmet", "Wood Helmet"), ("Chestplate", "Wood Chestplate"), ("Leggings", "Wood Leggings"), ("Boots", "Wood Boots")] {
        if let Some(icon) = by_item.get(wood_name).cloned() {
            by_item.insert(format!("Leather {piece}"), icon);
        }
    }
    commands.insert_resource(ItemIcons { by_item });
    *done = true;
}

const SLOT_SIZE: f32 = 48.0;
const HOTBAR_W: f32 = SLOT_SIZE * 9.0 + 4.0 * 9.0;
const CELL_SIZE: f32 = 44.0;
pub(crate) const HOTBAR_BASE: usize = 27;
const TOTAL_SLOTS: usize = 36;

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
    pub held: Option<String>,
    pub counts: std::collections::HashMap<String, u64>,
    pub gear: std::collections::HashMap<String, GearInfo>,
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
            held: None,
            counts: std::collections::HashMap::new(),
            gear: std::collections::HashMap::new(),
        }
    }
}

impl Inventory {
    pub fn active_item(&self) -> Option<&String> {
        self.slots[HOTBAR_BASE + self.active].as_ref()
    }
}

fn item_badge(item: &str) -> (Color, &'static str) {
    match item {
        "Seed" => (Color::srgb(0.52, 0.78, 0.34), "Se"),
        "Wood" => (Color::srgb(0.72, 0.50, 0.28), "Wo"),
        "Stone" => (Color::srgb(0.68, 0.68, 0.74), "St"),
        "Grass" => (Color::srgb(0.45, 0.72, 0.32), "Gr"),
        "Log" => (Color::srgb(0.55, 0.38, 0.22), "Lo"),
        "Workbench" => (Color::srgb(0.80, 0.62, 0.34), "Wb"),
        "Pickaxe" => (Color::srgb(0.55, 0.62, 0.72), "Pi"),
        "Axe" => (Color::srgb(0.62, 0.55, 0.45), "Ax"),
        "Shovel" => (Color::srgb(0.50, 0.58, 0.62), "Sh"),
        "Hoe" => (Color::srgb(0.58, 0.50, 0.58), "Ho"),
        "WateringCan" => (Color::srgb(0.45, 0.62, 0.85), "Wc"),
        "Horse" => (Color::srgb(0.40, 0.44, 0.54), "Ho"),
        "Bicycle" => (Color::srgb(0.40, 0.44, 0.54), "Ca"),
        "Car" => (Color::srgb(0.40, 0.44, 0.54), "Ca"),
        "Scooter" => (Color::srgb(0.40, 0.44, 0.54), "Sc"),
        "Motorcycle" => (Color::srgb(0.40, 0.44, 0.54), "Mo"),
        "Boat" => (Color::srgb(0.40, 0.44, 0.54), "Bo"),
        "Airplane" => (Color::srgb(0.40, 0.44, 0.54), "Ai"),
        _ => (Color::srgb(0.6, 0.6, 0.65), "?"),
    }
}

#[derive(Component)]
pub(crate) struct HotbarSlot(pub(crate) usize);

#[derive(Component)]
pub(crate) struct InvSlot(pub(crate) usize);

#[derive(Component)]
pub(crate) struct EquipSlot(pub u8);

pub fn item_tint(name: &str) -> Color {
    match idlecore_core::upgrade::grade_of_item(name) {
        Some(g) => {
            let [r, gr, b] = g.tint();
            Color::srgb(r, gr, b)
        }
        None if name == "Grass" => Color::srgb(0.42, 0.72, 0.38),
        None => Color::WHITE,
    }
}

pub fn plus_badge(g: &GearInfo) -> String {
    match (g.plus, g.equipped) {
        (0, true) => "E".to_string(),
        (0, false) => String::new(),
        (n, _) => format!("+{n}"),
    }
}

pub fn upgrade_line(g: &GearInfo) -> Option<String> {
    if g.plus == 0 {
        return None;
    }
    let base = if idlecore_core::upgrade::boosts_damage(g.slot) { g.dmg } else { g.def };
    let stat = if idlecore_core::upgrade::boosts_damage(g.slot) { "dano" } else { "defesa" };
    Some(format!("Aprimoramento +{}: +{} {stat}", g.plus, idlecore_core::upgrade::stat_bonus(base, g.plus)))
}

fn gear_tooltip(g: &GearInfo) -> String {
    let mut lines = vec![
        idlecore_core::upgrade::plus_name(&g.name, g.plus),
        format!(
            "{} · {} · nível {}",
            crate::net::loot::rarity_label(g.rarity),
            ac::slot_name(g.slot),
            g.item_level
        ),
    ];
    if g.item_level > 2 {
        lines.push(format!("Requer nível {}", g.item_level - 2));
    }
    if g.slot == ac::SLOT_WEAPON {
        if let Some(w) = idlecore_core::player_combat::weapon(g.weapon_id) {
            lines.push(format!("Dano base {}", w.dmg));
        }
    }
    let mut bonus = Vec::new();
    if g.dmg > 0 {
        bonus.push(format!("+{} dano", g.dmg));
    }
    if g.def > 0 {
        bonus.push(format!("+{} defesa", g.def));
    }
    if g.hp > 0 {
        bonus.push(format!("+{} vida", g.hp));
    }
    if g.crit_pct > 0 {
        bonus.push(format!("{}% crítico", g.crit_pct));
    }
    if !bonus.is_empty() {
        lines.push(bonus.join(" · "));
    }
    if let Some(line) = upgrade_line(g) {
        lines.push(line);
    }
    if g.progress > 0 {
        lines.push(format!("Progresso arcano {}%", g.progress));
    }
    lines.push(if g.equipped { "Equipado".to_string() } else { String::new() });
    lines.push(format!(
        "[Botão direito] {} · [Shift + direito] Desmontar",
        if g.equipped { "Tirar" } else { "Equipar" }
    ));
    lines.retain(|l| !l.is_empty());
    lines.join("\n")
}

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
struct ChestRowList;

#[derive(Component)]
struct ChestRow {
    chest_id: u64,
    item: String,
    count: u64,
}

#[derive(Component)]
struct ChestDepositBtn;

#[derive(Component)]
struct ActiveItemLabel;

#[derive(Component)]
struct ToastText;

#[derive(Component)]
struct ToastCard;

#[derive(Resource, Default)]
pub struct DragState {
    pub item: Option<String>,
    pub ghost: Option<Entity>,
}

#[derive(Component)]
struct DragGhost;

pub struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Inventory>()
            .init_resource::<TooltipRoot>()
            .init_resource::<ChestNear>()
            .init_resource::<DragState>()
            .add_systems(Startup, (spawn_hotbar, spawn_inventory_panel))
            .add_systems(Update, crate::status_hud::announce_rest)
            .add_systems(
                Update,
                (
                    load_item_icons,
                    sync_inventory,
                    update_slot_uis,
                    update_slot_tooltip,
                    update_chest_near,
                    update_chest_tab,
                    chest_row_clicks,
                    chest_deposit_click,
                    handle_inventory_input,
                    sync_inventory_from_panel,
                    handle_slot_clicks,
                    update_drag_ghost,
                    auto_unequip_on_deselect,
                    auto_equip_weapon_on_select,
                    update_toast,
                    handle_world_click,
                    update_hotbar_xp_bar,
                    update_hotbar_cooldown,
                    crate::status_hud::update_status,
                    crate::status_hud::hide_hud_until_login,
                ),
            )
            .add_systems(Update, (update_equip_slots, gear_right_click, update_gear_stats));
    }
}

fn slot_bundle(marker: impl Component, size: f32) -> impl Bundle {
    (
        marker,
        Button,
        Node {
            position_type: PositionType::Relative,
            width: Val::Px(size),
            height: Val::Px(size),
            margin: UiRect::all(Val::Px(2.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM + 1.0)),
            ..default()
        },
        BackgroundColor(SLOT_BG),
        theme::vgrad(Color::srgba(0.0, 0.0, 0.0, 0.42), Color::srgba(1.0, 0.9, 0.7, 0.04)),
        BorderColor::all(SLOT_BORDER),
        Outline::new(Val::Px(1.0), Val::ZERO, Color::srgba(0.85, 0.65, 0.4, 0.10)),
        BoxShadow::new(Color::NONE, Val::Px(0.0), Val::Px(0.0), Val::Px(0.0), Val::Px(8.0)),
        Hovered::default(),
        Interaction::default(),
    )
}

pub fn slot_border(picked: bool, active: bool, hovered: bool, rarity: Option<u8>) -> Color {
    if picked {
        PICKED_BORDER
    } else if active {
        ACTIVE_BORDER
    } else if hovered {
        SLOT_HOVER_BORDER
    } else {
        match rarity {
            Some(r) if r != ac::RARITY_COMMON => theme::rarity_frame(r),
            _ => SLOT_BORDER,
        }
    }
}

pub fn slot_glow(picked: bool, active: bool, rarity: Option<u8>) -> Color {
    if picked {
        PICKED_BORDER.with_alpha(0.55)
    } else if active {
        ACTIVE_BORDER.with_alpha(0.5)
    } else {
        rarity.and_then(theme::rarity_glow).unwrap_or(Color::NONE)
    }
}

fn spawn_texts(parent: &mut ChildSpawnerCommands, font: &Handle<Font>, _slot: usize) {
    parent.spawn((
        Name::new("slot-icon"),
        SlotIcon,
        Node {
            width: Val::Percent(78.0),
            height: Val::Percent(78.0),
            ..default()
        },
        ImageNode::default(),
        Visibility::Hidden,
    ));
    parent.spawn((
        SlotCount,
        Text::new(""),
        TextFont { font: FontSource::Handle(font.clone()), font_size: 13.0.into(), ..default() },
        TextColor(Color::srgb(1.0, 0.97, 0.88)),
        TextShadow { color: Color::srgba(0.0, 0.0, 0.0, 1.0), offset: Vec2::new(1.0, 1.0) },
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(3.0),
            bottom: Val::Px(0.0),
            ..default()
        },
        Pickable::IGNORE,
    ));
}

fn spawn_cooldown(parent: &mut ChildSpawnerCommands, font: &Handle<Font>, slot: usize) {
    parent
        .spawn((
            CooldownVeil(slot),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_SM)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            FocusPolicy::Pass,
            Pickable::IGNORE,
        ))
        .with_children(|veil| {
            veil.spawn((
                CooldownFill(slot),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    height: Val::Percent(0.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.02, 0.015, 0.01, 0.68)),
                FocusPolicy::Pass,
            ));
            veil.spawn((
                CooldownText(slot),
                Text::new(""),
                TextFont {
                    font: FontSource::Handle(font.clone()),
                    font_size: 15.0.into(),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.95, 0.82)),
                theme::deep_shadow(),
                FocusPolicy::Pass,
            ));
        });
}

fn spawn_hotbar(mut commands: Commands, asset_server: Res<AssetServer>, mut images: ResMut<Assets<Image>>) {
    let font: Handle<Font> = crate::ui::panel::ui_font();
    let hearts = crate::status_hud::heart_images(&mut images);
    commands.insert_resource(hearts.clone());
    commands
        .spawn((
            Name::new("hotbar"),
            crate::status_hud::GameHud,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(8.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|bar| {
            bar.spawn((
                ToastCard,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(184.0),
                    max_width: Val::Px(520.0),
                    padding: UiRect::axes(Val::Px(theme::SPACE_4 + 2.0), Val::Px(theme::SPACE_2 + 2.0)),
                    border: UiRect::new(Val::Px(3.0), Val::Px(1.0), Val::Px(1.0), Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                theme::vgrad(Color::srgba(0.16, 0.10, 0.07, 0.94), Color::srgba(0.08, 0.05, 0.04, 0.94)),
                BorderColor { left: Color::srgb(1.0, 0.55, 0.35), top: Color::srgba(1.0, 0.6, 0.4, 0.3), right: Color::srgba(1.0, 0.6, 0.4, 0.3), bottom: Color::srgba(1.0, 0.6, 0.4, 0.3) },
                theme::drop_shadow(),
                UiTransform::default(),
                Visibility::Hidden,
            ))
            .with_child((
                ToastText,
                Text::new(""),
                TextLayout::new(Justify::Center, bevy::text::LineBreak::WordBoundary),
                TextFont { font: FontSource::Handle(font.clone()), font_size: 14.0.into(), ..default() },
                TextColor(Color::srgb(1.0, 0.86, 0.66)),
                theme::shadow(),
            ));
            bar.spawn((
                ActiveItemLabel,
                Text::new(""),
                TextFont {
                    font: FontSource::Handle(font.clone()),
                    font_size: theme::FONT_HEADING.into(),
                    ..default()
                },
                TextColor(theme::TEXT_TITLE),
                theme::deep_shadow(),
            ));
            bar.spawn((
                Name::new("hud-console"),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(theme::SPACE_2),
                    padding: UiRect::new(Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_3), Val::Px(theme::SPACE_2), Val::Px(theme::SPACE_3)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::RADIUS_LG)),
                    ..default()
                },
                theme::vgrad(theme::HUD_PLATE_TOP, theme::HUD_PLATE_BOTTOM),
                BorderColor { top: theme::GOLD.with_alpha(0.35), left: theme::GOLD.with_alpha(0.5), right: theme::GOLD.with_alpha(0.5), bottom: theme::GOLD },
                Outline::new(Val::Px(1.0), Val::ZERO, Color::srgba(0.0, 0.0, 0.0, 0.6)),
                BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.45), Val::Px(0.0), Val::Px(4.0), Val::Px(0.0), Val::Px(16.0)),
            ))
            .with_children(|console| {
                crate::status_hud::spawn_status_row(console, &font, &hearts, HOTBAR_W);
                console
                    .spawn((
                        Name::new("hotbar-xp"),
                        Node {
                            width: Val::Px(HOTBAR_W),
                            height: Val::Px(16.0),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(theme::SPACE_3),
                            ..default()
                        },
                    ))
                    .with_children(|row| {
                        row.spawn((
                            Node {
                                height: Val::Px(16.0),
                                padding: UiRect::horizontal(Val::Px(6.0)),
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                ..default()
                            },
                            theme::vgrad(Color::srgb(0.36, 0.27, 0.12), Color::srgb(0.20, 0.14, 0.06)),
                            BorderColor::all(theme::GOLD.with_alpha(0.8)),
                        ))
                        .with_child((
                            Text::new("Nv 1"),
                            TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_LABEL.into(), ..default() },
                            TextColor(theme::GOLD_BRIGHT),
                            theme::shadow(),
                            XpLevelText,
                        ));
                        row.spawn((Node { flex_grow: 1.0, ..theme::bar_track_node(8.0) }, theme::bar_track_paint()))
                            .with_child((XpBarFill, theme::bar_fill(Color::srgb(0.70, 0.95, 0.40), Color::srgb(0.30, 0.62, 0.16), 0.0)));
                        row.spawn((
                            Text::new("0 / 100"),
                            TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_LABEL.into(), ..default() },
                            TextColor(theme::TEXT_BODY),
                            theme::shadow(),
                            XpNeededText,
                        ));
                    });
                console
                    .spawn((
                        Name::new("hotbar-slots"),
                        Node {
                            display: Display::Flex,
                            justify_content: JustifyContent::Center,
                            padding: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.35)),
                    ))
                    .with_children(|row| {
                        for i in 0..9 {
                            row.spawn(slot_bundle(HotbarSlot(i), SLOT_SIZE))
                                .with_children(|cell| {
                                    spawn_texts(cell, &font, i);
                                    spawn_cooldown(cell, &font, i);
                                    cell.spawn((
                                        Text::new((i + 1).to_string()),
                                        TextFont { font: FontSource::Handle(font.clone()), font_size: 10.0.into(), ..default() },
                                        TextColor(Color::srgba(1.0, 0.92, 0.75, 0.7)),
                                        theme::shadow(),
                                        Node { position_type: PositionType::Absolute, left: Val::Px(4.0), top: Val::Px(1.0), ..default() },
                                        Pickable::IGNORE,
                                    ));
                                });
                        }
                    });
            });
        });
}

#[derive(Component)]
struct XpLevelText;

#[derive(Component)]
struct GearStatsText;

fn update_gear_stats(player: Query<&ClientPlayer>, mut text: Query<&mut Text, With<GearStatsText>>) {
    let (Ok(p), Ok(mut t)) = (player.single(), text.single_mut()) else { return };
    let want = if p.gear_dmg + p.gear_def + p.gear_hp + p.gear_crit > 0 {
        format!("Dano +{}  ·  Defesa +{}  ·  Vida +{}  ·  Crítico {}%", p.gear_dmg, p.gear_def, p.gear_hp, p.gear_crit)
    } else {
        "Sem bônus de equipamento".to_string()
    };
    if t.0 != want {
        t.0 = want;
    }
}

#[derive(Component)]
struct XpNeededText;

#[derive(Component)]
struct XpBarFill;

#[derive(Component)]
struct CooldownVeil(pub usize);

#[derive(Component)]
struct CooldownFill(pub usize);

#[derive(Component)]
struct CooldownText(pub usize);

fn update_hotbar_xp_bar(
    player: Query<&ClientPlayer>,
    time: Res<Time>,
    mut throttle: Local<f32>,
    mut fills: Query<&mut theme::SmoothFill, With<XpBarFill>>,
    mut texts: ParamSet<(
        Query<&mut Text, With<XpLevelText>>,
        Query<&mut Text, With<XpNeededText>>,
    )>,
) {
    *throttle += time.delta_secs();
    if *throttle < 0.25 {
        return;
    }
    let Ok(player) = player.single() else {
        return;
    };
    *throttle = 0.0;

    let (level, into, needed, frac) = idlecore_core::progression::level_progress(player.xp);
    if let Ok(mut fill) = fills.single_mut() {
        fill.set(frac);
    }
    if let Ok(mut level_text) = texts.p0().single_mut() {
        level_text.set_if_neq(Text(format!("Nv {level}")));
    }
    if let Ok(mut needed_text) = texts.p1().single_mut() {
        needed_text.set_if_neq(Text(format!("{into} / {needed}")));
    }
}

fn unix_now_secs() -> u64 {
    crate::time_ext::now_unix_secs()
}

fn update_hotbar_cooldown(
    player: Query<&ClientPlayer>,
    inventory: Res<Inventory>,
    mut veils: Query<(&CooldownVeil, &mut Node)>,
    mut fills: Query<(&mut Node, &CooldownFill), Without<CooldownVeil>>,
    mut texts: Query<(&mut Text, &CooldownText), (Without<CooldownFill>, Without<CooldownVeil>)>,
) {
    let Ok(p) = player.single() else {
        return;
    };
    let now = unix_now_secs();
    let left = p.action_cd_until_utc.saturating_sub(now);
    let total = idlecore_core::actions::ACTION_COOLDOWN_SECS as f32;
    let frac = (left as f32 / total).clamp(0.0, 1.0);
    let on = left > 0;

    for (veil, mut node) in &mut veils {
        let want = if on && veil.0 == inventory.active {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != want {
            node.display = want;
        }
    }

    for (mut fill, which) in &mut fills {
        if which.0 == inventory.active {
            if fill.height != Val::Percent(100.0 * frac) {
                fill.height = Val::Percent(100.0 * frac);
            }
        }
    }

    for (mut text, which) in &mut texts {
        if which.0 == inventory.active {
            text.set_if_neq(Text(if left > 0 { format!("{left}s") } else { "".into() }));
        }
    }
}

fn spawn_inventory_panel(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: Handle<Font> = crate::ui::panel::ui_font();
    let panel_id = commands
        .spawn((
            Name::new("inventory-tab"),
            TabContent(Tab::Inventory),
            Node {
                width: Val::Px(9.0 * (CELL_SIZE + 4.0) + 20.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|panel| {
            panel
                .spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), ..default() })
                .with_children(|h| {
                    h.spawn(theme::section_header_in(Node { flex_grow: 1.0, ..theme::section_header_node() }, "Equipamento"));
                    h.spawn((
                        GearStatsText,
                        Text::new(""),
                        TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_LABEL.into(), ..default() },
                        TextColor(theme::TEXT_GOLD),
                        theme::shadow(),
                        Node { margin: UiRect::top(Val::Px(theme::SPACE_2)), ..default() },
                    ));
                });
            panel
                .spawn((theme::card_paint(), Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_4), padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_3)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)), ..default() }))
                .with_children(|card| {
                    card.spawn(Node { column_gap: Val::Px(theme::SPACE_2), ..default() })
                        .with_children(|row| {
                            for slot in ac::EQUIP_SLOTS {
                                row.spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    row_gap: Val::Px(1.0),
                                    ..default()
                                })
                                .with_children(|col| {
                                    col.spawn(slot_bundle(EquipSlot(slot), CELL_SIZE))
                                        .with_children(|cell| spawn_texts(cell, &font, 0));
                                    col.spawn((
                                        Text::new(ac::slot_name(slot)),
                                        TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_CAPTION.into(), ..default() },
                                        TextColor(theme::TEXT_MUTED),
                                    ));
                                });
                            }
                        });
                    card.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, row_gap: Val::Px(theme::SPACE_2), ..default() })
                        .with_children(|m| {
                            m.spawn((
                                crate::mastery_hud::MasteryText,
                                Text::new(""),
                                TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_LABEL.into(), ..default() },
                                TextColor(theme::TEXT_BODY),
                                theme::shadow(),
                            ));
                            m.spawn(theme::bar_track(7.0))
                                .with_child((crate::mastery_hud::MasteryBarFill, theme::bar_fill(Color::srgb(0.72, 0.88, 1.0), Color::srgb(0.30, 0.52, 0.85), 0.0)));
                        });
                });
            crate::upgrade_ui::spawn_box(panel);
            for row in 0..4 {
                if row == 0 || row == 3 {
                    panel.spawn(theme::section_header_in(
                        Node { margin: UiRect::new(Val::ZERO, Val::ZERO, Val::Px(if row == 3 { 6.0 } else { 2.0 }), Val::Px(2.0)), ..theme::section_header_node() },
                        if row == 0 { "Mochila" } else { "Barra rápida  [1–9]" },
                    ));
                }
                panel
                    .spawn((Node {
                        display: Display::Flex,
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(0.0),
                        ..default()
                    },))
                    .with_children(|row_node| {
                        for col in 0..9 {
                            let idx = row * 9 + col;
                            row_node
                                .spawn(slot_bundle(InvSlot(idx), CELL_SIZE))
                                .with_children(|cell| spawn_texts(cell, &font, idx));
                        }
                    });
            }
            panel.spawn(theme::divider());
            panel.spawn((
                Text::new("Clique em dois espaços para trocar · Botão direito equipa · [T] usa"),
                TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_CAPTION.into(), ..default() },
                TextColor(theme::TEXT_MUTED),
                Node { align_self: AlignSelf::Center, ..default() },
            ));
        })
        .id();

    let chest_id = commands
        .spawn((
            Name::new("chest-tab"),
            ChestTabRoot,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                margin: UiRect::top(Val::Px(6.0)),
                border: UiRect::top(Val::Px(1.0)),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|tab| {
            tab.spawn((
                Text::new("Baú"),
                TextFont { font: FontSource::Handle(font.clone()), font_size: 13.0.into(), ..default() },
                TextColor(Color::srgb(0.85, 0.66, 0.28)),
            ));
            tab.spawn((
                Button,
                Interaction::default(),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(22.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(5.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.16, 0.32, 0.2)),
                BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                ChestDepositBtn,
            ))
            .with_child((
                Text::new("Guardar tudo do item ativo"),
                TextFont { font: FontSource::Handle(font.clone()), font_size: 13.0.into(), ..default() },
                TextColor(TEXT_COLOR),
            ));
            tab.spawn((
                Name::new("chest-rows"),
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    width: Val::Percent(100.0),
                    ..default()
                },
                ChestRowList,
            ));
        })
        .id();
    commands.entity(panel_id).add_child(chest_id);

    let tip_id = commands
        .spawn((
            Name::new("slot-tooltip"),
            SlotTooltip,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                max_width: Val::Px(320.0),
                padding: UiRect::axes(Val::Px(theme::SPACE_4), Val::Px(theme::SPACE_3)),
                border: UiRect::new(Val::Px(1.0), Val::Px(1.0), Val::Px(3.0), Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(theme::RADIUS_MD)),
                ..default()
            },
            theme::vgrad(Color::srgba(0.15, 0.105, 0.08, 0.98), Color::srgba(0.07, 0.05, 0.04, 0.98)),
            BorderColor::all(theme::GOLD),
            Outline::new(Val::Px(1.0), Val::ZERO, theme::INK),
            theme::drop_shadow(),
            Text::new(""),
            TextFont { font: FontSource::Handle(font.clone()), font_size: theme::FONT_BODY.into(), ..default() },
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordBoundary),
            TextColor(theme::TEXT_BODY),
            theme::shadow(),
            Visibility::Hidden,
            GlobalZIndex(10_000),
        ))
        .id();
    commands.insert_resource(TooltipRoot(Some(tip_id)));
}

fn update_chest_near(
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

fn update_chest_tab(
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

fn chest_row_clicks(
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

fn chest_deposit_click(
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

fn update_slot_tooltip(
    inv: Res<Inventory>,
    view: Res<crate::net::forge::CraftView>,
    tooltip: Res<TooltipRoot>,
    mut tip: Query<(&mut Text, &mut Node, &mut Visibility, &mut BorderColor, &ComputedNode), With<SlotTooltip>>,
    hot_q: Query<(&Interaction, &HotbarSlot)>,
    inv_q: Query<(&Interaction, &InvSlot)>,
    equip_q: Query<(&Interaction, &EquipSlot)>,
    windows: Query<&Window>,
) {
    let Some(entity) = tooltip.0 else { return };
    let Ok((mut text, mut node, mut vis, mut border, computed)) = tip.get_mut(entity) else {
        return;
    };
    let hovered = hot_q
        .iter()
        .find(|(i, _)| **i == Interaction::Hovered)
        .map(|(_, s)| HOTBAR_BASE + s.0)
        .or_else(|| {
            inv_q
                .iter()
                .find(|(i, _)| **i == Interaction::Hovered)
                .map(|(_, s)| s.0)
        });

    let worn = equip_q
        .iter()
        .find(|(i, _)| **i == Interaction::Hovered)
        .and_then(|(_, s)| inv.equipped_in(s.0).map(|g| gear_key(g.id)).or_else(|| Some(format!("empty:{}", s.0))));
    let show = worn
        .or_else(|| hovered.and_then(|idx| inv.slots[idx].clone()))
        .map(|item| {
            if let Some(slot) = item.strip_prefix("empty:").and_then(|s| s.parse::<u8>().ok()) {
                return (format!("{} — vazio", ac::slot_name(slot)), None);
            }
            if let Some(g) = inv.gear.get(&item) {
                return (gear_tooltip(g), Some(g.rarity));
            }
            let count = inv.counts.get(item.as_str()).copied().unwrap_or(0);
            let name = normalize_item_name(&item);
            let mut label = format!("{} ×{}", crate::net::forge::display_label(name), count);
            if idlecore_core::blueprints::scroll_of(name).is_some() {
                label.push_str("\nSegure e aperte [T] para aprender a receita.\nPode ser vendido ou trocado.");
            }
            let uses: Vec<&str> = idlecore_core::crafting::used_in(name)
                .filter(|r| view.recipes.contains(r.id))
                .map(|r| r.label)
                .collect();
            if !uses.is_empty() {
                let shown = uses.iter().take(4).copied().collect::<Vec<_>>().join(", ");
                let more = if uses.len() > 4 { format!(" +{}", uses.len() - 4) } else { String::new() };
                label.push_str(&format!("\nUsado em: {shown}{more}"));
            }
            (label, None)
        });
    let window = windows.single().ok();
    let cursor = window.and_then(|w| w.cursor_position());
    let screen = window.map(|w| Vec2::new(w.width(), w.height())).unwrap_or(Vec2::splat(f32::MAX));
    let size = computed.size() * computed.inverse_scale_factor();
    match (show, cursor) {
        (Some((label, rarity)), Some(cursor)) => {
            if text.0 != label {
                text.set_if_neq(Text(label));
            }
            let edge = rarity.map(theme::rarity_frame).unwrap_or(theme::GOLD);
            let want_border = BorderColor { top: edge, left: edge.with_alpha(0.6), right: edge.with_alpha(0.6), bottom: edge.with_alpha(0.6) };
            if *border != want_border {
                *border = want_border;
            }
            let want = Visibility::Visible;
            if *vis != want {
                *vis = want;
            }
            let at = tooltip_anchor(cursor, size, screen);
            let left = Val::Px(at.x);
            let top = Val::Px(at.y);
            if node.left != left {
                node.left = left;
            }
            if node.top != top {
                node.top = top;
            }
        }
        _ => {
            let want = Visibility::Hidden;
            if *vis != want {
                *vis = want;
            }
        }
    }
}

pub fn tooltip_anchor(cursor: Vec2, size: Vec2, screen: Vec2) -> Vec2 {
    let mut x = cursor.x + 16.0;
    let mut y = cursor.y + 12.0;
    if x + size.x > screen.x - 4.0 {
        x = (cursor.x - size.x - 12.0).max(4.0);
    }
    if y + size.y > screen.y - 4.0 {
        y = (cursor.y - size.y - 8.0).max(4.0);
    }
    Vec2::new(x, y)
}

fn handle_inventory_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut inv: ResMut<Inventory>,
) {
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

fn sync_inventory_from_panel(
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

fn is_vehicle_item(name: &str) -> bool {
    matches!(
        name,
        "Horse" | "Bicycle" | "Car" | "Scooter" | "Motorcycle" | "Boat" | "Airplane"
    )
}

pub fn normalize_item_name<'a>(name: &'a str) -> &'a str {
    match name {
        "Bicycle" | "Car" => "Horse",
        other => other,
    }
}

fn toggle_vehicle_equip(
    name: &str,
    player_q: &Query<&ClientPlayer, With<PhysicsBody>>,
    net: &mut ResMut<crate::net::plugin::Net>,
) {
    if let Ok(player) = player_q.single() {
        let name = normalize_item_name(name);
        let equipped = player
            .owned_vehicle
            .as_ref()
            .map(|v| v.display_name() == name)
            .unwrap_or(false);
        let tx = net.sender();
        let target = if equipped {
            "None".to_string()
        } else {
            name.to_string()
        };
        send_reducer(
            net,
            |r| r.equip_vehicle_then(target, reducer_report("equip_vehicle", tx.clone(), 0)),
        );
    }
}

fn auto_unequip_on_deselect(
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

    if prev_was_vehicle && !curr_is_vehicle {
        let equipped = player_q
            .single()
            .ok()
            .and_then(|p| p.owned_vehicle.as_ref())
            .is_some();
        if equipped {
            let tx = net.sender();
            send_reducer(
                &mut net,
                |r| {
                    r.equip_vehicle_then(
                        "None".to_string(),
                        reducer_report("equip_vehicle", tx.clone(), 0),
                    )
                },
            );
        }
    } else if curr_is_vehicle && !prev_was_vehicle {
        let already = player_q
            .single()
            .ok()
            .and_then(|p| p.owned_vehicle.as_ref())
            .map(|v| {
                v.display_name() == curr_item.as_deref().map(normalize_item_name).unwrap_or("")
            })
            .unwrap_or(false);
        if !already {
            if let Some(name) = curr_item {
                let tx = net.sender();
                send_reducer(
                    &mut net,
                    |r| {
                        r.equip_vehicle_then(
                            name,
                            reducer_report("equip_vehicle", tx.clone(), 0),
                        )
                    },
                );
            }
        }
    }
    *prev_active = active;
}

fn auto_equip_weapon_on_select(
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

fn layout_key(address: &str) -> String {
    let safe: String = address.chars().filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-').collect();
    format!("idlebot_inventory_{safe}")
}

pub fn encode_layout(slots: &[Option<String>]) -> String {
    serde_json::to_string(slots).unwrap_or_default()
}

pub fn decode_layout(text: &str) -> Option<[Option<String>; TOTAL_SLOTS]> {
    let saved: Vec<Option<String>> = serde_json::from_str(text).ok()?;
    let mut out: [Option<String>; TOTAL_SLOTS] = std::array::from_fn(|_| None);
    let mut seen = std::collections::HashSet::new();
    for (i, slot) in saved.into_iter().take(TOTAL_SLOTS).enumerate() {
        if let Some(name) = slot {
            if seen.insert(name.clone()) {
                out[i] = Some(name);
            }
        }
    }
    Some(out)
}

#[cfg(not(target_arch = "wasm32"))]
fn load_layout(address: &str) -> Option<String> {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    std::fs::read_to_string(std::path::Path::new(&home).join(format!(".{}.json", layout_key(address)))).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn store_layout(address: &str, text: &str) {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let _ = std::fs::write(std::path::Path::new(&home).join(format!(".{}.json", layout_key(address))), text);
}

#[cfg(target_arch = "wasm32")]
fn load_layout(address: &str) -> Option<String> {
    web_sys::window()?.local_storage().ok()??.get_item(&layout_key(address)).ok()?
}

#[cfg(target_arch = "wasm32")]
fn store_layout(address: &str, text: &str) {
    if let Some(Ok(Some(storage))) = web_sys::window().map(|w| w.local_storage()) {
        let _ = storage.set_item(&layout_key(address), text);
    }
}

#[derive(Default)]
struct LayoutMemory {
    restored_for: Option<String>,
    last_saved: String,
}

fn sync_inventory(
    time: Res<Time>,
    net: Res<crate::net::plugin::Net>,
    mut inv: ResMut<Inventory>,
    mut next_run: Local<f64>,
    mut layout: Local<LayoutMemory>,
) {
    if time.elapsed_secs_f64() < *next_run {
        return;
    }
    *next_run = time.elapsed_secs_f64() + 0.25;
    let conn_guard = net.conn.lock().unwrap();
    let Some(conn) = conn_guard.as_ref() else { return };
    let Some(mine) = net.address.clone() else { return };

    inv.counts.clear();
    for row in conn.db.player_item().iter() {
        if row.player == mine && row.count > 0 {
            inv.counts.insert(row.item.clone(), row.count);
        }
    }
    for row in conn.db.player_vehicle().iter() {
        if row.player == mine {
            inv.counts.entry(row.vehicle_type.clone()).or_insert(1);
        }
    }
    ARROWS.store(inv.counts.get("Arrow").copied().unwrap_or(0), std::sync::atomic::Ordering::Relaxed);
    let mut gear = std::collections::HashMap::new();
    let ups: std::collections::HashMap<u64, (u8, u32)> =
        conn.db.gear_upgrade().iter().filter(|u| u.owner == mine).map(|u| (u.gear_id, (u.level, u.progress))).collect();
    for g in conn.db.gear().iter() {
        if g.owner == mine {
            let key = gear_key(g.gear_id);
            inv.counts.insert(key.clone(), 1);
            gear.insert(
                key,
                GearInfo {
                    id: g.gear_id,
                    slot: g.slot,
                    weapon_id: g.weapon_id,
                    base: g.base.clone(),
                    name: g.name.clone(),
                    rarity: g.rarity,
                    item_level: g.item_level,
                    dmg: g.dmg,
                    def: g.def,
                    hp: g.hp,
                    crit_pct: g.crit_pct,
                    equipped: g.equipped,
                    plus: ups.get(&g.gear_id).map(|u| u.0).unwrap_or(0),
                    progress: ups.get(&g.gear_id).map(|u| u.1).unwrap_or(0),
                },
            );
        }
    }
    if inv.gear != gear {
        inv.gear = gear;
    }

    let mut counts = inv.counts.clone();
    counts.retain(|name, _| !inv.gear.get(name).is_some_and(|g| g.equipped));
    let restored = layout.restored_for.as_deref() == Some(mine.as_str());
    if !restored && !counts.is_empty() {
        if let Some(saved) = load_layout(&mine).as_deref().and_then(decode_layout) {
            inv.slots = saved;
        }
        layout.last_saved = encode_layout(&inv.slots);
        layout.restored_for = Some(mine.clone());
    }
    let mut placed: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut vacated: Vec<usize> = Vec::new();
    for (i, slot) in inv.slots.iter_mut().enumerate() {
        match slot {
            Some(name) if counts.contains_key(name) => {
                placed.insert(name.clone());
            }
            Some(_) => {
                vacated.push(i);
                *slot = None;
            }
            None => {}
        }
    }

    let mut names: Vec<&String> = counts.keys().collect();
    names.sort();
    for name in names {
        if placed.contains(name) {
            continue;
        }
        let piece = inv.gear.get(name).cloned();
        if piece.is_some() {
            if let Some(pos) = vacated.iter().position(|i| inv.slots[*i].is_none()) {
                let i = vacated.remove(pos);
                inv.slots[i] = Some(name.clone());
                continue;
            }
        }
        let bag_first = piece.is_some();
        let target = if bag_first {
            (0..HOTBAR_BASE).chain(HOTBAR_BASE..TOTAL_SLOTS).find(|i| inv.slots[*i].is_none())
        } else {
            (HOTBAR_BASE..TOTAL_SLOTS).chain(0..HOTBAR_BASE).find(|i| inv.slots[*i].is_none())
        };
        if let Some(i) = target {
            inv.slots[i] = Some(name.clone());
        }
    }
    if layout.restored_for.as_deref() == Some(mine.as_str()) && inv.picked.is_none() && inv.held.is_none() {
        let text = encode_layout(&inv.slots);
        if text != layout.last_saved {
            store_layout(&mine, &text);
            layout.last_saved = text;
        }
    }
}

fn handle_slot_clicks(
    mut inv: ResMut<Inventory>,
    mut net: ResMut<crate::net::plugin::Net>,
    player_q: Query<&ClientPlayer, With<PhysicsBody>>,
    target: Res<ActionTarget>,
    mut drag: ResMut<DragState>,
    mut commands: Commands,
    hotbar_q: Query<(&Interaction, &HotbarSlot), Changed<Interaction>>,
    inv_q: Query<(&Interaction, &InvSlot), Changed<Interaction>>,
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
        if *interaction != Interaction::Pressed {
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

fn try_place_station(net: &mut ResMut<crate::net::plugin::Net>, target: &ActionTarget, item: &str) {
    let hex_id = idlecore_core::grid::TileCoord::new(target.x, target.y).to_id();
    let (slot_x, slot_y) = (target.slot_x, target.slot_y);
    let tx = net.sender();
    let item = item.to_string();
    send_reducer(net, |r| {
        r.place_station_then(hex_id, slot_x, slot_y, item.clone(), reducer_report("place_station", tx.clone(), hex_id))
    });
}

fn update_drag_ghost(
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
        if let Some(cursor) = window.cursor_position() {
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

fn handle_world_click(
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
            if dx * dx + dy * dy < half_slot * half_slot && obj.kind == "CraftBench" {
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
fn update_slot_uis(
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

pub fn friendly_toast(line: &str) -> Option<String> {
    if !toast_worthy(line) {
        return None;
    }
    let msg = line.split_once(" FAILED: ").map(|(_, m)| m).unwrap_or(line).trim();
    if msg.ends_with("cooldown") {
        return None;
    }
    let pt = match msg {
        "Not logged in — connect first" => "Você não está conectado",
        "Out of range (1 hex)" | "Hex is out of interaction range (1 hex)" => "Longe demais",
        "Dead — respawn timer is still running" => "Você está caído, aguarde",
        "Hex is full" | "Hex full (max 8 players)" => "Este lugar está cheio",
        "That spot is already taken" => "Este espaço já está ocupado",
        "Not your item" => "Esse item não é seu",
        "Not enough items in your inventory" | "Not enough materials" => "Materiais insuficientes",
        "Slot is outside the selected hex" => "Fora da área selecionada",
        "You can only remove your own structures" => "Você só pode remover suas construções",
        "You already have a capital" => "Você já tem uma capital",
        "Place your capital first" => "Coloque sua capital primeiro",
        "Structure is already max level" => "Construção já está no nível máximo",
        "The chest does not hold that item" => "O baú não tem esse item",
        "Only the owner withdraws from a chest" | "Only the owner stores items here" => "Só o dono pode usar este baú",
        "Hex busy — another player is acting on it" => "Outro jogador está usando isto",
        "Hex occupied — closer player wins" => "Outro jogador chegou antes",
        other => other,
    };
    Some(pt.to_string())
}

pub fn toast_worthy(line: &str) -> bool {
    if line.contains("FAILED") || line.starts_with("Error") || line.starts_with("Disconnected") {
        return true;
    }
    !(line.contains(" ok") || line.starts_with("login:") || line.starts_with("Connected"))
}

const ERROR_TOAST_SECS: f32 = 3.5;

fn update_toast(
    net: Res<crate::net::plugin::Net>,
    time: Res<Time>,
    mut toast: Query<(&mut Text, &mut TextColor), With<ToastText>>,
    mut card: Query<(&mut Visibility, &mut UiTransform, &mut BackgroundGradient, &mut BorderColor), With<ToastCard>>,
    mut shown: Local<(String, f64)>,
) {
    let (Ok((mut text, mut color)), Ok((mut vis, mut xf, mut grad, mut border))) = (toast.single_mut(), card.single_mut()) else { return };
    if let Some(latest) = net.log.back().and_then(|l| friendly_toast(l)) {
        if latest != shown.0 {
            shown.0 = latest;
            shown.1 = time.elapsed_secs_f64();
        }
    }
    let age = (time.elapsed_secs_f64() - shown.1) as f32;
    if shown.0.is_empty() || age >= ERROR_TOAST_SECS {
        vis.set_if_neq(Visibility::Hidden);
        return;
    }
    if text.0 != shown.0 {
        text.0 = shown.0.clone();
    }
    let (alpha, dy) = theme::toast_motion(age, ERROR_TOAST_SECS);
    color.set_if_neq(TextColor(Color::srgb(1.0, 0.86, 0.66).with_alpha(alpha)));
    let want_grad = theme::vgrad(Color::srgba(0.16, 0.10, 0.07, 0.94 * alpha), Color::srgba(0.08, 0.05, 0.04, 0.94 * alpha));
    if *grad != want_grad {
        *grad = want_grad;
    }
    let edge = Color::srgba(1.0, 0.6, 0.4, 0.3 * alpha);
    let want_border = BorderColor { left: Color::srgb(1.0, 0.55, 0.35).with_alpha(alpha), top: edge, right: edge, bottom: edge };
    if *border != want_border {
        *border = want_border;
    }
    let want_xf = UiTransform { translation: Val2::px(0.0, dy), ..default() };
    if *xf != want_xf {
        *xf = want_xf;
    }
    vis.set_if_neq(Visibility::Inherited);
}

#[allow(clippy::type_complexity)]
fn equip_placeholder(slot: u8) -> &'static str {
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
fn update_equip_slots(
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
                *vis = Visibility::Visible;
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

fn gear_right_click(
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
    if shift {
        send_reducer(&mut net, |r| r.salvage_gear_then(id, reducer_report("salvage", tx, 0)));
    } else if g.equipped {
        send_reducer(&mut net, |r| r.unequip_gear_then(id, reducer_report("unequip", tx, 0)));
    } else {
        send_reducer(&mut net, |r| r.equip_gear_then(id, reducer_report("equip", tx, 0)));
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
        assert!(tip.starts_with("Iron Helmet +3"));
        assert!(tip.contains(&format!("Aprimoramento +3: +{} defesa", idlecore_core::upgrade::stat_bonus(10, 3))));
        assert!(upgrade_line(&piece(0, true, ac::SLOT_HELMET)).is_none());
    }

    #[test]
    fn arcane_items_are_tinted_by_grade() {
        assert_ne!(item_tint("Arcane:baixo"), item_tint("Arcane:altissimo"));
        assert_eq!(item_tint("Wood"), Color::WHITE);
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
}
