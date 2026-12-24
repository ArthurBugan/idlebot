use bevy::asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::*;
use crate::armor_look::{shade, ArmorLook, Ramp, MATERIALS};

pub const CELL: u32 = 64;
#[cfg(test)]
pub const SHEET_COLS: u32 = 9;
pub const VIEWS: u32 = 3;
const FOOT_LINE: u32 = 40;
const INK: [u8; 3] = [14, 7, 27];

pub const CLIPS: [(&str, u32); 20] = [
    ("Idle", 6),
    ("Walk", 6),
    ("Sword", 4),
    ("Sickle", 4),
    ("Fists", 4),
    ("Bow", 5),
    ("Axe", 6),
    ("Pickaxe", 6),
    ("Hoe", 6),
    ("Watering", 6),
    ("PickUp", 6),
    ("Cheer", 6),
    ("Hurt", 3),
    ("Dead", 4),
    ("Cast", 9),
    ("FishWait", 4),
    ("Reel", 8),
    ("Swim", 4),
    ("HorseIdle", 2),
    ("HorseRun", 6),
];

const ACTIONS: [&str; ACTION_SHEETS] = ["Watering", "PickUp", "Cheer", "Cheer", "Hurt", "Dead", "Cast", "FishWait", "Reel", "Reel", "Swim"];
const SHARED: [&str; 6] = ["Horse", "Tools", "Plate_Boots", "Plate_Legs", "Plate_Chest", "Plate_Helmet"];

fn layer_path(layer: &str) -> String {
    format!("models/cf/Hero/{layer}.png")
}

pub fn wardrobe_paths() -> Vec<String> {
    let own = CHARACTERS.iter().flat_map(|n| ["Body", "Hands", "Hair"].map(|part| layer_path(&format!("{n}_{part}"))));
    own.chain(SHARED.map(layer_path)).collect()
}

pub(super) struct Layer<'a> {
    pub width: u32,
    pub data: &'a [u8],
    pub ramp: Option<&'a Ramp>,
}

pub(super) fn layer_names(name: &str, look: &ArmorLook) -> Vec<(String, Option<u8>)> {
    let plate = |part: &str, m: Option<u8>| m.map(|m| (part.to_string(), Some(m)));
    let mut out = vec![("Horse".to_string(), None), (format!("{name}_Body"), None)];
    out.extend(plate("Plate_Boots", look.boots));
    out.extend(plate("Plate_Legs", look.legs));
    out.extend(plate("Plate_Chest", look.chest));
    out.push((format!("{name}_Hands"), None));
    out.push(plate("Plate_Helmet", look.helmet).unwrap_or((format!("{name}_Hair"), None)));
    out.push(("Tools".to_string(), None));
    out
}

pub(super) fn frame_pixels(layers: &[Layer], cell: UVec2, size: UVec2, flip: bool) -> Vec<u8> {
    let left = (CELL - size.x) / 2;
    let top = match size.y {
        FRAME_H => FOOT_LINE - 26,
        HORSE_FRAME_H => CELL - HORSE_FRAME_H - 10,
        _ => 0,
    };
    let mut out = vec![0u8; (size.x * size.y * 4) as usize];
    for l in layers {
        for y in 0..size.y {
            for x in 0..size.x {
                let from = (((cell.y * CELL + top + y) * l.width + cell.x * CELL + left + x) * 4) as usize;
                let Some(px) = l.data.get(from..from + 4) else { continue };
                if px[3] == 0 {
                    continue;
                }
                let c = [px[0], px[1], px[2]];
                let c = match l.ramp {
                    Some(r) if c != INK => shade(c, r),
                    _ => c,
                };
                let to = ((y * size.x + if flip { size.x - 1 - x } else { x }) * 4) as usize;
                out[to..to + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
            }
        }
    }
    out
}

fn clip_frames(images: &mut Assets<Image>, layers: &[Layer], clip: &str, size: UVec2) -> Vec<Handle<Image>> {
    let row = CLIPS.iter().position(|c| c.0 == clip).unwrap_or(0) as u32;
    let count = CLIPS[row as usize].1;
    let views: Vec<Vec<Handle<Image>>> = [(0, false), (1, false), (2, false), (2, true)]
        .into_iter()
        .map(|(view, flip)| {
            (0..count)
                .map(|col| {
                    let data = frame_pixels(layers, UVec2::new(col, row * VIEWS + view), size, flip);
                    images.add(Image::new(
                        Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 },
                        TextureDimension::D2,
                        data,
                        TextureFormat::Rgba8UnormSrgb,
                        RenderAssetUsages::default(),
                    ))
                })
                .collect()
        })
        .collect();
    DIR_VIEW.iter().flat_map(|v| views[*v].iter().cloned()).collect()
}

