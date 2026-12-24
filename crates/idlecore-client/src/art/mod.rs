use bevy::prelude::*;

mod table;

pub use table::{HOUSE, HOUSE_PNG, ITEMS, ITEMS_PNG, WORLD, WORLD_PNG};

pub type Cell = [u32; 4];

fn seek(sheet: &[(&'static str, Cell)], key: &str) -> Option<Cell> {
    sheet.binary_search_by(|e| e.0.cmp(key)).ok().map(|i| sheet[i].1)
}

pub fn find(key: &str) -> Option<(&'static str, Cell)> {
    seek(&ITEMS, key)
        .map(|r| (ITEMS_PNG, r))
        .or_else(|| seek(&WORLD, key).map(|r| (WORLD_PNG, r)))
        .or_else(|| seek(&HOUSE, key).map(|r| (HOUSE_PNG, r)))
}

pub fn size(key: &str) -> Vec2 {
    find(key).map_or(Vec2::ONE, |(_, r)| Vec2::new(r[2] as f32, r[3] as f32))
}

pub fn rect(key: &str) -> Option<Rect> {
    find(key).map(|(_, [x, y, w, h])| Rect::new(x as f32, y as f32, (x + w) as f32, (y + h) as f32))
}

pub fn picture(assets: &AssetServer, key: &str) -> ImageNode {
    match find(key) {
        Some((path, _)) => ImageNode { image: assets.load(path), rect: rect(key), ..default() },
        None => ImageNode::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_sorted_and_belong_to_one_sheet_only() {
        for sheet in [&ITEMS[..], &WORLD[..], &HOUSE[..]] {
            assert!(sheet.windows(2).all(|w| w[0].0 < w[1].0));
        }
        let all: Vec<&str> = ITEMS.iter().chain(&WORLD).chain(&HOUSE).map(|e| e.0).collect();
        assert_eq!(all.iter().collect::<std::collections::HashSet<_>>().len(), all.len());
    }

    #[test]
    fn every_cell_is_inside_its_sheet_and_has_paint() {
        for (path, sheet) in [(ITEMS_PNG, &ITEMS[..]), (WORLD_PNG, &WORLD[..]), (HOUSE_PNG, &HOUSE[..])] {
            assert!(crate::skins::exists_exact_case(path), "{path}");
            let bytes = std::fs::read(format!("{}/assets/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
            let img = Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::nearest(), bevy::asset::RenderAssetUsages::default()).unwrap();
            let (w, h, px) = (img.width(), img.height(), img.data.unwrap());
            for (key, [x, y, cw, ch]) in sheet {
                assert!(x + cw <= w && y + ch <= h, "{key}");
                assert!((*y..y + ch).any(|j| (*x..x + cw).any(|i| px[((j * w + i) * 4 + 3) as usize] > 0)), "{key} is empty");
            }
        }
    }

    #[test]
    fn an_unknown_key_has_no_picture() {
        assert!(find("nada").is_none() && rect("nada").is_none());
        assert_eq!(size("nada"), Vec2::ONE);
        assert_eq!(find("ui_coin").unwrap().0, WORLD_PNG);
    }
}
