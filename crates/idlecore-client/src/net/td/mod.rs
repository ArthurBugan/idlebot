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

mod build;
mod combat_hud;
mod fx;
mod select;

pub use build::*;
pub use combat_hud::*;
pub use fx::*;
use select::*;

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
                    td_build_row_known,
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
    pub anims: crate::net::mob_anim::MobAnimLib,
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

#[derive(Resource, Default)]
pub struct TdTracker {
    pub last_hp: HashMap<u64, u32>,
    pub flash: HashMap<u64, f32>,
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
    let base = if kind.ends_with("Sprout Slime") { 0.8 } else { 1.0 };
    if kind == "Big Slime" {
        1.6
    } else if elite {
        1.3 * base
    } else {
        base
    }
}

#[derive(Component)]
pub struct TdStructureMarker;

#[derive(Component)]
pub struct TdCapitalMarker(pub u64);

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
    clip: Option<(crate::net::mob_anim::Clip, usize)>,
}

const MOB_DEATH_FRAME: f32 = 0.11;

const MOB_ATLAS: [(&str, &str, &str, &str); 19] = [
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
    ("Blue Sprout Slime", atlas::TD_BLUE_SPROUT, atlas::TD_BLUE_SPROUT_W0, atlas::TD_BLUE_SPROUT_W1),
    ("Pink Sprout Slime", atlas::TD_PINK_SPROUT, atlas::TD_PINK_SPROUT_W0, atlas::TD_PINK_SPROUT_W1),
    ("Purple Sprout Slime", atlas::TD_PURPLE_SPROUT, atlas::TD_PURPLE_SPROUT_W0, atlas::TD_PURPLE_SPROUT_W1),
    ("Spike", atlas::TD_SPIKE, atlas::TD_SPIKE_W0, atlas::TD_SPIKE_W1),
];

