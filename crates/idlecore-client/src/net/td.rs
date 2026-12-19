use bevy::prelude::*;
use std::collections::{HashMap, HashSet};

use idlecore_core::defense_config as cfg;
use idlecore_core::grid::TileCoord;
use idlecore_core::grid::WorldGrid;
use idlecore_core::world_gen::WorldGenConfig;

use super::gen::*;
use spacetimedb_sdk::__codegen::TableLike;
use super::plugin::{Net, NetEvent};
use bevy::ui_widgets::Button;
use crate::player::PlayerTransform;
use crate::player::ClientPlayer;
use crate::ui::panel::{CommandPanel, Tab, TabContent};
use crate::world_floor::{atlas, prop_depth};
use super::hud::{reducer_report, send_reducer};
use bevy::asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

const TEXT_COLOR: Color = Color::srgb(0.9, 0.95, 1.0);

const VIEW_RADIUS: f32 = 90.0;
const MAX_CULL_RADIUS: f32 = 340.0;
const TERRITORY_RADIUS: f32 = 120.0;

fn cull_radii(extent: &crate::plugins::camera::ViewExtent) -> (f32, f32) {
    let view = VIEW_RADIUS.max((extent.half_diagonal * 1.1).min(MAX_CULL_RADIUS));
    let terr = TERRITORY_RADIUS.max((extent.half_diagonal * 1.15).min(MAX_CULL_RADIUS));
    (view * view, terr * terr)
}

pub struct TdPlugin;

impl Plugin for TdPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TdTerritory>()
            .init_resource::<TdTextures>()
            .init_resource::<TdView>()
            .init_resource::<TdTracker>()
            .init_resource::<TdFx>()
            .init_resource::<TdBuildMode>()
            .init_resource::<TdSelect>()
            .init_resource::<TdStructRows>()
            .init_resource::<TdHexTex>()
            .add_systems(Startup, spawn_td_hud)
            .add_systems(Startup, load_td_mob_anims)
            .add_systems(Startup, spawn_td_wellness)
            .add_systems(
                Update,
                (
                    init_td_textures,
                    init_td_hex_tex,
                    sync_td_entities,
                    sync_struct_rows,
                    td_combat_input,
                    update_combat_hud,
                    glide_td_markers,
                    animate_mobs,
                    mob_spawn_pop,
                    mob_fade_tick,
                    combat_fx_tick,
                    load_dmg_font,
                    td_pulse,
                    td_place_hints,
                    td_structure_pick,
                    td_selection_fx,
                ),
            )
            .add_systems(
                Update,
                (
                    mob_beat_telegraph,
                    wind_ring_pass,
                    update_select_panel,
                    update_select_refund,
                    td_select_buttons,
                    td_build_keys,
                ),
            )
            .add_systems(
                Update,
                (
                    td_upgrade_keys,
                    td_build_row_clicks,
                    td_build_row_tint,
                    td_build_icons,
                    update_td_hud,
                ),
            );
    }
}

#[derive(Resource, Default)]
pub struct TdTerritory {
    pub owners: HashMap<u64, String>,
    pub capitals: Vec<u64>,
    pub wave_targets: HashSet<u64>,
}

#[derive(Resource, Default)]
pub struct TdView {
    pub capital: Option<TdCapitalSnapshot>,
    pub incoming: Option<u32>,
    pub next_wave_in: Option<u64>,
    pub next_wave_total: u64,
    pub next_wave_sync_utc: u64,
    pub wave_banner: Option<(u64, &'static str)>,
}

#[derive(Clone)]
pub struct TdCapitalSnapshot {
    #[allow(dead_code)]
    pub capital_id: u64,
    pub hex_id: u64,
    pub hp: u32,
    pub level: u32,
}

#[derive(Resource, Default)]
pub struct TdTextures {
    pub ready: bool,
    pub mobs: HashMap<String, MobSprite>,
    pub anims: super::mob_anim::MobAnimLib,
    pub capital: (Handle<Image>, f32),
    pub barricade: (Handle<Image>, f32),
    pub arrow_tower: (Handle<Image>, f32),
    pub ballista: (Handle<Image>, f32),
    pub wood_wall: (Handle<Image>, f32),
    pub iron_wall: (Handle<Image>, f32),
    pub lantern: (Handle<Image>, f32),
    pub coconut: (Handle<Image>, f32),
    pub snowman: (Handle<Image>, f32),
    pub spike: (Handle<Image>, f32),
    pub web: (Handle<Image>, f32),
    pub fire: (Handle<Image>, f32),
    pub icon_core: Handle<Image>,
    pub icon_part: Handle<Image>,
    pub icon_bone: Handle<Image>,
    pub icon_gel: Handle<Image>,
    pub icon_barricade: Handle<Image>,
    pub icon_arrow: Handle<Image>,
    pub icon_ballista: Handle<Image>,
    pub icon_wood_wall: Handle<Image>,
    pub icon_iron_wall: Handle<Image>,
    pub icon_lantern: Handle<Image>,
    pub icon_coconut: Handle<Image>,
    pub icon_snowman: Handle<Image>,
    pub icon_spike: Handle<Image>,
    pub icon_web: Handle<Image>,
    pub icon_fire: Handle<Image>,
}

#[derive(Clone, Debug)]
pub struct MobSprite {
    pub idle: Handle<Image>,
    pub walk: [Handle<Image>; 2],
    pub aspect: f32,
}

#[derive(Resource, Default)]
pub struct TdTracker {
    pub last_hp: HashMap<u64, u32>,
    pub flash: HashMap<u64, f32>,
    pub paths: HashMap<u64, (u64, i32, i32)>,
}

pub const WIND_POSE_SECS: f32 = 0.9;
pub const WIND_POSE_BOSS_SECS: f32 = 1.8;
pub const WIND_BOSS_SWELL: f32 = 1.35;

#[derive(Resource)]
pub struct TdFx {
    pub last_event_id: u64,
    pub posing: HashMap<u64, f32>,
    pub winding: HashMap<u64, f32>,
    pub capital_hit: HashMap<u64, f32>,
    pub toasted_waves: HashSet<u64>,
    pub player_swing: f32,
    pub hitstop_left: f32,
    pub last_attack_sent: f64,
    pub dmg_salt: u32,
    pub font_dmg: Option<Handle<Font>>,
    pub hurt_flash: f32,
    pub wind_rings: HashMap<u64, Entity>,
}

impl Default for TdFx {
    fn default() -> Self {
        Self {
            last_event_id: 0,
            posing: HashMap::default(),
            winding: HashMap::default(),
            capital_hit: HashMap::default(),
            toasted_waves: HashSet::default(),
            player_swing: 0.0,
            hitstop_left: 0.0,
            last_attack_sent: 0.0,
            dmg_salt: 0,
            font_dmg: None,
            hurt_flash: 0.0,
            wind_rings: HashMap::default(),
        }
    }
}

pub(crate) fn shift_origin_caches(
    mut shifted: MessageReader<crate::floating_origin::OriginShifted>,
    mut moves: Query<&mut TdMove>,
    mut bolts: Query<&mut TdBolt>,
    mut floats: Query<&mut TdFloatText>,
) {
    for crate::floating_origin::OriginShifted { delta } in shifted.read().copied() {
        for mut m in &mut moves {
            m.target += delta;
        }
        for mut b in &mut bolts {
            b.from += delta;
            b.to += delta;
        }
        for mut f in &mut floats {
            f.base += delta;
        }
    }
}

#[derive(Component)]
pub struct TdBolt {
    pub t: f32,
    pub ttl: f32,
    pub from: Vec2,
    pub to: Vec2,
}

#[derive(Component)]
pub struct TdImpact {
    pub t: f32,
    pub ttl: f32,
    pub size: f32,
}

#[derive(Component)]
pub struct TdWorldToast {
    pub t: f32,
}

fn fx_plan(kind: &str) -> Option<FxBirth> {
    match kind {
        "shot" => Some(FxBirth::Bolt([0.95, 0.95, 1.0])),
        "melee" => Some(FxBirth::Impact([1.0, 0.85, 0.4])),
        "bomb" => Some(FxBirth::Bolt([1.0, 0.55, 0.1])),
        "spore" => Some(FxBirth::Bolt([0.75, 0.5, 0.95])),
        "splash" => Some(FxBirth::Impact([1.0, 0.55, 0.1])),
        "struct_fell" => Some(FxBirth::Impact([0.7, 0.7, 0.7])),
        "capital_hit" => Some(FxBirth::CapitalHit),
        "trap" => Some(FxBirth::Impact([1.0, 0.4, 0.3])),
        "player_hit" => Some(FxBirth::PlayerHit),
        "player_hurt" => Some(FxBirth::PlayerHurt),
        "mob_fell" => Some(FxBirth::MobFall),
        "mob_wind" => Some(FxBirth::MobWind),
        "player_dodge" => Some(FxBirth::PlayerDodge),
        _ => None,
    }
}

enum FxBirth {
    Bolt([f32; 3]),
    Impact([f32; 3]),
    CapitalHit,
    PlayerHit,
    PlayerHurt,
    MobFall,
    MobWind,
    PlayerDodge,
}

#[derive(Component)]
pub struct TdMobMarker;

#[derive(Component)]
pub struct TdMobAnim {
    pub mob_id: u64,
    pub kind: String,
    pub elite: bool,
    pub row: usize,
    pub t: f32,
    pub strike_left: f32,
    pub was_winding: bool,
    pub walk_hold: f32,
}

pub(crate) fn mob_body_scale(kind: &str, elite: bool) -> f32 {
    if kind == "Big Slime" {
        1.6
    } else if elite {
        1.3
    } else {
        1.0
    }
}

#[derive(Component)]
pub struct TdStructureMarker;

#[derive(Component)]
pub struct TdCapitalMarker(pub String, pub u64);

#[derive(Component)]
pub struct TdOverlay;

#[derive(Component, Clone)]
pub(crate) struct TdMove {
    target: Vec2,
    speed: f32,
}

#[derive(Component)]
struct TdSpawnPop {
    left: f32,
}

#[derive(Component)]
struct TdMobFade {
    secs: f32,
    total: f32,
    clip: Option<(super::mob_anim::Clip, usize)>,
}

const MOB_DEATH_FRAME: f32 = 0.11;

const MOB_ATLAS: [(&str, &str, &str, &str); 15] = [
    ("Slime", atlas::TD_SLIME, atlas::TD_SLIME_W0, atlas::TD_SLIME_W1),
    ("Blue Slime", atlas::TD_SLIME_BLUE, atlas::TD_SLIME_BLUE_W0, atlas::TD_SLIME_BLUE_W1),
    ("Pink Slime", atlas::TD_SLIME_PINK, atlas::TD_SLIME_PINK_W0, atlas::TD_SLIME_PINK_W1),
    ("Pupple Slime", atlas::TD_SLIME_PUPPLE, atlas::TD_SLIME_PUPPLE_W0, atlas::TD_SLIME_PUPPLE_W1),
    ("Black Slime", atlas::TD_SLIME_BLACK, atlas::TD_SLIME_BLACK_W0, atlas::TD_SLIME_BLACK_W1),
    ("Big Slime", atlas::TD_BIG_SLIME, atlas::TD_BIG_SLIME_W0, atlas::TD_BIG_SLIME_W1),
    ("Spear Goblin", atlas::TD_GOBLIN_SPEAR, atlas::TD_GOBLIN_SPEAR_W0, atlas::TD_GOBLIN_SPEAR_W1),
    ("Archer Goblin", atlas::TD_GOBLIN_ARCHER, atlas::TD_GOBLIN_ARCHER_W0, atlas::TD_GOBLIN_ARCHER_W1),
    ("Bomb Goblin", atlas::TD_GOBLIN_BOMB, atlas::TD_GOBLIN_BOMB_W0, atlas::TD_GOBLIN_BOMB_W1),
    ("Myconid", atlas::TD_MYCONID, atlas::TD_MYCONID_W0, atlas::TD_MYCONID_W1),
    ("Myconid Blue", atlas::TD_MYCONID_BLUE, atlas::TD_MYCONID_BLUE_W0, atlas::TD_MYCONID_BLUE_W1),
    ("Myconid Pink", atlas::TD_MYCONID_PINK, atlas::TD_MYCONID_PINK_W0, atlas::TD_MYCONID_PINK_W1),
    ("Myconid Purple", atlas::TD_MYCONID_PURPLE, atlas::TD_MYCONID_PURPLE_W0, atlas::TD_MYCONID_PURPLE_W1),
    ("Myconid Red", atlas::TD_MYCONID_RED, atlas::TD_MYCONID_RED_W0, atlas::TD_MYCONID_RED_W1),
    ("Venom Bloom", atlas::TD_VENOM_BLOOM, atlas::TD_VENOM_BLOOM, atlas::TD_VENOM_BLOOM),
];

fn load_td_mob_anims(
    mut td: ResMut<TdTextures>,
    assets: Res<AssetServer>,
    layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    td.anims = super::mob_anim::load_mob_anims(&assets, layouts);
}

fn init_td_textures(atlas: Res<crate::slice::SlicedAtlas>, mut td: ResMut<TdTextures>) {
    if td.ready {
        return;
    }
    let g = |k: &str| atlas.items.get(k).cloned();
    let with_aspect = |key: &str, aspect: f32| g(key).map(|h| (h, aspect));
    let (Some(capital), Some(barricade), Some(arrow_tower), Some(ballista)) = (
        with_aspect(atlas::TD_CAPITAL, 128.0 / 112.0),
        with_aspect(atlas::TD_BARRICADE, 32.0 / 18.0),
        with_aspect(atlas::TD_ARROW_TOWER, 24.0 / 32.0),
        with_aspect(atlas::TD_BALLISTA, 1.0),
    ) else {
        return;
    };
    let mut mobs = HashMap::new();
    for (kind, idle, w0, w1) in MOB_ATLAS {
        let (Some(idle), Some(w0), Some(w1)) = (g(idle), g(w0), g(w1)) else {
            return;
        };
        mobs.insert(
            kind.to_string(),
            MobSprite {
                idle,
                walk: [w0, w1],
                aspect: 1.0,
            },
        );
    }
    let (Some(icon_core), Some(icon_part), Some(icon_bone)) = (
        g(atlas::ICON_CAPITAL_CORE),
        g(atlas::ICON_METAL_PART),
        g(atlas::ICON_BONE),
    ) else {
        return;
    };
    let Some(icon_gel) = g(atlas::ICON_SLIME_GEL) else {
        return;
    };
    let (Some(icon_barricade), Some(icon_arrow), Some(icon_ballista)) = (
        g(atlas::ICON_BONE_BARRICADE),
        g(atlas::ICON_ARROW_TOWER),
        g(atlas::ICON_BALLISTA),
    ) else {
        return;
    };
    let (Some(wood_wall), Some(iron_wall), Some(lantern), Some(coconut)) = (
        with_aspect(atlas::TD_WOOD_WALL, 1.0),
        with_aspect(atlas::TD_IRON_WALL, 16.0 / 32.0),
        with_aspect(atlas::TD_LANTERN, 32.0 / 48.0),
        with_aspect(atlas::TD_COCONUT, 1.0),
    ) else {
        return;
    };
    let (Some(snowman), Some(spike), Some(web), Some(fire)) = (
        with_aspect(atlas::TD_SNOWMAN, 16.0 / 24.0),
        with_aspect(atlas::TD_TRAP, 16.0 / 32.0),
        with_aspect(atlas::TD_WEB, 1.0),
        with_aspect(atlas::TD_FIRE, 16.0 / 32.0),
    ) else {
        return;
    };
    let icon_wood_wall = g(atlas::ICON_WOOD_WALL).unwrap_or_default();
    let icon_iron_wall = g(atlas::ICON_IRON_WALL).unwrap_or_default();
    let icon_lantern = g(atlas::ICON_LANTERN).unwrap_or_default();
    let icon_coconut = g(atlas::ICON_COCONUT).unwrap_or_default();
    let icon_snowman = g(atlas::ICON_SNOWMAN).unwrap_or_default();
    let icon_spike = g(atlas::ICON_SPIKE_TRAP).unwrap_or_default();
    let icon_web = g(atlas::ICON_WEB_TRAP).unwrap_or_default();
    let icon_fire = g(atlas::ICON_FIRE_TRAP).unwrap_or_default();
    td.mobs = mobs;
    td.capital = capital;
    td.barricade = barricade;
    td.arrow_tower = arrow_tower;
    td.ballista = ballista;
    td.wood_wall = wood_wall;
    td.iron_wall = iron_wall;
    td.lantern = lantern;
    td.coconut = coconut;
    td.snowman = snowman;
    td.spike = spike;
    td.web = web;
    td.fire = fire;
    td.icon_core = icon_core;
    td.icon_part = icon_part;
    td.icon_bone = icon_bone;
    td.icon_gel = icon_gel;
    td.icon_barricade = icon_barricade;
    td.icon_arrow = icon_arrow;
    td.icon_ballista = icon_ballista;
    td.icon_wood_wall = icon_wood_wall;
    td.icon_iron_wall = icon_iron_wall;
    td.icon_lantern = icon_lantern;
    td.icon_coconut = icon_coconut;
    td.icon_snowman = icon_snowman;
    td.icon_spike = icon_spike;
    td.icon_web = icon_web;
    td.icon_fire = icon_fire;
    td.ready = true;
    info!("TD textures ready (Spec 023)");
}

fn mob_sprite_kind<'a>(td: &'a TdTextures, kind: &str) -> &'a MobSprite {
    td.mobs
        .get(kind)
        .or_else(|| td.mobs.get("Slime"))
        .expect("Slime is in the Spec 025 roster map")
}

