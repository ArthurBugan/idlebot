use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Voice {
    Slime,
    Goblin,
    Bone,
    Vulture,
    Raider,
    Boar,
    Orc,
    Shroom,
    Snail,
}

pub const VOICES: [Voice; 9] = [Voice::Slime, Voice::Goblin, Voice::Bone, Voice::Vulture, Voice::Raider, Voice::Boar, Voice::Orc, Voice::Shroom, Voice::Snail];

impl Voice {
    pub fn of(kind: &str) -> Voice {
        match kind {
            "Wolf" => Voice::Bone,
            "Crow" => Voice::Vulture,
            "Pirate" => Voice::Raider,
            "Boar" => Voice::Boar,
            "Hippo" => Voice::Orc,
            "Spike" => Voice::Snail,
            "Venom Bloom" => Voice::Shroom,
            k if k.starts_with("Myconid") => Voice::Shroom,
            k if k.contains("Goblin") => Voice::Goblin,
            _ => Voice::Slime,
        }
    }

    pub fn pain(self) -> Cue {
        match self {
            Voice::Slime => Cue::SlimePain,
            Voice::Goblin => Cue::GoblinPain,
            Voice::Bone => Cue::BonePain,
            Voice::Vulture => Cue::VulturePain,
            Voice::Raider => Cue::RaiderPain,
            Voice::Boar => Cue::BoarPain,
            Voice::Orc => Cue::OrcPain,
            Voice::Shroom => Cue::ShroomPain,
            Voice::Snail => Cue::SnailPain,
        }
    }

    pub fn wind(self) -> Cue {
        match self {
            Voice::Slime => Cue::SlimeWind,
            Voice::Goblin => Cue::GoblinWind,
            Voice::Bone => Cue::BoneWind,
            Voice::Vulture => Cue::VultureWind,
            Voice::Raider => Cue::RaiderWind,
            Voice::Boar => Cue::BoarWind,
            Voice::Orc => Cue::OrcWind,
            Voice::Shroom => Cue::ShroomWind,
            Voice::Snail => Cue::SnailWind,
        }
    }

    pub fn death(self) -> Cue {
        match self {
            Voice::Slime => Cue::SlimeDeath,
            Voice::Goblin => Cue::GoblinDeath,
            Voice::Bone => Cue::BoneDeath,
            Voice::Vulture => Cue::VultureDeath,
            Voice::Raider => Cue::RaiderDeath,
            Voice::Boar => Cue::BoarDeath,
            Voice::Orc => Cue::OrcDeath,
            Voice::Shroom => Cue::ShroomDeath,
            Voice::Snail => Cue::SnailDeath,
        }
    }

    pub fn impact(self) -> Cue {
        match self {
            Voice::Slime => Cue::HitWet,
            Voice::Bone => Cue::HitBone,
            Voice::Snail => Cue::HitShell,
            _ => Cue::Hit,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cry {
    pub voice: Voice,
    pub rate: f32,
}

impl Cry {
    pub fn of(kind: &str, elite: bool, boss: bool) -> Cry {
        let rate = if boss || idlecore_core::action_combat::is_colossal(kind) {
            0.72
        } else if elite {
            0.86
        } else if kind.ends_with("Sprout Slime") {
            1.18
        } else {
            match kind {
                "Goblin Shaman" => 0.88,
                "Bomb Goblin" => 1.1,
                _ => 1.0,
            }
        };
        Cry { voice: Voice::of(kind), rate }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_enemy_speaks_with_its_own_kind_of_voice() {
        for k in ["Spear Goblin", "Archer Goblin", "Bomb Goblin", "Goblin Shaman"] {
            assert_eq!(Voice::of(k), Voice::Goblin, "{k}");
        }
        for k in ["Slime", "Blue Slime", "Giant Slime", "Golden Slime", "Pink Sprout Slime"] {
            assert_eq!(Voice::of(k), Voice::Slime, "{k}");
        }
        for k in ["Myconid", "Myconid Red", "Venom Bloom"] {
            assert_eq!(Voice::of(k), Voice::Shroom, "{k}");
        }
        let rest: Vec<Voice> = ["Wolf", "Crow", "Pirate", "Boar", "Hippo", "Spike"].map(Voice::of).into();
        assert_eq!(rest, [Voice::Bone, Voice::Vulture, Voice::Raider, Voice::Boar, Voice::Orc, Voice::Snail]);
    }

    #[test]
    fn only_slimes_fall_back_to_the_slime_voice() {
        for m in idlecore_core::mob_config::MOB_KINDS {
            assert_eq!(Voice::of(m.name) == Voice::Slime, m.name.contains("Slime"), "{} has no voice", m.name);
        }
    }

    #[test]
    fn no_two_voices_share_a_sound() {
        let all: HashSet<Cue> = VOICES.iter().flat_map(|v| [v.pain(), v.wind(), v.death()]).collect();
        assert_eq!(all.len(), VOICES.len() * 3);
    }

    #[test]
    fn bigger_enemies_sound_deeper() {
        let plain = Cry::of("Spear Goblin", false, false).rate;
        let elite = Cry::of("Spear Goblin", true, false).rate;
        let boss = Cry::of("Spear Goblin", true, true).rate;
        assert!(boss < elite && elite < plain);
        assert!(Cry::of("Giant Slime", false, false).rate < Cry::of("Slime", false, false).rate);
        assert!(Cry::of("Pink Sprout Slime", false, false).rate > 1.0);
    }
}
