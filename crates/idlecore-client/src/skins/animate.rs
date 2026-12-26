use super::*;

pub(super) fn load_wardrobe(asset_server: Res<AssetServer>, mut skins: ResMut<PlayerSkins>) {
    let cpu_only = |s: &mut bevy::image::ImageLoaderSettings| s.asset_usage = bevy::asset::RenderAssetUsages::MAIN_WORLD;
    skins.wardrobe = wardrobe_paths().into_iter().map(|p| (p.clone(), asset_server.load_builder().with_settings(cpu_only).load::<Image>(p))).collect();
    skins.selected = Some(CHARACTERS[0].to_string());
    skins.need_bake = true;
}

pub fn undressed<'a>(wanted: impl Iterator<Item = &'a str>, dressed: impl Fn(&str) -> bool) -> Option<&'static str> {
    let wanted: Vec<&str> = wanted.collect();
    CHARACTERS.iter().copied().find(|c| wanted.contains(c) && !dressed(c))
}

pub(super) fn dress_heroes(mut images: ResMut<Assets<Image>>, mut skins: ResMut<PlayerSkins>, remotes: Query<&RemoteSkin>, faces: Query<&portrait::HeroFace>) {
    if skins.characters.len() == CHARACTERS.len() {
        return;
    }
    let seen = remotes.iter().map(|r| r.character.as_str()).chain(faces.iter().filter_map(|f| f.0.as_deref()));
    let Some(name) = undressed(skins.selected.as_deref().into_iter().chain(seen), |c| skins.characters.contains_key(c)) else { return };
    if let Some(hero) = dress(&mut images, &skins.wardrobe, name, None) {
        info!("Hero dressed: {name}");
        skins.characters.insert(name.to_string(), hero);
    }
}

pub(super) fn apply_skin_to_sprite(
    mut skins: ResMut<PlayerSkins>,
    mut player_query: Query<(&mut Sprite, &mut Anchor), With<Player>>,
) {
    if !skins.need_bake {
        return;
    }
    let Some(name) = skins.selected.clone() else {
        return;
    };
    let Some(character) = skins.characters.get(&name) else {
        return;
    };
    let start = character.idle[3 * IDLE_FRAMES].clone();
    let Ok((mut sprite, mut anchor)) = player_query.single_mut() else {
        return;
    };
    sprite.image = start;
    sprite.flip_x = false;
    sprite.custom_size = Some(if skins.mount {
        mount_sprite_size()
    } else {
        Vec2::splat(TINY_FIGURE_HEIGHT)
    });
    *anchor = PLAYER_FOOT_ANCHOR;
    skins.anim_time = 0.0;
    skins.idle_frame = 0;
    skins.run_frame = 0;
    skins.walk_frame = 0;
    skins.attack = None;
    skins.attack_time = 0.0;
    skins.need_bake = false;
    skins.applied = true;
    info!("Skin applied to sprite: {name}");
}