fn sync_path_slots(
    capitals: &[CapRow],
    paths: &mut crate::world_floor::RaidPathSlots,
) {
    let mut lane = std::collections::HashSet::new();
    let mut pad = std::collections::HashSet::new();
    for row in capitals.iter().filter(|c| !c.destroyed) {
        let pts: Vec<(f32, f32)> = row
            .path_hexes
            .iter()
            .map(|&hex_id| {
                let c = TileCoord::from_id(hex_id);
                let (x, y) = hex_center(c.x, c.y);
                (x, y)
            })
            .collect();
        if pts.len() < 2 {
            continue;
        }
        let s = idlecore_core::slots::SLOT_SIZE;
        let half_lane = s * 1.2;
        let pad_r = s * 2.1;
        let path_tiles: Vec<TileCoord> = row
            .path_hexes
            .iter()
            .map(|&h| TileCoord::from_id(h))
            .collect();
        let qs = path_tiles.iter().map(|t| t.x);
        let rs = path_tiles.iter().map(|t| t.y);
        let (q0, q1) = (qs.clone().min().unwrap(), qs.max().unwrap());
        let (r0, r1) = (rs.clone().min().unwrap(), rs.max().unwrap());
        for q in q0 - 1..=q1 + 1 {
            for r in r0 - 1..=r1 + 1 {
                for gx in 0..4 {
                    for gy in 0..4 {
                        let key = (q * 4 + gx, r * 4 + gy);
                        let (x, y) = idlecore_core::slots::slot_center(q * 4 + gx, r * 4 + gy);
                        let mut best = f32::MAX;
                        for w in pts.windows(2) {
                            let (ax, ay) = w[0];
                            let (bx, by) = w[1];
                            let (vx, vy) = (bx - ax, by - ay);
                            let len2 = vx * vx + vy * vy;
                            let t = if len2 <= f32::EPSILON {
                                0.0
                            } else {
                                (((x - ax) * vx + (y - ay) * vy) / len2).clamp(0.0, 1.0)
                            };
                            let (dx, dy) = (x - (ax + t * vx), y - (ay + t * vy));
                            best = best.min((dx * dx + dy * dy).sqrt());
                        }
                        if best <= half_lane {
                            lane.insert(key);
                        }
                        let (px, py) = (pts[0].0 - x, pts[0].1 - y);
                        if (px * px + py * py).sqrt() <= pad_r + half_lane {
                            pad.insert(key);
                        }
                    }
                }
            }
        }
    }
    if lane != paths.lane {
        paths.lane = lane;
        paths.pad = pad;
        paths.dirty = true;
    }
}

fn structure_sprite(td: &TdTextures, kind: &str) -> (Handle<Image>, f32, Color, f32) {
    match kind {
        cfg::ITEM_BONE_BARRICADE => (
            td.barricade.0.clone(),
            td.barricade.1,
            Color::srgb(0.8, 0.7, 0.5),
            2.2,
        ),
        cfg::ITEM_ARROW_TOWER => (
            td.arrow_tower.0.clone(),
            td.arrow_tower.1,
            Color::srgb(0.55, 0.8, 1.0),
            2.2,
        ),
        cfg::ITEM_STORAGE_CHEST => (
            td.barricade.0.clone(),
            td.barricade.1,
            Color::srgb(0.65, 0.45, 0.25),
            2.2,
        ),
        cfg::ITEM_WOOD_WALL => (td.wood_wall.0.clone(), td.wood_wall.1, Color::WHITE, 2.4),
        cfg::ITEM_IRON_WALL => (td.iron_wall.0.clone(), td.iron_wall.1, Color::WHITE, 2.4),
        cfg::ITEM_LANTERN_TOWER => (td.lantern.0.clone(), td.lantern.1, Color::WHITE, 3.0),
        cfg::ITEM_COCONUT_TOWER => (td.coconut.0.clone(), td.coconut.1, Color::WHITE, 3.2),
        cfg::ITEM_FROST_TOWER => (td.snowman.0.clone(), td.snowman.1, Color::WHITE, 2.0),
        cfg::ITEM_SPIKE_TRAP => (td.spike.0.clone(), td.spike.1, Color::WHITE, 1.3),
        cfg::ITEM_WEB_TRAP => (td.web.0.clone(), td.web.1, Color::WHITE, 1.1),
        cfg::ITEM_FIRE_TRAP => (td.fire.0.clone(), td.fire.1, Color::WHITE, 1.5),
        _ => (td.ballista.0.clone(), td.ballista.1, Color::srgb(0.7, 0.55, 1.0), 2.2),
    }
}

static TD_SNAPSHOT: std::sync::Mutex<Option<TdSnapshot>> = std::sync::Mutex::new(None);

#[derive(Clone)]
struct CapRow {
    capital_id: u64,
    owner: String,
    hex_id: u64,
    hp: u32,
    level: u32,
    grace_until: u64,
    last_raid: u64,
    placed_at: u64,
    destroyed: bool,
    spawn_q: i32,
    spawn_r: i32,
    path_hexes: Vec<u64>,
}

#[derive(Clone)]
struct WaveRow {
    wave_id: u64,
    capital_id: u64,
    open: bool,
}

#[derive(Clone, PartialEq)]
struct StructRow {
    structure_id: u64,
    x: f32,
    y: f32,
    kind: String,
    hp: u32,
    level: u8,
    owner: String,
    total_xp: u64,
}

#[derive(Clone)]
struct MobRow {
    mob_id: u64,
    wave_id: u64,
    spawn_at: u64,
    x: f32,
    y: f32,
    kind: String,
    hp: u32,
    next_strike_ms: u64,
    roamer: bool,
    ai_state: u8,
    state_until_ms: u64,
    elite: bool,
    max_hp: u32,
    shape: u8,
    aim: Vec2,
    attack_size: f32,
    attack_width: f32,
    windup_ms: u32,
}

#[derive(Clone, Debug)]
pub(crate) struct Telegraph {
    pub mob_id: u64,
    pub shape: u8,
    pub origin: Vec2,
    pub aim: Vec2,
    pub size: f32,
    pub width: f32,
    pub state_until_ms: u64,
    pub windup_ms: u32,
}

pub(crate) fn mob_positions() -> Vec<Vec2> {
    let Ok(guard) = TD_SNAPSHOT.lock() else { return Vec::new() };
    let Some(snap) = guard.as_ref() else { return Vec::new() };
    snap.mobs.iter().map(|m| Vec2::new(m.x, m.y)).collect()
}

pub(crate) fn roamer_states() -> HashMap<u64, u8> {
    let Ok(guard) = TD_SNAPSHOT.lock() else { return HashMap::new() };
    let Some(snap) = guard.as_ref() else { return HashMap::new() };
    snap.mobs.iter().filter(|m| m.roamer).map(|m| (m.mob_id, m.ai_state)).collect()
}

pub(crate) fn roamer_telegraphs() -> Vec<Telegraph> {
    let Ok(guard) = TD_SNAPSHOT.lock() else { return Vec::new() };
    let Some(snap) = guard.as_ref() else { return Vec::new() };
    snap.mobs
        .iter()
        .filter(|m| m.roamer && m.ai_state == idlecore_core::action_combat::AI_WINDUP && m.shape != 0)
        .map(|m| Telegraph {
            mob_id: m.mob_id,
            shape: m.shape,
            origin: Vec2::new(m.x, m.y),
            aim: m.aim,
            size: m.attack_size,
            width: m.attack_width,
            state_until_ms: m.state_until_ms,
            windup_ms: m.windup_ms,
        })
        .collect()
}

#[derive(Clone, Default)]
struct TdSnapshot {
    territory: HashMap<u64, String>,
    capitals: Vec<CapRow>,
    waves: Vec<WaveRow>,
    structures: Vec<StructRow>,
    mobs: Vec<MobRow>,
    events: Vec<FxEventRow>,
    now: u64,
    now_ms: u64,
}

#[derive(Clone)]
struct FxEventRow {
    event_id: u64,
    capital_id: u64,
    wave_id: u64,
    kind: String,
    attacker_mob: u64,
    target_hex_id: u64,
    slot_x: i32,
    slot_y: i32,
    detail: String,
}

fn unix_now_secs() -> u64 {
    crate::time_ext::now_unix_secs()
}

fn hex_center(q: i32, r: i32) -> (f32, f32) {
    WorldGrid::tile_center(q, r, WorldGenConfig::TILE_SIZE)
}

fn clamp_ratio(hp: f32, max: f32) -> f32 {
    if max <= 0.0 {
        return 0.0;
    }
    (hp / max).clamp(0.0, 1.0)
}

fn structure_level_label(level: u8) -> Option<String> {
    (level >= 2).then(|| format!("L{}", level.min(cfg::STRUCTURE_LEVEL_MAX)))
}

fn bar_color(ratio: f32) -> Color {
    if ratio > 0.6 {
        Color::srgb(0.25, 0.9, 0.3)
    } else if ratio > 0.3 {
        Color::srgb(0.95, 0.8, 0.2)
    } else {
        Color::srgb(0.95, 0.25, 0.2)
    }
}

fn sync_struct_rows(
    net: Res<Net>,
    mut rows: ResMut<TdStructRows>,
    mut throttle: Local<f32>,
    time: Res<Time>,
) {
    *throttle += time.delta_secs();
    if *throttle < 0.2 {
        return;
    }
    *throttle = 0.0;
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    let fresh: Vec<StructRow> = conn
        .db
        .defense_structure()
        .iter()
        .map(|s| {
            let c = TileCoord::from_id(s.hex_id);
            let (hx, hy) = hex_center(c.x, c.y);
            StructRow {
                structure_id: s.structure_id,
                x: hx + s.offset_x,
                y: hy + s.offset_y,
                kind: s.kind.clone(),
                hp: s.hp,
                level: s.level,
                owner: s.owner.clone(),
                total_xp: s.total_xp,
            }
        })
        .collect();
    if fresh == rows.rows {
        return;
    }
    rows.rows = fresh;
}

