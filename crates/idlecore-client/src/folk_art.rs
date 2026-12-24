use bevy::prelude::*;
use idlecore_core::folk::Folk;

pub const FRAMES: u8 = 4;
pub const CELL: [i32; 2] = [32, 28];
pub const FACE: f32 = 64.0;

pub const SHEETS: [(Folk, [&str; 2], [&str; 2]); 7] = [
    (Folk::Merchant, ["models/Character/NPC'S/Merchant/Premade/Gideon/Idle.png", "models/Character/NPC'S/Merchant/Premade/Silas/Idle.png"], ["models/Character/NPC'S/Merchant/Premade/Gideon/Portrait.png", "models/Character/NPC'S/Merchant/Premade/Silas/Portrait.png"]),
    (Folk::Smith, ["models/Character/NPC'S/Blacksmith/Premade/Oak/Idle.png", "models/Character/NPC'S/Blacksmith/Premade/Alaric/Idle.png"], ["models/Character/NPC'S/Blacksmith/Premade/Oak/Portrait.png", "models/Character/NPC'S/Blacksmith/Premade/Alaric/Portrait.png"]),
    (Folk::Fisher, ["models/Character/NPC'S/Fisherman/Premade/Gus/Idle.png", "models/Character/NPC'S/Fisherman/Premade/Bob/Idle.png"], ["models/Character/NPC'S/Fisherman/Premade/Gus/Portrait.png", "models/Character/NPC'S/Fisherman/Premade/Bob/Portrait.png"]),
    (Folk::Cook, ["models/Character/NPC'S/Chef/Premade/Gaston/Idle.png", "models/Character/NPC'S/Chef/Premade/Jasper/Idle.png"], ["models/Character/NPC'S/Chef/Premade/Gaston/Chef_Portrait.png", "models/Character/NPC'S/Chef/Premade/Jasper/Portrait.png"]),
    (Folk::Witch, ["models/Character/NPC'S/Witch/Premade/Raven/Idle.png", "models/Character/NPC'S/Witch/Premade/Rowena/Idle.png"], ["models/Character/NPC'S/Witch/Premade/Raven/Portrait.png", "models/Character/NPC'S/Witch/Premade/Rowena/Portrait.png"]),
    (Folk::Farmer, ["models/Character/NPC'S/Farmer/Premade/Molly/Idle.png", "models/Character/NPC'S/Farmer/Premade/Rosie/Idle.png"], ["models/Character/NPC'S/Farmer/Premade/Molly/Portrait.png", "models/Character/NPC'S/Farmer/Premade/Rosie/Portrait.png"]),
    (Folk::Mayor, ["models/Character/NPC'S/Mayor/Premade/William/Idle.png", "models/Character/NPC'S/Mayor/Premade/Arthur/Idle.png"], ["models/Character/NPC'S/Mayor/Premade/William/Portrait.png", "models/Character/NPC'S/Mayor/Premade/Arthur/Portrait.png"]),
];

pub fn idle(f: Folk, variant: u8) -> &'static str {
    SHEETS.iter().find(|s| s.0 == f).map_or(SHEETS[0].1[0], |s| s.1[usize::from(variant % 2)])
}

pub fn portrait(f: Folk, variant: u8) -> &'static str {
    SHEETS.iter().find(|s| s.0 == f).map_or(SHEETS[0].2[0], |s| s.2[usize::from(variant % 2)])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mood {
    #[default]
    Calm,
    Happy,
    Unsure,
}

pub fn face(m: Mood) -> Rect {
    let col = match m {
        Mood::Calm => 0.0,
        Mood::Happy => 1.0,
        Mood::Unsure => 3.0,
    };
    Rect::new(col * FACE, 0.0, (col + 1.0) * FACE, FACE)
}

pub fn turn(to_player: Vec2) -> u8 {
    if to_player.length() > NOTICE || to_player.y.abs() >= to_player.x.abs() {
        if to_player.y > 0.0 && to_player.length() <= NOTICE { 1 } else { 0 }
    } else if to_player.x > 0.0 {
        2
    } else {
        3
    }
}

pub const NOTICE: f32 = 13.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_has_a_body_and_a_face_with_moods() {
        for (f, idle, portrait) in SHEETS {
            for path in idle.into_iter().chain(portrait) {
                assert!(crate::skins::exists_exact_case(path), "{path}");
            }
            assert_eq!(super::idle(f, 0), idle[0]);
            for v in 0..2u8 {
                assert!(super::idle(f, v).contains(f.name(v)) && super::portrait(f, v).contains(f.name(v)));
            }
        }
        assert_eq!(SHEETS.len(), idlecore_core::folk::ALL.len());
    }

    #[test]
    fn villagers_look_at_whoever_comes_close() {
        assert_eq!(turn(Vec2::new(0.0, -5.0)), 0);
        assert_eq!(turn(Vec2::new(0.0, 5.0)), 1);
        assert_eq!(turn(Vec2::new(6.0, 1.0)), 2);
        assert_eq!(turn(Vec2::new(-6.0, 1.0)), 3);
        assert_eq!(turn(Vec2::new(-90.0, 1.0)), 0);
    }
}