pub(super) fn animate_player_sprite(
    time: Res<Time>,
    orientation: Res<PlayerOrientation>,
    fx: Res<crate::net::td::TdFx>,
    mut skins: ResMut<PlayerSkins>,
    mut player_query: Query<(&mut Sprite, &mut Transform, &mut Anchor, &ClientPlayer), With<Player>>,
    mut last_hurt: Local<f32>,
) {
    let Ok((mut sprite, mut transform, mut anchor, player)) = player_query.single_mut() else {
        return;
    };
    let skins: &mut PlayerSkins = &mut skins;
    if let Some(a) = take_pending_action() {
        if skins.attack.is_none() {
            skins.attack = Some(a);
            skins.attack_time = 0.0;
            skins.attack_span = 0.0;
        }
    }
    if fx.hurt_flash > *last_hurt + 0.2 && skins.attack.is_none() && skins.pose != Some(AttackAnim::Dead) {
        skins.attack = Some(AttackAnim::Hurt);
        skins.attack_time = 0.0;
        skins.attack_span = 0.0;
    }
    *last_hurt = fx.hurt_flash;
    if fx.hurt_flash > 0.0 {
        let k = (fx.hurt_flash / 0.45).clamp(0.0, 1.0);
        sprite.color = Color::srgb(1.0, 1.0 - 0.65 * k, 1.0 - 0.65 * k);
    } else {
        let glow = if player.empowered_until_ms > crate::time_ext::now_unix_ms() { Color::srgb(1.45, 1.25, 0.75) } else { Color::WHITE };
        if sprite.color != glow {
            sprite.color = glow;
        }
    }
    let d = direction_index(Facing::from_angle(orientation.facing_angle));
    let speed = if crate::mounts::sailing(player.owned_vehicle.as_ref()) { 0.0 } else { player.velocity.length() };

    let mounted = matches!(
        player.owned_vehicle,
        Some(idlecore_core::Vehicle::Bicycle)
    );
    if skins.mount != mounted {
        skins.mount = mounted;
        skins.anim_time = 0.0;
        skins.mount_time = 0.0;
        skins.mount_frame = 0;
        skins.mount_run_frame = 0;
        skins.idle_frame = 0;
        skins.run_frame = 0;
        skins.walk_frame = 0;
        sprite.custom_size = Some(if mounted {
            mount_sprite_size()
        } else {
            Vec2::splat(TINY_FIGURE_HEIGHT)
        });
    }

    let Some(name) = skins.selected.clone() else {
        return;
    };
    let armored = skins.armored.as_ref().filter(|a| a.name == name).map(|a| &a.character);
    let Some(character) = armored.or_else(|| skins.characters.get(&name)) else {
        return;
    };

    if skins.mount {
        let run_frames: &[Handle<Image>] =
            &character.horse_run[d * HORSE_RUN_FRAMES..(d + 1) * HORSE_RUN_FRAMES];
        let idle_frames: &[Handle<Image>] =
            &character.horse_idle[d * HORSE_IDLE_FRAMES..(d + 1) * HORSE_IDLE_FRAMES];
        if let Some(anim) = skins.attack {
            let t = skins.attack_time + time.delta_secs();
            if (t / anim.pace(skins.attack_span, anim.per_dir(character))) as usize >= anim.per_dir(character).max(1) {
                skins.attack = None;
                skins.attack_time = 0.0;
            } else {
                skins.attack_time = t;
            }
            let target = idle_frames[0].clone();
            if sprite.image != target {
                sprite.image = target;
            }
            transform.scale = Vec3::ONE;
            transform.rotation = Quat::IDENTITY;
            return;
        }
        if speed > MOVE_EPS {
            let mut t = skins.mount_time + time.delta_secs();
            while t >= HORSE_RUN_FRAME_TIME {
                t -= HORSE_RUN_FRAME_TIME;
                skins.mount_run_frame = (skins.mount_run_frame + 1) % HORSE_RUN_FRAMES;
            }
            skins.mount_time = t;
            let target = run_frames[skins.mount_run_frame].clone();
            if sprite.image != target {
                sprite.image = target;
            }
        } else {
            let mut t = skins.mount_time + time.delta_secs();
            while t >= HORSE_IDLE_FRAME_TIME {
                t -= HORSE_IDLE_FRAME_TIME;
                skins.mount_frame = (skins.mount_frame + 1) % HORSE_IDLE_FRAMES;
            }
            skins.mount_time = t;
            let target = idle_frames[skins.mount_frame].clone();
            if sprite.image != target {
                sprite.image = target;
            }
        }
        transform.scale = Vec3::ONE;
        transform.rotation = Quat::IDENTITY;
        return;
    }

    if player.swimming && skins.pose != Some(AttackAnim::Dead) {
        skins.attack = None;
        skins.attack_time = 0.0;
        (skins.swim_time, skins.swim_frame) = swim_step(skins.swim_time, skins.swim_frame, time.delta_secs(), speed);
        if let Some(h) = character.actions[SWIM_SHEET].get(d * SWIM_FRAMES + skins.swim_frame) {
            show_frame(&mut sprite, &mut anchor, h.clone(), false);
        }
        anchor.set_if_neq(SWIM_ANCHOR);
        transform.scale = Vec3::ONE;
        transform.rotation = Quat::IDENTITY;
        return;
    }

    let idle_frames: &[Handle<Image>] =
        &character.idle[d * IDLE_FRAMES..(d + 1) * IDLE_FRAMES];
    let walk_frames: &[Handle<Image>] =
        &character.walk[d * WALK_FRAMES..(d + 1) * WALK_FRAMES];
    let run_frames: &[Handle<Image>] =
        &character.run[d * RUN_FRAMES..(d + 1) * RUN_FRAMES];

    if let Some(anim) = skins.attack {
        let frames = anim.frames_of(character);
        let per_dir = frames.len() / DIRECTIONS;
        let t = skins.attack_time + time.delta_secs();
        let idx = (t / anim.pace(skins.attack_span, per_dir)) as usize;
        if per_dir == 0 || idx >= per_dir {
            skins.attack = None;
            skins.attack_time = 0.0;
        } else {
            let target = frames[d * per_dir + idx].clone();
            skins.attack_time = t;
            show_frame(&mut sprite, &mut anchor, target, anim.big());
            transform.scale = Vec3::ONE;
            transform.rotation = Quat::IDENTITY;
            return;
        }
    }

    if let Some(anim) = skins.pose.filter(|a| *a == AttackAnim::Dead || speed <= MOVE_EPS) {
        let frames = anim.frames_of(character);
        let per_dir = frames.len() / DIRECTIONS;
        if per_dir > 0 {
            skins.pose_time += time.delta_secs();
            let idx = (skins.pose_time / anim.frame_time()) as usize;
            let idx = if anim.loops() { idx % per_dir } else { idx.min(per_dir - 1) };
            let target = frames[d * per_dir + idx].clone();
            show_frame(&mut sprite, &mut anchor, target, anim.big());
            transform.scale = Vec3::ONE;
            transform.rotation = Quat::IDENTITY;
            return;
        }
    }
    if *anchor != PLAYER_FOOT_ANCHOR || sprite.custom_size != Some(Vec2::splat(TINY_FIGURE_HEIGHT)) {
        *anchor = PLAYER_FOOT_ANCHOR;
        sprite.custom_size = Some(Vec2::splat(TINY_FIGURE_HEIGHT));
    }

    if speed > MOVE_EPS {
        if speed > RUN_SPEED {
            skins.anim_time += time.delta_secs();
            while skins.anim_time >= SPRINT_FRAME_TIME {
                skins.anim_time -= SPRINT_FRAME_TIME;
                skins.run_frame = step_run_frame(skins.run_frame);
            }
            skins.idle_frame = 0;
            skins.walk_frame = 0;
            let frame = if speed > BASE_SPEED * 3.0 { 3 } else { skins.run_frame };
            let target = run_frames[frame].clone();
            if sprite.image != target {
                sprite.image = target;
            }
        } else {
            skins.anim_time += time.delta_secs();
            while skins.anim_time >= WALK_FRAME_TIME {
                skins.anim_time -= WALK_FRAME_TIME;
                skins.walk_frame = step_walk_frame(skins.walk_frame);
            }
            skins.idle_frame = 0;
            skins.run_frame = 0;
            let target = walk_frames[skins.walk_frame].clone();
            if sprite.image != target {
                sprite.image = target;
            }
        }
    } else {
        skins.anim_time += time.delta_secs();
        while skins.anim_time >= IDLE_FRAME_TIME {
            skins.anim_time -= IDLE_FRAME_TIME;
            skins.idle_frame = step_idle_frame(skins.idle_frame);
        }
        skins.run_frame = 0;
        skins.walk_frame = 0;
        let target = idle_frames[skins.idle_frame].clone();
        if sprite.image != target {
            sprite.image = target;
        }
        skins.breath_time = (skins.breath_time + time.delta_secs()) % BREATH_PERIOD;
        let b = (skins.breath_time / BREATH_PERIOD * TAU).sin();
        transform.scale = Vec3::new(1.0 - BREATH_AMP * 0.5 * b, 1.0 + BREATH_AMP * b, 1.0);
        transform.rotation = Quat::IDENTITY;
        return;
    }
    transform.scale = Vec3::ONE;
    transform.rotation = Quat::IDENTITY;
}

