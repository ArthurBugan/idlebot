use bevy::prelude::*;
use idlecore_core::folk::Folk;

pub const FRAMES: u8 = 4;
pub const CELL: [i32; 2] = [32, 28];
pub const FACE: f32 = 64.0;

pub const SHEETS: [(Folk, [&str; 2], [&str; 2]); 7] = [
    (Folk::Merchant, ["models/cf/Folk/Gideon.png", "models/cf/Folk/Silas.png"], ["models/cf/Folk/Gideon_Face.png", "models/cf/Folk/Silas_Face.png"]),
    (Folk::Smith, ["models/cf/Folk/Oak.png", "models/cf/Folk/Alaric.png"], ["models/cf/Folk/Oak_Face.png", "models/cf/Folk/Alaric_Face.png"]),
    (Folk::Fisher, ["models/cf/Folk/Gus.png", "models/cf/Folk/Bob.png"], ["models/cf/Folk/Gus_Face.png", "models/cf/Folk/Bob_Face.png"]),
    (Folk::Cook, ["models/cf/Folk/Gaston.png", "models/cf/Folk/Jasper.png"], ["models/cf/Folk/Gaston_Face.png", "models/cf/Folk/Jasper_Face.png"]),
    (Folk::Witch, ["models/cf/Folk/Raven.png", "models/cf/Folk/Rowena.png"], ["models/cf/Folk/Raven_Face.png", "models/cf/Folk/Rowena_Face.png"]),
    (Folk::Farmer, ["models/cf/Folk/Molly.png", "models/cf/Folk/Rosie.png"], ["models/cf/Folk/Molly_Face.png", "models/cf/Folk/Rosie_Face.png"]),
    (Folk::Mayor, ["models/cf/Folk/William.png", "models/cf/Folk/Arthur.png"], ["models/cf/Folk/William_Face.png", "models/cf/Folk/Arthur_Face.png"]),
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
        Mood::Unsure => 2.0,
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
