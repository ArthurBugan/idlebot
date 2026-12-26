use idlecore_core::combat_event::{detail_is_crit, detail_mentions, CombatEventKind, CE_MOB_FELL, CE_PLAYER_HIT};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Mutex;
use std::time::Duration;

use bevy::prelude::*;
use bevy_kira_audio::prelude::{AudioApp, AudioChannel, AudioControl, AudioPlugin, AudioSource, Decibels};
use idlecore_core::crafting::Station;
use idlecore_core::earth::Biome;
use idlecore_core::player_combat::WeaponAnim;
use spacetimedb_sdk::__codegen::TableLike;

use crate::inventory::{ChestNear, DragState, Inventory};
use crate::net::gen::combat_event_table::CombatEventTableAccess;
use crate::net::gen::mob_table::MobTableAccess;
use crate::net::gen::player_table::PlayerTableAccess;
use crate::net::gen::scenery_stump_table::SceneryStumpTableAccess;
use crate::net::gen::world_object_table::WorldObjectTableAccess;
use crate::net::plugin::Net;
use crate::skins::{AttackAnim, PlayerSkins};
use crate::ui::panel::CommandPanel;
use crate::ui::theme::ThemedButton;

mod ambience;
mod cues;
mod events;
mod music;
mod playback;
mod systems;
mod voices;
pub use cues::*;
pub use events::*;
pub use music::*;
pub use playback::*;
pub use systems::*;
pub use voices::*;

pub const MUSIC_VOLUME: f32 = 0.32;
pub const MUSIC_FADE_SECS: f32 = 2.5;
pub const ZONE_SETTLE_SECS: f32 = 4.0;
pub const SFX_DIR: &str = "audio/sfx";
pub const SWING_GAP_SECS: f32 = 0.1;
pub const VOICE_SECS: f32 = 0.35;
pub const SAME_CUE_GAP_SECS: f32 = 0.045;
pub const CRY_GAP_SECS: f32 = 0.22;
pub const MIX_BUDGET: f32 = 1.1;
pub const MIN_SHARE: f32 = 0.2;
pub const INV_QUIET_SECS: f32 = 0.9;
pub const FELL_WINDOW_SECS: f32 = 2.5;
pub const WATCH_OBJECT_SECS: f32 = 3.0;

pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(bevy_kira_audio::AudioSettings { sound_capacity: std::num::NonZeroUsize::new(512).unwrap(), sub_track_capacity: std::num::NonZeroUsize::new(256).unwrap() })
            .add_plugins(AudioPlugin)
            .add_audio_channel::<SfxChannel>()
            .add_audio_channel::<MusicChannel>()
            .add_audio_channel::<ambience::RainChannel>()
            .add_audio_channel::<ambience::FallChannel>()
            .init_resource::<Sfx>()
            .init_resource::<AudioWatch>()
            .init_resource::<MusicState>()
            .add_systems(Startup, load_sounds)
            .add_systems(
                Update,
                (
                    drain_notes,
                    play_inventory_sfx,
                    combat_sfx,
                    world_sfx,
                    play_footsteps,
                    pose_sfx,
                    ui_sfx,
                    panel_sfx,
                    hud_sfx,
                    play_scheduled,
                    zone_music,
                    ambience::play_ambience,
                    silence_sfx,
                )
                    .chain(),
            );
    }
}

#[derive(Resource)]
pub struct SfxChannel;

#[derive(Resource)]
pub struct MusicChannel;

macro_rules! cues {
    ($($name:ident => $stem:literal, $n:literal;)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum Cue { $($name),* }

        pub const ALL_CUES: &[Cue] = &[$(Cue::$name),*];

        impl Cue {
            pub fn stem(self) -> &'static str {
                match self { $(Cue::$name => $stem),* }
            }

            pub fn variants(self) -> usize {
                match self { $(Cue::$name => $n),* }
            }
        }
    };
}

