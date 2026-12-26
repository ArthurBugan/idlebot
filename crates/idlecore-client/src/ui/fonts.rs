use bevy::prelude::*;
use bevy::text::FontSource;

#[cfg(not(target_arch = "wasm32"))]
pub const FALLBACK_FILES: [&str; 7] = [
    "NotoSans-SemiBold.ttf",
    "NotoSansSymbols-SemiBold.ttf",
    "NotoSansSymbols2-Regular.ttf",
    "NotoSansMath-Regular.ttf",
    "NotoEmoji.ttf",
    "unifont.otf",
    "unifont_upper.otf",
];

#[derive(Resource, Default)]
pub struct Fallbacks(pub Vec<Handle<Font>>);

pub struct FontsPlugin;

impl Plugin for FontsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fallbacks>().add_systems(PreStartup, load_fallbacks).add_systems(PostUpdate, widen.before(bevy::ui::UiSystems::Content).before(bevy::text::Text2dUpdateSystems));
    }
}

fn load_fallbacks(mut fonts: ResMut<Assets<Font>>, mut fallbacks: ResMut<Fallbacks>) {
    fallbacks.0 = read_all(&crate::paths::assets()).into_iter().map(|bytes| fonts.add(Font::from_bytes(bytes))).collect();
}

#[cfg(not(target_arch = "wasm32"))]
fn read_all(assets: &str) -> Vec<Vec<u8>> {
    FALLBACK_FILES.iter().filter_map(|f| std::fs::read(std::path::Path::new(assets).join("fonts").join(f)).ok()).collect()
}

#[cfg(target_arch = "wasm32")]
fn read_all(_assets: &str) -> Vec<Vec<u8>> {
    Vec::new()
}

pub fn widened(source: &FontSource, fallbacks: &[Handle<Font>]) -> Option<FontSource> {
    if fallbacks.is_empty() {
        return None;
    }
    match source {
        FontSource::Handle(h) => Some(FontSource::List(std::iter::once(h.clone()).chain(fallbacks.iter().cloned()).map(FontSource::Handle).collect())),
        _ => None,
    }
}

fn widen(fallbacks: Res<Fallbacks>, mut texts: Query<&mut TextFont, Changed<TextFont>>) {
    for mut t in &mut texts {
        if let Some(wide) = widened(&t.font, &fallbacks.0) {
            t.bypass_change_detection().font = wide;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_font_gains_the_fallbacks_in_order() {
        let fonts = Assets::<Font>::default();
        let extra: Vec<Handle<Font>> = (0..2).map(|_| fonts.reserve_handle()).collect();
        let wide = widened(&FontSource::Handle(Handle::default()), &extra).unwrap();
        let FontSource::List(list) = &wide else { panic!() };
        assert_eq!(list.len(), 3);
        assert!(matches!(&list[0], FontSource::Handle(h) if *h == Handle::default()));
        assert!(widened(&wide, &extra).is_none());
        assert!(widened(&FontSource::Handle(Handle::default()), &[]).is_none());
    }

    #[test]
    fn every_fallback_file_ships_with_the_game() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fonts/");
        for f in FALLBACK_FILES {
            assert!(std::path::Path::new(&format!("{dir}{f}")).exists(), "{f}");
        }
    }
}
