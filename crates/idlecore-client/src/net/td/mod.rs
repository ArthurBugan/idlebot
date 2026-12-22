use bevy::prelude::*;
use std::collections::{HashMap, HashSet};

use idlecore_core::mob_config as cfg;
use idlecore_core::combat_event::{
    CE_BOMB, CE_MELEE, CE_MOB_FELL, CE_MOB_WIND, CE_PLAYER_DODGE, CE_PLAYER_HIT, CE_PLAYER_HURT,
    CE_SHOT, CE_SPLASH,
};
use idlecore_core::grid::TileCoord;
use idlecore_core::grid::WorldGrid;
use idlecore_core::world_gen::WorldGenConfig;

use super::gen::*;
use spacetimedb_sdk::__codegen::TableLike;
use super::plugin::Net;
use crate::player::PlayerTransform;
use crate::world_floor::{atlas, prop_depth};
use super::hud::{reducer_report, send_reducer};

mod combat_hud;
mod fx;

pub use combat_hud::*;
pub use fx::*;

mod textures;
mod snapshot;
mod entities;
use textures::*;
pub(crate) use snapshot::*;
use entities::*;


pub struct TdPlugin;

impl Plugin for TdPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TdTextures>()
            .init_resource::<TdTracker>()
            .init_resource::<TdFx>()
            .add_systems(Startup, (load_td_mob_anims, spawn_td_wellness))
            .add_systems(
                Update,
                (
                    init_td_textures,
                    sync_td_entities,
                    td_combat_input,
                    update_combat_hud,
                    glide_td_markers,
                    animate_mobs,
                    mob_spawn_pop,
                    mob_fade_tick,
                    combat_fx_tick,
                    load_dmg_font,
                    mob_beat_telegraph,
                ),
            );
    }
}

#[derive(Resource, Default)]
pub struct TdTextures {
    pub ready: bool,
    pub anims: crate::net::mob_anim::MobAnimLib,
    pub icon_part: Handle<Image>,
    pub icon_bone: Handle<Image>,
    pub icon_gel: Handle<Image>,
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
    pub player_swing: f32,
    pub hitstop_left: f32,
    pub dmg_salt: u32,
    pub font_dmg: Option<Handle<Font>>,
    pub hurt_flash: f32,
}

impl Default for TdFx {
    fn default() -> Self {
        Self {
            last_event_id: 0,
            posing: HashMap::default(),
            winding: HashMap::default(),
            player_swing: 0.0,
            hitstop_left: 0.0,
            dmg_salt: 0,
            font_dmg: None,
            hurt_flash: 0.0,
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

fn fx_plan(kind: &str) -> Option<FxBirth> {
    match kind {
        CE_SHOT => Some(FxBirth::Bolt([0.95, 0.95, 1.0])),
        CE_MELEE => Some(FxBirth::Impact([1.0, 0.85, 0.4])),
        CE_BOMB => Some(FxBirth::Bolt([1.0, 0.55, 0.1])),
        "spore" => Some(FxBirth::Bolt([0.75, 0.5, 0.95])),
        CE_SPLASH => Some(FxBirth::Impact([1.0, 0.55, 0.1])),
        CE_PLAYER_HIT => Some(FxBirth::PlayerHit),
        CE_PLAYER_HURT => Some(FxBirth::PlayerHurt),
        CE_MOB_FELL => Some(FxBirth::MobFall),
        CE_MOB_WIND => Some(FxBirth::MobWind),
        CE_PLAYER_DODGE => Some(FxBirth::PlayerDodge),
        _ => None,
    }
}

enum FxBirth {
    Bolt([f32; 3]),
    Impact([f32; 3]),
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
    pub boss: bool,
    pub row: usize,
    pub t: f32,
    pub strike_left: f32,
    pub was_winding: bool,
    pub walk_hold: f32,
}

pub(crate) fn mob_body_scale(kind: &str, elite: bool, boss: bool) -> f32 {
    let base = if kind.ends_with("Sprout Slime") { 0.8 } else { 1.0 };
    if kind == "Big Slime" {
        1.6
    } else if boss {
        2.0 * base
    } else if elite {
        1.3 * base
    } else {
        base
    }
}

#[derive(Component, Clone)]
pub(crate) struct TdMove {
    pub target: Vec2,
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
        for kind in idlecore_core::combat_event::CombatEventKind::ALL {
            if kind != idlecore_core::combat_event::CombatEventKind::Pickup {
                assert!(fx_plan(kind.as_str()).is_some(), "core kind {kind:?} must map to an fx plan");
            }
        }
        assert!(
            matches!(fx_plan("player_hurt"), Some(FxBirth::PlayerHurt)),
            "REV: player_hurt pops a red damage number"
        );
        for kind in ["shot", "bomb", "spore"] {
            assert!(matches!(fx_plan(kind), Some(FxBirth::Bolt(_))));
        }
        for kind in ["melee", "splash"] {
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
        use idlecore_core::combat_event::{detail_actor as event_actor, detail_damage as strike_damage};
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
}