pub(super) fn show_frame(sprite: &mut Sprite, anchor: &mut Anchor, image: Handle<Image>, big: bool) {
    if sprite.image != image {
        sprite.image = image;
    }
    let (size, want) = if big {
        (Vec2::splat(TINY_FIGURE_HEIGHT * BIG_FRAME as f32 / FRAME_H as f32), BIG_FOOT_ANCHOR)
    } else {
        (Vec2::splat(TINY_FIGURE_HEIGHT), PLAYER_FOOT_ANCHOR)
    };
    if sprite.custom_size != Some(size) {
        sprite.custom_size = Some(size);
    }
    if *anchor != want {
        *anchor = want;
    }
}

pub fn set_pose(skins: &mut PlayerSkins, pose: Option<AttackAnim>) {
    if skins.pose != pose {
        skins.pose = pose;
        skins.pose_time = 0.0;
    }
}

pub(crate) fn set_skin_by_name(skins: &mut PlayerSkins, name: &str) -> bool {
    if !CHARACTERS.contains(&name) {
        return false;
    }
    if skins.selected.as_deref() != Some(name) {
        skins.selected = Some(name.to_string());
        skins.need_bake = true;
        skins.applied = false;
        return true;
    }
    if !skins.applied {
        skins.need_bake = true;
    }
    false
}

pub fn swing_frame_time(span: f32, frames: usize) -> f32 {
    if span > 0.0 && frames > 0 { span / frames as f32 } else { ATTACK_FRAME_TIME }
}