cues! {
    StepGrass => "step_grass", 5;
    StepDirt => "step_dirt", 6;
    StepSand => "step_sand", 5;
    StepSnow => "step_snow", 5;
    StepStone => "step_stone", 5;
    SwingBlade => "swing_blade", 5;
    SwingHeavy => "swing_heavy", 5;
    SwingLight => "swing_light", 5;
    BowShot => "bow_shot", 3;
    Dash => "dash", 4;
    Dodge => "dodge", 3;
    Hit => "hit", 5;
    Crit => "crit", 5;
    Hurt => "hurt", 5;
    Grunt => "grunt", 5;
    Death => "death", 3;
    Respawn => "respawn", 1;
    HitWet => "hit_wet", 4;
    HitBone => "hit_bone", 4;
    HitShell => "hit_shell", 4;
    SlimePain => "slime_pain", 4;
    SlimeWind => "slime_wind", 3;
    SlimeDeath => "slime_death", 3;
    GoblinPain => "goblin_pain", 4;
    GoblinWind => "goblin_wind", 4;
    GoblinDeath => "goblin_death", 3;
    BonePain => "bone_pain", 3;
    BoneWind => "bone_wind", 3;
    BoneDeath => "bone_death", 3;
    VulturePain => "vulture_pain", 3;
    VultureWind => "vulture_wind", 3;
    VultureDeath => "vulture_death", 3;
    RaiderPain => "raider_pain", 4;
    RaiderWind => "raider_wind", 3;
    RaiderDeath => "raider_death", 3;
    BoarPain => "boar_pain", 3;
    BoarWind => "boar_wind", 3;
    BoarDeath => "boar_death", 3;
    OrcPain => "orc_pain", 3;
    OrcWind => "orc_wind", 3;
    OrcDeath => "orc_death", 3;
    ShroomPain => "shroom_pain", 3;
    ShroomWind => "shroom_wind", 3;
    ShroomDeath => "shroom_death", 3;
    SnailPain => "snail_pain", 3;
    SnailWind => "snail_wind", 3;
    SnailDeath => "snail_death", 3;
    EnemyShot => "enemy_shot", 3;
    Blast => "blast", 3;
    BossRoar => "boss_roar", 3;
    Chop => "chop", 5;
    TreeFall => "tree_fall", 3;
    Mine => "mine", 5;
    RockBreak => "rock_break", 3;
    Dig => "dig", 3;
    Plant => "plant", 5;
    Harvest => "harvest", 5;
    Forage => "forage", 3;
    Water => "water", 4;
    FishPlop => "fish_plop", 2;
    FishReel => "fish_reel", 1;
    FishCatch => "fish_catch", 3;
    FishJingle => "fish_jingle", 1;
    FishMiss => "fish_miss", 2;
    CraftWood => "craft_wood", 4;
    CraftMetal => "craft_metal", 5;
    CraftFire => "craft_fire", 3;
    CraftCook => "craft_cook", 3;
    CraftHand => "craft_hand", 4;
    Pickup => "pickup", 5;
    Coins => "coins", 5;
    LootGear => "loot_gear", 4;
    Eat => "eat", 4;
    Drink => "drink", 4;
    Bandage => "bandage", 4;
    EquipWeapon => "equip_weapon", 5;
    Equip => "equip", 4;
    Unequip => "unequip", 3;
    Salvage => "salvage", 4;
    Place => "place", 5;
    ScrollRead => "scroll_read", 3;
    ScrollWrite => "scroll_write", 3;
    Skill => "skill", 3;
    Rest => "rest", 1;
    ChestOpen => "chest_open", 3;
    UiClick => "ui_click", 4;
    UiHover => "ui_hover", 3;
    UiConfirm => "ui_confirm", 4;
    UiError => "ui_error", 4;
    UiOpen => "ui_open", 3;
    UiClose => "ui_close", 3;
    UiTab => "ui_tab", 3;
    UiDrag => "ui_drag", 4;
    UiDrop => "ui_drop", 4;
    LevelUp => "levelup", 3;
    UpgradeOk => "upgrade_ok", 2;
    UpgradeFail => "upgrade_fail", 2;
    Exhausted => "exhausted", 2;
    PartyInvite => "party_invite", 2;
    Splash => "splash", 2;
    Stroke => "stroke", 3;
}

