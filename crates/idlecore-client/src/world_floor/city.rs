use super::*;

#[derive(Resource, Default)]
pub struct CityTextures {
    pub pavement: Handle<Image>,
    pub sidewalk: Handle<Image>,
    pub buildings: Vec<Handle<Image>>,
}

pub(super) fn make_solid_image(
    images: &mut Assets<Image>,
    size: u32,
    color: [u8; 3],
) -> Handle<Image> {
    let mut pixels = vec![0u8; (size * size * 4) as usize];
    for i in 0..(size * size) as usize {
        pixels[i * 4..i * 4 + 3].copy_from_slice(&color);
        pixels[i * 4 + 3] = 255;
    }
    images.add(Image::new(
        Extent3d { width: size, height: size, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ))
}

pub(super) fn city_kind_at(x: i32, y: i32) -> CityCellKind {
    let (lx, ly) = slot_center(x, y);
    let (gx, gy) = idlecore_core::grid::local_to_global(lx, ly);
    city_cell(gx, gy).kind
}

pub(super) fn city_block_at(x: i32, y: i32) -> (i64, i64) {
    let (lx, ly) = slot_center(x, y);
    let (gx, gy) = idlecore_core::grid::local_to_global(lx, ly);
    idlecore_core::world_detail::city_block_id(gx, gy)
}

pub(super) fn city_lot(sx: i32, sy: i32, lots: &mut HashMap<(i64, i64), crate::village::Lot>) -> (CityCellKind, crate::village::Lot) {
    let here = city_kind_at(sx, sy);
    if here == CityCellKind::Road {
        return (here, crate::village::Lot::Empty);
    }
    if lots.len() > 4096 {
        lots.clear();
    }
    let lot = *lots
        .entry(city_block_at(sx, sy))
        .or_insert_with(|| crate::village::lot_at((sx, sy), city_kind_at, city_block_at));
    (here, lot)
}

pub fn init_city_textures(mut images: ResMut<Assets<Image>>, mut city: ResMut<CityTextures>) {
    if !city.buildings.is_empty() {
        return;
    }
    city.pavement = make_solid_image(&mut images, 16, [170, 140, 102]);
    city.sidewalk = make_solid_image(&mut images, 16, [158, 150, 136]);
    city.buildings = vec![city.pavement.clone()];
}
