use std::collections::HashMap;

use bevy::prelude::*;
use idlecore_core::glow::tier_for_level;
use spacetimedb_sdk::Table;

use super::effects::{self, Cue, Effect, Target};
use super::{request, Particles, ParticleEmitter};
use crate::inventory::Inventory;
use crate::net::gen::PlayerTableAccess;
use crate::net::plugin::{Net, RemotePlayerMarker};
use crate::net::td::{TdMobAnim, TdMobMarker};
use crate::player::{ClientPlayer, Player};
use crate::skins::PlayerSkins;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct TriggerSet;

pub const BODY_LIFT: f32 = 1.5;
pub const STATION_REACH: f32 = 8.0;
pub const LEAVES_PER_SEC: f32 = 1.6;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FxStation(pub &'static str);

#[derive(Component)]
pub struct BossAuraTag;

pub fn register(app: &mut App) {
    app.configure_sets(Update, TriggerSet.in_set(super::FxSet::Emit))
        .init_resource::<FxDemo>()
        .add_observer(on_object_hit)
        .add_observer(on_tree_hit)
        .add_observer(on_tree_fall)
        .add_observer(on_bobber_cast)
        .add_observer(on_bobber_reel)
        .add_observer(on_bite)
        .add_observer(on_named)
        .add_systems(
            Update,
            (combat_events, local_motion, others_level_up, reducer_results, upgrade_outcomes, ambient_leaves, boss_auras, demo_effects).in_set(TriggerSet),
        );
}

pub fn object_kind(name: &str) -> Option<&str> {
    let rest = name.strip_prefix("obj-")?;
    rest.rsplit_once('-').map(|(k, _)| k)
}

pub fn station_kind(kind: &str) -> Option<&'static str> {
    idlecore_core::crafting::Station::of_object(kind).and_then(idlecore_core::crafting::Station::object_kind)
}

pub fn ambient_for_station(kind: &str) -> Option<(Effect, Vec2)> {
    match kind {
        "Campfire" => Some((Effect::Embers, Vec2::new(0.0, -0.35))),
        "Furnace" => Some((Effect::FurnaceGlow, Vec2::ZERO)),
        _ => None,
    }
}

