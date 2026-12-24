use super::*;

pub(super) const MOB_DEATH_FRAME: f32 = 0.11;

pub(super) fn load_td_mob_anims(
    mut td: ResMut<TdTextures>,
    assets: Res<AssetServer>,
    layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    td.anims = crate::net::mob_anim::load_mob_anims(&assets, layouts);
}

pub(super) fn init_td_textures(atlas: Res<crate::slice::SlicedAtlas>, mut td: ResMut<TdTextures>) {
    if td.ready {
        return;
    }
    let g = |k: &str| atlas.items.get(k).cloned();
    let (Some(icon_part), Some(icon_bone)) = (g(atlas::ICON_METAL_PART), g(atlas::ICON_BONE)) else {
        return;
    };
    let Some(icon_gel) = g(atlas::ICON_SLIME_GEL) else {
        return;
    };
    td.icon_part = icon_part;
    td.icon_bone = icon_bone;
    td.icon_gel = icon_gel;
    td.ready = true;
    info!("mob textures ready");
}
