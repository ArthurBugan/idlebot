use serde::{Deserialize, Serialize};

pub mod actions;
pub mod grid;

pub mod scenery;
pub mod slots;
pub mod player;
pub mod player_combat;
pub mod action_combat;
pub mod combat_event;
pub mod world_object;
pub mod affixes;
pub mod mob_ai;
pub mod mob_path;
pub mod boss_kit;
pub mod party;
pub mod world_boss;
pub mod scroll_market;
pub mod mastery;
pub mod materials;
pub mod stamina;
pub mod skills;
pub mod upgrade;
pub mod glow;
pub mod housing;
pub mod land;
pub mod landmarks;
pub mod quests;
pub mod collection;
pub mod villages;
pub mod shop;
pub mod folk;
pub mod livestock;
pub mod makers;
pub mod pets;
pub mod weather;
pub mod bridges;
pub mod social;
pub mod news;
pub mod shrines;
pub mod corruption;
pub mod constellation;
pub mod powers;
pub mod tales;
pub mod region_events;
pub mod gear_market;
pub mod talents;
pub mod meals;
pub mod works;
pub mod depths;
pub mod dig;
pub mod ticket;
pub mod professions;
pub mod combat_clock;
pub mod daylight;
pub mod progression;
pub mod terrain;
pub mod idle_config;
pub mod mounts;
pub mod pace;
pub mod trails;
pub mod explored;
pub mod world_gen;
pub mod earth;
pub mod world_detail;
pub mod world_deco;
pub mod crafting;
pub mod crossing;
pub mod gather;
pub mod bag;
pub mod blueprints;
pub mod falls;
pub mod farming;
pub mod fight;
pub mod fishing;
pub mod zones;
pub mod mob_config;
pub mod account;
pub mod jobs;
pub mod ledger;
pub mod live;
pub mod live_brain;
pub mod live_mind;
pub mod notices;
pub mod protocol;
#[cfg(feature = "bevy")]
pub mod assets;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub fn srgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    #[cfg(feature = "bevy")]
    pub fn to_bevy(&self) -> bevy::color::Color {
        bevy::color::Color::srgb(self.r, self.g, self.b)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Vehicle {
    Bicycle,
    Boat,
}

impl Vehicle {
    pub fn speed_multiplier(&self) -> f32 {
        mounts::speed_of(self.mount())
    }

    pub fn mount(&self) -> &'static str {
        match self {
            Vehicle::Bicycle => mounts::HORSE,
            Vehicle::Boat => mounts::BOAT,
        }
    }
}