impl Cue {
    pub fn spread(self) -> f32 {
        match self {
            Cue::LevelUp | Cue::UpgradeOk | Cue::UpgradeFail | Cue::FishJingle | Cue::Respawn | Cue::Rest | Cue::PartyInvite => 0.0,
            Cue::UiClick | Cue::UiHover | Cue::UiConfirm | Cue::UiError | Cue::UiOpen | Cue::UiClose | Cue::UiTab | Cue::UiDrag | Cue::UiDrop => 0.03,
            Cue::StepGrass | Cue::StepDirt | Cue::StepSand | Cue::StepSnow | Cue::StepStone => 0.08,
            Cue::SwingBlade | Cue::SwingHeavy | Cue::SwingLight | Cue::Dash | Cue::Dodge | Cue::BowShot => 0.1,
            _ => 0.06,
        }
    }

    pub fn gap(self) -> f32 {
        if VOICES.iter().any(|v| v.wind() == self || v.pain() == self) {
            CRY_GAP_SECS
        } else {
            SAME_CUE_GAP_SECS
        }
    }

    pub fn is_swing(self) -> bool {
        matches!(self, Cue::SwingBlade | Cue::SwingHeavy | Cue::SwingLight | Cue::BowShot)
    }

    pub fn paths(self) -> Vec<String> {
        (1..=self.variants()).map(|i| format!("{SFX_DIR}/{}_{i}.ogg", self.stem())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_volume_follows_the_setting() {
        for t in [Track::Campos, Track::Floresta, Track::Neve, Track::Ermos] {
            assert!((t.volume(1.0).0 - linear_to_db(MUSIC_VOLUME).0 - TRACK_GAIN_DB).abs() < 1e-4);
            assert!(t.volume(0.5).0 < t.volume(1.0).0);
            assert_eq!(t.volume(0.0), Decibels::SILENCE);
        }
    }

    fn assets_root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
    }

    #[test]
    fn every_cue_variant_file_exists() {
        let root = assets_root();
        for cue in ALL_CUES {
            assert!(cue.variants() >= 1, "{cue:?} has no variants");
            for p in cue.paths() {
                assert!(root.join(&p).exists(), "missing {p}");
            }
        }
        for t in [Track::Campos, Track::Floresta, Track::Neve, Track::Ermos] {
            assert!(root.join(t.path()).exists(), "missing {}", t.path());
        }
    }

    #[test]
    fn sfx_folder_has_no_orphan_files() {
        let wanted: HashSet<String> = ALL_CUES.iter().flat_map(|c| c.paths()).collect();
        for entry in std::fs::read_dir(assets_root().join(SFX_DIR)).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().to_string();
            assert!(wanted.contains(&format!("{SFX_DIR}/{name}")), "orphan sfx file {name}");
        }
    }

    #[test]
    fn stems_are_unique() {
        let stems: HashSet<&str> = ALL_CUES.iter().map(|c| c.stem()).collect();
        assert_eq!(stems.len(), ALL_CUES.len());
    }

    #[test]
    fn no_path_references_licensed_packs() {
        for cue in ALL_CUES {
            for p in cue.paths() {
                assert!(!p.to_lowercase().contains("khron"), "{p}");
                assert!(!p.to_lowercase().contains("humble"), "{p}");
                assert!(p.starts_with(SFX_DIR), "{p}");
            }
        }
        let src = [
            include_str!("mod.rs"),
            include_str!("cues.rs"),
            include_str!("events.rs"),
            include_str!("music.rs"),
            include_str!("playback.rs"),
            include_str!("systems.rs"),
            include_str!("voices.rs"),
        ]
        .concat();
        let needle = ["kh", "ron/"].concat();
        assert!(!src.contains(&needle));
    }

