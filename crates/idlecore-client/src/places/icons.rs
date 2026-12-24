use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub const SIZE: usize = 11;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Village,
    Cave,
    Ruin,
    Lair,
    Fall,
    Home,
    Camp,
    Personal,
    Me,
    Friend,
    Arrow,
}

impl Icon {
    pub const ALL: [Icon; 11] = [Icon::Village, Icon::Cave, Icon::Ruin, Icon::Lair, Icon::Fall, Icon::Home, Icon::Camp, Icon::Personal, Icon::Me, Icon::Friend, Icon::Arrow];

    fn rows(self) -> [&'static str; SIZE] {
        match self {
            Icon::Village => [
                "     .     ", "    .#.    ", "   .###.   ", "  .#####.  ", " .#######. ", ".#########.", ".ooooooooo.", " .oo...oo. ", " .oo.#.oo. ", " .oo.#.oo. ", " ......... ",
            ],
            Icon::Cave => [
                "           ", "   .....   ", "  .#####.  ", " .#ooo###. ", ".#oo...o##.", ".#o.....##.", ".##.....##.", ".##.....##.", ".##.....##.", "...........", "           ",
            ],
            Icon::Ruin => [
                "...........", ".ooooooooo.", ".#########.", "...........", " .o#. .o#. ", " .o#. .o#. ", " .o#. .o#. ", " .o#. .... ", " .o#.      ", ".......... ", ".########. ",
            ],
            Icon::Lair => [
                "  .......  ", " .ooooooo. ", ".ooooooooo.", ".o##ooo##o.", ".o..ooo..o.", ".o..ooo..o.", ".oooo.oooo.", " .ooooooo. ", " .o.o.o.o. ", " .o.o.o.o. ", "  .......  ",
            ],
            Icon::Fall => [
                "...........", ".oo#oo#oo#.", ".#oo#oo#oo.", ".oo#oo#oo#.", ".#oo#oo#oo.", ".oo#oo#oo#.", ".#oo#oo#oo.", " .ooooooo. ", ".#########.", " .o#####o. ", "  .......  ",
            ],
            Icon::Home => [
                "           ", "..         ", ".#.        ", ".#.........", ".#.ooo####.", ".#.ooo####.", ".#########.", ".#########.", "...........", ".#.     .#.", "...     ...",
            ],
            Icon::Camp => [
                "     .     ", "    .#.    ", "    .##.   ", "   .###..  ", "  .##o##.  ", " .##ooo##. ", " .#ooooo#. ", " .##ooo##. ", "  .......  ", " .#.#.#.#. ", " ......... ",
            ],
            Icon::Personal => [
                " ..        ", ".o........ ", ".o######## ", ".o#######. ", ".o######.  ", ".o#######. ", ".o######## ", ".o........ ", ".o.        ", ".o.        ", "...        ",
            ],
            Icon::Me => [
                "           ", "   .....   ", "  .ooooo.  ", " .oo###oo. ", ".oo#####oo.", ".o#######o.", ".oo#####oo.", " .oo###oo. ", "  .ooooo.  ", "   .....   ", "           ",
            ],
            Icon::Friend => [
                "   .....   ", "  .#####.  ", "  .#ooo#.  ", "  .#ooo#.  ", "  .#####.  ", "  .......  ", " .#######. ", ".#########.", ".##ooooo##.", ".#########.", "...........",
            ],
            Icon::Arrow => [
                "...        ", ".##..      ", ".####..    ", " .#####..  ", "  .######..", "   .oo####.", "  .######..", " .#####..  ", ".####..    ", ".##..      ", "...        ",
            ],
        }
    }

    pub fn color(self) -> [u8; 3] {
        match self {
            Icon::Village => [214, 96, 58],
            Icon::Cave => [96, 200, 200],
            Icon::Ruin => [226, 176, 92],
            Icon::Lair => [240, 84, 140],
            Icon::Fall => [84, 170, 250],
            Icon::Home => [120, 170, 255],
            Icon::Camp => [255, 140, 40],
            Icon::Personal => [255, 84, 84],
            Icon::Me => [90, 200, 255],
            Icon::Friend => [90, 240, 120],
            Icon::Arrow => [255, 210, 90],
        }
    }
}