fn sync_td_entities(
    mut commands: Commands,
    mut net: ResMut<Net>,
    mut territory: ResMut<TdTerritory>,
    mut tdview: ResMut<TdView>,
    mut tracker: ResMut<TdTracker>,
    mut fx: ResMut<TdFx>,
    extent: Res<crate::plugins::camera::ViewExtent>,
    td_tex: Res<TdTextures>,
    hex_tex: Res<TdHexTex>,
    player_xf: Res<PlayerTransform>,
    mode: Res<TdBuildMode>,
    panel: Res<CommandPanel>,
    mut mobs: Query<(Entity, &TdMobAnim, &mut TdMove, &mut Transform), With<TdMobMarker>>,
    mut respawn: Query<
        Entity,
        Or<(
            With<TdStructureMarker>,
            With<TdCapitalMarker>,
            With<TdOverlay>,
        )>,
    >,
    mut extent_paths: ParamSet<(
        Res<crate::plugins::camera::ViewExtent>,
        ResMut<crate::world_floor::RaidPathSlots>,
    )>,
    mut shake: ResMut<crate::plugins::camera::CameraShake>,
) {
    if !td_tex.ready || !hex_tex.ready || !net.poll_td_dirty() {
        return;
    }
    let (address, snap) = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let address = net.address.clone();
        let territory: HashMap<u64, String> = conn
            .db
            .territory()
            .iter()
            .map(|t| (t.hex_id, t.owner.clone()))
            .collect();
        let capitals: Vec<CapRow> = conn
            .db
            .capital()
            .iter()
            .map(|c| CapRow {
                capital_id: c.capital_id,
                owner: c.owner.clone(),
                hex_id: c.hex_id,
                hp: c.hp,
                level: c.level,
                grace_until: c.grace_until,
                last_raid: c.last_raid_at,
                placed_at: c.placed_at,
                spawn_q: c.spawn_q,
                spawn_r: c.spawn_r,
                path_hexes: c.path_hexes.clone(),
                destroyed: c.destroyed,
            })
            .collect();
        let waves: Vec<WaveRow> = conn
            .db
            .raid_wave()
            .iter()
            .map(|w| WaveRow {
                wave_id: w.wave_id,
                capital_id: w.capital_id,
                open: w.ended_at.is_none(),
            })
            .collect();
        let structures: Vec<StructRow> = conn
            .db
            .defense_structure()
            .iter()
            .map(|s| {
                let c = TileCoord::from_id(s.hex_id);
                let (hx, hy) = hex_center(c.x, c.y);
                StructRow {
                    structure_id: s.structure_id,
                    x: hx + s.offset_x,
                    y: hy + s.offset_y,
                    kind: s.kind.clone(),
                    hp: s.hp,
                    level: s.level,
                    owner: s.owner.clone(),
                    total_xp: s.total_xp,
                }
            })
            .collect();
        let mobs: Vec<MobRow> = conn
            .db
            .mob()
            .iter()
            .map(|m| {
                let local = crate::floating_origin::server_to_local(m.position_x, m.position_y);
                MobRow {
                mob_id: m.mob_id,
                wave_id: m.wave_id,
                spawn_at: m.spawn_at_secs,
                x: local.x,
                y: local.y,
                kind: m.kind.clone(),
                hp: m.hp,
                next_strike_ms: m.next_strike_ms,
                roamer: m.capital_id == 0,
                ai_state: m.ai_state,
                state_until_ms: m.state_until_ms,
                elite: m.elite,
                max_hp: m.max_hp,
                shape: m.attack_shape,
                aim: crate::floating_origin::server_to_local(m.aim_x, m.aim_y),
                attack_size: m.attack_size,
                attack_width: m.attack_width,
                windup_ms: m.windup_ms,
                }
            })
            .collect();
        let events: Vec<FxEventRow> = conn
            .db
            .combat_event()
            .iter()
            .map(|e| FxEventRow {
                event_id: e.event_id,
                capital_id: e.capital_id,
                wave_id: e.wave_id,
                kind: e.kind.clone(),
                attacker_mob: e.attacker_mob,
                target_hex_id: e.target_hex_id,
                slot_x: e.target_slot_x,
                slot_y: e.target_slot_y,
                detail: e.detail.clone(),
            })
            .collect();
        (
            address,
            TdSnapshot {
                territory,
                capitals,
                waves,
                structures,
                mobs,
                events,
                now: unix_now_secs(),
                now_ms: crate::time_ext::now_unix_ms(),
            },
        )
    };
    if let Ok(mut res) = TD_SNAPSHOT.lock() {
        *res = Some(snap.clone());
    }

    territory.owners = snap.territory.clone();
    territory.capitals = snap
        .capitals
        .iter()
        .filter(|c| !c.destroyed)
        .map(|c| c.hex_id)
        .collect();
    territory.wave_targets = snap
        .waves
        .iter()
        .filter(|w| w.open)
        .filter_map(|w| snap.capitals.iter().find(|c| c.capital_id == w.capital_id))
        .map(|c| c.hex_id)
        .collect();

    let mine = |owner: &str| Some(owner) == address.as_deref();
    let my_capital_row = snap
        .capitals
        .iter()
        .find(|c| !c.destroyed && mine(&c.owner));
    tdview.capital = my_capital_row.map(|c| TdCapitalSnapshot {
        capital_id: c.capital_id,
        hex_id: c.hex_id,
        hp: c.hp,
        level: c.level,
    });
    tdview.incoming = None;
    tdview.next_wave_in = None;
    tdview.next_wave_sync_utc = unix_now_secs();
    tdview.wave_banner = None;
    if let Some(cap) = my_capital_row {
        if let Some(wave) = snap
            .waves
            .iter()
            .find(|w| w.capital_id == cap.capital_id && w.open)
        {
            let count = snap
                .mobs
                .iter()
                .filter(|m| m.wave_id == wave.wave_id)
                .count() as u32;
            tdview.incoming = Some(count);
            let index = snap
                .waves
                .iter()
                .filter(|w| w.capital_id == wave.capital_id && !w.open && w.wave_id < wave.wave_id)
                .count() as u64;
            let name = if cfg::boss_wave(index, cap.level) {
                "Big Slime Boss"
            } else {
                cfg::wave_pattern(index, 1, cap.level)
                    .map(|(name, _)| name)
                    .unwrap_or("Scout Line")
            };
            tdview.wave_banner = Some((index + 1, name));
        } else {
            let reattack = cap.last_raid.saturating_add(cfg::WAVE_REATTACK_SECS);
            let horizon = cap.grace_until.max(reattack);
            tdview.next_wave_in = Some(horizon.saturating_sub(snap.now));
            tdview.next_wave_total = if horizon == reattack {
                cfg::WAVE_REATTACK_SECS
            } else {
                let start = cap.placed_at.max(cap.last_raid);
                horizon.saturating_sub(start).max(cfg::WAVE_REATTACK_SECS)
            };
        }
    }

    for e in respawn.iter() {
        commands.entity(e).despawn();
    }

    let (px, py) = (player_xf.translation.x, player_xf.translation.y);
    let (view_r2, terr_r2) = cull_radii(&extent_paths.p0());
    let show_overlays = mode.kind.is_some() || panel.is_open(Tab::Build);
    if show_overlays {
        for (hex_id, owner) in &snap.territory {
            let ownership_mine = Some(owner.as_str()) == address.as_deref();
            if !ownership_mine {
                continue;
            }
            let c = TileCoord::from_id(*hex_id);
            let (cx, cy) = hex_center(c.x, c.y);
            let dist_sq = {
                let dx = cx - px;
                let dy = cy - py;
                dx * dx + dy * dy
            };
            if dist_sq > terr_r2 {
                continue;
            }
            commands.spawn((
                TdOverlay,
                Sprite {
                    color: Color::srgba(1.0, 0.86, 0.35, 0.3),
                    custom_size: Some(Vec2::splat(WorldGenConfig::TILE_SIZE * 0.92)),
                    ..default()
                },
                Transform::from_xyz(cx, cy, prop_depth(cy) + 3.0),
            ));
        }
    }

    sync_path_slots(&snap.capitals, &mut extent_paths.p1());
    for row in &snap.capitals {
        if row.destroyed {
            continue;
        }
        let c = TileCoord::from_id(row.hex_id);
        let (cx, cy) = hex_center(c.x, c.y);
        let (dx, dy) = (cx - px, cy - py);
        if dx * dx + dy * dy > view_r2 {
            continue;
        }
        let max = cfg::capital_max_hp(row.level);
        let ratio = clamp_ratio(row.hp as f32, max as f32);
        let aspect = td_tex.capital.1;
        let height = 11.0;
        let pos = Vec3::new(cx, cy + 0.8, prop_depth(cy) + 18.0);
        commands.spawn((
            TdCapitalMarker(row.owner.clone(), row.capital_id),
            Sprite {
                image: td_tex.capital.0.clone(),
                color: Color::srgb(1.0, 0.9, 0.6),
                custom_size: Some(Vec2::new(height * aspect, height)),
                ..default()
            },
            bevy::sprite::Anchor::BOTTOM_CENTER,
            Transform::from_translation(pos),
        ))
        .with_child((
            Sprite {
                color: bar_color(ratio),
                custom_size: Some(Vec2::new(6.6 * ratio, 0.4)),
                ..default()
            },
            Transform::from_xyz(0.0, height + 0.5, 0.05),
        ));
    }

    for row in &snap.structures {
        let (dx, dy) = (row.x - px, row.y - py);
        if dx * dx + dy * dy > view_r2 {
            continue;
        }
        let Some(def) = cfg::defense_kind(&row.kind) else { continue };
        let (image, aspect, color, height) = structure_sprite(&td_tex, &row.kind);
        let ratio = clamp_ratio(row.hp as f32, cfg::structure_max_hp(def, row.level) as f32);
        let pos = Vec3::new(row.x, row.y + 0.4, prop_depth(row.y) + 12.0);
        commands.spawn((
            TdStructureMarker,
            Sprite {
                image,
                color,
                custom_size: Some(Vec2::new(height * aspect, height)),
                ..default()
            },
            bevy::sprite::Anchor::BOTTOM_CENTER,
            Transform::from_translation(pos),
        ))
        .with_child((
            Sprite {
                color: bar_color(ratio),
                custom_size: Some(Vec2::new(1.9 * ratio, 0.26)),
                ..default()
            },
            Transform::from_xyz(0.0, height + 0.3, 0.04),
        ));
        let _ = row.structure_id;
    }

    let mut alive: HashMap<u64, Entity> = mobs
        .iter()
        .map(|(e, anim, _, _)| (anim.mob_id, e))
        .collect();
    for row in &snap.mobs {
        if row.spawn_at > snap.now {
            alive.remove(&row.mob_id);
            continue;
        }
        let Some(mob) = cfg::mob_kind(&row.kind) else { continue };
        let Some(anims) = td_tex.anims.get(&row.kind) else { continue };
        let body = anims.size_wu() * mob_body_scale(&row.kind, row.elite);
        let bar_y = body * anims.top_above_feet() + 0.35;
        match tracker.last_hp.get(&row.mob_id) {
            Some(prev) if row.hp < *prev => {
                tracker.flash.insert(row.mob_id, 0.25);
            }
            _ => {}
        }
        tracker.last_hp.insert(row.mob_id, row.hp);
        let full_hp = if row.max_hp > 0 { row.max_hp } else { mob.hp };
        let ratio = clamp_ratio(row.hp as f32, full_hp as f32);
        let bar = (ratio < 0.995).then(|| (1.6 * ratio + 0.14, -(0.8 * (1.0 - ratio))));
        let target = Vec2::new(row.x, row.y);
        let speed = mob_glide_speed(mob.step_interval_secs);
        if let Some(ent) = alive.remove(&row.mob_id) {
            let Ok((_, _, mut mv, mut xf)) = mobs.get_mut(ent) else { continue };
            let speed = if row.roamer {
                let gap = Vec2::new(xf.translation.x, xf.translation.y).distance(target);
                (gap / 0.26).max(0.5)
            } else {
                speed
            };
            if mob_should_snap(mv.target.distance(target)) {
                xf.translation = Vec3::new(row.x, row.y, prop_depth(row.y) + 40.0);
            }
            mv.target = target;
            mv.speed = speed;
            let mut entity = commands.entity(ent);
            entity.despawn_children();
            if let Some((fill_w, fill_x)) = bar {
                entity.with_child((
                    Sprite {
                        color: Color::srgba(0.08, 0.05, 0.05, 0.8),
                        custom_size: Some(Vec2::new(1.74, 0.32)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, bar_y, 0.03),
                ));
            }
            if let Some((fill_w, fill_x)) = bar {
                entity.with_child((
                    Sprite {
                        color: bar_color(ratio),
                        custom_size: Some(Vec2::new(fill_w, 0.24)),
                        ..default()
                    },
                    Transform::from_xyz(fill_x, bar_y, 0.04),
                ));
            }
        } else {
            let pos = Vec3::new(row.x, row.y, prop_depth(row.y) + 40.0);
            let spawned = commands
                .spawn((
                    TdMobMarker,
                    TdMobAnim {
                        mob_id: row.mob_id,
                        kind: row.kind.clone(),
                        elite: row.elite,
                        row: 0,
                        t: (row.mob_id % 97) as f32 * 0.013,
                        strike_left: 0.0,
                        was_winding: false,
                        walk_hold: 0.0,
                    },
                    TdMove {
                        target,
                        speed,
                    },
                    TdSpawnPop {
                        left: 0.3,
                    },
                    Sprite {
                        image: anims.idle.image.clone(),
                        texture_atlas: Some(TextureAtlas {
                            layout: anims.idle.layout.clone(),
                            index: 0,
                        }),
                        color: Color::WHITE,
                        custom_size: Some(Vec2::splat(body)),
                        ..default()
                    },
                    anims.foot_anchor(),
                    Transform::from_translation(pos),
                ))
                .id();
            if let Some((fill_w, fill_x)) = bar {
                commands.entity(spawned).with_child((
                    Sprite {
                        color: Color::srgba(0.08, 0.05, 0.05, 0.8),
                        custom_size: Some(Vec2::new(1.74, 0.32)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, bar_y, 0.03),
                ));
                commands.entity(spawned).with_child((
                    Sprite {
                        color: bar_color(ratio),
                        custom_size: Some(Vec2::new(fill_w, 0.24)),
                        ..default()
                    },
                    Transform::from_xyz(fill_x, bar_y, 0.04),
                ));
            }
        }
    }
    for (mob_id, ent) in alive {
        let Ok((_, anim, _, xf)) = mobs.get(ent) else { continue };
        commands.entity(ent).despawn();
        if let Some(anims) = td_tex.anims.get(&anim.kind) {
            let clip = anims.dead.clone();
            let total = clip.cols as f32 * MOB_DEATH_FRAME + 0.35;
            commands.spawn((
                TdMobFade {
                    secs: total,
                    total,
                    clip: Some((clip.clone(), anim.row)),
                },
                Sprite {
                    image: clip.image.clone(),
                    texture_atlas: Some(TextureAtlas { layout: clip.layout.clone(), index: clip.index(0, anim.row) }),
                    color: if anim.elite { Color::srgb(1.25, 1.05, 0.45) } else { Color::WHITE },
                    custom_size: Some(Vec2::splat(anims.size_wu() * mob_body_scale(&anim.kind, anim.elite))),
                    ..default()
                },
                anims.foot_anchor(),
                Transform::from_translation(xf.translation),
            ));
        }
        tracker.last_hp.remove(&mob_id);
        tracker.flash.remove(&mob_id);
    }
    let live_ids: HashSet<u64> = snap.mobs.iter().map(|m| m.mob_id).collect();
    tracker.last_hp.retain(|id, _| live_ids.contains(id));

    process_combat_events(&snap, &mut fx, &mut commands, &player_xf, &mut shake, &mobs);
}

fn mob_glide_speed(step_interval_secs: u32) -> f32 {
    WorldGenConfig::TILE_SIZE / step_interval_secs.max(1) as f32
}

fn mob_should_snap(jump_wu: f32) -> bool {
    jump_wu > 2.0 * WorldGenConfig::TILE_SIZE
}

fn structure_cursor_hit(
    cursor: Vec2,
    sx: f32,
    sy: f32,
    aspect: f32,
    height: f32,
) -> bool {
    let w = height * aspect;
    let y0 = sy + 0.4 - 0.55;
    let y1 = sy + 0.4 + height;
    let rect = cursor.x >= sx - w * 0.5
        && cursor.x <= sx + w * 0.5
        && cursor.y >= y0
        && cursor.y <= y1;
    rect || structure_hex_hit(cursor, sx, sy)
}

fn structure_hex_hit(cursor: Vec2, sx: f32, sy: f32) -> bool {
    (cursor.x - sx).abs() <= WorldGenConfig::TILE_SIZE * 0.5
        && (cursor.y - sy).abs() <= WorldGenConfig::TILE_SIZE * 0.5
}

fn range_square_side(range_hexes: i32) -> f32 {
    (2 * range_hexes.max(0) + 1) as f32 * WorldGenConfig::TILE_SIZE
}

fn selection_ring_color(owner: Option<&str>, address: Option<&str>) -> Color {
    let mine = owner.is_some() && owner == address;
    if mine {
        Color::srgba(0.3, 1.0, 0.55, 0.85)
    } else {
        Color::srgba(0.75, 0.87, 0.95, 0.7)
    }
}

fn remove_refund_preview(kind: &cfg::DefenseKind) -> String {
    let parts: Vec<String> = kind
        .cost
        .iter()
        .filter_map(|(item, qty)| {
            let half = *qty / 2;
            (half > 0).then(|| format!("{}×{}", item, half))
        })
        .collect();
    if parts.is_empty() {
        "Refund: nothing".to_string()
    } else {
        format!("Refund: {}", parts.join(", "))
    }
}

fn td_structure_pick(
    mut mouse: Res<ButtonInput<MouseButton>>,
    mut keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    widgets: Query<&Interaction>,
    mode: Res<TdBuildMode>,
    panel: Res<CommandPanel>,
    rows: Res<TdStructRows>,
    mut select: ResMut<TdSelect>,
    td_tex: Res<TdTextures>,
    net: Res<Net>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        select.sid = None;
        select.confirm_remove = false;
        return;
    }
    if mode.kind.is_some() || panel.is_open(Tab::Build) {
        if select.sid.is_some() {
            select.sid = None;
            select.confirm_remove = false;
        }
        return;
    }
    if !(mouse.just_pressed(MouseButton::Left)) || net.address.is_none() {
        return;
    }
    let Ok(window) = windows.single() else { return };
    let Some(cursor) = window.cursor_position() else { return };
    if widgets.iter().any(|i| {
        matches!(i, Interaction::Hovered | Interaction::Pressed)
    }) {
        return;
    }
    let Ok((camera, cam_xf)) = cameras.single() else { return };
    let Ok(world) = camera.viewport_to_world_2d(cam_xf, cursor) else { return };
    let world = Vec2::new(world.x, world.y);
    let hit = rows
        .rows
        .iter()
        .filter(|row| {
            let Some(def) = cfg::defense_kind(&row.kind) else { return false };
            let (_, aspect, _, height) = structure_sprite(&td_tex, &row.kind);
            structure_cursor_hit(world, row.x, row.y, aspect, height)
        })
        .min_by_key(|row| {
            let d = (Vec2::new(row.x, row.y) - world).length();
            (d * 1000.0) as u64
        })
        .map(|row| row.structure_id);
    match hit {
        Some(sid) if select.sid == Some(sid) => {
            select.sid = None;
        }
        Some(sid) => {
            select.sid = Some(sid);
            select.confirm_remove = false;
        }
        None => {
            select.sid = None;
        }
    }
}

fn area_tint(kind: &cfg::DefenseKind) -> Color {
    match kind.name {
        cfg::ITEM_ARROW_TOWER => Color::srgba(0.5, 0.72, 1.0, 0.16),
        cfg::ITEM_BALLISTA => Color::srgba(0.9, 0.88, 0.75, 0.16),
        cfg::ITEM_LANTERN_TOWER => Color::srgba(1.0, 0.74, 0.35, 0.18),
        cfg::ITEM_COCONUT_TOWER => Color::srgba(0.45, 0.85, 0.42, 0.16),
        cfg::ITEM_FROST_TOWER => Color::srgba(0.55, 0.85, 1.0, 0.18),
        cfg::ITEM_FIRE_TRAP => Color::srgba(1.0, 0.55, 0.2, 0.2),
        cfg::ITEM_SPIKE_TRAP => Color::srgba(1.0, 0.35, 0.25, 0.2),
        cfg::ITEM_WEB_TRAP => Color::srgba(0.6, 0.9, 1.0, 0.14),
        _ => Color::srgba(0.3, 1.0, 0.55, 0.12),
    }
}

fn spawn_area(commands: &mut Commands, cx: f32, cy: f32, side: f32, color: Color, z: f32) {
    commands.spawn((
        TdSelectFx,
        Sprite {
            color,
            custom_size: Some(Vec2::splat(side)),
            ..default()
        },
        Transform::from_xyz(cx, cy, z),
    ));
}

fn spawn_ring(
    commands: &mut Commands,
    cx: f32,
    cy: f32,
    side: f32,
    thickness: f32,
    color: Color,
    z: f32,
) {
    let half = side * 0.5;
    let spark = |commands: &mut Commands, x: f32, y: f32, w: f32, h: f32| {
        commands.spawn((
            TdSelectFx,
            Sprite {
                color,
                custom_size: Some(Vec2::new(w, h)),
                ..default()
            },
            Transform::from_xyz(x, y, z),
        ));
    };
    spark(commands, cx, cy + half, side, thickness);
    spark(commands, cx, cy - half, side, thickness);
    spark(commands, cx + half, cy, thickness, side);
    spark(commands, cx - half, cy, thickness, side);
}

fn td_selection_fx(
    mut commands: Commands,
    time: Res<Time>,
    mut acc: Local<f32>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    rows: Res<TdStructRows>,
    select: Res<TdSelect>,
    net: Res<Net>,
    mode: Res<TdBuildMode>,
    player_xf: Res<PlayerTransform>,
    fxq: Query<Entity, With<TdSelectFx>>,
) {
    use idlecore_core::grid::world_pos_to_tile;
    *acc += time.delta_secs();
    if *acc < 0.25 {
        return;
    }
    *acc = 0.0;
    for e in fxq.iter() {
        commands.entity(e).despawn();
    }

    if let Some(sid) = select.sid {
        let Some(row) = rows.rows.iter().find(|r| r.structure_id == sid) else {
            return;
        };
        let z = prop_depth(row.y) + 7.0;
        spawn_ring(
            &mut commands,
            row.x,
            row.y,
            WorldGenConfig::TILE_SIZE + 0.6,
            0.35,
            selection_ring_color(Some(&row.owner), net.address.as_deref()),
            z,
        );
        if let Some(def) = cfg::defense_kind(&row.kind) {
            let pulse = if cfg::is_trap(def) {
                0.10 + 0.06 * (time.elapsed_secs() * 2.2).sin().abs()
            } else {
                0.0
            };
            if def.range_hexes > 0 && (def.dps > 0 || def.burn_secs > 0) {
                let mut tint = area_tint(def);
                if pulse > 0.0 {
                    tint.set_alpha(tint.alpha() + pulse);
                }
                spawn_area(
                    &mut commands,
                    row.x,
                    row.y,
                    range_square_side(def.range_hexes as i32),
                    tint,
                    z,
                );
            }
            if def.slow_radius > 0 {
                let side = range_square_side(def.slow_radius as i32);
                spawn_ring(&mut commands, row.x, row.y, side, 0.55, Color::srgba(0.6, 0.92, 1.0, 0.6), z);
            }
            if def.range_hexes == 0 && cfg::is_trap(def) {
                let mut tint = area_tint(def);
                if pulse > 0.0 {
                    tint.set_alpha(tint.alpha() + pulse);
                }
                spawn_area(&mut commands, row.x, row.y, WorldGenConfig::TILE_SIZE, tint, z);
            }
        }
    }

    let building = mode.kind.filter(|k| BUILDABLES.contains(k));
    let Some(kind) = building else { return };
    let cursor = windows
        .single()
        .ok()
        .and_then(|w| w.cursor_position())
        .and_then(|c| {
            let (cam, cam_xf) = cameras.single().ok()?;
            let wf = cam.viewport_to_world_2d(cam_xf, c).ok()?;
            Some(Vec2::new(wf.x, wf.y))
        });
    let placed_at: Vec2 = match cursor {
        Some(world) => {
            let (q, r) = world_pos_to_tile(world.x, world.y, WorldGenConfig::TILE_SIZE);
            let (cx, cy) = hex_center(q, r);
            Vec2::new(cx, cy)
        }
        None => Vec2::new(player_xf.translation.x, player_xf.translation.y),
    };
    let Some(def) = cfg::defense_kind(&kind) else { return };
    let z = prop_depth(placed_at.y) + 7.0;
    spawn_ring(
        &mut commands,
        placed_at.x,
        placed_at.y,
        WorldGenConfig::TILE_SIZE + 0.6,
        0.35,
        Color::srgba(0.3, 1.0, 0.55, 0.85),
        z,
    );
    if def.range_hexes > 0 && (def.dps > 0 || def.burn_secs > 0) {
        spawn_area(
            &mut commands,
            placed_at.x,
            placed_at.y,
            range_square_side(def.range_hexes as i32),
            area_tint(def),
            z,
        );
    }
    if def.slow_radius > 0 {
        spawn_ring(
            &mut commands,
            placed_at.x,
            placed_at.y,
            range_square_side(def.slow_radius as i32),
            0.55,
            Color::srgba(0.6, 0.92, 1.0, 0.6),
            z,
        );
    }
    if def.range_hexes == 0 && cfg::is_trap(def) {
        spawn_area(
            &mut commands,
            placed_at.x,
            placed_at.y,
            WorldGenConfig::TILE_SIZE,
            area_tint(def),
            z,
        );
    }
}

