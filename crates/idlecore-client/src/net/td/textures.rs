use super::*;

pub(super) const MOB_DEATH_FRAME: f32 = 0.11;

pub(super) const MOB_ATLAS: [(&str, &str, &str, &str); 19] = [
    ("Slime", atlas::TD_SLIME, atlas::TD_SLIME_W0, atlas::TD_SLIME_W1),
    ("Blue Slime", atlas::TD_SLIME_BLUE, atlas::TD_SLIME_BLUE_W0, atlas::TD_SLIME_BLUE_W1),
    ("Pink Slime", atlas::TD_SLIME_PINK, atlas::TD_SLIME_PINK_W0, atlas::TD_SLIME_PINK_W1),
    ("Pupple Slime", atlas::TD_SLIME_PUPPLE, atlas::TD_SLIME_PUPPLE_W0, atlas::TD_SLIME_PUPPLE_W1),
    ("Black Slime", atlas::TD_SLIME_BLACK, atlas::TD_SLIME_BLACK_W0, atlas::TD_SLIME_BLACK_W1),
    ("Big Slime", atlas::TD_BIG_SLIME, atlas::TD_BIG_SLIME_W0, atlas::TD_BIG_SLIME_W1),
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
    let with_aspect = |key: &str, aspect: f32| g(key).map(|h| (h, aspect));
    let (Some(capital), Some(barricade), Some(arrow_tower), Some(ballista)) = (
        with_aspect(atlas::TD_CAPITAL, 128.0 / 112.0),
        with_aspect(atlas::TD_BARRICADE, 32.0 / 18.0),
        with_aspect(atlas::TD_ARROW_TOWER, 24.0 / 32.0),
        with_aspect(atlas::TD_BALLISTA, 1.0),
    ) else {
        return;
    };
    for (_, idle, w0, w1) in MOB_ATLAS {
        let (Some(_), Some(_), Some(_)) = (g(idle), g(w0), g(w1)) else {
            return;
        };
    }
    let (Some(icon_core), Some(icon_part), Some(icon_bone)) = (
        g(atlas::ICON_CAPITAL_CORE),
        g(atlas::ICON_METAL_PART),
        g(atlas::ICON_BONE),
    ) else {
        return;
    };
    let Some(icon_gel) = g(atlas::ICON_SLIME_GEL) else {
        return;
    };
    let (Some(icon_barricade), Some(icon_arrow), Some(icon_ballista)) = (
        g(atlas::ICON_BONE_BARRICADE),
        g(atlas::ICON_ARROW_TOWER),
        g(atlas::ICON_BALLISTA),
    ) else {
        return;
    };
    let (Some(wood_wall), Some(iron_wall), Some(lantern), Some(coconut)) = (
        with_aspect(atlas::TD_WOOD_WALL, 1.0),
        with_aspect(atlas::TD_IRON_WALL, 16.0 / 32.0),
        with_aspect(atlas::TD_LANTERN, 32.0 / 48.0),
        with_aspect(atlas::TD_COCONUT, 1.0),
    ) else {
        return;
    };
    let (Some(snowman), Some(spike), Some(web), Some(fire)) = (
        with_aspect(atlas::TD_SNOWMAN, 16.0 / 24.0),
        with_aspect(atlas::TD_TRAP, 16.0 / 32.0),
        with_aspect(atlas::TD_WEB, 1.0),
        with_aspect(atlas::TD_FIRE, 16.0 / 32.0),
    ) else {
        return;
    };
    let icon_wood_wall = g(atlas::ICON_WOOD_WALL).unwrap_or_default();
    let icon_iron_wall = g(atlas::ICON_IRON_WALL).unwrap_or_default();
    let icon_lantern = g(atlas::ICON_LANTERN).unwrap_or_default();
    let icon_coconut = g(atlas::ICON_COCONUT).unwrap_or_default();
    let icon_snowman = g(atlas::ICON_SNOWMAN).unwrap_or_default();
    let icon_spike = g(atlas::ICON_SPIKE_TRAP).unwrap_or_default();
    let icon_web = g(atlas::ICON_WEB_TRAP).unwrap_or_default();
    let icon_fire = g(atlas::ICON_FIRE_TRAP).unwrap_or_default();
    td.capital = capital;
    td.barricade = barricade;
    td.arrow_tower = arrow_tower;
    td.ballista = ballista;
    td.wood_wall = wood_wall;
    td.iron_wall = iron_wall;
    td.lantern = lantern;
    td.coconut = coconut;
    td.snowman = snowman;
    td.spike = spike;
    td.web = web;
    td.fire = fire;
    td.icon_core = icon_core;
    td.icon_part = icon_part;
    td.icon_bone = icon_bone;
    td.icon_gel = icon_gel;
    td.icon_barricade = icon_barricade;
    td.icon_arrow = icon_arrow;
    td.icon_ballista = icon_ballista;
    td.icon_wood_wall = icon_wood_wall;
    td.icon_iron_wall = icon_iron_wall;
    td.icon_lantern = icon_lantern;
    td.icon_coconut = icon_coconut;
    td.icon_snowman = icon_snowman;
    td.icon_spike = icon_spike;
    td.icon_web = icon_web;
    td.icon_fire = icon_fire;
    td.ready = true;
    info!("TD textures ready (Spec 023)");
}