const INK: [u8; 3] = [24, 14, 20];
const PALE: [u8; 3] = [255, 244, 214];
const GREY: [u8; 3] = [132, 128, 134];
pub const OPEN_GEM: [u8; 3] = [90, 255, 190];

pub fn pixel(icon: Icon, spent: bool, x: usize, y: usize) -> Option<[u8; 3]> {
    match icon.rows()[y].as_bytes()[x] {
        b'.' => Some(INK),
        b'#' => Some(if spent { GREY } else { icon.color() }),
        b'o' => Some(if spent { [186, 182, 184] } else { PALE }),
        _ => None,
    }
}

fn badge(x: usize, y: usize) -> Option<[u8; 3]> {
    match (x as i32 - 9, y as i32 - 1) {
        (0, 0) | (-1, 0) | (0, 1) | (0, -1) | (1, 0) => Some(OPEN_GEM),
        (-1, 1) | (-1, -1) | (1, 1) | (1, -1) => Some(INK),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Badge {
    #[default]
    None,
    Open,
    Locked,
}

const LOCK: [&str; 6] = [" ... ", ".ooo.", ".o.o.", ".###.", ".###.", "....."];
const LOCK_AT: (usize, usize) = (6, 5);
const BRASS: [u8; 3] = [240, 190, 70];

fn lock(x: usize, y: usize) -> Option<[u8; 3]> {
    let (x, y) = (x.checked_sub(LOCK_AT.0)?, y.checked_sub(LOCK_AT.1)?);
    match LOCK.get(y)?.as_bytes().get(x)? {
        b'.' => Some(INK),
        b'o' => Some(PALE),
        b'#' => Some(BRASS),
        _ => None,
    }
}

pub fn badged(icon: Icon, spent: bool, on: Badge, x: usize, y: usize) -> Option<[u8; 3]> {
    match on {
        Badge::None => None,
        Badge::Open => badge(x, y),
        Badge::Locked => lock(x, y),
    }
    .or_else(|| pixel(icon, spent, x, y))
}

#[derive(Resource, Default)]
pub struct IconSet {
    made: std::collections::HashMap<(Icon, bool, Badge), Handle<Image>>,
}

impl IconSet {
    pub fn get(&self, icon: Icon, spent: bool, on: Badge) -> Handle<Image> {
        self.made.get(&(icon, spent, on)).cloned().unwrap_or_default()
    }
}

pub fn paint_icons(mut set: ResMut<IconSet>, mut images: ResMut<Assets<Image>>) {
    for icon in Icon::ALL {
        for (spent, on) in [false, true].into_iter().flat_map(|s| [Badge::None, Badge::Open, Badge::Locked].map(|b| (s, b))) {
            let mut data = Vec::with_capacity(SIZE * SIZE * 4);
            for y in 0..SIZE {
                for x in 0..SIZE {
                    let c = badged(icon, spent, on, x, y);
                    data.extend(c.map_or([0; 4], |c| [c[0], c[1], c[2], 255]));
                }
            }
            let size = Extent3d { width: SIZE as u32, height: SIZE as u32, depth_or_array_layers: 1 };
            let image = Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
            set.made.insert((icon, spent, on), images.add(image));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_locked_village_looks_different_from_an_open_one() {
        let face = |b| (0..SIZE * SIZE).map(|i| badged(Icon::Village, false, b, i % SIZE, i / SIZE)).collect::<Vec<_>>();
        assert!(LOCK.iter().all(|r| r.len() == 5) && LOCK_AT.0 + 5 <= SIZE && LOCK_AT.1 + LOCK.len() <= SIZE);
        assert_ne!(face(Badge::Locked), face(Badge::Open));
        assert_ne!(face(Badge::Locked), face(Badge::None));
    }

    #[test]
    fn icons_are_square_and_distinct() {
        let mut seen = std::collections::HashSet::new();
        for i in Icon::ALL {
            assert!(i.rows().iter().all(|r| r.len() == SIZE), "{i:?}");
            assert!(seen.insert(i.rows().concat()));
            assert!((0..SIZE).any(|y| (0..SIZE).any(|x| pixel(i, false, x, y) != pixel(i, true, x, y))));
        }
    }
}