fn update_select_panel(
    mut throttle: Local<f32>,
    time: Res<Time>,
    select: Res<TdSelect>,
    rows: Res<TdStructRows>,
    net: Res<Net>,
    player: Query<&ClientPlayer>,
    mut ps: ParamSet<(
        Query<&mut Node, With<TdSelPanelRoot>>,
        Query<&mut Node, With<TdSelActions>>,
        Query<&mut Node, With<TdSelHpBar>>,
        Query<&mut Text, With<TdSelHeader>>,
        Query<&mut Text, With<TdSelStats>>,
        Query<&mut Text, With<TdSelXp>>,
        Query<&mut Text, With<TdSelUpgradeTxt>>,
        Query<&mut Text, With<TdSelRemoveTxt>>,
    )>,
) {
    *throttle += time.delta_secs();
    if *throttle < 0.4 {
        return;
    }
    let Some(sid) = select.sid else {
        if let Ok(mut node) = ps.p0().single_mut() {
            node.display = Display::None;
        }
        return;
    };
    let Some(row) = rows.rows.iter().find(|r| r.structure_id == sid) else {
        if let Ok(mut node) = ps.p0().single_mut() {
            node.display = Display::None;
        }
        return;
    };
    *throttle = 0.0;
    let Some(def) = cfg::defense_kind(&row.kind) else { return };
    let is_mine = net.address.as_deref() == Some(row.owner.as_str());
    let max = cfg::structure_max_hp(def, row.level);
    if let Ok(mut node) = ps.p0().single_mut() {
        node.display = Display::Flex;
    }
    if let Ok(mut text) = ps.p3().single_mut() {
        text.0 = format!(
            "{}{}",
            kind_display(&row.kind),
            structure_level_label(row.level)
                .map(|l| format!(" [{l}]"))
                .unwrap_or_default(),
        );
    }
    let ratio = clamp_ratio(row.hp as f32, max as f32);
    if let Ok(mut node) = ps.p2().single_mut() {
        node.width = Val::Percent(ratio * 100.0);
    }
    let hp_txt = format!("HP {}/{}", row.hp, max);
    let stat = if def.dps > 0 && def.burn_secs > 0 {
        format!(
            "{hp_txt} · burn {}dps×{}s (fuel = HP)",
            cfg::structure_dps(def, row.level),
            def.burn_secs
        )
    } else if def.trap_dmg > 0 {
        format!("{hp_txt} · burst {} dmg", def.trap_dmg)
    } else if def.pin_secs > 0 {
        format!("{hp_txt} · pin {}s", def.pin_secs)
    } else if def.dps > 0 {
        format!(
            "{hp_txt} · dps {} · range {}",
            cfg::structure_dps(def, row.level),
            def.range_hexes
        )
    } else {
        hp_txt
    };
    if let Ok(mut text) = ps.p4().single_mut() {
        text.0 = stat;
    }
    let spendable = player
        .single()
        .ok()
        .map(|p| idlecore_core::progression::level_progress(p.xp).1)
        .unwrap_or(0);
    if let Ok(mut text) = ps.p5().single_mut() {
        text.0 = if !is_mine {
            String::new()
        } else if row.level >= cfg::STRUCTURE_LEVEL_MAX {
            "MAX level".to_string()
        } else if spendable == 0 {
            "No spare XP in your level — earn XP".to_string()
        } else {
            format!(
                "XP {}/{} · surplus {} · {}",
                row.total_xp,
                cfg::structure_xp_for_next_level(row.level),
                spendable,
                upgrade_delta_line(def, row.level).unwrap_or_default(),
            )
        };
    }
    let cooling = player
        .single()
        .ok()
        .map(|p| p.action_cd_until_utc.saturating_sub(unix_now_secs()))
        .unwrap_or(0);
    if let Ok(mut text) = ps.p6().single_mut() {
        text.0 = if !is_mine {
            "Upgrade (not yours)".to_string()
        } else if row.level >= cfg::STRUCTURE_LEVEL_MAX {
            "Upgrade (MAX)".to_string()
        } else if cooling > 0 {
            format!("Upgrade ({cooling}s)")
        } else {
            format!("Upgrade → L{}", row.level + 1)
        };
    }
    if let Ok(mut text) = ps.p7().single_mut() {
        text.0 = if select.confirm_remove { "Sure?".to_string() } else { "Remove".to_string() };
    }
    if let Ok(mut node) = ps.p1().single_mut() {
        node.display = if is_mine { Display::Flex } else { Display::None };
    }
}

fn update_select_refund(
    select: Res<TdSelect>,
    rows: Res<TdStructRows>,
    net: Res<Net>,
    mut text: Query<&mut Text, With<TdSelRefund>>,
) {
    if !select.is_changed() && !rows.is_changed() && !net.is_changed() {
        return;
    }
    let Ok(mut text) = text.single_mut() else { return };
    text.0 = match select
        .sid
        .and_then(|sid| rows.rows.iter().find(|r| r.structure_id == sid))
    {
        Some(row) => match (cfg::defense_kind(&row.kind), net.address.as_deref()) {
            (Some(def), Some(addr)) if addr == row.owner => {
                remove_refund_preview(def)
            }
            _ => String::new(),
        },
        None => String::new(),
    };
}

fn upgrade_delta_line(def: &cfg::DefenseKind, level: u8) -> Option<String> {
    if level >= cfg::STRUCTURE_LEVEL_MAX {
        return None;
    }
    let next = level + 1;
    let mut parts = vec![format!(
        "hp {}→{}",
        cfg::structure_max_hp(def, level),
        cfg::structure_max_hp(def, next)
    )];
    if def.dps > 0 && def.burn_secs > 0 {
        parts.push(format!(
            "burn {}→{}",
            cfg::structure_dps(def, level),
            cfg::structure_dps(def, next)
        ));
    } else if def.dps > 0 {
        parts.push(format!(
            "dps {}→{}",
            cfg::structure_dps(def, level),
            cfg::structure_dps(def, next)
        ));
    }
    Some(parts.join(" "))
}

fn td_select_buttons(
    mut upg: Query<&Interaction, (Changed<Interaction>, With<TdSelUpgrade>)>,
    mut rem: Query<&Interaction, (Changed<Interaction>, With<TdSelRemove>)>,
    mut select: ResMut<TdSelect>,
    rows: Res<TdStructRows>,
    mut net: ResMut<Net>,
    player: Query<&ClientPlayer>,
) {
    let upgrade = upg.iter_mut().any(|i| *i == Interaction::Pressed);
    let remove = rem.iter_mut().any(|i| *i == Interaction::Pressed);
    if !upgrade && !remove {
        if select.confirm_remove {
            if rem.iter().all(|i| *i != Interaction::Pressed)
                && upg.iter().all(|i| *i != Interaction::Pressed)
            {
                select.confirm_remove = false;
            }
        }
        return;
    }
    let Some(sid) = select.sid else { return };
    let Some(row) = rows.rows.iter().find(|r| r.structure_id == sid) else {
        return;
    };
    let Some(def) = cfg::defense_kind(&row.kind) else { return };
    let _ = def;
    let is_mine = net.address.as_deref() == Some(row.owner.as_str());
    let cooling = player
        .single()
        .ok()
        .is_some_and(|p| p.action_cd_until_utc > unix_now_secs());
    if !is_mine || cooling {
        return;
    }
    if upgrade && row.level < cfg::STRUCTURE_LEVEL_MAX {
        let tx = net.sender();
        send_reducer(&mut net, |r| {
            r.transfer_building_xp_then(
                row.structure_id,
                reducer_report("transfer_building_xp", tx.clone(), 0),
            )
        });
    }
    if remove {
        if !select.confirm_remove {
            select.confirm_remove = true;
        } else {
            let tx = net.sender();
            let target = row.structure_id;
            send_reducer(&mut net, |r| {
                r.remove_defense_then(target, reducer_report("remove_defense", tx.clone(), 0))
            });
            select.sid = None;
            select.confirm_remove = false;
        }
    }
}

fn glide_td_markers(time: Res<Time>, mut markers: Query<(&mut Transform, &mut TdMove)>) {
    let dt = time.delta_secs();
    for (mut transform, interp) in &mut markers {
        let (tx, ty) = (interp.target.x, interp.target.y);
        let (mx, my) = (transform.translation.x, transform.translation.y);
        let (dx, dy) = (tx - mx, ty - my);
        let dist = (dx * dx + dy * dy).sqrt();
        if dist <= 0.001 {
            continue;
        }
        let step = (interp.speed * dt).min(dist);
        if step <= 0.0 {
            continue;
        }
        transform.translation.x += dx / dist * step;
        transform.translation.y += dy / dist * step;
    }
}

pub fn mob_beat_telegraph(mut fx: ResMut<TdFx>) {
    let guard = match TD_SNAPSHOT.lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    let Some(snap) = guard.as_ref() else { return };
    let now_ms = snap.now_ms;
    let windup = idlecore_core::combat_clock::WINDUP_MS;
    for m in &snap.mobs {
        if m.roamer {
            if m.ai_state == idlecore_core::action_combat::AI_WINDUP {
                let left = m.state_until_ms.saturating_sub(crate::time_ext::now_unix_ms());
                if left > 0 {
                    fx.winding.insert(m.mob_id, left as f32 / 1000.0);
                }
            }
            continue;
        }
        if m.next_strike_ms == 0 {
            continue;
        }
        let remaining_ms = m.next_strike_ms.saturating_sub(now_ms);
        if remaining_ms > 0 && remaining_ms <= windup {
            fx.winding.insert(
                m.mob_id,
                remaining_ms as f32 / 1000.0,
            );
        }
    }
}

#[derive(Component)]
pub struct TdWindRing {
    pub mob_id: u64,
}

pub fn wind_ring_pass(
    mut commands: Commands,
    mut fx: ResMut<TdFx>,
    time: Res<Time>,
    markers: Query<(&TdMobAnim, &Transform), With<TdMobMarker>>,
    mut rings: Query<(&TdWindRing, &mut Transform, &mut Sprite), Without<TdMobMarker>>,
    rings_all: Query<(Entity, &TdWindRing)>,
) {
    let roamers: std::collections::HashSet<u64> = TD_SNAPSHOT
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.mobs.iter().filter(|m| m.roamer).map(|m| m.mob_id).collect()))
        .unwrap_or_default();
    let winding_ids: std::collections::HashSet<u64> = fx
        .winding
        .keys()
        .copied()
        .filter(|id| !roamers.contains(id))
        .collect();
    for id in winding_ids.iter().copied() {
        if fx.wind_rings.contains_key(&id) {
            continue;
        }
        let Some((_, xf)) = markers.iter().find(|(a, _)| a.mob_id == id) else {
            continue;
        };
        let (x, y) = (xf.translation.x, xf.translation.y);
        let ring = commands
            .spawn((
                TdWindRing { mob_id: id },
                Sprite {
                    color: Color::srgba(1.0, 0.45, 0.12, 0.0),
                    custom_size: Some(Vec2::new(1.5, 0.55)),
                    ..default()
                },
                Transform::from_xyz(x, y + 0.34, prop_depth(y) + 38.0),
            ))
            .id();
        fx.wind_rings.insert(id, ring);
    }
    fx.wind_rings.retain(|id, ent| {
        let keep = winding_ids.contains(id);
        if !keep {
            commands.entity(*ent).try_despawn();
        }
        keep
    });
    let tracked: std::collections::HashSet<Entity> = fx.wind_rings.values().copied().collect();
    for (ent, _ring) in rings_all.iter() {
        if !tracked.contains(&ent) {
            commands.entity(ent).try_despawn();
        }
    }
    for (ring, mut xf, mut sprite) in rings.iter_mut() {
        let Some((_, mxf)) = markers.iter().find(|(a, _)| a.mob_id == ring.mob_id) else {
            continue;
        };
        let y = mxf.translation.y;
        xf.translation.x = mxf.translation.x;
        xf.translation.y = y + 0.34;
        if let Some(left) = fx.winding.get(&ring.mob_id) {
            let closeness = 1.0 - (left / 0.9).clamp(0.0, 1.0);
            let blink = (time.elapsed_secs() * (2.0 + closeness * 8.0)).sin();
            let a = 0.32 + closeness * 0.38 + 0.08 * blink;
            sprite
                .color
                .set_alpha(a.clamp(0.25, 0.82));
            let s = 1.0 - closeness * 0.3;
            sprite.custom_size = Some(Vec2::new(1.5 * s, 0.55 * s));
        }
    }
}

