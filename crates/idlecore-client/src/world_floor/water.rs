use super::*;

#[derive(Resource, Default)]
pub struct WaterTextures {
    pub by_class: HashMap<WaterClass, [f32; 3]>,
    pub white: Option<Handle<Image>>,
}

pub(super) fn water_color(class: WaterClass) -> [f32; 3] {
    match class {
        WaterClass::Ocean => [0.09, 0.22, 0.42],
        WaterClass::Sea => [0.14, 0.32, 0.55],
        WaterClass::Lake => [0.18, 0.42, 0.63],
        WaterClass::River => [0.16, 0.38, 0.61],
        WaterClass::Wetland => [0.2, 0.44, 0.58],
        WaterClass::Coast => [0.22, 0.5, 0.75],
        WaterClass::None => [0.15, 0.36, 0.58],
    }
}

pub fn init_water_textures(
    mut water: ResMut<WaterTextures>,
    mut images: ResMut<Assets<Image>>,
) {
    if water.white.is_some() {
        return;
    }
    let tile = images.add(crate::ground_art::water_image());
    for class in [
        WaterClass::Ocean,
        WaterClass::Sea,
        WaterClass::Coast,
        WaterClass::Lake,
        WaterClass::River,
        WaterClass::Wetland,
    ] {
        water.by_class.insert(class, water_color(class));
    }
    water.white = Some(tile);
}

pub fn animate_water(
    time: Res<Time>,
    water: Res<WaterTextures>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<u32>,
) {
    let Some(handle) = water.white.as_ref() else { return };
    let frame = (time.elapsed_secs() / 0.3) as u32 % crate::ground_art::WATER_FRAMES;
    if frame == *last {
        return;
    }
    *last = frame;
    if let Some(mut image) = images.get_mut(handle) {
        image.data = Some(crate::ground_art::water_pixels(frame));
    }
}
