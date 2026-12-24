use super::*;

pub(super) const MOB_DEATH_FRAME: f32 = 0.11;

pub(super) const MOB_ATLAS: [(&str, &str, &str, &str); 20] = [
    ("Slime", atlas::TD_SLIME, atlas::TD_SLIME_W0, atlas::TD_SLIME_W1),
    ("Blue Slime", atlas::TD_SLIME_BLUE, atlas::TD_SLIME_BLUE_W0, atlas::TD_SLIME_BLUE_W1),
    ("Pink Slime", atlas::TD_SLIME_PINK, atlas::TD_SLIME_PINK_W0, atlas::TD_SLIME_PINK_W1),
    ("Pupple Slime", atlas::TD_SLIME_PUPPLE, atlas::TD_SLIME_PUPPLE_W0, atlas::TD_SLIME_PUPPLE_W1),
    ("Black Slime", atlas::TD_SLIME_BLACK, atlas::TD_SLIME_BLACK_W0, atlas::TD_SLIME_BLACK_W1),
    ("Big Slime", atlas::TD_BIG_SLIME, atlas::TD_BIG_SLIME_W0, atlas::TD_BIG_SLIME_W1),
    ("Giant Slime", atlas::TD_BIG_SLIME, atlas::TD_BIG_SLIME_W0, atlas::TD_BIG_SLIME_W1),
    ("Spear Goblin", atlas::TD_GOBLIN_SPEAR, atlas::TD_GOBLIN_SPEAR_W0, atlas::TD_GOBLIN_SPEAR_W1),
    ("Archer Goblin", atlas::TD_GOBLIN_ARCHER, atlas::TD_GOBLIN_ARCHER_W0, atlas::TD_GOBLIN_ARCHER_W1),
    ("Bomb Goblin", atlas::TD_GOBLIN_BOMB, atlas::TD_GOBLIN_BOMB_W0, atlas::TD_GOBLIN_BOMB_W1),
    ("Myconid", atlas::TD_MYCONID, atlas::TD_MYCONID_W0, atlas::TD_MYCONID_W1),
    ("Myconid Blue", atlas::TD_MYCONID_BLUE, atlas::TD_MYCONID_BLUE_W0, atlas::TD_MYCONID_BLUE_W1),
    ("Myconid Pink", atlas::TD_MYCONID_PINK, atlas::TD_MYCONID_PINK_W0, atlas::TD_MYCONID_PINK_W1),
    ("Myconid Purple", atlas::TD_MYCONID_PURPLE, atlas::TD_MYCONID_PURPLE_W0, atlas::TD_MYCONID_PURPLE_W1),
    ("Myconid Red", atlas::TD_MYCONID_RED, atlas::TD_MYCONID_RED_W0, atlas::TD_MYCONID_RED_W1),
    ("Venom Bloom", atlas::TD_VENOM_BLOOM, atlas::TD_VENOM_BLOOM, atlas::TD_VENOM_BLOOM),
    ("Blue Sprout Slime", atlas::TD_BLUE_SPROUT, atlas::TD_BLUE_SPROUT_W0, atlas::TD_BLUE_SPROUT_W1),
    ("Pink Sprout Slime", atlas::TD_PINK_SPROUT, atlas::TD_PINK_SPROUT_W0, atlas::TD_PINK_SPROUT_W1),
    ("Purple Sprout Slime", atlas::TD_PURPLE_SPROUT, atlas::TD_PURPLE_SPROUT_W0, atlas::TD_PURPLE_SPROUT_W1),
    ("Spike", atlas::TD_SPIKE, atlas::TD_SPIKE_W0, atlas::TD_SPIKE_W1),
];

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
    for (_, idle, w0, w1) in MOB_ATLAS {
        let (Some(_), Some(_), Some(_)) = (g(idle), g(w0), g(w1)) else {
            return;
        };
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_roster_kind_has_a_sprite_map_entry() {
        let mut names: Vec<&str> = MOB_ATLAS.iter().map(|(name, ..)| *name).collect();
        names.sort_unstable();
        let mut roster: Vec<&str> = cfg::MOB_KINDS.iter().map(|k| k.name).collect();
        roster.sort_unstable();
        assert_eq!(names, roster);
    }
}