fn mob_spawn_pop(
    time: Res<Time>,
    mut commands: Commands,
    mut pops: Query<(Entity, &mut TdSpawnPop, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (ent, mut pop, mut xf) in &mut pops {
        pop.left -= dt;
        if pop.left <= 0.0 {
            xf.scale = Vec3::ONE;
            commands.entity(ent).remove::<TdSpawnPop>();
            continue;
        }
        let k = (pop.left / 0.3).clamp(0.0, 1.0);
        xf.scale = Vec3::splat(1.0 + 0.3 * k);
    }
}

fn mob_fade_tick(
    time: Res<Time>,
    mut commands: Commands,
    mut fades: Query<(Entity, &mut Sprite, &mut TdMobFade)>,
) {
    let dt = time.delta_secs();
    for (ent, mut sprite, mut fade) in &mut fades {
        fade.secs -= dt;
        if fade.secs <= 0.0 {
            commands.entity(ent).despawn();
            continue;
        }
        if let Some((clip, row)) = &fade.clip {
            let elapsed = fade.total - fade.secs;
            let col = (elapsed / MOB_DEATH_FRAME) as usize;
            if let Some(atlas) = sprite.texture_atlas.as_mut() {
                atlas.index = clip.index(col.min(clip.cols - 1), *row);
            }
            sprite.color.set_alpha((fade.secs / 0.35).clamp(0.0, 1.0));
            continue;
        }
        let k = (fade.secs / fade.total).clamp(0.0, 1.0);
        if let Some(size) = sprite.custom_size {
            sprite.custom_size = Some(size * (0.4 + 0.6 * k));
        }
        sprite.color.set_alpha(k);
    }
}

fn animate_mobs(
    time: Res<Time>,
    td_tex: Res<TdTextures>,
    mut tracker: ResMut<TdTracker>,
    fx: Res<TdFx>,
    mut mobs: Query<(&mut TdMobAnim, &TdMove, &mut Sprite, &mut Transform), With<TdMobMarker>>,
) {
    let dt = time.delta_secs();
    tracker.flash.retain(|_, left| {
        *left -= dt;
        *left > 0.0
    });
    let aims: HashMap<u64, Vec2> = roamer_telegraphs().into_iter().map(|t| (t.mob_id, t.aim)).collect();
    let states = roamer_states();
    let wall = time.elapsed_secs();
    for (mut anim, mv, mut sprite, mut xf) in &mut mobs {
        let Some(set) = td_tex.anims.get(&anim.kind) else { continue };
        let here = Vec2::new(xf.translation.x, xf.translation.y);
        let to_target = mv.target - here;
        if to_target.length() > 0.05 {
            anim.walk_hold = 0.2;
        } else {
            anim.walk_hold = (anim.walk_hold - dt).max(0.0);
        }
        let moving = anim.walk_hold > 0.0;
        let winding = fx.winding.get(&anim.mob_id).copied();
        let flash_on = tracker.flash.get(&anim.mob_id).copied();

        if let Some(aim) = aims.get(&anim.mob_id) {
            let d = *aim - here;
            if d.length() > 0.05 {
                anim.row = super::mob_anim::facing_row(d);
            }
        } else if to_target.length() > 0.12 {
            anim.row = super::mob_anim::facing_row(to_target);
        }
        if anim.was_winding && winding.is_none() {
            anim.strike_left = 0.3;
            anim.t = 0.0;
        }
        anim.was_winding = winding.is_some();
        anim.t += dt;
        anim.strike_left = (anim.strike_left - dt).max(0.0);

        let ai = states.get(&anim.mob_id).copied().unwrap_or(0);
        let staggered = ai == idlecore_core::action_combat::AI_STAGGER;
        let vulnerable = ai == idlecore_core::action_combat::AI_RECOVER;
        let (clip, col) = if staggered && flash_on.is_none() {
            let c = &set.hurt;
            (c, c.cols.saturating_sub(1))
        } else if let Some(left) = flash_on {
            let c = &set.hurt;
            let k = 1.0 - (left / 0.25).clamp(0.0, 1.0);
            (c, (k * c.cols as f32) as usize)
        } else if anim.strike_left > 0.0 {
            let c = &set.attack;
            let span = c.cols.saturating_sub(set.strike_col).max(1);
            let k = 1.0 - anim.strike_left / 0.3;
            (c, set.strike_col + (k * span as f32) as usize)
        } else if winding.is_some() {
            let c = &set.attack;
            let hold = set.strike_col.max(1);
            (c, ((anim.t / 0.12) as usize) % hold)
        } else if moving {
            let c = &set.walk;
            let frame = if ai == idlecore_core::action_combat::AI_IDLE { 0.16 } else { 0.1 };
            (c, ((anim.t / frame) as usize) % c.cols)
        } else {
            let c = &set.idle;
            (c, ((anim.t / 0.16) as usize) % c.cols)
        };
        if sprite.image.id() != clip.image.id() {
            sprite.image = clip.image.clone();
        }
        let index = clip.index(col.min(clip.cols - 1), anim.row);
        match sprite.texture_atlas.as_mut() {
            Some(a) if a.layout == clip.layout => a.index = index,
            _ => sprite.texture_atlas = Some(TextureAtlas { layout: clip.layout.clone(), index }),
        }
        if sprite.flip_x {
            sprite.flip_x = false;
        }

        let is_boss = anim.kind == "Big Slime";
        let color = if flash_on.is_some() {
            Color::srgb(1.0, 0.45, 0.4)
        } else if let Some(left) = winding {
            let urgency = 1.0 + (1.0 - (left / 0.9).clamp(0.0, 1.0)) * 5.0;
            let period = (0.45 / urgency).clamp(0.03, 0.45);
            if (time.elapsed_secs() / period) as usize % 2 == 0 {
                Color::srgb(1.6, 1.5, 1.5)
            } else if anim.elite {
                Color::srgb(1.25, 1.05, 0.45)
            } else {
                Color::WHITE
            }
        } else if vulnerable {
            let k = 0.5 + 0.5 * (wall * 9.0).sin();
            Color::srgb(0.8 + 0.1 * k, 0.9 + 0.1 * k, 1.25 + 0.25 * k)
        } else if anim.elite {
            Color::srgb(1.25, 1.05, 0.45)
        } else {
            Color::WHITE
        };
        let want_rot = if staggered { (wall * 38.0).sin() * 0.14 } else { 0.0 };
        xf.rotation = Quat::from_rotation_z(want_rot);
        if sprite.color != color {
            sprite.color = color;
        }
        if is_boss {
            let want = if winding.is_some() { WIND_BOSS_SWELL } else { 1.0 };
            let s = xf.scale.x;
            let ns = s + (want - s) * dt.min(1.0) * 8.0;
            xf.scale = Vec3::splat(ns);
        }
    }
}

fn mob_anchor_pos(
    mobs_live: &Query<(Entity, &TdMobAnim, &mut TdMove, &mut Transform), With<TdMobMarker>>,
    mob_id: u64,
) -> Option<(f32, f32)> {
    mobs_live
        .iter()
        .find(|(_, anim, _, _)| anim.mob_id == mob_id)
        .map(|(_, _, _, t)| (t.translation.x, t.translation.y))
}

fn process_combat_events(
    snap: &TdSnapshot,
    fx: &mut TdFx,
    commands: &mut Commands,
    player_xf: &PlayerTransform,
    shake: &mut crate::plugins::camera::CameraShake,
    mobs_live: &Query<(Entity, &TdMobAnim, &mut TdMove, &mut Transform), With<TdMobMarker>>,
) {
    for row in &snap.events {
        if row.event_id <= fx.last_event_id {
            continue;
        }
        fx.last_event_id = fx.last_event_id.max(row.event_id);
        let Some(plan) = fx_plan(&row.kind) else { continue };
        if row.attacker_mob > 0 && row.kind != "player_hit" {
            fx.posing.insert(row.attacker_mob, 0.55);
        }
        if row.kind == "mob_wind" && row.attacker_mob > 0 {
            let boss = snap
                .mobs
                .iter()
                .find(|m| m.mob_id == row.attacker_mob)
                .is_some_and(|m| m.kind == "Big Slime");
            fx.winding.insert(
                row.attacker_mob,
                if boss { WIND_POSE_BOSS_SECS } else { WIND_POSE_SECS },
            );
        }
        if row.kind == "player_hit" {
            fx.player_swing = 0.35;
        }
        if row.kind == "player_hurt" {
            shake.shake(0.3);
            fx.hitstop_left = fx.hitstop_left.max(0.05);
            fx.hurt_flash = 0.45;
        }
        let (tx, ty) = fx_target_pos(row);
        match plan {
            FxBirth::Bolt(color) => {
                let from = (row.attacker_mob != 0)
                    .then(|| snap.mobs.iter().find(|m| m.mob_id == row.attacker_mob))
                    .flatten()
                    .map(|m| Vec2::new(m.x, m.y - 0.4));
                if let Some(from) = from {
                    let dist = (Vec2::new(tx, ty) - from).length();
                    commands.spawn((
                        TdBolt {
                            t: 0.0,
                            ttl: (dist / 22.0).clamp(0.15, 0.6),
                            from,
                            to: Vec2::new(tx, ty),
                        },
                        Sprite {
                            color: Color::srgb(color[0], color[1], color[2]),
                            custom_size: Some(Vec2::new(0.7, 0.18)),
                            ..default()
                        },
                        Transform::from_xyz(from.x, from.y, prop_depth(ty) + 41.0),
                    ));
                    commands.spawn((
                        TdImpact { t: -0.3, ttl: 0.3, size: 0.9 },
                        Sprite {
                            color: Color::srgba(color[0], color[1], color[2], 0.9),
                            custom_size: Some(Vec2::splat(0.4)),
                            ..default()
                        },
                        Transform::from_xyz(tx, ty, prop_depth(ty) + 42.0),
                    ));
                } else {
                    impact_sprite(commands, color, tx, ty, 0.9);
                    if let Some(dmg) = strike_damage(&row.detail) {
                        let jitter = dmg_jitter(fx.dmg_salt);
                        fx.dmg_salt = fx.dmg_salt.wrapping_add(1);
                        spawn_float_number(
                            commands,
                            zelda_font(fx),
                            tx,
                            ty,
                            &dmg.to_string(),
                            Color::srgba(1.0, 0.85, 0.7, 0.95),
                            jitter,
                            0.72,
                            0.6,
                            0.02,
                            Color::srgba(0.12, 0.07, 0.04, 0.9),
                        );
                    }
                }
            }
            FxBirth::Impact(color) => {
                let size = if row.kind == "struct_fell" { 1.6 } else { 1.0 };
                impact_sprite(commands, color, tx, ty, size);
                if let Some(dmg) = strike_damage(&row.detail) {
                    let jitter = dmg_jitter(fx.dmg_salt);
                    fx.dmg_salt = fx.dmg_salt.wrapping_add(1);
                    spawn_float_number(
                        commands,
                        zelda_font(fx),
                        tx,
                        ty,
                        &dmg.to_string(),
                        Color::srgba(1.0, 0.85, 0.7, 0.95),
                        jitter,
                        0.72,
                        0.6,
                        0.02,
                        Color::srgba(0.12, 0.07, 0.04, 0.9),
                    );
                }
            }
            FxBirth::PlayerHurt => {
                impact_sprite(commands, [1.0, 0.2, 0.15], tx, ty, 1.0);
                {
                    let (sx, sy) = crate::floating_origin::local_to_server(Vec2::new(
                        player_xf.translation.x,
                        player_xf.translation.y,
                    ));
                    info!("HURT-CLIENT {} screen_srv=({sx:.2},{sy:.2}) event={}", row.detail, row.event_id);
                }
            }
            FxBirth::CapitalHit => {                fx.capital_hit.insert(row.capital_id, 0.5);
                if row.wave_id != 0 && fx.toasted_waves.insert(row.wave_id) {
                    commands.spawn((
                        TdWorldToast { t: 0.0 },
                        Text2d::new("⚑ Capital under attack!"),
                        TextFont { font_size: 22.0.into(), ..default() },
                        TextColor(Color::srgb(1.0, 0.35, 0.3)),
                        TextShadow {
                            color: Color::BLACK,
                            offset: Vec2::new(1.0, 1.0),
                        },
                        Transform::from_xyz(tx, ty + 2.0, prop_depth(ty) + 60.0),
                    ));
                }
            }
            FxBirth::PlayerHit => {
                let to = Vec2::new(tx, ty);
                let ranged = event_weapon_is_ranged(&row.detail);
                if ranged {
                    let from = Vec2::new(player_xf.translation.x, player_xf.translation.y - 0.4);
                    let dist = to.distance(from);
                    if dist > 0.4 {
                        let dir = (to - from) / dist.max(1e-3);
                        commands.spawn((
                            TdBolt {
                                t: 0.0,
                                ttl: (dist / 26.0).clamp(0.12, 0.45),
                                from,
                                to,
                            },
                            Sprite {
                                color: Color::srgba(1.0, 0.9, 0.5, 1.0),
                                custom_size: Some(Vec2::new(0.9, 0.22)),
                                ..default()
                            },
                            Transform::from_xyz(from.x, from.y, prop_depth(ty) + 43.0),
                        ));
                        impact_sprite(
                            commands,
                            [1.0, 0.9, 0.5],
                            tx + dir.x * 0.25,
                            ty + dir.y * 0.25,
                            1.0,
                        );
                    } else {
                        impact_sprite(commands, [1.0, 0.9, 0.5], tx, ty, 0.9);
                    }
                } else {
                    impact_sprite(commands, [1.0, 0.9, 0.5], tx, ty, 0.9);
                }
                let (nx, ny) = mob_anchor_pos(mobs_live, row.attacker_mob)
                    .unwrap_or((tx, ty));
                let _ = (nx, ny);
                fx.hitstop_left = fx.hitstop_left.max(0.07);
                shake.shake(0.18);
            }
            FxBirth::MobFall => {
                impact_sprite(commands, [1.0, 0.85, 0.4], tx, ty, 1.7);
                impact_sprite(commands, [1.0, 1.0, 1.0], tx, ty + 0.1, 1.1);
                fx.hitstop_left = fx.hitstop_left.max(0.09);
                shake.shake(0.32);
            }
            FxBirth::MobWind => {
                let (wx, wy) = mob_anchor_pos(mobs_live, row.attacker_mob).unwrap_or((tx, ty));
                let boss = snap
                    .mobs
                    .iter()
                    .find(|m| m.mob_id == row.attacker_mob)
                    .is_some_and(|m| m.kind == "Big Slime");
                impact_sprite(commands, [0.95, 0.95, 0.95], wx, wy, if boss { 1.6 } else { 1.0 });
            }
            FxBirth::PlayerDodge => {
                spawn_zelda_number(
                    commands,
                    zelda_font(fx),
                    player_xf.translation.x,
                    player_xf.translation.y,
                    "DODGED!",
                    Color::srgb(0.75, 0.75, 0.78),
                    0.0,
                );
            }
        }
    }
}

fn impact_sprite(commands: &mut Commands, color: [f32; 3], x: f32, y: f32, size: f32) {
    commands.spawn((
        TdImpact { t: 0.0, ttl: 0.38, size },
        Sprite {
            color: Color::srgba(color[0], color[1], color[2], 0.85),
            custom_size: Some(Vec2::splat(0.5)),
            ..default()
        },
        Transform::from_xyz(x, y, prop_depth(y) + 42.0),
    ));
}

fn strike_damage(detail: &str) -> Option<u32> {
    strip_actor(detail).rsplit_once('|')?.1.trim().parse::<u32>().ok()
}

pub(crate) fn event_actor(detail: &str) -> Option<&str> {
    detail.rsplit_once("|@").map(|(_, a)| a)
}

fn strip_actor(detail: &str) -> &str {
    detail.rsplit_once("|@").map(|(d, _)| d).unwrap_or(detail)
}

fn event_weapon_is_ranged(detail: &str) -> bool {
    let Some(name) = detail.split_once('|').map(|(w, _)| w.trim()) else {
        return false;
    };
    name.rsplit(' ').next().is_some_and(|last| last.eq_ignore_ascii_case("Bow"))
}

#[derive(Component)]
pub(crate) struct TdFloatText {
    t: f32,
    base: Vec2,
    rise: f32,
}

fn dmg_jitter(salt: u32) -> f32 {
    let h = salt.wrapping_mul(0x9E37_79B9).wrapping_mul(0x9E37_79B9);
    let tap = (h >> 16) % 9;
    (tap as f32 - 4.0) * 0.088
}

fn spawn_zelda_number(
    commands: &mut Commands,
    font: Option<&Handle<Font>>,
    x: f32,
    y: f32,
    text: &str,
    fill: Color,
    jitter: f32,
) {
    spawn_float_number(
        commands,
        font,
        x,
        y,
        text,
        fill,
        jitter,
        1.15,
        1.15,
        0.034,
        Color::srgb(0.3, 0.06, 0.03),
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_float_number(
    commands: &mut Commands,
    font: Option<&Handle<Font>>,
    x: f32,
    y: f32,
    text: &str,
    fill: Color,
    jitter: f32,
    font_size: f32,
    rise: f32,
    shadow_offset: f32,
    shadow_color: Color,
) {
    let base = Vec2::new(x + jitter, y + 0.55);
    commands.spawn((
        TdFloatText { t: 0.0, base, rise },
        Text2d::new(text),
        TextFont {
            font: font.map(bevy::text::FontSource::from).unwrap_or_default(),
            font_size: font_size.into(),
            ..default()
        },
        TextColor(fill),
        TextShadow {
            color: shadow_color,
            offset: Vec2::new(shadow_offset, shadow_offset),
        },
        Transform::from_translation(Vec3::new(base.x, base.y, prop_depth(y) + 60.0))
            .with_scale(Vec3::ZERO),
    ));
}

fn load_dmg_font(mut fx: ResMut<TdFx>, asset: Res<AssetServer>) {
    if fx.font_dmg.is_none() {
        fx.font_dmg = Some(asset.load("fonts/FiraSans-Bold.ttf"));
    }
}

fn zelda_font(fx: &TdFx) -> Option<&Handle<Font>> {
    fx.font_dmg.as_ref()
}

fn fx_target_pos(row: &FxEventRow) -> (f32, f32) {
    if row.slot_x >= 0 && row.slot_y >= 0 {
        let (x, y) = idlecore_core::slots::slot_center(row.slot_x, row.slot_y);
        return (x, y);
    }
    let c = TileCoord::from_id(row.target_hex_id);
    hex_center(c.x, c.y)
}

#[allow(clippy::type_complexity)]
fn combat_fx_tick(
    time: Res<Time>,
    mut ftime: ResMut<Time<Virtual>>,
    mut fx: ResMut<TdFx>,
    mut commands: Commands,
    mut bolts: Query<(Entity, &mut TdBolt, &mut Transform), (Without<TdMobMarker>, Without<TdFloatText>)>,
    mut impacts: Query<(Entity, &mut TdImpact, &mut Sprite), (Without<TdMobMarker>, Without<TdCapitalMarker>)>,
    mut toasts: Query<(Entity, &mut TdWorldToast, &mut TextColor), Without<TdFloatText>>,
    mut floats: Query<
        (Entity, &mut TdFloatText, &mut Transform, &mut TextColor),
        (Without<TdMobMarker>, Without<TdWorldToast>, Without<TdBolt>),
    >,
    mut capitals: Query<(Entity, &TdCapitalMarker, &mut Sprite), (Without<TdMobMarker>, Without<TdImpact>)>,
) {
    if fx.hitstop_left > 0.0 {
        fx.hitstop_left -= ftime.delta_secs();
        ftime.set_relative_speed(0.3);
    } else if ftime.relative_speed() != 1.0 {
        ftime.set_relative_speed(1.0);
    }
    let dt = time.delta_secs();
    fx.posing.retain(|_, left| {
        *left -= dt;
        *left > 0.0
    });
    fx.winding.retain(|_, left| {
        *left -= dt;
        *left > 0.0
    });
    fx.hurt_flash = (fx.hurt_flash - dt).max(0.0);
    fx.capital_hit.retain(|_, left| {
        *left -= dt;
        *left > 0.0
    });

    for (entity, mut bolt, mut transform) in bolts.iter_mut() {
        bolt.t += dt;
        if bolt.t >= bolt.ttl {
            commands.entity(entity).despawn();
            continue;
        }
        let k = (bolt.t / bolt.ttl).clamp(0.0, 1.0);
        let pos = bolt.from.lerp(bolt.to, k);
        transform.translation.x = pos.x;
        transform.translation.y = pos.y + 0.25 * (k * std::f32::consts::PI).sin();
    }

    for (entity, mut impact, mut sprite) in impacts.iter_mut() {
        impact.t += dt;
        if impact.t < 0.0 {
            sprite.color.set_alpha(0.0);
            continue;
        }
        if impact.t >= impact.ttl {
            commands.entity(entity).despawn();
            continue;
        }
        let k = (impact.t / impact.ttl).clamp(0.0, 1.0);
        sprite.custom_size = Some(Vec2::splat(impact.size * (0.5 + k)));
        let base = sprite.color.to_srgba();
        sprite.color.set_alpha(0.85 * (1.0 - k));
        let _ = base;
    }

    for (entity, mut toast, mut text_color) in toasts.iter_mut() {
        toast.t += dt;
        if toast.t >= 2.0 {
            commands.entity(entity).despawn();
            continue;
        }
        text_color.0.set_alpha((1.0 - toast.t / 2.0).max(0.0));
    }

    for (entity, mut float, mut transform, mut text_color) in floats.iter_mut() {
        float.t += dt;
        const T_POP: f32 = 0.14;
        const T_LIFE: f32 = 0.95;
        if float.t >= T_LIFE {
            commands.entity(entity).despawn();
            continue;
        }
        let k = (float.t / T_LIFE).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - k) * (1.0 - k);
        transform.translation.x = float.base.x;
        transform.translation.y = float.base.y + float.rise * eased;
        let scale = if float.t < T_POP {
            let p = float.t / T_POP;
            p * (1.0 + 0.18 * (p * std::f32::consts::PI).sin())
        } else {
            1.0
        };
        transform.scale = Vec3::splat(scale);
        let fade_k = ((k - 0.65) / 0.35).clamp(0.0, 1.0);
        text_color.0.set_alpha(1.0 - fade_k);
    }

    for (_entity, marker, mut sprite) in capitals.iter_mut() {
        let flash = fx.capital_hit.get(&marker.1).copied().unwrap_or(0.0);
        let color = if flash > 0.0 && (flash * 18.0) as usize % 2 == 0 {
            Color::srgb(1.0, 0.25, 0.2)
        } else if flash > 0.0 {
            Color::srgb(1.0, 0.65, 0.4)
        } else {
            Color::srgb(1.0, 0.9, 0.6)
        };
        if sprite.color != color {
            sprite.color = color;
        }
    }
}

fn td_pulse(
    time: Res<Time>,
    tdview: Res<TdView>,
    mut overlays: Query<&mut Sprite, With<TdOverlay>>,
) {
    if tdview.incoming.is_none() {
        return;
    }
    let alpha = 0.10 + 0.10 * (time.elapsed_secs() * 2.5).sin().abs();
    for mut sprite in &mut overlays {
        if sprite.color.alpha() > 0.05 {
            sprite.color.set_alpha(alpha);
        }
    }
}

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
        "WALLS",
        &[
            cfg::ITEM_BONE_BARRICADE,
            cfg::ITEM_WOOD_WALL,
            cfg::ITEM_IRON_WALL,
        ],
    ),
    (
        "TOWERS",
        &[
            cfg::ITEM_ARROW_TOWER,
            cfg::ITEM_BALLISTA,
            cfg::ITEM_LANTERN_TOWER,
            cfg::ITEM_COCONUT_TOWER,
            cfg::ITEM_FROST_TOWER,
        ],
    ),
    (
        "TRAPS",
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

fn hint_color(held: &str, claim_ready: bool) -> Option<Color> {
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
struct TdHexTex {
    ready: bool,
    hex: Handle<Image>,
}

fn make_td_hex_image() -> Image {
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

fn point_in_hex(tx: f32, ty: f32, corners: &[(f32, f32); 6]) -> bool {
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

fn init_td_hex_tex(mut td: ResMut<TdHexTex>, mut images: ResMut<Assets<Image>>) {
    if td.ready {
        return;
    }
    td.hex = images.add(make_td_hex_image());
    td.ready = true;
    info!("TD hex hint texture ready");
}

fn td_place_hints(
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
        let (cx, cy) = hex_center(q, r);
        commands.spawn((
            TdHint,
            Sprite {
                color,
                custom_size: Some(Vec2::splat(WorldGenConfig::TILE_SIZE)),
                ..default()
            },
            Transform::from_xyz(cx, cy, prop_depth(cy) + 4.0),
        ));
    };

    match held.as_str() {
        _ if building.is_some() => {
            for (&hex_id, owner) in &td.owners {
                if !mine(owner) {
                    continue;
                }
                let c = TileCoord::from_id(hex_id);
                let (cx, cy) = hex_center(c.x, c.y);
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
                    let (cx, cy) = hex_center(coord.x, coord.y);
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
                let (cx, cy) = hex_center(c.x, c.y);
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
                    let (cx, cy) = hex_center(nq, nr);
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

fn td_build_keys(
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

fn choose_upgrade_target(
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

fn td_upgrade_keys(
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

fn td_build_row_clicks(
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
            .map(|d| d.cost.iter().map(|(i, q)| format!("{q}x{i} ")).collect::<String>())
            .unwrap_or_default();
        net.push(NetEvent::ServerMessage(format!(
            "BUILD MODE: {kind} ({cost}) — E on a lit hex; ESC cancels"
        )));
        panel.close();
        net.mark_td_dirty();
    }
}

fn td_build_row_tint(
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
            Color::srgb(0.16, 0.42, 0.32)
        } else if can_afford {
            crate::ui::panel::ROW_BG
        } else {
            Color::srgb(0.09, 0.1, 0.14)
        };
        if bg.0 != want_bg {
            bg.0 = want_bg;
        }
        let want_border = if armed {
            crate::ui::panel::GOOD
        } else {
            crate::ui::panel::FRAME_BORDER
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

fn td_build_icons(td: Res<TdTextures>, mut rows: Query<(&TdBuildRow, &mut ImageNode, &mut Node)>) {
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
            node.width = Val::Px(w);
            node.height = Val::Px(h);
        }
    }
}

#[derive(Component)]
pub struct TdWellnessRoot;

#[derive(Component)]
pub struct TdHpFill;

#[derive(Component)]
pub struct TdHpTxt;

#[derive(Component)]
pub struct TdWeaponTxt;

#[derive(Component)]
pub struct TdDashTxt;

#[derive(Component)]
pub struct TdVeilRoot;

#[derive(Component)]
pub struct TdVeilTxt;

fn combat_hp_ratio(hp: u32, max: u32) -> f32 {
    clamp_ratio(hp as f32, max as f32)
}

fn next_owned_tier(current: u8, owned_mask: u16) -> u8 {
    let owned = owned_mask | 0b1;
    if (current + 1..=5).find(|&t| owned & (1 << t) != 0).is_none() {
        (0..current).find(|&t| owned & (1 << t) != 0).unwrap_or(current)
    } else {
        (current + 1..=5).find(|&t| owned & (1 << t) != 0).unwrap() as u8
    }
}

fn spawn_td_wellness(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: bevy::text::FontSource = asset_server.load("fonts/FiraSans-Bold.ttf").into();

    commands
        .spawn((
            Name::new("td_wellness"),
            TdWellnessRoot,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(16.0),
                right: Val::Px(16.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: Val::Px(4.0),
                padding: UiRect::all(Val::Px(8.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.05, 0.09, 0.85)),
            BorderColor::all(Color::srgb(0.6, 0.15, 0.15)),
        ))
        .with_children(|parent| {
            parent.spawn((
                TdWeaponTxt,
                Text::default(),
                TextFont { font: font.clone(), font_size: 12.0.into(), ..default() },
                TextColor(Color::srgb(1.0, 0.9, 0.5)),
            ));
            parent
                .spawn((
                    Node {
                        width: Val::Px(260.0),
                        height: Val::Px(16.0),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)),
                ))
                .with_child((
                    TdHpFill,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(16.0),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.25, 0.9, 0.3)),
                ));
            parent.spawn((
                TdHpTxt,
                Text::default(),
                TextFont { font: font.clone(), font_size: 15.0.into(), ..default() },
                TextColor(Color::WHITE),
            ));
            parent.spawn((
                TdDashTxt,
                Text::default(),
                TextFont { font: font.clone(), font_size: 12.0.into(), ..default() },
                TextColor(Color::srgb(0.55, 0.85, 1.0)),
            ));
        });

    commands
        .spawn((
            Name::new("td_death_veil"),
            TdVeilRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.0, 0.04, 0.65)),
            GlobalZIndex(50),
        ))
        .with_children(|parent| {
            parent.spawn((
                TdVeilTxt,
                Text::new("You fell."),
                TextFont { font, font_size: 26.0.into(), ..default() },
                TextColor(Color::WHITE),
                TextLayout::new(Justify::Center, bevy::text::LineBreak::NoWrap),
            ));
        });
}

fn update_combat_hud(
    time: Res<Time>,
    inv: Res<crate::inventory::Inventory>,
    player: Query<&crate::player::ClientPlayer>,
    net: Option<Res<crate::net::plugin::Net>>,
    mut throttle: Local<f32>,
    mut ps: ParamSet<(
        Query<(&mut Node, &mut BackgroundColor), With<TdHpFill>>,
        Query<&mut Node, With<TdVeilRoot>>,
        Query<&mut Text, With<TdHpTxt>>,
        Query<&mut Text, With<TdWeaponTxt>>,
        Query<&mut Text, With<TdDashTxt>>,
        Query<&mut Text, With<TdVeilTxt>>,
    )>,
) {
    *throttle += time.delta_secs();
    if *throttle < 0.1 {
        return;
    }
    *throttle = 0.0;
    let Ok(p) = player.single() else { return };
    let now = unix_now_secs();

    let known = net
        .as_ref()
        .map(|n| n.address.is_some())
        .unwrap_or(false);
    if !known {
        if let Ok(mut text) = ps.p2().single_mut() {
            **text = String::new();
        }
        if let Ok(mut text) = ps.p3().single_mut() {
            **text = String::new();
        }
        if let Ok(mut node) = ps.p1().single_mut() {
            node.display = Display::None;
        }
        return;
    }

    if p.death_until_utc > now {
        if let Ok(mut node) = ps.p1().single_mut() {
            node.display = Display::Flex;
        }
        if let Ok(mut text) = ps.p5().single_mut() {
            **text = format!("You fell. Respawning in {}s", p.death_until_utc - now);
        }
        return;
    }
    if let Ok(mut node) = ps.p1().single_mut() {
        node.display = Display::None;
    }

    let max = idlecore_core::player_combat::player_max_hp(p.level) + p.gear_hp;
    let hp = if p.hp == 0 { max } else { p.hp };
    let ratio = combat_hp_ratio(hp, max);
    if let Ok((mut node, mut bg)) = ps.p0().single_mut() {
        node.width = Val::Percent(ratio * 100.0);
        *bg = BackgroundColor(hp_bar_color(ratio));
    }
    let in_combat = p.hostile_until_utc > now;
    if let Ok(mut text) = ps.p2().single_mut() {
        **text = format!(
            "Vida {hp} / {max}{}",
            if in_combat { "  (em combate)" } else { "  +" }
        );
    }
    if let Ok(mut text) = ps.p3().single_mut() {
        let arrows = match p.weapon_def().ammo {
            Some(ammo) => inv.counts.get(ammo).copied().unwrap_or(0).to_string(),
            None => String::new(),
        };
        let ammo_note = if arrows.is_empty() {
            String::new()
        } else {
            format!(" · {arrows} {}", p.weapon_def().ammo.unwrap_or(""))
        };
        **text = format!("Wpn: {}{}", p.weapon_def().name, ammo_note);
    }
    if let Ok(mut text) = ps.p4().single_mut() {
        let fine_left = p.dodge_cd_until_ms.saturating_sub(unix_ms());
        **text = if fine_left > 0 {
            format!("Esquiva [Espaço] · {}ms", fine_left)
        } else {
            "Esquiva [Espaço]".to_string()
        };
    }
}

#[allow(clippy::type_complexity)]
fn td_combat_input(
    mut keys: Res<ButtonInput<KeyCode>>,
    mut mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    widgets: Query<&Interaction>,
    mut mode_panel: ParamSet<(Res<TdBuildMode>, Res<CommandPanel>, Res<crate::plugins::camera::CameraZoom>)>,
    mobs: Query<(&TdMobAnim, &Transform), With<TdMobMarker>>,
    mut net: ResMut<Net>,
    player_xf: Res<PlayerTransform>,
    mut orientation: ResMut<crate::player::PlayerOrientation>,
    mut p: Query<&mut crate::player::ClientPlayer>,
    rows: Res<TdStructRows>,
    td_tex: Res<TdTextures>,
    mut skins: ResMut<crate::skins::PlayerSkins>,
    minimap_state: Res<crate::minimap::MinimapState>,
    mut fx: ResMut<TdFx>,
) {
    if net.address.is_none() {
        return;
    }
    let armed_build = mode_panel.p0().kind.is_some();
    let panel_open = mode_panel.p1().open || mode_panel.p1().is_open(Tab::Build);
    let Ok(mut player) = p.single_mut() else { return };
    let now = unix_now_secs();
    if player.death_until_utc > now {
        return;
    }

    let ground_zoom = mode_panel.p2().scale >= crate::world_map::SHOW_BELOW_ZOOM;
    let now_ms = unix_ms();
    let swing_busy = now_ms < player.attack_cd_until_ms;
    if let Some((angle, queued_at)) = skins.buffered_attack {
        if (now_ms as f64 / 1000.0) - queued_at > 0.5 {
            skins.buffered_attack = None;
        } else if !armed_build && !panel_open && !swing_busy {
            skins.buffered_attack = None;
            fire_player_strike(
                &mut skins,
                &mut orientation,
                &mut net,
                &mut *player,
                angle,
            );
        }
    }

    let special_pressed = keys.just_pressed(KeyCode::KeyQ)
        || (ground_zoom && mouse.just_pressed(MouseButton::Right));
    if special_pressed && !armed_build && !panel_open && player.special_cd_until_ms <= now_ms {
        let angle = cursor_angle(&windows, &cameras, &player_xf).unwrap_or(orientation.facing_angle);
        fire_player_special(&mut skins, &mut orientation, &mut net, &mut player, angle);
    }

    if keys.just_pressed(KeyCode::KeyF) && !armed_build {
        let angle = orientation.facing_angle;
        if swing_busy {
            skins.buffered_attack = Some((angle, now_ms as f64 / 1000.0));
        } else {
            fire_player_strike(
                &mut skins,
                &mut orientation,
                &mut net,
                &mut *player,
                angle,
            );
        }
    }

    if keys.just_pressed(KeyCode::KeyC) {
        let owned = player.weapons_owned | 0b1;
        let next = next_owned_tier(player.weapon, owned);
        let tx = net.sender();
        send_reducer(&mut net, |r| {
            r.equip_weapon_then(next, reducer_report("equip", tx.clone(), 0))
        });
    }
    if keys.just_pressed(KeyCode::KeyV) && player.weapon < 5 {
        let next = player.weapon + 1;
        let tx = net.sender();
        send_reducer(&mut net, |r| {
            r.equip_weapon_then(next, reducer_report("equip", tx.clone(), 0))
        });
    }

    if armed_build || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    if panel_open {
        return;
    }
    if widgets.iter().any(|i| matches!(i, Interaction::Hovered | Interaction::Pressed)) {
        return;
    }
    if crate::minimap::cursor_on_minimap(&windows, &minimap_state) {
        return;
    }
    let Ok(window) = windows.single() else { return };
    let Some(cursor) = window.cursor_position() else { return };
    let Ok((camera, cam_xf)) = cameras.single() else { return };
    let Ok(world) = camera.viewport_to_world_2d(cam_xf, cursor) else { return };
    let world = Vec2::new(world.x, world.y);
    let me = Vec2::new(player_xf.translation.x, player_xf.translation.y);
    let structure_hit = rows.rows.iter().any(|row| {
        cfg::defense_kind(&row.kind).is_some()
            && {
                let (_, aspect, _, height) = structure_sprite(&td_tex, &row.kind);
                structure_cursor_hit(world, row.x, row.y, aspect, height)
            }
    });
    if structure_hit {
        return;
    }
    let reach =
        (player.weapon_def().range_hexes.max(1) as f32) * WorldGenConfig::TILE_SIZE * 1.6;
    let target = mobs
        .iter()
        .map(|(a, t)| (a.mob_id, Vec2::new(t.translation.x, t.translation.y + 1.6)))
        .min_by(|a, b| (a.1 - world).length().total_cmp(&(b.1 - world).length()))
        .filter(|(_, mob_pos)| {
            (mob_pos - world).length() < 2.4
                && (mob_pos - me).length() <= reach + WorldGenConfig::TILE_SIZE
        })
        .map(|(_, pos)| pos)
        .unwrap_or(world);
    let angle = (target - me).y.atan2((target - me).x);
    orientation.facing_angle = angle;
    if swing_busy {
        skins.buffered_attack = Some((angle, now_ms as f64 / 1000.0));
    } else {
        fire_player_strike(
            &mut skins,
            &mut orientation,
            &mut net,
            &mut *player,
            angle,
        );
    }
}

fn fire_player_strike(
    skins: &mut crate::skins::PlayerSkins,
    orientation: &mut crate::player::PlayerOrientation,
    net: &mut Net,
    player: &mut crate::player::ClientPlayer,
    angle: f32,
) {
    if out_of_ammo(net, player) {
        return;
    }
    orientation.facing_angle = angle;
    crate::skins::start_attack(
        skins,
        crate::skins::AttackAnim::of_weapon(player.weapon_def().anim),
    );
    let now_ms = unix_ms();
    let w = player.weapon_def();
    let class = idlecore_core::action_combat::weapon_class(w.anim);
    let step = idlecore_core::action_combat::next_combo_step(player.combo_step, player.combo_until_ms, now_ms);
    let sw = idlecore_core::action_combat::combo_swing(class, step, w.cd_secs >= 2);
    player.combo_step = step;
    player.move_lock_until_ms = now_ms + sw.commit_ms;
    player.attack_cd_until_ms = now_ms + sw.recovery_ms;
    player.combo_until_ms = now_ms + sw.recovery_ms + idlecore_core::action_combat::COMBO_WINDOW_MS;
    crate::net::telegraph::queue_swing(Vec2::new(player.position.x, player.position.y), angle, sw, step);
    let tx = net.sender();
    send_reducer(net, |r| {
        r.player_strike_then(angle, reducer_report("attack", tx, 0))
    });
}

fn out_of_ammo(net: &mut Net, player: &crate::player::ClientPlayer) -> bool {
    let Some(ammo) = player.weapon_def().ammo else { return false };
    if crate::inventory::ammo_count(ammo) > 0 {
        return false;
    }
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let now = unix_ms();
    if now.saturating_sub(LAST.load(std::sync::atomic::Ordering::Relaxed)) > 1500 {
        LAST.store(now, std::sync::atomic::Ordering::Relaxed);
        net.push(crate::net::plugin::NetEvent::ServerMessage(format!(
            "Sem {ammo}s! Crie na forja (G) ou troque de arma na hotbar."
        )));
    }
    true
}

fn fire_player_special(
    skins: &mut crate::skins::PlayerSkins,
    orientation: &mut crate::player::PlayerOrientation,
    net: &mut Net,
    player: &mut crate::player::ClientPlayer,
    angle: f32,
) {
    if out_of_ammo(net, player) {
        return;
    }
    orientation.facing_angle = angle;
    crate::skins::start_attack(
        skins,
        crate::skins::AttackAnim::of_weapon(player.weapon_def().anim),
    );
    let now_ms = unix_ms();
    let class = idlecore_core::action_combat::weapon_class(player.weapon_def().anim);
    let sw = idlecore_core::action_combat::special_swing(class);
    player.special_cd_until_ms = now_ms + idlecore_core::action_combat::SPECIAL_CD_MS;
    player.attack_cd_until_ms = now_ms + sw.recovery_ms;
    player.move_lock_until_ms = now_ms + sw.commit_ms;
    player.dodge_until_ms = player.dodge_until_ms.max(now_ms + idlecore_core::action_combat::SPECIAL_IFRAME_MS);
    player.combo_step = 0;
    player.combo_until_ms = 0;
    crate::net::telegraph::queue_swing(Vec2::new(player.position.x, player.position.y), angle, sw, 9);
    let tx = net.sender();
    send_reducer(net, |r| {
        r.player_special_then(angle, reducer_report("special", tx, 0))
    });
}

fn cursor_angle(
    windows: &Query<&Window>,
    cameras: &Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    player_xf: &PlayerTransform,
) -> Option<f32> {
    let window = windows.single().ok()?;
    let cursor = window.cursor_position()?;
    let (camera, cam_xf) = cameras.single().ok()?;
    let world = camera.viewport_to_world_2d(cam_xf, cursor).ok()?;
    let d = world - Vec2::new(player_xf.translation.x, player_xf.translation.y);
    (d.length() > 0.01).then(|| d.y.atan2(d.x))
}

fn unix_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Component)]
struct TdBannerRoot;

#[derive(Component)]
struct TdBannerText;

#[derive(Component)]
pub struct TdBuildRow(pub &'static str);

#[derive(Component)]
struct TdBuildRowIcon;

#[derive(Component)]
struct TdBuildCost;

#[derive(Component)]
struct TdSelPanelRoot;
#[derive(Component)]
struct TdSelHeader;
#[derive(Component)]
struct TdSelHpBar;
#[derive(Component)]
struct TdSelStats;
#[derive(Component)]
struct TdSelXp;
#[derive(Component)]
struct TdSelActions;
#[derive(Component)]
struct TdSelUpgrade;
#[derive(Component)]
struct TdSelUpgradeTxt;
#[derive(Component)]
struct TdSelRemove;
#[derive(Component)]
struct TdSelRemoveTxt;
#[derive(Component)]
struct TdSelRefund;

#[derive(Component)]
struct TdSelectFx;

#[derive(Component)]
struct TdNextRaidRoot;

#[derive(Component)]
struct TdNextRaidText;

#[derive(Component)]
struct TdNextRaidBar;

#[derive(Component)]
struct TdStatsRoot;

#[derive(Component)]
struct TdStatGoldVal;

#[derive(Component)]
struct TdCapLevelVal;

#[derive(Component)]
struct TdCapHpBar;

#[derive(Component)]
struct TdCapHpVal;

const NEXT_RAID_BAR_W: f32 = 132.0;

fn spawn_td_hud(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: bevy::text::FontSource = asset_server.load("fonts/FiraSans-Bold.ttf").into();

    commands
        .spawn((
            Name::new("td_banner"),
            TdBannerRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(110.0),
                left: Val::Percent(25.0),
                width: Val::Percent(50.0),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Text::default(),
                    TextFont {
                        font: font.clone(),
                        font_size: FontSize::Px(20.0),
                        ..default()
                    },
                    TextLayout::new(Justify::Center, bevy::text::LineBreak::NoWrap),
                    TextShadow {
                        color: Color::BLACK,
                        offset: Vec2::new(1.0, 1.0),
                    },
                ))
                .with_child((
                    TextSpan::new(""),
                    TextColor(Color::srgb(1.0, 0.35, 0.3)),
                    TdBannerText,
                ));
        });

    commands
        .spawn((
            Name::new("td_next_raid_widget"),
            TdNextRaidRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(20.0),
                left: Val::Px(20.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)),
                column_gap: Val::Px(4.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(9.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.05, 0.09, 0.85)),
            BorderColor::all(Color::srgb(0.55, 0.4, 0.0)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("NEXT RAID"),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.78, 0.15)),
                TextShadow {
                    color: Color::BLACK,
                    offset: Vec2::new(1.0, 1.0),
                },
            ));
            parent.spawn((
                Text::new("--:--"),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                TextShadow {
                    color: Color::BLACK,
                    offset: Vec2::new(1.0, 1.0),
                },
                TdNextRaidText,
            ));
            parent
                .spawn((
                    Node {
                        width: Val::Px(NEXT_RAID_BAR_W),
                        height: Val::Px(6.0),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)),
                ))
                .with_child((
                    Node {
                        width: Val::Px(NEXT_RAID_BAR_W),
                        height: Val::Px(6.0),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(1.0, 0.78, 0.15)),
                    TdNextRaidBar,
                ));
        });

    commands
        .spawn((
            Name::new("td_stats_panel"),
            TdStatsRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(122.0),
                left: Val::Px(20.0),
                width: Val::Px(176.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(10.0)),
                row_gap: Val::Px(5.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(9.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.05, 0.09, 0.85)),
            BorderColor::all(Color::srgb(0.35, 0.33, 0.6)),
        ))
        .with_children(|parent| {
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Text::new("⛁ GOLD"),
                        TextFont {
                            font: font.clone(),
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.84, 0.0)),
                        TextShadow {
                            color: Color::BLACK,
                            offset: Vec2::new(1.0, 1.0),
                        },
                    ));
                    row.spawn((
                        Text::new("-"),
                        TextFont {
                            font: font.clone(),
                            font_size: FontSize::Px(16.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        TextShadow {
                            color: Color::BLACK,
                            offset: Vec2::new(1.0, 1.0),
                        },
                        TdStatGoldVal,
                    ));
                });
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(2.0),
                    ..default()
                })
                .with_children(|cap_row| {
                    cap_row
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|inner| {
                            inner.spawn((
                                Text::new("⛨ CAPITAL"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: FontSize::Px(12.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(1.0, 0.84, 0.0)),
                                TextShadow {
                                    color: Color::BLACK,
                                    offset: Vec2::new(1.0, 1.0),
                                },
                                TdCapLevelVal,
                            ));
                            inner.spawn((
                                Text::new("-"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: FontSize::Px(14.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                TextShadow {
                                    color: Color::BLACK,
                                    offset: Vec2::new(1.0, 1.0),
                                },
                                TdCapHpVal,
                            ));
                        });
                    cap_row
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(7.0),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)),
                        ))
                        .with_child((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(7.0),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.25, 0.9, 0.3)),
                            TdCapHpBar,
                        ));
                });
        });

    commands
        .spawn((
            Name::new("td_build_tab"),
            TabContent(Tab::Build),
            Node {
                width: Val::Px(330.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(4.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|panel| {
                panel.spawn((
                    Text::new("pick one → press E on a lit hex; ESC cancels"),
                    TextFont {
                        font: font.clone(),
                        font_size: FontSize::Px(10.0),
                        ..default()
                    },
                    TextColor(Color::srgba(0.75, 0.85, 0.8, 0.9)),
                ));
                for (label, kinds) in BUILD_GROUPS {
                    panel.spawn((
                        Text::new(label),
                        TextFont {
                            font: font.clone(),
                            font_size: FontSize::Px(10.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.55, 0.7, 0.75)),
                        TextShadow { color: Color::BLACK, offset: Vec2::new(1.0, 1.0) },
                        Node { margin: UiRect::top(Val::Px(2.0)), ..default() },
                    ));
                    for kind in kinds.iter() {
                    let cost = cfg::defense_kind(kind)
                        .map(|d| d.cost.iter().map(|(i, q)| format!("{q}×{i}")).collect::<Vec<_>>().join("  "))
                        .unwrap_or_default();
                    panel
                        .spawn((
                            Name::new(format!("td_build_row_{kind}")),
                            Button,
                            Interaction::default(),
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(34.0),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                padding: UiRect::horizontal(Val::Px(7.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(crate::ui::panel::ROW_BG),
                            BorderColor::all(crate::ui::panel::FRAME_BORDER),
                            TdBuildRow(kind),
                        ))
                        .with_children(|row| {
                            row.spawn((
                                TdBuildRowIcon,
                                ImageNode::default(),
                                Node {
                                    width: Val::Px(26.0),
                                    height: Val::Px(26.0),
                                    margin: UiRect::right(Val::Px(6.0)),
                                    ..default()
                                },
                            ));
                            row.spawn((
                                Text::new(kind_display(kind)),
                                TextFont {
                                    font: font.clone(),
                                    font_size: FontSize::Px(13.0),
                                    ..default()
                                },
                                TextColor(TEXT_COLOR),
                                TextShadow {
                                    color: Color::BLACK,
                                    offset: Vec2::new(1.0, 1.0),
                                },
                                TextLayout::new(
                                    Justify::Left,
                                    bevy::text::LineBreak::NoWrap,
                                ),
                            ));
                            row.spawn((
                                Text::new(cost),
                                TextFont {
                                    font: font.clone(),
                                    font_size: FontSize::Px(11.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(1.0, 0.85, 0.4)),
                                TdBuildCost,
                            ));
                        });
                    }
                }
            });

    commands
        .spawn((
            Name::new("td_select_panel_root"),
            TdSelPanelRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(18.0),
                bottom: Val::Px(150.0),
                width: Val::Px(250.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(9.0)),
                row_gap: Val::Px(3.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(9.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.08, 0.15, 0.9)),
            BorderColor::all(Color::srgb(0.28, 0.62, 0.5)),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("-"),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                TextShadow { color: Color::BLACK, offset: Vec2::new(1.0, 1.0) },
                TdSelHeader,
            ));
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(7.0),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)),
                ))
                .with_child((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(7.0),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.25, 0.9, 0.3)),
                    TdSelHpBar,
                ));
            panel.spawn((
                Text::new("-"),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(11.0),
                    ..default()
                },
                TextColor(TEXT_COLOR),
                TdSelStats,
            ));
            panel.spawn((
                Text::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(11.0),
                    ..default()
                },
                TextColor(Color::srgb(0.65, 0.95, 0.7)),
                TdSelXp,
            ));
            panel
                .spawn((Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, display: Display::None, ..default() }, TdSelActions))
                .with_children(|actions| {
                    actions.spawn((
                        Button,
                        Interaction::default(),
                        Node {
                            flex_grow: 1.0,
                            margin: UiRect::horizontal(Val::Px(2.0)),
                            padding: UiRect::horizontal(Val::Px(9.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.1, 0.18, 0.3)),
                        BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                        TdSelUpgrade,
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new("Upgrade"),
                            TextFont {
                                font: font.clone(),
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.65, 0.95, 0.7)),
                            TextShadow { color: Color::BLACK, offset: Vec2::new(0.5, 0.5) },
                            TdSelUpgradeTxt,
                        ));
                    });
                    actions.spawn((
                        Button,
                        Interaction::default(),
                        Node {
                            flex_grow: 1.0,
                            margin: UiRect::horizontal(Val::Px(2.0)),
                            padding: UiRect::horizontal(Val::Px(9.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.1, 0.18, 0.3)),
                        BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                        TdSelRemove,
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new("Remove"),
                            TextFont {
                                font: font.clone(),
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.5, 0.35)),
                            TextShadow { color: Color::BLACK, offset: Vec2::new(0.5, 0.5) },
                            TdSelRemoveTxt,
                        ));
                    });
                });
            panel.spawn((
                Text::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(11.0),
                    ..default()
                },
                TextColor(TEXT_COLOR),
                TdSelRefund,
            ));
        });
}