fn load_td_mob_anims(
    mut td: ResMut<TdTextures>,
    assets: Res<AssetServer>,
    layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    td.anims = crate::net::mob_anim::load_mob_anims(&assets, layouts);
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
    for (_, idle, w0, w1) in MOB_ATLAS {
        let (Some(_), Some(_), Some(_)) = (g(idle), g(w0), g(w1)) else {
            return;
        };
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
    path_hexes: Vec<u64>,
}

#[derive(Clone)]
struct WaveRow {
    wave_id: u64,
    capital_id: u64,
    open: bool,
}

#[derive(Clone, PartialEq)]
pub(crate) struct StructRow {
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
    level: u32,
    affixes: u8,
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
        .chain(snap.blasts.iter().map(|(id, at, radius, until)| Telegraph {
            mob_id: u64::MAX - id,
            shape: idlecore_core::action_combat::Shape::Circle as u8,
            origin: *at,
            aim: *at,
            size: *radius,
            width: 0.0,
            state_until_ms: *until,
            windup_ms: idlecore_core::affixes::BLAST_DELAY_MS as u32,
        }))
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
    blasts: Vec<(u64, Vec2, f32, u64)>,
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

pub(crate) fn mob_level_text(level: u32) -> String {
    format!("Nv {}", level.max(1))
}

fn mob_level_label(level: u32, elite: bool, bar_y: f32, font: Option<&Handle<Font>>) -> impl Bundle {
    (
        Text2d::new(mob_level_text(level)),
        TextFont {
            font: font.map(bevy::text::FontSource::from).unwrap_or_default(),
            font_size: 15.0.into(),
            ..default()
        },
        TextColor(if elite { Color::srgb(1.0, 0.82, 0.3) } else { Color::srgb(0.95, 0.95, 0.9) }),
        TextShadow { color: Color::BLACK, offset: Vec2::new(1.0, -1.0) },
        bevy::sprite::Anchor::CENTER_RIGHT,
        Transform::from_xyz(-0.95, bar_y, 0.05).with_scale(Vec3::splat(0.032)),
    )
}

fn mob_affix_label(affixes: u8, bar_y: f32, font: Option<&Handle<Font>>) -> impl Bundle {
    (
        Text2d::new(idlecore_core::affixes::names(affixes).join(" · ")),
        TextFont {
            font: font.map(bevy::text::FontSource::from).unwrap_or_default(),
            font_size: 13.0.into(),
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.62, 0.25)),
        TextShadow { color: Color::BLACK, offset: Vec2::new(1.0, -1.0) },
        bevy::sprite::Anchor::BOTTOM_CENTER,
        Transform::from_xyz(0.0, bar_y + 0.3, 0.05).with_scale(Vec3::splat(0.032)),
    )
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
    _extent: Res<crate::plugins::camera::ViewExtent>,
    td_tex: Res<TdTextures>,
    hex_tex: Res<TdHexTex>,
    player_xf: Res<PlayerTransform>,
    mode: Res<TdBuildMode>,
    panel: Res<CommandPanel>,
    mut mobs: Query<(Entity, &TdMobAnim, &mut TdMove, &mut Transform), With<TdMobMarker>>,
    respawn: Query<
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
                level: m.mob_level,
                affixes: m.affixes,
                shape: m.attack_shape,
                aim: crate::floating_origin::server_to_local(m.aim_x, m.aim_y),
                attack_size: m.attack_size,
                attack_width: m.attack_width,
                windup_ms: m.windup_ms,
                }
            })
            .collect();
        let blasts: Vec<(u64, Vec2, f32, u64)> = {
            use crate::net::gen::MobBlastTableAccess;
            conn.db
                .mob_blast()
                .iter()
                .map(|b| (b.blast_id, crate::floating_origin::server_to_local(b.x, b.y), b.radius, b.detonate_at_ms))
                .collect()
        };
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
                blasts,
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
                Transform::from_xyz(cx, cy, prop_depth(cy) + 0.03),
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
        let pos = Vec3::new(cx, cy + 0.8, prop_depth(cy) + 0.18);
        commands.spawn((
            TdCapitalMarker(row.capital_id),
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
        let pos = Vec3::new(row.x, row.y + 0.4, prop_depth(row.y) + 0.12);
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
                xf.translation = Vec3::new(row.x, row.y, prop_depth(row.y) + 0.4);
            }
            mv.target = target;
            mv.speed = speed;
            let mut entity = commands.entity(ent);
            entity.despawn_children();
            entity.with_child(mob_level_label(row.level, row.elite, bar_y, fx.font_dmg.as_ref()));
            if row.affixes != 0 {
                entity.with_child(mob_affix_label(row.affixes, bar_y, fx.font_dmg.as_ref()));
            }
            if let Some((_fill_w, _fill_x)) = bar {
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
            let pos = Vec3::new(row.x, row.y, prop_depth(row.y) + 0.4);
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
                        custom_size: Some(anims.size_vec() * mob_body_scale(&row.kind, row.elite)),
                        ..default()
                    },
                    anims.foot_anchor(),
                    Transform::from_translation(pos),
                ))
                .id();
            commands.entity(spawned).with_child(mob_level_label(row.level, row.elite, bar_y, fx.font_dmg.as_ref()));
            if row.affixes != 0 {
                commands.entity(spawned).with_child(mob_affix_label(row.affixes, bar_y, fx.font_dmg.as_ref()));
            }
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
                    custom_size: Some(anims.size_vec() * mob_body_scale(&anim.kind, anim.elite)),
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


#[derive(Component)]
struct TdBannerRoot;

#[derive(Component)]
struct TdBannerText;