fn with_layers<T>(images: &mut Assets<Image>, wardrobe: &HashMap<String, Handle<Image>>, name: &str, look: &ArmorLook, make: impl FnOnce(&mut Assets<Image>, &[Layer]) -> T) -> Option<T> {
    let sheets: Vec<(u32, Vec<u8>, Option<u8>)> = layer_names(name, look)
        .into_iter()
        .map(|(layer, mat)| {
            let img = images.get(wardrobe.get(&layer_path(&layer))?)?;
            Some((img.width(), img.data.clone()?, mat))
        })
        .collect::<Option<_>>()?;
    let layers: Vec<Layer> = sheets.iter().map(|(width, data, mat)| Layer { width: *width, data, ramp: mat.map(|m| &MATERIALS[m as usize].1) }).collect();
    Some(make(images, &layers))
}

pub fn dress(images: &mut Assets<Image>, wardrobe: &HashMap<String, Handle<Image>>, name: &str, look: Option<&ArmorLook>) -> Option<IsoCharacter> {
    with_layers(images, wardrobe, name, look.unwrap_or(&ArmorLook::default()), |images, layers| {
        let small = UVec2::new(FRAME_W, FRAME_H);
        let big = UVec2::splat(BIG_FRAME);
        let horse = UVec2::new(HORSE_FRAME_W, HORSE_FRAME_H);
        let mut clip = |name: &str, size: UVec2| clip_frames(images, layers, name, size);
        let walk = clip("Walk", small);
        let hoe = clip("Hoe", big);
        let mut actions: [Vec<Handle<Image>>; ACTION_SHEETS] = std::array::from_fn(|_| Vec::new());
        for k in 0..ACTION_SHEETS {
            let same = (0..k).find(|j| ACTIONS[*j] == ACTIONS[k]);
            actions[k] = match same {
                Some(j) => actions[j].clone(),
                None => clip(ACTIONS[k], if matches!(ACTIONS[k], "Hurt" | "Dead" | "Swim") { small } else { big }),
            };
        }
        IsoCharacter {
            idle: clip("Idle", small),
            run: walk.clone(),
            walk,
            sword: clip("Sword", big),
            bow: clip("Bow", big),
            axe: clip("Axe", big),
            sickle: clip("Sickle", big),
            pickaxe: clip("Pickaxe", big),
            shovel: hoe.clone(),
            hoe,
            fists: clip("Fists", big),
            horse_idle: clip("HorseIdle", horse),
            horse_run: clip("HorseRun", horse),
            actions,
        }
    })
}