fn kind_display(kind: &str) -> &'static str {
    match kind {
        cfg::ITEM_BONE_BARRICADE => "Barricade",
        cfg::ITEM_ARROW_TOWER => "Arrow Tower",
        cfg::ITEM_BALLISTA => "Ballista",
        cfg::ITEM_STORAGE_CHEST => "Chest",
        cfg::ITEM_WOOD_WALL => "Wood Wall",
        cfg::ITEM_IRON_WALL => "Iron Wall",
        cfg::ITEM_LANTERN_TOWER => "Lantern Tower",
        cfg::ITEM_COCONUT_TOWER => "Coconut Tower",
        cfg::ITEM_FROST_TOWER => "Frost Tower",
        cfg::ITEM_SPIKE_TRAP => "Spike Trap",
        cfg::ITEM_WEB_TRAP => "Web Trap",
        cfg::ITEM_FIRE_TRAP => "Fire Trap",
        _ => "Structure",
    }
}

#[allow(clippy::too_many_arguments)]
fn update_td_hud(
    tdview: Res<TdView>,
    time: Res<Time>,
    player: Query<&crate::player::ClientPlayer>,
    mut throttle: Local<f32>,
    mut nodes: ParamSet<(
        Query<&mut Node, With<TdBannerRoot>>,
        Query<(&mut Node, &mut BorderColor), With<TdNextRaidRoot>>,
        Query<(&mut Node, &mut BackgroundColor), With<TdNextRaidBar>>,
        Query<&mut Node, With<TdStatsRoot>>,
        Query<(&mut Node, &mut BackgroundColor), With<TdCapHpBar>>,
    )>,
    mut spans: ParamSet<(
        Query<&mut TextSpan, With<TdBannerText>>,
        Query<(&mut Text, &mut TextColor), With<TdNextRaidText>>,
        Query<&mut Text, With<TdStatGoldVal>>,
        Query<&mut Text, With<TdCapLevelVal>>,
        Query<&mut Text, With<TdCapHpVal>>,
    )>,
) {
    *throttle += time.delta_secs();
    if *throttle < 0.4 {
        return;
    }
    *throttle = 0.0;

    if let Ok(mut node) = nodes.p0().single_mut() {
        node.display = if tdview.incoming.is_some() {
            Display::Flex
        } else {
            Display::None
        };
    }
    if tdview.incoming.is_some() {
        if let Ok(mut text) = spans.p0().single_mut() {
            let count = tdview.incoming.unwrap_or(0);
            **text = match tdview.wave_banner {
                Some((n, pattern)) => {
                    format!("⚔ Wave {n} — {pattern}: {count} raiders march on your capital")
                }
                None => format!("⚔ RAID! {count} raiders marching on your capital"),
            };
        }
    }

    let (countdown, bar_fill, accent) = {
        let elapsed = unix_now_secs().saturating_sub(tdview.next_wave_sync_utc);
        let remaining = tdview
            .next_wave_in
            .map(|s| s.saturating_sub(elapsed))
            .or(tdview.incoming.map(|_| 0));
        if tdview.incoming.is_some() {
            ("RAID NOW".to_string(), 1.0, Color::srgb(1.0, 0.4, 0.35))
        } else {
            match remaining {
                Some(secs) => {
                    let label = fmt_countdown(secs);
                    let total = tdview.next_wave_total.max(cfg::WAVE_REATTACK_SECS) as f32;
                    let frac = (secs as f32 / total).clamp(0.0, 1.0);
                    (label, frac, Color::srgb(1.0, 0.78, 0.15))
                }
                None => ("--:--".to_string(), 0.0, Color::srgb(0.6, 0.6, 0.6)),
            }
        }
    };
    let raided = tdview.incoming.is_some();
    if let Ok((mut root, mut root_border)) = nodes.p1().single_mut() {
        root.display = if tdview.capital.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        root_border.set_all(if raided {
            Color::srgb(0.85, 0.25, 0.2)
        } else {
            Color::srgb(0.55, 0.4, 0.0)
        });
    }
    if let Ok((mut text, mut color)) = spans.p1().single_mut() {
        text.0 = countdown;
        color.0 = if raided {
            Color::srgb(1.0, 0.4, 0.35)
        } else {
            Color::WHITE
        };
    }
    if let Ok((mut bar, mut bar_color)) = nodes.p2().single_mut() {
        bar.width = Val::Px((NEXT_RAID_BAR_W * bar_fill).max(2.0));
        bar_color.0 = accent;
    }

    if let Ok(mut root) = nodes.p3().single_mut() {
        root.display = Display::Flex;
    }
    let gold = player.single().map(|p| p.gold).unwrap_or(0);
    if let Ok(mut text) = spans.p2().single_mut() {
        text.0 = fmt_short(gold);
    }
    if let Some(cap) = tdview.capital.as_ref() {
        let max_hp = cfg::capital_max_hp(cap.level);
        let ratio = clamp_ratio(cap.hp as f32, max_hp as f32);
        if let Ok(mut text) = spans.p3().single_mut() {
            text.0 = format!("⛨ L{}", cap.level);
        }
        if let Ok(mut text) = spans.p4().single_mut() {
            text.0 = format!("{} / {}", cap.hp, max_hp);
        }
        if let Ok((mut bar, mut bar_color)) = nodes.p4().single_mut() {
            bar.width = Val::Percent(100.0 * ratio);
            bar_color.0 = hp_bar_color(ratio);
        }
    } else if let Ok((mut bar, mut bar_color)) = nodes.p4().single_mut() {
        bar.width = Val::Px(2.0);
        bar_color.0 = hp_bar_color(0.0);
    }
}