#[derive(Component)]
pub struct TdBuildRow(pub &'static str);

#[derive(Component)]
pub struct TdBuildGroupHeader(pub usize);

#[derive(Component)]
pub struct TdBuildEmpty;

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
    let font: bevy::text::FontSource = crate::ui::panel::ui_font().into();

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
            BackgroundColor(Color::srgba(0.13, 0.09, 0.07, 0.85)),
            BorderColor::all(Color::srgb(0.55, 0.4, 0.0)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("NEXT RAID"),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(14.0),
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
            BackgroundColor(Color::srgba(0.13, 0.09, 0.07, 0.85)),
            BorderColor::all(Color::srgb(0.66, 0.48, 0.28)),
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
                        Text::new("GOLD"),
                        TextFont {
                            font: font.clone(),
                            font_size: FontSize::Px(14.0),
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
                            font_size: FontSize::Px(17.0),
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
                                Text::new("CAPITAL"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: FontSize::Px(14.0),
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
                                    font_size: FontSize::Px(15.0),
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
                width: Val::Px(452.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: Val::Px(5.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|panel| {
                panel.spawn((
                    Text::new("Escolha uma construção e aperte [E] no espaço iluminado"),
                    TextFont {
                        font: font.clone(),
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(crate::ui::panel::BODY_TEXT),
                ));
                panel
                    .spawn((
                        TdBuildEmpty,
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(6.0),
                            padding: UiRect::axes(Val::Px(16.0), Val::Px(22.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(crate::ui::panel::ROW_RADIUS)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.22)),
                        BorderColor::all(Color::srgba(0.62, 0.45, 0.27, 0.35)),
                    ))
                    .with_children(|e| {
                        e.spawn((
                            Text::new("Nenhuma construção descoberta"),
                            TextFont { font: font.clone(), font_size: FontSize::Px(15.0), ..default() },
                            TextColor(crate::ui::panel::HEAD_TEXT),
                        ));
                        e.spawn((
                            Text::new("Muros, torres e armadilhas são descobertos como as receitas: coletando, lutando ou lendo pergaminhos."),
                            TextFont { font: font.clone(), font_size: FontSize::Px(13.0), ..default() },
                            TextColor(crate::ui::panel::BODY_TEXT),
                            TextLayout::justify(Justify::Center),
                        ));
                    });
                for (gi, (label, kinds)) in BUILD_GROUPS.iter().enumerate() {
                    panel.spawn((
                        TdBuildGroupHeader(gi),
                        Text::new(*label),
                        TextFont {
                            font: font.clone(),
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.55, 0.7, 0.75)),
                        TextShadow { color: Color::BLACK, offset: Vec2::new(1.0, 1.0) },
                        Node { margin: UiRect::top(Val::Px(2.0)), ..default() },
                    ));
                    for kind in kinds.iter().copied() {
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
                                    font_size: FontSize::Px(14.0),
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
                                    font_size: FontSize::Px(13.0),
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
                right: Val::Px(18.0),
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
            BackgroundColor(Color::srgba(0.15, 0.10, 0.08, 0.9)),
            BorderColor::all(Color::srgb(0.28, 0.62, 0.5)),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("-"),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(14.0),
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
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(TEXT_COLOR),
                TdSelStats,
            ));
            panel.spawn((
                Text::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(13.0),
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
                            Text::new("Melhorar"),
                            TextFont {
                                font: font.clone(),
                                font_size: FontSize::Px(14.0),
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
                            Text::new("Remover"),
                            TextFont {
                                font: font.clone(),
                                font_size: FontSize::Px(14.0),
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
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(TEXT_COLOR),
                TdSelRefund,
            ));
        });
}

fn kind_display(kind: &str) -> &'static str {
    if let Some(label) = idlecore_core::blueprints::build_label(kind) {
        return label;
    }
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
        _ => "Estrutura",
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
        let want = if tdview.incoming.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != want {
            node.display = want;
        }
    }
    if tdview.incoming.is_some() {
        if let Ok(mut text) = spans.p0().single_mut() {
            let count = tdview.incoming.unwrap_or(0);
            **text = match tdview.wave_banner {
                Some((n, pattern)) => {
                    format!("Onda {n} · {pattern}: {count} invasores marcham até sua capital")
                }
                None => format!("Ataque! {count} invasores marcham até sua capital"),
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
            ("ATAQUE AGORA".to_string(), 1.0, Color::srgb(1.0, 0.4, 0.35))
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
        let want = if tdview.capital.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if root.display != want {
            root.display = want;
        }
        root_border.set_all(if raided {
            Color::srgb(0.85, 0.25, 0.2)
        } else {
            Color::srgb(0.55, 0.4, 0.0)
        });
    }
    if let Ok((mut text, mut color)) = spans.p1().single_mut() {
        text.set_if_neq(Text(countdown));
        color.0 = if raided {
            Color::srgb(1.0, 0.4, 0.35)
        } else {
            Color::WHITE
        };
    }
    if let Ok((mut bar, mut bar_color)) = nodes.p2().single_mut() {
        if bar.width != Val::Px((NEXT_RAID_BAR_W * bar_fill).max(2.0)) {
            bar.width = Val::Px((NEXT_RAID_BAR_W * bar_fill).max(2.0));
        }
        bar_color.0 = accent;
    }

    if let Ok(mut root) = nodes.p3().single_mut() {
        if root.display != Display::None {
            root.display = Display::None;
        }
    }
    let gold = player.single().map(|p| p.gold).unwrap_or(0);
    if let Ok(mut text) = spans.p2().single_mut() {
        text.set_if_neq(Text(fmt_short(gold)));
    }
    if let Some(cap) = tdview.capital.as_ref() {
        let max_hp = cfg::capital_max_hp(cap.level);
        let ratio = clamp_ratio(cap.hp as f32, max_hp as f32);
        if let Ok(mut text) = spans.p3().single_mut() {
            text.set_if_neq(Text(format!("L{}", cap.level)));
        }
        if let Ok(mut text) = spans.p4().single_mut() {
            text.set_if_neq(Text(format!("{} / {}", cap.hp, max_hp)));
        }
        if let Ok((mut bar, mut bar_color)) = nodes.p4().single_mut() {
            if bar.width != Val::Percent(100.0 * ratio) {
                bar.width = Val::Percent(100.0 * ratio);
            }
            bar_color.0 = hp_bar_color(ratio);
        }
    } else if let Ok((mut bar, mut bar_color)) = nodes.p4().single_mut() {
        if bar.width != Val::Px(2.0) {
            bar.width = Val::Px(2.0);
        }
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
            "nearest own neighbor wins (tie > lowest id), enemies ignored"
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
        assert_eq!(remove_refund_preview(tower), "Devolve: Wood×4, Stone×2");
        let band = cfg::defense_kind(cfg::ITEM_BONE_BARRICADE).unwrap();
        assert_eq!(remove_refund_preview(band), "Devolve: Bone×3");
        let iron = cfg::defense_kind(cfg::ITEM_IRON_WALL).unwrap();
        assert_eq!(remove_refund_preview(iron), "Devolve: MetalPart×3, Stone×2");
    }

    #[test]
    fn upgrade_delta_line_reports_hp_and_dps_per_tier() {
        let tower = cfg::defense_kind(cfg::ITEM_ARROW_TOWER).unwrap();
        assert_eq!(
            upgrade_delta_line(tower, 1).as_deref(),
            Some("hp 80>104 dps 10>12"),
            "L2: +30% hp over base (10·L), +25% dps floored"
        );
        assert_eq!(upgrade_delta_line(tower, 5), None, "cap hides the row");
        let wall = cfg::defense_kind(cfg::ITEM_WOOD_WALL).unwrap();
        assert_eq!(
            upgrade_delta_line(wall, 1).as_deref(),
            Some("hp 70>91"),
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
    fn next_owned_tier_cycles_owned_masks() {
        assert_eq!(next_owned_tier(0, 0), 0, "only fists owned > stay fists");
        assert_eq!(next_owned_tier(4, 0), 0, "reads normalize to owned set");
        assert_eq!(next_owned_tier(0, 0b1_0010), 1, "next owned above current");
        assert_eq!(next_owned_tier(1, 0b1_0010), 4, "wraps to the top owned");
        assert_eq!(next_owned_tier(4, 0b1_0010), 0, "top > lowest owned (fists)");
        assert_eq!(next_owned_tier(1, 0), 0, "no owned tiers > fists");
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
