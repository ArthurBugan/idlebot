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
use crate::net::gen::player_table::PlayerTableAccess;
use crate::net::gen::scenery_stump_table::SceneryStumpTableAccess;
use crate::net::gen::world_object_table::WorldObjectTableAccess;
use crate::net::plugin::Net;
use crate::skins::{AttackAnim, PlayerSkins};
use crate::ui::panel::CommandPanel;
use crate::ui::theme::ThemedButton;

pub const MUSIC_VOLUME: f32 = 0.32;
pub const MUSIC_FADE_SECS: f32 = 2.5;
pub const ZONE_SETTLE_SECS: f32 = 4.0;
pub const SFX_DIR: &str = "audio/sfx";
pub const SWING_GAP_SECS: f32 = 0.1;
pub const INV_QUIET_SECS: f32 = 0.9;
pub const FELL_WINDOW_SECS: f32 = 2.5;
pub const WATCH_OBJECT_SECS: f32 = 3.0;

pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(AudioPlugin)
            .add_audio_channel::<SfxChannel>()
            .add_audio_channel::<MusicChannel>()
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
                    toggle_music,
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
    StepSand => "step_sand", 6;
    StepSnow => "step_snow", 5;
    StepStone => "step_stone", 6;
    SwingBlade => "swing_blade", 5;
    SwingHeavy => "swing_heavy", 5;
    SwingLight => "swing_light", 5;
    BowShot => "bow_shot", 1;
    Dash => "dash", 4;
    Dodge => "dodge", 3;
    Hit => "hit", 5;
    Crit => "crit", 5;
    Hurt => "hurt", 5;
    Grunt => "grunt", 5;
    Death => "death", 3;
    Respawn => "respawn", 1;
    MobPain => "mob_pain", 5;
    MobDeath => "mob_death", 5;
    MobWind => "mob_wind", 5;
    BossRoar => "boss_roar", 3;
    Chop => "chop", 5;
    TreeFall => "tree_fall", 3;
    Mine => "mine", 5;
    RockBreak => "rock_break", 3;
    Dig => "dig", 2;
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

    pub fn is_swing(self) -> bool {
        matches!(self, Cue::SwingBlade | Cue::SwingHeavy | Cue::SwingLight | Cue::BowShot)
    }

    pub fn paths(self) -> Vec<String> {
        (1..=self.variants()).map(|i| format!("{SFX_DIR}/{}_{i}.ogg", self.stem())).collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Surface {
    Grass,
    Dirt,
    Sand,
    Snow,
    Stone,
}

impl Surface {
    pub fn of_biome(biome: Option<Biome>) -> Surface {
        match biome {
            Some(Biome::Forest | Biome::Rainforest) => Surface::Dirt,
            Some(Biome::Desert) => Surface::Sand,
            Some(Biome::Tundra | Biome::PolarIce | Biome::Taiga) => Surface::Snow,
            Some(Biome::Mountain | Biome::City) => Surface::Stone,
            _ => Surface::Grass,
        }
    }

    pub fn cue(self) -> Cue {
        match self {
            Surface::Grass => Cue::StepGrass,
            Surface::Dirt => Cue::StepDirt,
            Surface::Sand => Cue::StepSand,
            Surface::Snow => Cue::StepSnow,
            Surface::Stone => Cue::StepStone,
        }
    }
}

pub fn swing_cue(anim: WeaponAnim) -> Cue {
    match anim {
        WeaponAnim::Sword | WeaponAnim::Sickle => Cue::SwingBlade,
        WeaponAnim::Axe | WeaponAnim::Pickaxe | WeaponAnim::Hoe | WeaponAnim::Shovel => Cue::SwingHeavy,
        WeaponAnim::Bow => Cue::BowShot,
        WeaponAnim::Fists => Cue::SwingLight,
    }
}

pub fn craft_cue(station: Station) -> Cue {
    match station {
        Station::Workbench => Cue::CraftWood,
        Station::Anvil => Cue::CraftMetal,
        Station::Furnace | Station::Campfire => Cue::CraftFire,
        Station::Kitchen => Cue::CraftCook,
        Station::Hand => Cue::CraftHand,
    }
}

pub fn use_cue(item: &str) -> Cue {
    let lower = item.to_lowercase();
    if item == idlecore_core::crafting::BANDAGE {
        Cue::Bandage
    } else if item == idlecore_core::crafting::POTION || ["soup", "stew", "potion", "tea", "milk", "water"].iter().any(|w| lower.contains(w)) {
        Cue::Drink
    } else {
        Cue::Eat
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shot {
    pub cue: Cue,
    pub volume: f32,
    pub delay: f32,
}

fn now(cue: Cue, volume: f32) -> Shot {
    Shot { cue, volume, delay: 0.0 }
}

fn later(cue: Cue, volume: f32, delay: f32) -> Shot {
    Shot { cue, volume, delay }
}

pub fn sent_shots(label: &str) -> Vec<Shot> {
    match label {
        "chop" => vec![now(Cue::SwingHeavy, 0.32), later(Cue::Chop, 0.75, 0.18)],
        "mine" => vec![now(Cue::SwingHeavy, 0.32), later(Cue::Mine, 0.7, 0.2)],
        "gather" | "till" | "clean" => vec![now(Cue::SwingHeavy, 0.25), later(Cue::Dig, 0.65, 0.2)],
        "claim_land" => vec![later(Cue::Dig, 0.6, 0.15)],
        "harvest" => vec![now(Cue::SwingBlade, 0.3), later(Cue::Harvest, 0.6, 0.12)],
        "harvest_tree" | "forage" => vec![now(Cue::Forage, 0.55)],
        "gather_log" | "pickup_bench" => vec![now(Cue::Pickup, 0.5)],
        "water" => vec![later(Cue::Water, 0.5, 0.15)],
        "plant" | "plant_tree" | "plant_grass" => vec![later(Cue::Plant, 0.6, 0.1)],
        "place_station" | "place_capital" | "build_defense" | "remove_defense" => vec![later(Cue::Place, 0.6, 0.1)],
        "salvage" => vec![now(Cue::SwingHeavy, 0.2), later(Cue::Salvage, 0.55, 0.15)],
        "cast" => vec![now(Cue::SwingLight, 0.4), later(Cue::FishPlop, 0.5, 0.55)],
        "fish" => vec![now(Cue::FishReel, 0.45)],
        "read_scroll" => vec![now(Cue::ScrollRead, 0.5)],
        "scroll" => vec![now(Cue::ScrollWrite, 0.5)],
        "rest" => vec![now(Cue::Rest, 0.45), now(Cue::CraftFire, 0.3)],
        "revive" => vec![now(Cue::Respawn, 0.4)],
        "dodge" => vec![now(Cue::Dash, 0.45)],
        "upgrade_gear" => vec![now(Cue::CraftMetal, 0.55)],
        "chest_deposit" | "chest_withdraw" => vec![now(Cue::Pickup, 0.45)],
        _ => Vec::new(),
    }
}

pub fn result_shots(label: &str, ok: bool) -> Vec<Shot> {
    if !ok {
        return match label {
            "craft" | "equip" | "equip_weapon" | "unequip" | "upgrade_gear" | "combine_arcane" | "salvage" | "market_buy"
            | "use" | "read_scroll" | "scroll" | "place_station" | "chest_deposit" | "chest_withdraw" | "equip_skill"
            | "party_invite" | "party_accept" => vec![now(Cue::UiError, 0.35)],
            _ => Vec::new(),
        };
    }
    match label {
        "craft" => vec![now(Cue::CraftHand, 0.55)],
        "equip" => vec![now(Cue::Equip, 0.5)],
        "equip_weapon" => vec![now(Cue::EquipWeapon, 0.5)],
        "unequip" => vec![now(Cue::Unequip, 0.5)],
        "combine_arcane" | "equip_skill" | "party_accept" | "party_invite" => vec![now(Cue::UiConfirm, 0.35)],
        "market_buy" => vec![now(Cue::Coins, 0.5)],
        "skill" => vec![now(Cue::Skill, 0.55)],
        "use" => vec![now(Cue::Eat, 0.55)],
        _ => Vec::new(),
    }
}

pub fn quiets_inventory(label: &str) -> bool {
    matches!(
        label,
        "craft" | "equip" | "equip_weapon" | "unequip" | "salvage" | "market_buy" | "use" | "read_scroll" | "scroll"
            | "place_station" | "pickup_bench" | "chest_deposit" | "chest_withdraw" | "combine_arcane" | "upgrade_gear"
            | "plant" | "plant_tree" | "plant_grass" | "place_capital" | "build_defense"
    )
}

pub fn anim_shots(anim: AttackAnim) -> Vec<Shot> {
    match anim {
        AttackAnim::Caught => vec![now(Cue::FishCatch, 0.6), later(Cue::FishJingle, 0.4, 0.25)],
        AttackAnim::Missed => vec![now(Cue::FishMiss, 0.5)],
        _ => Vec::new(),
    }
}

enum Note {
    Play(Shot),
    Sent(&'static str),
    Done(&'static str, bool),
    Expect(&'static str, Cue),
    WatchObject(u64, Cue),
}

static NOTES: Mutex<Vec<Note>> = Mutex::new(Vec::new());

fn note(n: Note) {
    if let Ok(mut q) = NOTES.lock() {
        if q.len() < 256 {
            q.push(n);
        }
    }
}

pub fn emit(cue: Cue, volume: f32) {
    note(Note::Play(now(cue, volume)));
}

pub fn action_sent(label: &'static str) {
    note(Note::Sent(label));
}

pub fn action_done(label: &'static str, ok: bool) {
    note(Note::Done(label, ok));
}

pub fn expect_ok(label: &'static str, cue: Cue) {
    note(Note::Expect(label, cue));
}

pub fn watch_object(object_id: u64, cue: Cue) {
    note(Note::WatchObject(object_id, cue));
}

pub const HEAR_RADIUS: i32 = 10;
pub const MAX_EVENT_SOUNDS_PER_FRAME: usize = 4;

pub fn distance_gain(d: i32) -> Option<f32> {
    (d <= HEAR_RADIUS).then(|| 1.0 - d.max(0) as f32 / (HEAR_RADIUS + 1) as f32)
}

pub fn hit_is_mine(detail: &str, address: &str) -> bool {
    detail.split('|').any(|part| part.strip_prefix('@') == Some(address))
}

pub fn hit_is_crit(detail: &str) -> bool {
    detail.split('|').next().is_some_and(|w| w.ends_with('!'))
}

#[derive(Debug, PartialEq)]
pub struct Layer {
    pub cue: Cue,
    pub volume: f32,
    pub chance: f32,
}

fn layer(cue: Cue, volume: f32) -> Layer {
    Layer { cue, volume, chance: 1.0 }
}

pub fn event_layers(kind: &str, detail: &str, mine: bool, gain: f32) -> Vec<Layer> {
    match kind {
        "player_hit" if mine => {
            let impact = if hit_is_crit(detail) { layer(Cue::Crit, 0.8) } else { layer(Cue::Hit, 0.65) };
            vec![impact, Layer { cue: Cue::MobPain, volume: 0.4, chance: 0.6 }]
        }
        "player_hit" => vec![layer(Cue::Hit, 0.3 * gain)],
        "player_hurt" if mine => vec![layer(Cue::Hurt, 0.65), Layer { cue: Cue::Grunt, volume: 0.45, chance: 0.7 }],
        "player_hurt" => vec![layer(Cue::Hurt, 0.25 * gain)],
        "player_dodge" if mine => vec![layer(Cue::Dodge, 0.45)],
        "mob_wind" if mine => vec![layer(Cue::MobWind, 0.45)],
        "mob_wind" => vec![layer(Cue::MobWind, 0.2 * gain)],
        "mob_fell" => vec![layer(Cue::MobDeath, 0.55 * gain)],
        _ => Vec::new(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Track {
    Campos,
    Floresta,
    Neve,
    Ermos,
}

impl Track {
    pub fn path(self) -> &'static str {
        match self {
            Track::Campos => "audio/music/campos.ogg",
            Track::Floresta => "audio/music/floresta.ogg",
            Track::Neve => "audio/music/neve.ogg",
            Track::Ermos => "audio/music/ermos.ogg",
        }
    }

    pub fn gain_db(self) -> f32 {
        match self {
            Track::Campos => 0.0,
            Track::Floresta => -8.5,
            Track::Neve => 8.0,
            Track::Ermos => 1.5,
        }
    }

    pub fn for_biome(biome: Option<Biome>) -> Track {
        match biome {
            Some(Biome::Forest | Biome::Rainforest) => Track::Floresta,
            Some(Biome::Taiga | Biome::Tundra | Biome::PolarIce | Biome::Mountain) => Track::Neve,
            Some(Biome::Desert | Biome::City) => Track::Ermos,
            _ => Track::Campos,
        }
    }
}

#[derive(Resource, Default)]
pub struct Sfx {
    cues: HashMap<Cue, Vec<Handle<AudioSource>>>,
    last: HashMap<Cue, usize>,
    rng: Noise,
    scheduled: Vec<Shot>,
    last_swing: f32,
    clock: f32,
}

#[derive(Resource, Default)]
struct MusicState {
    playing: Option<Track>,
    candidate: Option<Track>,
    settle: f32,
    poll: f32,
    tracks: HashMap<Track, Handle<AudioSource>>,
}

#[derive(Resource, Default)]
struct AudioWatch {
    items: u64,
    gear: usize,
    primed: bool,
    muted: bool,
    walk_frame: usize,
    run_frame: usize,
    last_event: Option<u64>,
    level: u32,
    gold: Option<u64>,
    inv_quiet: f32,
    expect: HashMap<&'static str, VecDeque<Cue>>,
    objects: Vec<(u64, Cue, f32)>,
    felled: Option<HashSet<u64>>,
    chop_recent: f32,
    world_poll: f32,
    surface: Option<Surface>,
    surface_poll: f32,
    attack: Option<AttackAnim>,
    attack_time: f32,
    pose: Option<AttackAnim>,
    bosses: Option<HashSet<u64>>,
    hud_poll: f32,
    invite: Option<String>,
    exhausted: bool,
}

struct Noise(u32);

impl Default for Noise {
    fn default() -> Self {
        Noise(0x2545_F491)
    }
}

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn pick(&mut self, n: usize, avoid: Option<usize>) -> usize {
        if n <= 1 {
            return 0;
        }
        let i = (((self.next() + 1.0) * 0.5 * n as f32) as usize).min(n - 1);
        match avoid {
            Some(a) if a == i => (i + 1) % n,
            _ => i,
        }
    }

    fn roll(&mut self, chance: f32) -> bool {
        chance >= 1.0 || (self.next() + 1.0) * 0.5 <= chance
    }
}

pub fn linear_to_db(volume: f32) -> Decibels {
    if volume <= 0.001 {
        Decibels::SILENCE
    } else {
        Decibels(20.0 * volume.log10())
    }
}

pub fn pitch_variation(roll: f32, spread: f32) -> f64 {
    1.0 + (roll.clamp(-1.0, 1.0) * spread) as f64
}

pub fn is_footfall(frame: usize, frames: usize) -> bool {
    frame == 1 || frame == 1 + frames / 2
}

pub fn anim_started(prev: Option<AttackAnim>, prev_time: f32, next: Option<AttackAnim>, next_time: f32) -> Option<AttackAnim> {
    let a = next?;
    (prev != Some(a) || next_time < prev_time).then_some(a)
}

fn load_sounds(mut sfx: ResMut<Sfx>, assets: Res<AssetServer>) {
    for cue in ALL_CUES {
        let handles = cue.paths().into_iter().map(|p| assets.load(p)).collect();
        sfx.cues.insert(*cue, handles);
    }
}

impl Sfx {
    fn play(&mut self, channel: &AudioChannel<SfxChannel>, cue: Cue, volume: f32) {
        if cue.is_swing() {
            if self.clock - self.last_swing < SWING_GAP_SECS {
                return;
            }
            self.last_swing = self.clock;
        }
        let Some(variants) = self.cues.get(&cue) else { return };
        let i = self.rng.pick(variants.len(), self.last.get(&cue).copied());
        let Some(h) = variants.get(i).cloned() else { return };
        self.last.insert(cue, i);
        channel
            .play(h)
            .with_volume(linear_to_db(volume))
            .with_playback_rate(pitch_variation(self.rng.next(), cue.spread()));
    }

    fn shoot(&mut self, channel: &AudioChannel<SfxChannel>, shot: Shot) {
        if shot.delay > 0.0 {
            self.scheduled.push(shot);
        } else {
            self.play(channel, shot.cue, shot.volume);
        }
    }
}

fn drain_notes(channel: Res<AudioChannel<SfxChannel>>, time: Res<Time>, mut sfx: ResMut<Sfx>, mut watch: ResMut<AudioWatch>) {
    let notes: Vec<Note> = match NOTES.lock() {
        Ok(mut q) => q.drain(..).collect(),
        Err(_) => return,
    };
    let dt = time.delta_secs();
    sfx.clock += dt;
    let w = &mut *watch;
    w.inv_quiet = (w.inv_quiet - dt).max(0.0);
    w.chop_recent = (w.chop_recent - dt).max(0.0);
    for n in notes {
        match n {
            Note::Play(s) => sfx.shoot(&channel, s),
            Note::Sent(label) => {
                if label == "chop" {
                    w.chop_recent = FELL_WINDOW_SECS;
                }
                for s in sent_shots(label) {
                    sfx.shoot(&channel, s);
                }
            }
            Note::Expect(label, cue) => {
                let q = w.expect.entry(label).or_default();
                if q.len() < 8 {
                    q.push_back(cue);
                }
            }
            Note::Done(label, ok) => {
                if quiets_inventory(label) {
                    w.inv_quiet = INV_QUIET_SECS;
                }
                let expected = w.expect.get_mut(label).and_then(|q| q.pop_front());
                match (ok, expected) {
                    (true, Some(cue)) => sfx.play(&channel, cue, result_shots(label, true).first().map_or(0.55, |s| s.volume)),
                    _ => {
                        for s in result_shots(label, ok) {
                            sfx.shoot(&channel, s);
                        }
                    }
                }
            }
            Note::WatchObject(id, cue) => {
                if w.objects.len() < 16 {
                    w.objects.push((id, cue, WATCH_OBJECT_SECS));
                }
            }
        }
    }
}

fn play_scheduled(channel: Res<AudioChannel<SfxChannel>>, time: Res<Time>, mut sfx: ResMut<Sfx>) {
    if sfx.scheduled.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    let mut due = Vec::new();
    sfx.scheduled.retain_mut(|s| {
        s.delay -= dt;
        if s.delay <= 0.0 {
            due.push(*s);
            false
        } else {
            true
        }
    });
    for s in due {
        sfx.play(&channel, s.cue, s.volume);
    }
}

fn play_inventory_sfx(channel: Res<AudioChannel<SfxChannel>>, mut sfx: ResMut<Sfx>, mut watch: ResMut<AudioWatch>, inv: Res<Inventory>) {
    let items: u64 = inv.counts.values().sum();
    let gear = inv.gear.len();
    let w = &mut *watch;
    if w.primed && w.inv_quiet <= 0.0 {
        if gear > w.gear {
            sfx.play(&channel, Cue::LootGear, 0.5);
        } else if items > w.items {
            sfx.play(&channel, Cue::Pickup, 0.4);
        }
    }
    w.primed = w.primed || items > 0 || gear > 0;
    w.items = items;
    w.gear = gear;
}

fn combat_sfx(channel: Res<AudioChannel<SfxChannel>>, mut sfx: ResMut<Sfx>, mut watch: ResMut<AudioWatch>, net: Res<Net>) {
    let guard = match net.conn.lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    let (Some(conn), Some(addr)) = (guard.as_ref(), net.address.as_ref()) else { return };
    let Some(me) = conn.db.player().address().find(addr) else { return };
    let w = &mut *watch;
    if w.level > 0 && me.level > w.level {
        sfx.play(&channel, Cue::LevelUp, 0.6);
    }
    w.level = me.level;
    if w.gold.is_some_and(|g| me.gold > g) && w.inv_quiet <= 0.0 {
        sfx.play(&channel, Cue::Coins, 0.45);
    }
    w.gold = Some(me.gold);
    let mut fresh: Vec<_> = conn
        .db
        .combat_event()
        .iter()
        .filter(|e| w.last_event.is_none_or(|last| e.event_id > last))
        .collect();
    let Some(newest) = fresh.iter().map(|e| e.event_id).max() else { return };
    let first = w.last_event.is_none();
    w.last_event = Some(newest);
    if first {
        return;
    }
    fresh.sort_by_key(|e| e.event_id);
    let mut played = 0;
    for e in fresh {
        let target = idlecore_core::grid::TileCoord::from_id(e.target_hex_id);
        let d = (target.x - me.hex_q).abs().max((target.y - me.hex_r).abs());
        let Some(gain) = distance_gain(d) else { continue };
        let mine = match e.kind.as_str() {
            "player_hit" => hit_is_mine(&e.detail, addr),
            _ => e.target_hex_id == me.hex_id,
        };
        for l in event_layers(&e.kind, &e.detail, mine, gain) {
            if played >= MAX_EVENT_SOUNDS_PER_FRAME {
                return;
            }
            if !sfx.rng.roll(l.chance) {
                continue;
            }
            sfx.play(&channel, l.cue, l.volume);
            played += 1;
        }
    }
}

pub fn newly_felled(prev: &HashSet<u64>, next: &HashSet<u64>) -> usize {
    next.difference(prev).count()
}

fn world_sfx(channel: Res<AudioChannel<SfxChannel>>, time: Res<Time>, mut sfx: ResMut<Sfx>, mut watch: ResMut<AudioWatch>, net: Res<Net>) {
    let w = &mut *watch;
    let dt = time.delta_secs();
    w.world_poll -= dt;
    for o in w.objects.iter_mut() {
        o.2 -= dt;
    }
    w.objects.retain(|o| o.2 > 0.0);
    if w.world_poll > 0.0 {
        return;
    }
    w.world_poll = 0.15;
    let Ok(guard) = net.conn.lock() else { return };
    let Some(conn) = guard.as_ref() else { return };
    let mut gone = Vec::new();
    w.objects.retain(|(id, cue, _)| {
        let alive = conn.db.world_object().object_id().find(id).is_some();
        if !alive {
            gone.push(*cue);
        }
        alive
    });
    let now_secs = crate::time_ext::now_unix_secs();
    let felled: HashSet<u64> = conn.db.scenery_stump().iter().filter(|s| s.regrow_at > now_secs).map(|s| s.key).collect();
    drop(guard);
    for cue in gone {
        sfx.play(&channel, cue, 0.7);
    }
    if let Some(prev) = w.felled.as_ref() {
        if w.chop_recent > 0.0 && newly_felled(prev, &felled) > 0 {
            sfx.play(&channel, Cue::TreeFall, 0.7);
            w.chop_recent = 0.0;
        }
    }
    w.felled = Some(felled);
}

fn current_biome(net: &Net) -> Option<Option<Biome>> {
    let guard = net.conn.lock().ok()?;
    let (conn, addr) = (guard.as_ref()?, net.address.as_ref()?);
    let me = conn.db.player().address().find(addr)?;
    Some(idlecore_core::earth::biome_at_tile(me.hex_q, me.hex_r))
}

fn play_footsteps(
    channel: Res<AudioChannel<SfxChannel>>,
    time: Res<Time>,
    net: Res<Net>,
    mut sfx: ResMut<Sfx>,
    mut watch: ResMut<AudioWatch>,
    skins: Res<PlayerSkins>,
) {
    let w = &mut *watch;
    w.surface_poll -= time.delta_secs();
    if w.surface_poll <= 0.0 {
        w.surface_poll = 0.5;
        if let Some(b) = current_biome(&net) {
            w.surface = Some(Surface::of_biome(b));
        }
    }
    let step = w.surface.unwrap_or(Surface::Grass).cue();
    let walk = skins.walk_frame;
    let run = skins.run_frame;
    if !skins.mount && skins.attack.is_none() {
        if walk != w.walk_frame && is_footfall(walk, crate::skins::WALK_FRAMES) {
            sfx.play(&channel, step, 0.17);
        }
        if run != w.run_frame && is_footfall(run, crate::skins::RUN_FRAMES) {
            sfx.play(&channel, step, 0.24);
        }
    }
    w.walk_frame = walk;
    w.run_frame = run;
}

fn pose_sfx(channel: Res<AudioChannel<SfxChannel>>, mut sfx: ResMut<Sfx>, mut watch: ResMut<AudioWatch>, skins: Res<PlayerSkins>) {
    let w = &mut *watch;
    if let Some(a) = anim_started(w.attack, w.attack_time, skins.attack, skins.attack_time) {
        for s in anim_shots(a) {
            sfx.shoot(&channel, s);
        }
    }
    w.attack = skins.attack;
    w.attack_time = skins.attack_time;
    if skins.pose != w.pose {
        match (w.pose, skins.pose) {
            (_, Some(AttackAnim::Dead)) => {
                sfx.play(&channel, Cue::Death, 0.6);
                sfx.play(&channel, Cue::Hurt, 0.5);
            }
            (Some(AttackAnim::Dead), _) => sfx.play(&channel, Cue::Respawn, 0.5),
            (_, Some(AttackAnim::FishWait)) => sfx.play(&channel, Cue::FishPlop, 0.35),
            _ => {}
        }
        w.pose = skins.pose;
    }
}

fn ui_sfx(
    channel: Res<AudioChannel<SfxChannel>>,
    mut sfx: ResMut<Sfx>,
    q: Query<(Entity, &Interaction, Option<&ThemedButton>), Changed<Interaction>>,
    mut prev: Local<HashMap<Entity, Interaction>>,
) {
    for (e, i, themed) in &q {
        let before = prev.insert(e, *i).unwrap_or(Interaction::None);
        match *i {
            Interaction::Pressed if themed.is_some_and(|t| !t.enabled) => sfx.play(&channel, Cue::UiError, 0.25),
            Interaction::Pressed => sfx.play(&channel, Cue::UiClick, 0.35),
            Interaction::Hovered if before == Interaction::None && themed.is_some_and(|t| t.enabled) => {
                sfx.play(&channel, Cue::UiHover, 0.18)
            }
            _ => {}
        }
    }
    if prev.len() > 4096 {
        prev.clear();
    }
}

pub fn panel_cue(before: CommandPanel, after: CommandPanel) -> Option<Cue> {
    match (before.open, after.open) {
        (false, true) => Some(Cue::UiOpen),
        (true, false) => Some(Cue::UiClose),
        (true, true) if before.tab != after.tab => Some(Cue::UiTab),
        _ => None,
    }
}

fn panel_sfx(
    channel: Res<AudioChannel<SfxChannel>>,
    mut sfx: ResMut<Sfx>,
    panel: Res<CommandPanel>,
    drag: Res<DragState>,
    chest: Res<ChestNear>,
    mut last: Local<Option<(CommandPanel, bool, Option<u64>)>>,
) {
    let next = (*panel, drag.item.is_some(), chest.0);
    let Some((before, dragging, near)) = last.replace(next) else { return };
    if let Some(cue) = panel_cue(before, *panel) {
        sfx.play(&channel, cue, 0.4);
    }
    match (dragging, next.1) {
        (false, true) => sfx.play(&channel, Cue::UiDrag, 0.35),
        (true, false) => sfx.play(&channel, Cue::UiDrop, 0.4),
        _ => {}
    }
    if panel.open && near.is_none() && next.2.is_some() {
        sfx.play(&channel, Cue::ChestOpen, 0.45);
    }
}

fn hud_sfx(
    channel: Res<AudioChannel<SfxChannel>>,
    time: Res<Time>,
    net: Res<Net>,
    stamina: Option<Res<crate::stamina_hud::StaminaPrediction>>,
    mut sfx: ResMut<Sfx>,
    mut watch: ResMut<AudioWatch>,
) {
    let w = &mut *watch;
    if let Some(s) = stamina {
        let ex = s.exhausted(crate::time_ext::now_unix_ms());
        if ex && !w.exhausted {
            sfx.play(&channel, Cue::Exhausted, 0.5);
        }
        w.exhausted = ex;
    }
    w.hud_poll -= time.delta_secs();
    if w.hud_poll > 0.0 || net.address.is_none() {
        return;
    }
    w.hud_poll = 1.0;
    let ids: HashSet<u64> = crate::boss_hud::bosses(&net).into_iter().map(|b| b.mob_id).collect();
    if let Some(seen) = w.bosses.as_mut() {
        if ids.iter().any(|id| !seen.contains(id)) {
            sfx.play(&channel, Cue::BossRoar, 0.7);
        }
        seen.extend(ids);
    } else {
        w.bosses = Some(ids);
    }
    let invite = crate::party_hud::pending_invite(&net);
    if invite.is_some() && invite != w.invite {
        sfx.play(&channel, Cue::PartyInvite, 0.5);
    }
    w.invite = invite;
}

fn zone_music(
    time: Res<Time>,
    net: Res<Net>,
    watch: Res<AudioWatch>,
    assets: Res<AssetServer>,
    music: Res<AudioChannel<MusicChannel>>,
    mut state: ResMut<MusicState>,
) {
    if watch.muted {
        return;
    }
    let dt = time.delta_secs();
    state.poll -= dt;
    if state.poll <= 0.0 {
        state.poll = 1.0;
        let wanted = match current_biome(&net) {
            Some(b) => Some(Track::for_biome(b)),
            None if state.playing.is_none() => Some(Track::Campos),
            None => None,
        };
        if wanted.is_some() && wanted != state.candidate {
            state.candidate = wanted;
            state.settle = 0.0;
        }
    }
    if state.candidate != state.playing {
        state.settle += dt;
    }
    let Some(wanted) = state.candidate else { return };
    let first = state.playing.is_none();
    if state.playing == Some(wanted) || (!first && state.settle < ZONE_SETTLE_SECS) {
        return;
    }
    let fade = Duration::from_secs_f32(MUSIC_FADE_SECS);
    if !first {
        music.stop().linear_fade_out(fade);
    }
    let handle = state.tracks.entry(wanted).or_insert_with(|| assets.load(wanted.path())).clone();
    let volume = Decibels(linear_to_db(MUSIC_VOLUME).0 + wanted.gain_db());
    music.play(handle).looped().with_volume(volume).linear_fade_in(fade);
    state.playing = Some(wanted);
}

fn toggle_music(
    keys: Res<ButtonInput<KeyCode>>,
    mut watch: ResMut<AudioWatch>,
    mut state: ResMut<MusicState>,
    music: Res<AudioChannel<MusicChannel>>,
) {
    if !keys.just_pressed(KeyCode::KeyO) {
        return;
    }
    watch.muted = !watch.muted;
    if watch.muted {
        music.stop().linear_fade_out(Duration::from_millis(400));
        state.playing = None;
        state.candidate = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let src = include_str!("audio.rs");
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
        assert!(hit_is_mine("Iron Axe!|42|@arthur", "arthur"));
        assert!(!hit_is_mine("Iron Axe|42|@bob", "arthur"));
        assert!(!hit_is_mine("Iron Axe|42", "arthur"));
        assert!(hit_is_crit("Iron Axe!|42|@arthur"));
        assert!(!hit_is_crit("Iron Axe|42|@arthur"));
    }

    #[test]
    fn distance_gain_fades_and_cuts_off() {
        assert_eq!(distance_gain(0), Some(1.0));
        assert!(distance_gain(5).unwrap() < distance_gain(1).unwrap());
        assert!(distance_gain(HEAR_RADIUS).unwrap() > 0.0);
        assert_eq!(distance_gain(HEAR_RADIUS + 1), None);
    }

    #[test]
    fn my_hits_layer_impact_with_monster_pain() {
        let l = event_layers("player_hit", "Sword|10|@me", true, 1.0);
        assert_eq!(l[0].cue, Cue::Hit);
        assert_eq!(l[1].cue, Cue::MobPain);
        assert_eq!(event_layers("player_hit", "Sword!|20|@me", true, 1.0)[0].cue, Cue::Crit);
        assert_eq!(event_layers("player_hit", "Sword|10|@x", false, 0.5).len(), 1);
        assert_eq!(event_layers("player_hurt", "bite|3", true, 1.0)[1].cue, Cue::Grunt);
        assert_eq!(event_layers("player_dodge", "", true, 1.0)[0].cue, Cue::Dodge);
        assert_eq!(event_layers("mob_fell", "", false, 0.5)[0].cue, Cue::MobDeath);
        assert!(event_layers("mob_tick", "", true, 1.0).is_empty());
    }

    #[test]
    fn footfalls_land_twice_per_cycle() {
        let walk: Vec<_> = (0..6).filter(|f| is_footfall(*f, 6)).collect();
        let run: Vec<_> = (0..8).filter(|f| is_footfall(*f, 8)).collect();
        assert_eq!(walk, vec![1, 4]);
        assert_eq!(run, vec![1, 5]);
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