fn fmt_short(n: u64) -> String {
    if n >= 10_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 10_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn hp_bar_color(ratio: f32) -> Color {
    if ratio > 0.6 {
        Color::srgb(0.25, 0.9, 0.3)
    } else if ratio > 0.3 {
        Color::srgb(0.95, 0.75, 0.2)
    } else {
        Color::srgb(1.0, 0.3, 0.25)
    }
}

fn fmt_countdown(secs: u64) -> String {
    if secs < 600 {
        format!("{}:{:02}", secs / 60, secs % 60)
    } else if secs < 7200 {
        format!("{}m{:02}", secs / 60, secs % 60)
    } else {
        format!("{}h{:02}m", secs / 3600, secs % 3600 / 60)
    }
}

#[cfg(test)]
mod stat_tests {
    use super::*;

    #[test]
    fn fmt_short_scales_at_the_readout_breaks() {
        assert_eq!(fmt_short(0), "0");
        assert_eq!(fmt_short(9_999), "9999");
        assert_eq!(fmt_short(10_000), "10.0k");
        assert_eq!(fmt_short(1_200_000), "1200.0k");
        assert_eq!(fmt_short(10_000_000), "10.0M");
        assert_eq!(fmt_short(24_300_000), "24.3M");
    }

    #[test]
    fn hp_bar_color_matches_the_world_health_bars() {
        assert_eq!(hp_bar_color(1.0), Color::srgb(0.25, 0.9, 0.3));
        assert_eq!(hp_bar_color(0.45), Color::srgb(0.95, 0.75, 0.2));
        assert_eq!(hp_bar_color(0.1), Color::srgb(1.0, 0.3, 0.25));
    }

    #[test]
    fn structure_level_pip_hides_for_level_1_and_legacy_rows() {
        assert_eq!(structure_level_label(0), None, "legacy (0) = L1, no pip");
        assert_eq!(structure_level_label(1), None);
        assert_eq!(structure_level_label(2).as_deref(), Some("L2"));
        assert_eq!(structure_level_label(5).as_deref(), Some("L5"));
        assert_eq!(
            structure_level_label(9).as_deref(),
            Some("L5"),
            "over-cap rows read as the top level"
        );
    }

    #[test]
    fn upgrade_target_only_picks_own_neighbor_structures() {
        let rows = vec![
            (7u64, "other".to_string(), 0, 1),
            (11u64, "me".to_string(), 0, 1),
            (12u64, "me".to_string(), 3, 0),
            (13u64, "me".to_string(), 1, 0),
        ];
        let me = TileCoord::new(0, 0);
        assert_eq!(
            choose_upgrade_target("me", me, &rows),
            Some(11),
            "nearest own neighbor wins (tie → lowest id), enemies ignored"
        );
        assert_eq!(choose_upgrade_target("me", TileCoord::new(9, 9), &rows), None);
        assert_eq!(choose_upgrade_target("nobody", me, &rows), None);
    }

    #[test]
    fn every_roster_kind_has_a_sprite_map_entry() {
        let mut names: Vec<&str> = MOB_ATLAS.iter().map(|(name, ..)| *name).collect();
        names.sort_unstable();
        let mut roster: Vec<&str> = cfg::MOB_KINDS.iter().map(|k| k.name).collect();
        roster.sort_unstable();
        assert_eq!(names, roster);
        let (_, venom_idle, venom_w0, venom_w1) = mob_atlas_row("Venom Bloom");
        assert_eq!(venom_idle, venom_w0);
        assert_eq!(venom_w0, venom_w1);
    }

    #[test]
    fn walk_flip_cadence_alternates_two_frames() {
        for (elapsed, want) in [(0.0, 0), (0.24, 0), (0.25, 1), (0.49, 1), (0.52, 0), (1.0, 0)] {
            assert_eq!((elapsed / 0.25) as usize % 2, want, "at {elapsed}s");
        }
    }

    fn mob_atlas_row(name: &str) -> (&'static str, &'static str, &'static str, &'static str) {
        *MOB_ATLAS.iter().find(|(n, ..)| *n == name).unwrap()
    }

    #[test]
    fn fmt_countdown_scales_with_window_length() {
        assert_eq!(fmt_countdown(0), "0:00");
        assert_eq!(fmt_countdown(45), "0:45");
        assert_eq!(fmt_countdown(599), "9:59");
        assert_eq!(fmt_countdown(600), "10m00");
        assert_eq!(fmt_countdown(7199), "119m59");
        assert_eq!(fmt_countdown(7200), "2h00m");
        assert_eq!(fmt_countdown(79_978), "22h12m");
    }
}

#[cfg(test)]
mod tests_spec026_select {
    use super::*;

    #[test]
    fn cursor_hits_the_sprite_rect_with_hex_fallback() {
        let (hx, hy) = (10.0f32, 10.0f32);
        assert!(structure_cursor_hit(
            Vec2::new(hx, hy + 1.0),
            hx,
            hy,
            24.0 / 32.0,
            2.2
        ), "body rect hit");
        assert!(structure_cursor_hit(
            Vec2::new(hx, hy + 1.4),
            hx,
            hy,
            24.0 / 32.0,
            2.2
        ), "up to the top of the sprite");
        assert!(!structure_cursor_hit(
            Vec2::new(hx + 1.6, hy + 1.0),
            hx,
            hy,
            24.0 / 32.0,
            2.2
        ) == false || structure_hex_hit(
            Vec2::new(hx + 1.0, hy),
            hx,
            hy,
        ), "hex fallback catches near-groud.fx");
        assert!(!structure_cursor_hit(
            Vec2::new(hx + 9.0, hy + 9.0),
            hx,
            hy,
            1.0,
            2.0
        ), "far away is a terrain click (deselect)");
    }

    #[test]
    fn chebyshev_hex_hit_matches_the_tile_size() {
        let half = WorldGenConfig::TILE_SIZE * 0.5;
        assert!(structure_hex_hit(
            Vec2::new(half, half - 0.01),
            0.0,
            0.0
        ), "inside the half-tile box");
        assert!(!structure_hex_hit(
            Vec2::new(half + 0.01, half + 0.01),
            0.0,
            0.0
        ), "outside is another hex");
        assert!(structure_hex_hit(Vec2::new(half, half), 0.0, 0.0));
    }

    #[test]
    fn range_square_sides_cover_the_full_chebyshev_window() {
        assert_eq!(range_square_side(0), WorldGenConfig::TILE_SIZE);
        assert_eq!(range_square_side(2), 5.0 * WorldGenConfig::TILE_SIZE);
        assert_eq!(range_square_side(3), 7.0 * WorldGenConfig::TILE_SIZE);
        assert_eq!(range_square_side(-1), WorldGenConfig::TILE_SIZE, "clamp");
    }

    #[test]
    fn selection_ring_differs_for_owners_and_neighbors() {
        let mine = selection_ring_color(Some("arthur"), Some("arthur"));
        let theirs = selection_ring_color(Some("bob"), Some("arthur"));
        assert_ne!(mine, theirs, "own land reads teal, others read ice");
    }

    #[test]
    fn remove_refund_preview_matches_half_of_every_ingredient() {
        let tower = cfg::defense_kind(cfg::ITEM_ARROW_TOWER).unwrap();
        assert_eq!(remove_refund_preview(tower), "Refund: Wood×4, Stone×2");
        let band = cfg::defense_kind(cfg::ITEM_BONE_BARRICADE).unwrap();
        assert_eq!(remove_refund_preview(band), "Refund: Bone×3");
        let iron = cfg::defense_kind(cfg::ITEM_IRON_WALL).unwrap();
        assert_eq!(remove_refund_preview(iron), "Refund: MetalPart×3, Stone×2");
    }

    #[test]
    fn upgrade_delta_line_reports_hp_and_dps_per_tier() {
        let tower = cfg::defense_kind(cfg::ITEM_ARROW_TOWER).unwrap();
        assert_eq!(
            upgrade_delta_line(tower, 1).as_deref(),
            Some("hp 80→104 dps 10→12"),
            "L2: +30% hp over base (10·L), +25% dps floored"
        );
        assert_eq!(upgrade_delta_line(tower, 5), None, "cap hides the row");
        let wall = cfg::defense_kind(cfg::ITEM_WOOD_WALL).unwrap();
        assert_eq!(
            upgrade_delta_line(wall, 1).as_deref(),
            Some("hp 70→91"),
            "extra text trimmed on wall tiers"
        );
    }
}

#[cfg(test)]
mod tests_rev5_glide {
    use super::*;

    #[test]
    fn glide_speed_matches_each_kind_step_cadence() {
        for (secs, name) in [(2u32, "Slime"), (3, "Spear Goblin"), (4, "Myconid"), (5, "Big Slime")] {
            let kind = cfg::mob_kind(name).expect("roster kind");
            assert_eq!(kind.step_interval_secs, secs, "{name} cadence pinned");
            let speed = mob_glide_speed(secs);
            assert!(
                (speed - WorldGenConfig::TILE_SIZE / secs as f32).abs() < 1e-6,
                "{name} glide speed"
            );
        }
        assert!(mob_glide_speed(0) > 0.0);
    }

    #[test]
    fn snapshot_jump_beyond_two_hexes_snaps_not_glides() {
        let t = WorldGenConfig::TILE_SIZE;
        assert!(!mob_should_snap(t), "a normal one-hex step glides");
        assert!(!mob_should_snap(t * 1.5), "sub-2-hex gaps keep gliding");
        assert!(mob_should_snap(t * 2.1), "> 2 hexes is a desync, snap it");
        assert!(mob_should_snap(500.0));
    }

    #[test]
    fn walk_gate_threshold_distinguishes_standing_from_gliding() {
        assert!(Vec2::new(0.2, 0.0).length() > 0.05);
        assert!(Vec2::new(0.01, 0.0).length() <= 0.05);
    }
}

#[cfg(test)]
mod tests_cull_radii {
    use super::*;

    #[test]
    fn cull_radii_cover_the_zoomed_out_viewport() {
        let (v, t) = cull_radii(&crate::plugins::camera::ViewExtent { half_diagonal: 40.0 });
        assert_eq!(v, VIEW_RADIUS * VIEW_RADIUS);
        assert_eq!(t, TERRITORY_RADIUS * TERRITORY_RADIUS);
        let (v, t) = cull_radii(&crate::plugins::camera::ViewExtent { half_diagonal: 133.0 });
        assert!(v >= 133.0 * 133.0, "view must cover the viewport: {v}");
        assert!(t >= 133.0 * 133.0, "territory must cover the viewport: {t}");
        let (_, t) = cull_radii(&crate::plugins::camera::ViewExtent { half_diagonal: 10_000.0 });
        assert_eq!(t, MAX_CULL_RADIUS * MAX_CULL_RADIUS, "hard cap");
    }
}

#[cfg(test)]
mod tests_fx {
    use super::*;

    #[test]
    fn fx_plan_covers_every_server_event_kind() {
        let server_kinds = [
            "shot",
            "melee",
            "bomb",
            "spore",
            "splash",
            "struct_fell",
            "capital_hit",
            "trap",
            "player_hit",
            "player_hurt",
            "mob_fell",
            "mob_wind",
            "player_dodge",
        ];
        for kind in server_kinds {
            assert!(
                fx_plan(kind).is_some(),
                "kind {kind} must map to an fx plan"
            );
        }
        assert!(fx_plan("unknown-later").is_none());
        assert!(matches!(fx_plan("capital_hit"), Some(FxBirth::CapitalHit)));
        assert!(
            matches!(fx_plan("player_hurt"), Some(FxBirth::PlayerHurt)),
            "REV: player_hurt pops a red damage number"
        );
        for kind in ["shot", "bomb", "spore"] {
            assert!(matches!(fx_plan(kind), Some(FxBirth::Bolt(_))));
        }
        for kind in ["melee", "splash", "struct_fell"] {
            assert!(matches!(fx_plan(kind), Some(FxBirth::Impact(_))));
        }
        assert!(matches!(fx_plan("player_hit"), Some(FxBirth::PlayerHit)));
        assert!(matches!(fx_plan("mob_fell"), Some(FxBirth::MobFall)));
        assert!(matches!(fx_plan("mob_wind"), Some(FxBirth::MobWind)));
        assert!(matches!(
            fx_plan("player_dodge"),
            Some(FxBirth::PlayerDodge)
        ));
    }

    #[test]
    fn wind_pose_windows_beat_the_spec() {
        assert_eq!(WIND_POSE_SECS, 0.9);
        assert_eq!(WIND_POSE_BOSS_SECS, 1.8);
        assert_eq!(WIND_BOSS_SWELL, 1.35);
        assert_eq!(
            idlecore_core::combat_clock::WINDUP_MS as f32 / 1000.0,
            WIND_POSE_SECS
        );
    }

    #[test]
    fn strike_damage_parses_the_pipe_payload() {
        assert_eq!(strike_damage("Gold Sword|16"), Some(16));
        assert_eq!(strike_damage("Wood Sickle|8"), Some(8));
        assert_eq!(strike_damage("Slime"), None, "mob kinds have no pipe");
        assert_eq!(strike_damage("kind|notanumber"), None);
        assert_eq!(strike_damage("Slime|7|@arthur"), Some(7));
        assert_eq!(strike_damage("Iron Bow!|12|@arthur"), Some(12));
        assert_eq!(event_actor("Slime|7|@arthur"), Some("arthur"));
        assert_eq!(event_actor("Slime|7"), None);
        assert_eq!(strike_damage(""), None);
    }

    #[test]
    fn tower_and_fire_ticks_carry_damage() {
        assert_eq!(strike_damage("tower|12"), Some(12));
        assert_eq!(strike_damage("fire|5"), Some(5));
        assert_eq!(strike_damage("tower"), None);
        assert_eq!(strike_damage("fire"), None);
    }

    #[test]
    fn only_bow_events_fire_projectile_fx() {
        use idlecore_core::player_combat::{weapons, WEA_KINDS};
        for w in weapons() {
            let rngd = event_weapon_is_ranged(&format!("{}|9", w.name));
            assert_eq!(
                rngd,
                w.ammo.is_some(),
                "{} must {}",
                w.name,
                if rngd { "projectile" } else { "contact" }
            );
        }
        for k in WEA_KINDS {
            let matches_kind = event_weapon_is_ranged(&format!("Gold {}|9", k.name));
            assert_eq!(matches_kind, k.name == "Bow", "kind {}", k.name);
        }
        assert!(!event_weapon_is_ranged(""));
        assert!(!event_weapon_is_ranged("Bow"));
        assert!(!event_weapon_is_ranged("|12"));
    }

    #[test]
    fn cabal_jitter_stays_near_the_head_and_varies() {
        let base = dmg_jitter(0);
        assert!(base.abs() <= 0.36, "jitter {base} leaves the head zone");
        let mut varied = false;
        for salt in 0..40u32 {
            if dmg_jitter(salt) != dmg_jitter(salt.wrapping_add(1)) {
                varied = true;
            }
        }
        assert!(varied, "back-to-back hits should scatter");
    }

    #[test]
    fn dash_cd_is_two_secs() {
        assert_eq!(
            idlecore_core::player_combat::DASH_CD_SECS,
            2
        );
    }

    #[test]
    fn combat_hp_ratio_bars_are_a_clamped_fraction() {
        assert_eq!(combat_hp_ratio(0, 0), 0.0, "degenerate max");
        assert_eq!(combat_hp_ratio(100, 100), 1.0);
        assert_eq!(combat_hp_ratio(50, 100), 0.5);
        assert_eq!(combat_hp_ratio(0, 100), 0.0);
        assert_eq!(combat_hp_ratio(150, 100), 1.0, "overheal clamps");
    }

    #[test]
    fn next_owned_tier_cycles_owned_masks() {
        assert_eq!(next_owned_tier(0, 0), 0, "only fists owned → stay fists");
        assert_eq!(next_owned_tier(4, 0), 0, "reads normalize to owned set");
        assert_eq!(next_owned_tier(0, 0b1_0010), 1, "next owned above current");
        assert_eq!(next_owned_tier(1, 0b1_0010), 4, "wraps to the top owned");
        assert_eq!(next_owned_tier(4, 0b1_0010), 0, "top → lowest owned (fists)");
        assert_eq!(next_owned_tier(1, 0), 0, "no owned tiers → fists");
    }

    #[test]
    fn wave_banner_names_follow_the_server_cadence() {
        for level in 1..=5u32 {
            for idx in 0..24u64 {
                let client = if cfg::boss_wave(idx, level) {
                    "Big Slime Boss"
                } else {
                    cfg::wave_pattern(idx, 1, level)
                        .map(|(name, _)| name)
                        .unwrap_or("Scout Line")
                };
                let server = match cfg::wave_pattern(idx, 5, level) {
                    Some((name, _)) => name,
                    None => "Scout Line",
                };
                let expected = if cfg::boss_wave(idx, level) {
                    "Big Slime Boss"
                } else {
                    server
                };
                assert_eq!(client, expected, "banner cadence diverged: L{level} idx{idx}");
            }
        }
    }
}