pub fn is_footfall(frame: usize, frames: usize) -> bool {
    frame == 1 || frame == 1 + frames / 2
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpgradeChange {
    Success(u8),
    Fail,
}

pub fn upgrade_change(before: (u8, u32), after: (u8, u32)) -> Option<UpgradeChange> {
    if after.0 > before.0 {
        Some(UpgradeChange::Success(after.0))
    } else if after.0 == before.0 && after.1 > before.1 {
        Some(UpgradeChange::Fail)
    } else {
        None
    }
}

fn on_object_hit(add: On<Add<crate::world_floor::HitShake>>, q: Query<(&Transform, &Name)>) {
    let Ok((t, name)) = q.get(add.event().entity) else { return };
    let Some(effect) = object_kind(name.as_str()).and_then(effects::object_hit_effect) else { return };
    request(effect, t.translation.truncate(), None);
}

fn on_tree_hit(add: On<Add<crate::world_floor::TreeShake>>, q: Query<&Transform>) {
    let Ok(t) = q.get(add.event().entity) else { return };
    let base = crate::world_floor::trunk_base(t);
    request(Effect::WoodChips, base + Vec2::Y * 1.0, None);
}

fn on_tree_fall(add: On<Add<crate::world_floor::FallingTree>>, q: Query<&Transform>) {
    let Ok(t) = q.get(add.event().entity) else { return };
    request(Effect::LeafBurst, t.translation.truncate(), None);
    request(Effect::WoodChips, t.translation.truncate() + Vec2::Y * 0.6, None);
}

fn on_bobber_cast(add: On<Add<crate::net::fishing::Bobber>>, q: Query<&Transform>) {
    if let Ok(t) = q.get(add.event().entity) {
        request(Effect::Splash, t.translation.truncate(), None);
    }
}

fn on_bobber_reel(rem: On<Remove<crate::net::fishing::Bobber>>, q: Query<&Transform>) {
    if let Ok(t) = q.get(rem.event().entity) {
        request(Effect::BigSplash, t.translation.truncate(), None);
    }
}

fn on_bite(add: On<Add<crate::net::fishing::BiteMark>>, q: Query<&Transform>) {
    if let Ok(t) = q.get(add.event().entity) {
        request(Effect::Splash, t.translation.truncate() - Vec2::Y * 1.6, None);
    }
}

fn on_named(add: On<Add<Name>>, q: Query<&Name>, mut commands: Commands) {
    let e = add.event().entity;
    let Ok(name) = q.get(e) else { return };
    let Some(kind) = object_kind(name.as_str()).and_then(station_kind) else { return };
    let mut ec = commands.entity(e);
    ec.insert(FxStation(kind));
    if let Some((effect, offset)) = ambient_for_station(kind) {
        ec.insert(ParticleEmitter::new(effect, offset));
    }
}

fn player_at(
    address: Option<&str>,
    me: Option<&str>,
    local: Option<Vec2>,
    remotes: &Query<(&RemotePlayerMarker, &Transform)>,
) -> Option<Vec2> {
    let a = address?;
    if me.is_some_and(|m| m.eq_ignore_ascii_case(a)) {
        return local;
    }
    remotes.iter().find(|(m, _)| m.0.eq_ignore_ascii_case(a)).map(|(_, t)| t.translation.truncate())
}

fn hex_spot(hex_id: u64, slot: (i32, i32)) -> Vec2 {
    if slot.0 >= 0 && slot.1 >= 0 {
        let (x, y) = idlecore_core::slots::slot_center(slot.0, slot.1);
        return Vec2::new(x, y);
    }
    let c = idlecore_core::grid::TileCoord::from_id(hex_id);
    let (x, y) = idlecore_core::grid::WorldGrid::tile_center(c.x, c.y, idlecore_core::world_gen::WorldGenConfig::TILE_SIZE);
    Vec2::new(x, y)
}

struct EventRow {
    id: u64,
    kind: String,
    detail: String,
    mob: u64,
    hex: u64,
    slot: (i32, i32),
}

#[allow(clippy::too_many_arguments)]
fn combat_events(
    net: Res<Net>,
    mut cursor: Local<u64>,
    mut fx: ResMut<Particles>,
    local: Query<&Transform, With<Player>>,
    remotes: Query<(&RemotePlayerMarker, &Transform)>,
    mobs: Query<(&TdMobAnim, &Transform), With<TdMobMarker>>,
) {
    use crate::net::gen::combat_event_table::CombatEventTableAccess;
    let rows: Vec<EventRow> = {
        let Ok(guard) = net.conn.lock() else { return };
        let Some(conn) = guard.as_ref() else { return };
        if *cursor == 0 {
            *cursor = conn.db.combat_event().iter().map(|e| e.event_id).max().unwrap_or(0).max(1);
            return;
        }
        conn.db
            .combat_event()
            .iter()
            .filter(|e| e.event_id > *cursor)
            .map(|e| EventRow { id: e.event_id, kind: e.kind.clone(), detail: e.detail.clone(), mob: e.attacker_mob, hex: e.target_hex_id, slot: (e.target_slot_x, e.target_slot_y) })
            .collect()
    };
    if rows.is_empty() {
        return;
    }
    let me = net.address.as_deref();
    let local_pos = local.single().ok().map(|t| t.translation.truncate());
    let mut rows = rows;
    rows.sort_by_key(|r| r.id);
    for row in rows {
        *cursor = (*cursor).max(row.id);
        let mob = (row.mob > 0)
            .then(|| mobs.iter().find(|(a, _)| a.mob_id == row.mob))
            .flatten()
            .map(|(a, t)| (t.translation.truncate(), crate::net::td::mob_body_scale(&a.kind, a.elite, a.boss), a.kind.clone()));
        let ichor = mob.as_ref().map(|m| effects::ichor_for_mob(&m.2)).unwrap_or([0.8, 0.8, 0.8]);
        for cue in effects::cues_for_event(&row.kind, &row.detail) {
            let at = match effects::cue_target(cue) {
                Target::Mob => mob.as_ref().map(|(p, s, _)| *p + Vec2::Y * 0.9 * s),
                Target::Player => {
                    let who = effects::event_player(&row.kind, &row.detail);
                    let spot = hex_spot(row.hex, row.slot);
                    let lift = if cue == Cue::Dodge { 0.0 } else { BODY_LIFT };
                    player_at(who.as_deref(), me, local_pos, &remotes)
                        .or_else(|| {
                            local_pos
                                .into_iter()
                                .chain(remotes.iter().map(|(_, t)| t.translation.truncate()))
                                .filter(|p| p.distance(spot) < idlecore_core::world_gen::WorldGenConfig::TILE_SIZE)
                                .min_by(|a, b| a.distance(spot).total_cmp(&b.distance(spot)))
                        })
                        .map(|p| p + Vec2::Y * lift)
                }
                Target::Spot => Some(hex_spot(row.hex, row.slot)),
            };
            let Some(at) = at else { continue };
            let effect = effects::effect_for_cue(cue, ichor);
            let at = if cue == Cue::Pickup { at - Vec2::Y * BODY_LIFT } else { at };
            fx.spawn(effect, at, None, None);
        }
    }
}

#[derive(Default)]
struct MotionWatch {
    run_frame: usize,
    swim_frame: usize,
    swimming: bool,
    dash: f64,
    level: u32,
}

fn local_motion(
    skins: Option<Res<PlayerSkins>>,
    mut watch: Local<MotionWatch>,
    mut fx: ResMut<Particles>,
    q: Query<(Entity, &Transform, &ClientPlayer), With<Player>>,
) {
    let Ok((e, t, p)) = q.single() else { return };
    let feet = t.translation.truncate();
    if let Some(skins) = skins {
        let run = skins.run_frame;
        let fast = p.velocity.length() > crate::plugins::player::BASE_SPEED * 1.3;
        if run != watch.run_frame && fast && !skins.mount && skins.attack.is_none() && is_footfall(run, crate::skins::RUN_FRAMES) {
            let back = -p.velocity.normalize_or_zero() * 0.4;
            fx.spawn(Effect::RunDust, feet + back, None, None);
        }
        watch.run_frame = run;
        if p.swimming && skins.swim_frame != watch.swim_frame && skins.swim_frame == 2 && p.velocity.length() > 0.5 {
            fx.spawn(Effect::Splash, feet, None, None);
        }
        watch.swim_frame = skins.swim_frame;
    }
    if p.swimming && !watch.swimming {
        fx.spawn(Effect::BigSplash, feet, None, None);
    }
    watch.swimming = p.swimming;
    if p.dash_burst_secs > watch.dash + 0.05 {
        if watch.dash > 0.0 {
            fx.spawn(Effect::Dodge, feet, None, None);
        }
        watch.dash = p.dash_burst_secs;
    }
    if p.level != watch.level {
        if watch.level > 0 && p.level > watch.level {
            fx.spawn(Effect::LevelUp, feet, None, Some(e));
        }
        watch.level = p.level;
    }
}

pub fn rose(seen: &mut HashMap<String, u32>, who: &str, level: u32) -> bool {
    seen.insert(who.to_string(), level).is_some_and(|before| level > before)
}

fn others_level_up(net: Res<Net>, mut fx: ResMut<Particles>, mut seen: Local<HashMap<String, u32>>, fresh: Query<(Entity, &Transform, &RemotePlayerMarker), Added<RemotePlayerMarker>>) {
    if fresh.is_empty() {
        return;
    }
    seen.retain(|who, _| net.players.contains_key(who));
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    for (e, at, marker) in &fresh {
        let Some(row) = conn.db.player().address().find(&marker.0) else { continue };
        if rose(&mut seen, &marker.0, row.level) {
            fx.spawn(Effect::LevelUp, at.translation.truncate(), None, Some(e));
        }
    }
}

fn reducer_results(
    mut net: ResMut<Net>,
    mut fx: ResMut<Particles>,
    player: Query<&Transform, With<Player>>,
    stations: Query<(&FxStation, &Transform)>,
) {
    if net.results.is_empty() {
        return;
    }
    let results = std::mem::take(&mut net.results);
    let Ok(pt) = player.single() else { return };
    let me = pt.translation.truncate();
    for (name, ok) in results {
        if !ok || name != "craft" {
            continue;
        }
        let near = stations
            .iter()
            .filter(|(s, _)| s.0 != "Campfire")
            .map(|(s, t)| (s.0, t.translation.truncate()))
            .filter(|(_, p)| p.distance(me) < STATION_REACH)
            .min_by(|a, b| a.1.distance(me).total_cmp(&b.1.distance(me)));
        match near {
            Some((kind, at)) => fx.spawn(effects::station_effect(kind), at, None, None),
            None => fx.spawn(Effect::CraftPuff, me + Vec2::Y * 0.4, None, None),
        };
    }
}

fn upgrade_outcomes(
    inv: Res<Inventory>,
    mut seen: Local<HashMap<u64, (u8, u32)>>,
    mut primed: Local<bool>,
    mut fx: ResMut<Particles>,
    player: Query<(Entity, &Transform), With<Player>>,
) {
    if !inv.is_changed() {
        return;
    }
    let now: HashMap<u64, (u8, u32)> = inv.gear.values().map(|g| (g.id, (g.plus, g.progress))).collect();
    if *primed {
        if let Ok((e, t)) = player.single() {
            for (id, after) in &now {
                let Some(before) = seen.get(id) else { continue };
                match upgrade_change(*before, *after) {
                    Some(UpgradeChange::Success(level)) => {
                        fx.spawn(Effect::UpgradeSuccess(tier_for_level(level)), t.translation.truncate(), None, Some(e));
                    }
                    Some(UpgradeChange::Fail) => {
                        fx.spawn(Effect::UpgradeFail, t.translation.truncate(), None, Some(e));
                    }
                    None => {}
                }
            }
        }
    }
    *primed = *primed || !now.is_empty();
    *seen = now;
}

fn ambient_leaves(
    time: Res<Time>,
    mut acc: Local<f32>,
    mut fx: ResMut<Particles>,
    trees: Query<(&Transform, &Visibility, &Sprite), With<crate::world_floor::SceneryTrunk>>,
) {
    if !fx.active() {
        return;
    }
    let n = super::sim::rate_spawns(&mut acc, LEAVES_PER_SEC, time.delta_secs());
    if n == 0 {
        return;
    }
    let view = fx.view;
    let visible: Vec<Vec2> = trees
        .iter()
        .filter(|(_, v, _)| **v != Visibility::Hidden)
        .map(|(t, _, s)| t.translation.truncate() + Vec2::Y * s.custom_size.map_or(0.0, |z| z.y * 0.68))
        .filter(|p| super::in_view(view, *p, 0.0))
        .collect();
    if visible.is_empty() {
        return;
    }
    for _ in 0..n {
        let k = (fx.pool.rng.next_u32() as usize) % visible.len();
        fx.spawn(Effect::LeafFall, visible[k], None, None);
    }
}

fn boss_auras(
    net: Res<Net>,
    time: Res<Time>,
    mut next: Local<f32>,
    mut ids: Local<Vec<u64>>,
    mut commands: Commands,
    mobs: Query<(Entity, &TdMobAnim, Has<BossAuraTag>), With<TdMobMarker>>,
) {
    *next -= time.delta_secs();
    if *next <= 0.0 {
        *next = 0.5;
        *ids = {
            use crate::net::gen::world_boss_table::WorldBossTableAccess;
            let Ok(guard) = net.conn.lock() else { return };
            let Some(conn) = guard.as_ref() else { return };
            conn.db.world_boss().iter().map(|b| b.mob_id).collect()
        };
    }
    for (e, anim, tagged) in &mobs {
        let boss = ids.contains(&anim.mob_id) || anim.kind == idlecore_core::world_boss::KIND;
        if boss && !tagged {
            commands.entity(e).insert((BossAuraTag, ParticleEmitter::new(Effect::BossAura, Vec2::ZERO)));
        }
    }
}

#[derive(Resource, Default)]
pub struct FxDemo {
    pub effects: Vec<Effect>,
    pub period: f32,
    pub timer: f32,
}

impl FxDemo {
    pub fn parse(list: &str, period: Option<f32>) -> Self {
        Self { effects: list.split(',').filter_map(effects::by_name).collect(), period: period.unwrap_or(0.9).max(0.1), timer: 0.0 }
    }

    pub fn from_env() -> Self {
        let list = std::env::var("IDLEBOT_FX_DEMO").unwrap_or_default();
        let period = std::env::var("IDLEBOT_FX_DEMO_PERIOD").ok().and_then(|p| p.parse().ok());
        Self::parse(&list, period)
    }
}

pub fn demo_spot(i: usize, count: usize) -> Vec2 {
    if count <= 1 {
        return Vec2::ZERO;
    }
    let cols = count.min(5);
    let row = i / cols;
    let col = i % cols;
    let in_row = (count - row * cols).min(cols);
    Vec2::new((col as f32 - (in_row as f32 - 1.0) * 0.5) * 7.0, -6.0 - row as f32 * 7.0)
}

fn demo_effects(time: Res<Time>, mut demo: ResMut<FxDemo>, mut loaded: Local<bool>, mut fx: ResMut<Particles>, player: Query<(Entity, &Transform), With<Player>>) {
    if !*loaded {
        *loaded = true;
        *demo = FxDemo::from_env();
    }
    if demo.effects.is_empty() {
        return;
    }
    let beat = (time.elapsed_secs() / demo.period).floor();
    if beat == demo.timer {
        return;
    }
    demo.timer = beat;
    let Ok((e, t)) = player.single() else { return };
    let count = demo.effects.len();
    for (i, effect) in demo.effects.clone().into_iter().enumerate() {
        let at = t.translation.truncate() + demo_spot(i, count);
        let lift = match effect {
            Effect::HitSpark | Effect::CritBurst | Effect::Gore(_) | Effect::MobDeath(_) | Effect::Hurt | Effect::LootTwinkle | Effect::Blast => BODY_LIFT,
            _ => 0.0,
        };
        let anchor = (count == 1).then_some(e);
        fx.spawn(effect, at + Vec2::Y * lift, Some(0.0), anchor);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_names_parse_to_kinds() {
        assert_eq!(object_kind("obj-Tree-42"), Some("Tree"));
        assert_eq!(object_kind("obj-CraftBench-7"), Some("CraftBench"));
        assert_eq!(object_kind("scenery-tree"), None);
        assert_eq!(object_kind("obj-"), None);
    }

    #[test]
    fn stations_get_ambient_fire() {
        assert_eq!(station_kind("Campfire"), Some("Campfire"));
        assert_eq!(station_kind("Tree"), None);
        assert!(matches!(ambient_for_station("Campfire"), Some((Effect::Embers, _))));
        assert!(matches!(ambient_for_station("Furnace"), Some((Effect::FurnaceGlow, _))));
        assert_eq!(ambient_for_station("Anvil"), None);
    }

    #[test]
    fn upgrade_rows_classify_success_and_failure() {
        assert_eq!(upgrade_change((5, 0), (6, 0)), Some(UpgradeChange::Success(6)));
        assert_eq!(upgrade_change((5, 20), (5, 40)), Some(UpgradeChange::Fail));
        assert_eq!(upgrade_change((5, 20), (5, 20)), None);
        assert_eq!(upgrade_change((6, 0), (0, 0)), None);
    }

    #[test]
    fn running_dust_lands_on_footfalls() {
        let falls: Vec<usize> = (0..crate::skins::RUN_FRAMES).filter(|f| is_footfall(*f, crate::skins::RUN_FRAMES)).collect();
        assert_eq!(falls.len(), 2);
    }

    #[test]
    fn demo_lays_effects_out_in_rows() {
        assert_eq!(demo_spot(0, 1), Vec2::ZERO);
        let spots: Vec<Vec2> = (0..7).map(|i| demo_spot(i, 7)).collect();
        assert!((spots[0].x + spots[4].x).abs() < 1e-4);
        assert!(spots[5].y < spots[0].y);
        let demo = FxDemo::parse("crit, levelup,bogus", Some(0.5));
        assert_eq!(demo.effects, vec![Effect::CritBurst, Effect::LevelUp]);
        assert_eq!(demo.period, 0.5);
    }

    #[test]
    fn a_neighbour_glows_only_when_the_level_really_rises() {
        let mut seen = HashMap::new();
        assert!(!rose(&mut seen, "ana", 12));
        assert!(!rose(&mut seen, "ana", 12) && rose(&mut seen, "ana", 13) && !rose(&mut seen, "ana", 13));
        assert!(!rose(&mut seen, "bia", 40));
    }

    #[test]
    fn hex_spot_prefers_slot_center() {
        let (x, y) = idlecore_core::slots::slot_center(3, 4);
        assert_eq!(hex_spot(0, (3, 4)), Vec2::new(x, y));
        let c = hex_spot(idlecore_core::grid::TileCoord::new(2, 1).to_id(), (-1, -1));
        assert!(c.is_finite());
    }
}