pub(super) fn sync_path_slots(
    capitals: &[CapRow],
    paths: &mut crate::world_floor::RaidPathSlots,
) {
    let mut lane = std::collections::HashSet::new();
    let mut pad = std::collections::HashSet::new();
    for row in capitals.iter().filter(|c| !c.destroyed) {
        let pts: Vec<(f32, f32)> = row
            .path_hexes
            .iter()
            .map(|&hex_id| {
                let c = TileCoord::from_id(hex_id);
                let (x, y) = WorldGrid::tile_center_local(c.x, c.y);
                (x, y)
            })
            .collect();
        if pts.len() < 2 {
            continue;
        }
        let s = idlecore_core::slots::SLOT_SIZE;
        let half_lane = s * 1.2;
        let pad_r = s * 2.1;
        let path_tiles: Vec<TileCoord> = row
            .path_hexes
            .iter()
            .map(|&h| TileCoord::from_id(h))
            .collect();
        let qs = path_tiles.iter().map(|t| t.x);
        let rs = path_tiles.iter().map(|t| t.y);
        let (q0, q1) = (qs.clone().min().unwrap(), qs.max().unwrap());
        let (r0, r1) = (rs.clone().min().unwrap(), rs.max().unwrap());
        for q in q0 - 1..=q1 + 1 {
            for r in r0 - 1..=r1 + 1 {
                for gx in 0..4 {
                    for gy in 0..4 {
                        let key = (q * 4 + gx, r * 4 + gy);
                        let (x, y) = idlecore_core::slots::slot_center(q * 4 + gx, r * 4 + gy);
                        let mut best = f32::MAX;
                        for w in pts.windows(2) {
                            let (ax, ay) = w[0];
                            let (bx, by) = w[1];
                            let (vx, vy) = (bx - ax, by - ay);
                            let len2 = vx * vx + vy * vy;
                            let t = if len2 <= f32::EPSILON {
                                0.0
                            } else {
                                (((x - ax) * vx + (y - ay) * vy) / len2).clamp(0.0, 1.0)
                            };
                            let (dx, dy) = (x - (ax + t * vx), y - (ay + t * vy));
                            best = best.min((dx * dx + dy * dy).sqrt());
                        }
                        if best <= half_lane {
                            lane.insert(key);
                        }
                        let (px, py) = (pts[0].0 - x, pts[0].1 - y);
                        if (px * px + py * py).sqrt() <= pad_r + half_lane {
                            pad.insert(key);
                        }
                    }
                }
            }
        }
    }
    if lane != paths.lane {
        paths.lane = lane;
        paths.pad = pad;
        paths.dirty = true;
    }
}

pub(super) fn structure_sprite(td: &TdTextures, kind: &str) -> (Handle<Image>, f32, Color, f32) {
    match kind {
        cfg::ITEM_BONE_BARRICADE => (
            td.barricade.0.clone(),
            td.barricade.1,
            Color::srgb(0.8, 0.7, 0.5),
            2.2,
        ),
        cfg::ITEM_ARROW_TOWER => (
            td.arrow_tower.0.clone(),
            td.arrow_tower.1,
            Color::srgb(0.55, 0.8, 1.0),
            2.2,
        ),
        cfg::ITEM_STORAGE_CHEST => (
            td.barricade.0.clone(),
            td.barricade.1,
            Color::srgb(0.65, 0.45, 0.25),
            2.2,
        ),
        cfg::ITEM_WOOD_WALL => (td.wood_wall.0.clone(), td.wood_wall.1, Color::WHITE, 2.4),
        cfg::ITEM_IRON_WALL => (td.iron_wall.0.clone(), td.iron_wall.1, Color::WHITE, 2.4),
        cfg::ITEM_LANTERN_TOWER => (td.lantern.0.clone(), td.lantern.1, Color::WHITE, 3.0),
        cfg::ITEM_COCONUT_TOWER => (td.coconut.0.clone(), td.coconut.1, Color::WHITE, 3.2),
        cfg::ITEM_FROST_TOWER => (td.snowman.0.clone(), td.snowman.1, Color::WHITE, 2.0),
        cfg::ITEM_SPIKE_TRAP => (td.spike.0.clone(), td.spike.1, Color::WHITE, 1.3),
        cfg::ITEM_WEB_TRAP => (td.web.0.clone(), td.web.1, Color::WHITE, 1.1),
        cfg::ITEM_FIRE_TRAP => (td.fire.0.clone(), td.fire.1, Color::WHITE, 1.5),
        _ => (td.ballista.0.clone(), td.ballista.1, Color::srgb(0.7, 0.55, 1.0), 2.2),
    }
}