pub fn start_swing(skins: &mut PlayerSkins, anim: AttackAnim, secs: f32) {
    skins.attack = None;
    start_attack(skins, anim);
    skins.attack_span = secs;
}

pub fn start_attack(skins: &mut PlayerSkins, anim: AttackAnim) {
    if skins.attack != Some(anim) || skins.attack_time != 0.0 {
        skins.attack = Some(anim);
        skins.attack_time = 0.0;
        skins.attack_span = 0.0;
        skins.lunge_pending = true;
    }
}

pub const LUNGE_IMPULSE: f32 = 6.0;

pub fn consume_lunge(skins: &mut PlayerSkins) -> bool {
    if skins.lunge_pending {
        skins.lunge_pending = false;
        return true;
    }
    false
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Facing {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

impl Facing {
    pub(super) fn from_angle(angle: f32) -> Self {
        let a = angle.rem_euclid(TAU);
        let octant = ((a + std::f32::consts::FRAC_PI_8) / std::f32::consts::FRAC_PI_4) as usize % 8;
        [Facing::East, Facing::NorthEast, Facing::North, Facing::NorthWest,
         Facing::West, Facing::SouthWest, Facing::South, Facing::SouthEast][octant]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, PI};

    #[test]
    fn facing_from_angle_maps_eight_ways() {
        assert_eq!(Facing::from_angle(0.0), Facing::East);
        assert_eq!(Facing::from_angle(FRAC_PI_8 + 0.01), Facing::NorthEast);
        assert_eq!(Facing::from_angle(FRAC_PI_2), Facing::North);
        assert_eq!(Facing::from_angle(3.0 * FRAC_PI_8 + 0.01), Facing::North);
        assert_eq!(Facing::from_angle(5.0 * FRAC_PI_8 + 0.01), Facing::NorthWest);
        assert_eq!(Facing::from_angle(7.0 * FRAC_PI_8 + 0.01), Facing::West);
        assert_eq!(Facing::from_angle(PI), Facing::West);
        assert_eq!(Facing::from_angle(-PI + 0.01), Facing::West);
        assert_eq!(Facing::from_angle(9.0 * FRAC_PI_8 + 0.01), Facing::SouthWest);
        assert_eq!(Facing::from_angle(13.0 * FRAC_PI_8 - 0.01), Facing::South);
        assert_eq!(Facing::from_angle(-FRAC_PI_2), Facing::South);
        assert_eq!(Facing::from_angle(15.0 * FRAC_PI_8 - 0.01), Facing::SouthEast);
        assert_eq!(Facing::from_angle(-FRAC_PI_4), Facing::SouthEast);
        assert_eq!(Facing::from_angle(-FRAC_PI_8), Facing::East);
        assert_eq!(Facing::from_angle(TAU - 0.1), Facing::East);
        assert_eq!(Facing::from_angle(-TAU), Facing::East);
    }

    #[test]
    fn direction_index_matches_sheet_numbering() {
        assert_eq!(direction_index(Facing::NorthWest), 0);
        assert_eq!(direction_index(Facing::West), 1);
        assert_eq!(direction_index(Facing::SouthWest), 2);
        assert_eq!(direction_index(Facing::South), 3);
        assert_eq!(direction_index(Facing::SouthEast), 4);
        assert_eq!(direction_index(Facing::East), 5);
        assert_eq!(direction_index(Facing::NorthEast), 6);
        assert_eq!(direction_index(Facing::North), 7);
    }

    #[test]
    fn frame_steps_wrap_at_six() {
        assert_eq!((step_run_frame(0), step_run_frame(5)), (1, 0));
        assert_eq!((step_walk_frame(0), step_walk_frame(5)), (1, 0));
        assert_eq!((step_idle_frame(0), step_idle_frame(5)), (1, 0));
    }

    #[test]
    fn mount_frame_keeps_the_pixel_scale_of_the_character() {
        let size = mount_sprite_size();
        assert_eq!(size.x, TINY_FIGURE_HEIGHT * 1.5);
        assert_eq!(size.y, TINY_FIGURE_HEIGHT * 1.5);
    }
}

#[cfg(test)]
mod wardrobe_tests {
    use super::*;

    #[test]
    fn heroes_are_dressed_one_by_one_and_only_when_someone_wears_them() {
        let (first, last) = (CHARACTERS[0], CHARACTERS[CHARACTERS.len() - 1]);
        assert_eq!(undressed([].into_iter(), |_| false), None);
        assert_eq!(undressed([last, first, last].into_iter(), |_| false), Some(first));
        assert_eq!(undressed([last, first].into_iter(), |c| c == first), Some(last));
        assert_eq!(undressed([first, "ninguem"].into_iter(), |c| c == first), None);
    }
}