pub fn dress_walker(images: &mut Assets<Image>, wardrobe: &HashMap<String, Handle<Image>>, name: &str, look: &ArmorLook) -> Option<[Vec<Handle<Image>>; 2]> {
    with_layers(images, wardrobe, name, look, |images, layers| ["Idle", "Walk"].map(|c| clip_frames(images, layers, c, UVec2::new(FRAME_W, FRAME_H))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(x: u32, y: u32, c: [u8; 3]) -> Vec<u8> {
        let mut d = vec![0u8; (CELL * CELL * 4) as usize];
        let i = ((y * CELL + x) * 4) as usize;
        d[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        d
    }

    fn at(px: &[u8], w: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * w + x) * 4) as usize;
        px[i..i + 4].try_into().unwrap()
    }

    #[test]
    fn later_layers_cover_earlier_ones_and_feet_land_on_the_anchor() {
        let (under, over) = (dot(32, FOOT_LINE - 1, [200, 0, 0]), dot(32, FOOT_LINE - 1, [0, 200, 0]));
        let layers = [Layer { width: CELL, data: &under, ramp: None }, Layer { width: CELL, data: &over, ramp: None }];
        let px = frame_pixels(&layers, UVec2::ZERO, UVec2::new(FRAME_W, FRAME_H), false);
        assert_eq!(at(&px, FRAME_W, 16, 25), [0, 200, 0, 255]);
        let big = frame_pixels(&layers, UVec2::ZERO, UVec2::splat(BIG_FRAME), false);
        assert_eq!(at(&big, BIG_FRAME, 32, FOOT_LINE - 1), [0, 200, 0, 255]);
        assert_eq!(BIG_FOOT_ANCHOR.0.y, 0.5 - FOOT_LINE as f32 / BIG_FRAME as f32);
        assert_eq!(PLAYER_FOOT_ANCHOR.0.y, 0.5 - 26.0 / FRAME_H as f32);
    }

    #[test]
    fn mirrored_views_flip_the_frame() {
        let data = dot(20, 30, [9, 9, 9]);
        let layers = [Layer { width: CELL, data: &data, ramp: None }];
        let px = frame_pixels(&layers, UVec2::ZERO, UVec2::splat(BIG_FRAME), true);
        assert_eq!(at(&px, BIG_FRAME, 43, 30)[3], 255);
        assert_eq!(at(&px, BIG_FRAME, 20, 30)[3], 0);
    }

    #[test]
    fn plates_take_the_metal_but_keep_the_outline() {
        let ramp = &MATERIALS[4].1;
        let (plate, ink) = (dot(32, 30, [142, 154, 180]), dot(32, 30, INK));
        let one = |d: &[u8]| at(&frame_pixels(&[Layer { width: CELL, data: d, ramp: Some(ramp) }], UVec2::ZERO, UVec2::splat(BIG_FRAME), false), BIG_FRAME, 32, 30);
        assert!(ramp.contains(&[one(&plate)[0], one(&plate)[1], one(&plate)[2]]));
        assert_eq!(one(&ink), [14, 7, 27, 255]);
    }

    #[test]
    fn a_helmet_replaces_the_hair_and_tools_stay_on_top() {
        let bare: Vec<String> = layer_names("Alex", &ArmorLook::default()).into_iter().map(|l| l.0).collect();
        assert_eq!(bare, ["Horse", "Alex_Body", "Alex_Hands", "Alex_Hair", "Tools"]);
        let full = layer_names("Alex", &ArmorLook { helmet: Some(3), chest: Some(3), legs: Some(3), boots: Some(3) });
        assert!(!full.iter().any(|l| l.0 == "Alex_Hair"));
        assert_eq!(full.len(), 8);
        assert_eq!(full.last().unwrap().0, "Tools");
    }

    #[test]
    fn every_action_names_a_clip_that_fits_the_sheet() {
        for a in ACTIONS {
            assert!(CLIPS.iter().any(|c| c.0 == a), "{a}");
        }
        assert!(CLIPS.iter().all(|c| c.1 <= SHEET_COLS));
        for (name, frames) in [("Idle", IDLE_FRAMES), ("Walk", WALK_FRAMES), ("Walk", RUN_FRAMES), ("Swim", SWIM_FRAMES), ("HorseIdle", HORSE_IDLE_FRAMES), ("HorseRun", HORSE_RUN_FRAMES)] {
            assert_eq!(CLIPS.iter().find(|c| c.0 == name).unwrap().1 as usize, frames, "{name}");
        }
    }
}