    #[test]
    fn web_audio_budget_stays_small() {
        let dir = assets_root().join(SFX_DIR);
        let total: u64 = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().metadata().unwrap().len()).sum();
        let mb = total as f64 / (1024.0 * 1024.0);
        println!("sfx total {mb:.2} MB");
        assert!(mb < 4.0, "sfx folder is {mb:.2} MB");
        for cue in ALL_CUES {
            for p in cue.paths() {
                let len = std::fs::metadata(assets_root().join(&p)).unwrap().len();
                assert!(len < 64 * 1024, "{p} is {len} bytes");
            }
        }
    }

    #[test]
    fn surfaces_follow_the_biome_underfoot() {
        assert_eq!(Surface::of_biome(Some(Biome::Grass)), Surface::Grass);
        assert_eq!(Surface::of_biome(Some(Biome::Grassland)), Surface::Grass);
        assert_eq!(Surface::of_biome(Some(Biome::Forest)), Surface::Dirt);
        assert_eq!(Surface::of_biome(Some(Biome::Rainforest)), Surface::Dirt);
        assert_eq!(Surface::of_biome(Some(Biome::Desert)), Surface::Sand);
        assert_eq!(Surface::of_biome(Some(Biome::Tundra)), Surface::Snow);
        assert_eq!(Surface::of_biome(Some(Biome::Taiga)), Surface::Snow);
        assert_eq!(Surface::of_biome(Some(Biome::PolarIce)), Surface::Snow);
        assert_eq!(Surface::of_biome(Some(Biome::Mountain)), Surface::Stone);
        assert_eq!(Surface::of_biome(Some(Biome::City)), Surface::Stone);
        assert_eq!(Surface::of_biome(None), Surface::Grass);
        assert_eq!(Surface::Sand.cue(), Cue::StepSand);
        assert_eq!(Surface::Snow.cue(), Cue::StepSnow);
        let cues: HashSet<Cue> = [Surface::Grass, Surface::Dirt, Surface::Sand, Surface::Snow, Surface::Stone].map(Surface::cue).into();
        assert_eq!(cues.len(), 5);
    }

    #[test]
    fn weapons_swing_by_class() {
        assert_eq!(swing_cue(WeaponAnim::Sword), Cue::SwingBlade);
        assert_eq!(swing_cue(WeaponAnim::Sickle), Cue::SwingBlade);
        assert_eq!(swing_cue(WeaponAnim::Axe), Cue::SwingHeavy);
        assert_eq!(swing_cue(WeaponAnim::Pickaxe), Cue::SwingHeavy);
        assert_eq!(swing_cue(WeaponAnim::Bow), Cue::BowShot);
        assert_eq!(swing_cue(WeaponAnim::Fists), Cue::SwingLight);
    }

    #[test]
    fn crafting_sounds_follow_the_station() {
        assert_eq!(craft_cue(Station::Anvil), Cue::CraftMetal);
        assert_eq!(craft_cue(Station::Workbench), Cue::CraftWood);
        assert_eq!(craft_cue(Station::Furnace), Cue::CraftFire);
        assert_eq!(craft_cue(Station::Kitchen), Cue::CraftCook);
        assert_eq!(craft_cue(Station::Hand), Cue::CraftHand);
    }

    #[test]
    fn using_items_eats_drinks_or_bandages() {
        assert_eq!(use_cue(idlecore_core::crafting::BANDAGE), Cue::Bandage);
        assert_eq!(use_cue(idlecore_core::crafting::POTION), Cue::Drink);
        assert_eq!(use_cue("Pumpkin Soup"), Cue::Drink);
        assert_eq!(use_cue("Fish Stew"), Cue::Drink);
        assert_eq!(use_cue("Bread"), Cue::Eat);
        assert_eq!(use_cue("Baked Fish"), Cue::Eat);
    }

    fn cues_of(shots: Vec<Shot>) -> Vec<Cue> {
        shots.into_iter().map(|s| s.cue).collect()
    }

    #[test]
    fn actions_map_to_their_sounds() {
        assert_eq!(cues_of(sent_shots("chop")), vec![Cue::SwingHeavy, Cue::Chop]);
        assert_eq!(cues_of(sent_shots("mine")), vec![Cue::SwingHeavy, Cue::Mine]);
        assert_eq!(cues_of(sent_shots("till")), vec![Cue::SwingHeavy, Cue::Dig]);
        assert_eq!(cues_of(sent_shots("harvest")), vec![Cue::SwingBlade, Cue::Harvest]);
        assert_eq!(cues_of(sent_shots("forage")), vec![Cue::Forage]);
        assert_eq!(cues_of(sent_shots("water")), vec![Cue::Water]);
        assert_eq!(cues_of(sent_shots("plant")), vec![Cue::Plant]);
        assert_eq!(cues_of(sent_shots("cast")), vec![Cue::SwingLight, Cue::FishPlop]);
        assert_eq!(cues_of(sent_shots("fish")), vec![Cue::FishReel]);
        assert_eq!(cues_of(sent_shots("dodge")), vec![Cue::Dash]);
        assert_eq!(cues_of(sent_shots("place_station")), vec![Cue::Place]);
        assert_eq!(cues_of(sent_shots("read_scroll")), vec![Cue::ScrollRead]);
        assert_eq!(cues_of(sent_shots("rest")), vec![Cue::Rest, Cue::CraftFire]);
        assert!(sent_shots("attack").is_empty());
        assert!(sent_shots("chop").iter().all(|s| s.delay < 0.5));
        assert!(sent_shots("chop")[1].delay > 0.0);
        assert_eq!(cues_of(anim_shots(AttackAnim::Caught)), vec![Cue::FishCatch, Cue::FishJingle]);
        assert_eq!(cues_of(anim_shots(AttackAnim::Missed)), vec![Cue::FishMiss]);
    }

    #[test]
    fn results_confirm_or_buzz() {
        assert_eq!(cues_of(result_shots("equip", true)), vec![Cue::Equip]);
        assert_eq!(cues_of(result_shots("equip_weapon", true)), vec![Cue::EquipWeapon]);
        assert_eq!(cues_of(result_shots("unequip", true)), vec![Cue::Unequip]);
        assert_eq!(cues_of(result_shots("skill", true)), vec![Cue::Skill]);
        assert_eq!(cues_of(result_shots("market_buy", true)), vec![Cue::Coins]);
        assert_eq!(cues_of(result_shots("craft", false)), vec![Cue::UiError]);
        assert!(result_shots("attack", false).is_empty());
        assert!(result_shots("chop", false).is_empty());
        assert!(result_shots("skill", false).is_empty());
        assert!(quiets_inventory("craft"));
        assert!(!quiets_inventory("mine"));
    }

    #[test]
    fn panel_transitions_pick_open_close_and_tab() {
        use crate::ui::panel::Tab;
        let closed = CommandPanel { open: false, tab: Tab::Inventory };
        let inv = CommandPanel { open: true, tab: Tab::Inventory };
        let forge = CommandPanel { open: true, tab: Tab::Forge };
        assert_eq!(panel_cue(closed, inv), Some(Cue::UiOpen));
        assert_eq!(panel_cue(inv, closed), Some(Cue::UiClose));
        assert_eq!(panel_cue(inv, forge), Some(Cue::UiTab));
        assert_eq!(panel_cue(inv, inv), None);
    }

    #[test]
    fn animation_starts_are_detected_once() {
        assert_eq!(anim_started(None, 0.0, Some(AttackAnim::Caught), 0.0), Some(AttackAnim::Caught));
        assert_eq!(anim_started(Some(AttackAnim::Caught), 0.1, Some(AttackAnim::Caught), 0.2), None);
        assert_eq!(anim_started(Some(AttackAnim::Sword), 0.3, Some(AttackAnim::Sword), 0.0), Some(AttackAnim::Sword));
        assert_eq!(anim_started(Some(AttackAnim::Sword), 0.3, None, 0.0), None);
    }

    #[test]
    fn felled_trees_are_new_stump_keys() {
        let a: HashSet<u64> = [1, 2].into();
        let b: HashSet<u64> = [1, 2, 3].into();
        assert_eq!(newly_felled(&a, &b), 1);
        assert_eq!(newly_felled(&b, &a), 0);
    }

    #[test]
    fn queued_notes_reach_the_audio_thread() {
        NOTES.lock().unwrap().clear();
        emit(Cue::Hit, 0.5);
        action_sent("chop");
        action_done("craft", true);
        expect_ok("craft", Cue::CraftMetal);
        watch_object(7, Cue::RockBreak);
        assert_eq!(NOTES.lock().unwrap().len(), 5);
        NOTES.lock().unwrap().clear();
    }

    #[test]
    fn biomes_map_to_fitting_tracks() {
        assert_eq!(Track::for_biome(Some(Biome::Forest)), Track::Floresta);
        assert_eq!(Track::for_biome(Some(Biome::PolarIce)), Track::Neve);
        assert_eq!(Track::for_biome(Some(Biome::Desert)), Track::Ermos);
        assert_eq!(Track::for_biome(Some(Biome::Grass)), Track::Campos);
        assert_eq!(Track::for_biome(None), Track::Campos);
    }

    #[test]
    fn variant_picker_never_repeats_last() {
        let mut rng = Noise(7);
        let mut last = None;
        for _ in 0..200 {
            let i = rng.pick(3, last);
            assert!(i < 3);
            assert_ne!(Some(i), last);
            last = Some(i);
        }
        assert_eq!(rng.pick(1, Some(0)), 0);
    }

    #[test]
    fn hit_ownership_and_crit_parse_from_detail() {
        assert!(detail_mentions("Iron Axe!|42|@arthur", "arthur"));
        assert!(!detail_mentions("Iron Axe|42|@bob", "arthur"));
        assert!(!detail_mentions("Iron Axe|42", "arthur"));
        assert!(detail_is_crit("Iron Axe!|42|@arthur"));
        assert!(!detail_is_crit("Iron Axe|42|@arthur"));
    }

    #[test]
    fn the_camera_hears_only_what_is_around_where_it_looks() {
        assert_eq!(listener((1, 1), None), ((1, 1), HEAR_RADIUS));
        assert_eq!(listener((1, 1), Some((50, 60))), ((50, 60), CAMERA_HEAR_RADIUS));
        assert!(gain_within(CAMERA_HEAR_RADIUS + 1, CAMERA_HEAR_RADIUS).is_none());
        assert!(gain_within(0, CAMERA_HEAR_RADIUS).unwrap() > 0.99);
        set_ear(Some((4, 5)));
        assert_eq!(ear(), Some((4, 5)));
        set_ear(None);
    }

    #[test]
    fn distance_gain_fades_and_cuts_off() {
        assert_eq!(distance_gain(0), Some(1.0));
        assert!(distance_gain(5).unwrap() < distance_gain(1).unwrap());
        assert!(distance_gain(HEAR_RADIUS).unwrap() > 0.0);
        assert_eq!(distance_gain(HEAR_RADIUS + 1), None);
    }

    fn goblin() -> Option<Cry> {
        Some(Cry::of("Spear Goblin", false, false))
    }

    fn heard(kind: &str, detail: &str, mine: bool, cry: Option<Cry>, felled: bool) -> Vec<Cue> {
        event_layers(kind, detail, mine, 1.0, cry, felled).into_iter().map(|l| l.cue).collect()
    }

    #[test]
    fn my_hits_layer_impact_with_the_voice_of_the_enemy() {
        assert_eq!(heard("player_hit", "Sword|10|@me", true, goblin(), false), [Cue::Hit, Cue::GoblinPain]);
        assert_eq!(heard("player_hit", "Sword!|20|@me", true, goblin(), false), [Cue::Crit, Cue::GoblinPain]);
        assert_eq!(heard("player_hit", "Sword|10|@x", false, goblin(), false), [Cue::Hit]);
        assert_eq!(heard("player_hit", "Sword|10|@me", true, None, false), [Cue::Hit]);
        assert_eq!(heard("player_hurt", "bite|3", true, goblin(), false), [Cue::Hurt, Cue::Grunt]);
        assert_eq!(heard("player_dodge", "", true, None, false), [Cue::Dodge]);
        assert_eq!(heard("splash", "roar", false, None, false), [Cue::BossRoar]);
        assert!(heard("splash", "summon", false, None, false).is_empty());
        assert!(heard("mob_tick", "", true, None, false).is_empty());
    }

    #[test]
    fn enemy_voices_stay_under_the_impact_of_my_blows() {
        let hit = event_layers("player_hit", "Sword!|10|@me", true, 1.0, goblin(), false);
        assert!(hit[1].volume <= hit[0].volume * 0.5);
        for (kind, mine) in [("mob_wind", true), ("mob_wind", false), ("mob_fell", true)] {
            assert!(event_layers(kind, "Spear Goblin", mine, 1.0, goblin(), false)[0].volume < 0.45, "{kind}");
        }
    }

    #[test]
    fn a_killing_blow_leaves_the_cry_to_the_death_sound() {
        assert_eq!(heard("player_hit", "Sword|10|@me", true, goblin(), true), [Cue::Hit]);
        assert_eq!(heard("mob_fell", "Spear Goblin", true, goblin(), true), [Cue::GoblinDeath]);
        assert_eq!(heard("mob_fell", "Slime", true, Some(Cry::of("Slime", false, false)), true), [Cue::SlimeDeath]);
    }

    #[test]
    fn the_body_struck_changes_the_impact() {
        let hit = |kind: &str| heard("player_hit", "Sword|10|@me", true, Some(Cry::of(kind, false, false)), false)[0];
        assert_eq!(hit("Slime"), Cue::HitWet);
        assert_eq!(hit("Wolf"), Cue::HitBone);
        assert_eq!(hit("Spike"), Cue::HitShell);
        assert_eq!(hit("Hippo"), Cue::Hit);
    }

    #[test]
    fn a_pack_winding_up_together_cries_once() {
        let mut mix = Voices::default();
        assert!(mix.admit(Cue::GoblinWind, 0.4, 1.0).is_some());
        assert!(mix.admit(Cue::GoblinWind, 0.4, 1.15).is_none());
        assert!(mix.admit(Cue::SlimeWind, 0.4, 1.15).is_some());
        assert!(mix.admit(Cue::GoblinWind, 0.4, 1.3).is_some());
        assert!(mix.admit(Cue::Hit, 0.4, 2.0).is_some());
        assert!(mix.admit(Cue::Hit, 0.4, 2.1).is_some());
    }

    #[test]
    fn footfalls_land_twice_per_cycle() {
        let walk: Vec<_> = (0..6).filter(|f| is_footfall(*f, 6)).collect();
        let run: Vec<_> = (0..8).filter(|f| is_footfall(*f, 8)).collect();
        assert_eq!(walk, vec![1, 4]);
        assert_eq!(run, vec![1, 5]);
    }

    #[test]
    fn a_crowded_fight_never_goes_over_the_mix_budget() {
        let mut mix = Voices::default();
        for i in 0..600 {
            let clock = i as f32 / 60.0;
            for (cue, v) in [(Cue::Crit, 0.8), (Cue::Hit, 0.65), (Cue::Hurt, 0.65), (Cue::GoblinDeath, 0.55), (Cue::BossRoar, 0.7)] {
                mix.admit(cue, v, clock);
                assert!(mix.load(clock) <= MIX_BUDGET + 1e-4);
            }
        }
    }

    #[test]
    fn a_lone_sound_keeps_its_volume_and_an_echo_is_dropped() {
        let mut mix = Voices::default();
        assert_eq!(mix.admit(Cue::Crit, 0.8, 1.0), Some(0.8));
        assert_eq!(mix.admit(Cue::Crit, 0.8, 1.01), None);
        assert_eq!(mix.admit(Cue::Crit, 0.8, 2.0), Some(0.8));
    }

    #[test]
    fn volume_and_pitch_mapping() {
        assert_eq!(linear_to_db(1.0), Decibels(0.0));
        assert!((linear_to_db(0.5).0 + 6.02).abs() < 0.05);
        assert_eq!(linear_to_db(0.0), Decibels::SILENCE);
        assert!(pitch_variation(-5.0, 0.06) > 0.939 && pitch_variation(5.0, 0.06) < 1.061);
        assert_eq!(Cue::LevelUp.spread(), 0.0);
        assert!(Cue::StepGrass.spread() > 0.0);
    }
}
