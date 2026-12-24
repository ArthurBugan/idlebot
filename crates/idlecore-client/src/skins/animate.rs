use super::*;

pub(super) fn setup_skins(
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
    mut skins: ResMut<PlayerSkins>,
    mut sources: Local<Option<Vec<Handle<Image>>>>,
) {
    if !skins.characters.is_empty() {
        return;
    }
    let handles: Vec<Handle<Image>> = if let Some(h) = sources.as_ref() {
        h.clone()
    } else {
        let h: Vec<Handle<Image>> = CHARACTERS
            .iter()
            .flat_map(|name| {
                sheet_paths(name).into_iter().chain(action_paths(name)).map(|p| asset_server.load::<Image>(&p)).collect::<Vec<_>>()
            })
            .collect();
        *sources = Some(h.clone());
        h
    };
    if handles.iter().any(|h| images.get(h).is_none()) {
        return;
    }
    let mut map = HashMap::new();
    for (i, name) in CHARACTERS.iter().enumerate() {
        let h: &Vec<Handle<Image>> = &handles;
        let base = i * SHEETS_PER_CHARACTER;
        let sheet = |idx: usize| -> (u32, u32, Vec<u8>) {
            let img = images.get(&h[base + idx]).expect(
                "attack sheet loaded",
            );
            (
                img.width(),
                img.height(),
                img.data.as_deref().unwrap_or(&[]).to_vec(),
            )
        };
        let (iw, ih, idle_data) = sheet(0);
        let (ww, wh, walk_data) = sheet(1);
        let (rw, rh, run_data) = sheet(2);
        let (sw, sh, sword_data) = sheet(3);
        let (bw, bh, bow_data) = sheet(4);
        let (xw, xh, axe_data) = sheet(5);
        let (kw, kh, sickle_data) = sheet(6);
        let (pw, ph, pickaxe_data) = sheet(7);
        let (ow, oh, hoe_data) = sheet(8);
        let (vw, vh, shovel_data) = sheet(9);
        let (fw, fh, fists_data) = sheet(10);
        let (hiw, hih, horse_idle_data) = sheet(11);
        let (hrw, hrh, horse_run_data) = sheet(12);
        let action_data: Vec<(u32, u32, Vec<u8>)> = (0..ACTION_SHEETS).map(|k| sheet(13 + k)).collect();
        let character = IsoCharacter {
            name: name.to_string(),
            idle: build_action_frames(&mut images, &idle_data, iw, ih, iw / FRAME_W),
            walk: build_action_frames(&mut images, &walk_data, ww, wh, ww / FRAME_W),
            run: build_action_frames(&mut images, &run_data, rw, rh, rw / FRAME_W),
            sword: build_action_frames(&mut images, &sword_data, sw, sh, sw / FRAME_W),
            bow: build_action_frames(&mut images, &bow_data, bw, bh, bw / FRAME_W),
            axe: build_action_frames(&mut images, &axe_data, xw, xh, xw / FRAME_W),
            sickle: build_action_frames(&mut images, &sickle_data, kw, kh, kw / FRAME_W),
            pickaxe: build_action_frames(&mut images, &pickaxe_data, pw, ph, pw / FRAME_W),
            hoe: build_action_frames(&mut images, &hoe_data, ow, oh, ow / FRAME_W),
            shovel: build_action_frames(&mut images, &shovel_data, vw, vh, vw / FRAME_W),
            fists: build_action_frames(&mut images, &fists_data, fw, fh, fw / FRAME_W),
            horse_idle: build_horse_idle_frames(&mut images, &horse_idle_data, hiw, hih),
            horse_run: build_horse_run_frames(&mut images, &horse_run_data, hrw, hrh),
            actions: std::array::from_fn(|k| {
                let (w, h, data) = &action_data[k];
                let fw = if matches!(k, 1 | 6 | 7 | 8 | 9) { BIG_FRAME } else { FRAME_W };
                build_action_frames_at(&mut images, data, *w, *h, fw, fw, *w / fw)
            }),
        };
        map.insert(name.to_string(), character);
    }
    skins.characters = map;
    skins.selected = Some(CHARACTERS[0].to_string());
    skins.need_bake = true;
    info!("Pre-made skins sliced for {CHARACTERS:?}");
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
        let run_frames: Vec<Handle<Image>> =
            character.horse_run[d * HORSE_RUN_FRAMES..(d + 1) * HORSE_RUN_FRAMES].to_vec();
        let idle_frames: Vec<Handle<Image>> =
            character.horse_idle[d * HORSE_IDLE_FRAMES..(d + 1) * HORSE_IDLE_FRAMES].to_vec();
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

    let idle_frames: Vec<Handle<Image>> =
        character.idle[d * IDLE_FRAMES..(d + 1) * IDLE_FRAMES].to_vec();
    let walk_frames: Vec<Handle<Image>> =
        character.walk[d * WALK_FRAMES..(d + 1) * WALK_FRAMES].to_vec();
    let run_frames: Vec<Handle<Image>> =
        character.run[d * RUN_FRAMES..(d + 1) * RUN_FRAMES].to_vec();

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

pub(crate) fn cycle_skin_dir(skins: &mut PlayerSkins, dir: i32) -> Option<String> {    let cur = skins
        .selected
        .as_deref()
        .and_then(|n| CHARACTERS.iter().position(|c| c == &n));
    let idx = match cur {
        Some(i) => (i as i32 + dir).rem_euclid(CHARACTERS.len() as i32) as usize,
        None => 0,
    };
    let name = CHARACTERS[idx].to_string();
    if skins.selected.as_deref() != Some(name.as_str()) {
        skins.selected = Some(name.clone());
        skins.need_bake = true;
        skins.applied = false;
    }
    Some(name)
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

    fn synthetic_sheet(cols: u32) -> (Vec<u8>, u32, u32) {
        let w = cols * FRAME_W;
        let h = 3 * FRAME_H;
        let mut data = vec![0u8; (w * h * 4) as usize];
        for row in 0..3u32 {
            for col in 0..cols {
                let tag = (row * 100 + col) as u8;
                for fy in 0..FRAME_H {
                    for fx in 0..FRAME_W {
                        let sx = col * FRAME_W + fx;
                        let sy = row * FRAME_H + fy;
                        let i = ((sy * w + sx) * 4) as usize;
                        data[i] = tag;
                        data[i + 1] = tag;
                        data[i + 2] = tag;
                        data[i + 3] = 255;
                    }
                }
            }
        }
        (data, w, h)
    }

    fn tag_of(f: &Frame) -> u8 {
        for y in 0..FRAME_H as usize {
            for x in 0..FRAME_W as usize {
                if let Some(c) = f[y][x] {
                    return c[0];
                }
            }
        }
        0
    }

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
    fn run_frame_wraps_at_eight() {
        assert_eq!(step_run_frame(0), 1);
        assert_eq!(step_run_frame(7), 0);
    }

    #[test]
    fn movement_locks_while_a_swing_plays() {
        let mut skins = PlayerSkins::default();
        assert!(!movement_locked(&skins));
        skins.attack = Some(AttackAnim::Sword);
        assert!(movement_locked(&skins));
        skins.attack = None;
        assert!(!movement_locked(&skins));
    }

    #[test]
    fn mount_frame_is_taller_not_wider_than_the_character() {
        let size = mount_sprite_size();
        assert_eq!(size.x, TINY_FIGURE_HEIGHT);
        assert_eq!(size.y, TINY_FIGURE_HEIGHT * 1.5);
    }

    #[test]
    fn idle_frame_wraps_at_four() {
        assert_eq!(step_idle_frame(0), 1);
        assert_eq!(step_idle_frame(3), 0);
    }

    #[test]
    fn slice_reads_the_right_row_and_column() {
        let (data, w, h) = synthetic_sheet(4);
        let f = slice_frame(&data, w, h, 3, ROW_SIDE, false);
        assert_eq!(tag_of(&f), 203);
        let f = slice_frame(&data, w, h, 0, ROW_DOWN, false);
        assert_eq!(tag_of(&f), 0);
    }

    #[test]
    fn slice_mirrors_horizontally() {
        let (data, w, h) = synthetic_sheet(4);
        let mut tag_left = vec![0u8; (FRAME_W * FRAME_H * 4) as usize];
        for y in 0..FRAME_H as usize {
            for x in 0..(FRAME_W as usize / 2) {
                let i = (y * FRAME_W as usize + x) * 4;
                tag_left[i] = 90;
                tag_left[i + 1] = 90;
                tag_left[i + 2] = 90;
                tag_left[i + 3] = 255;
            }
        }
        let plain = slice_frame(&tag_left, FRAME_W, FRAME_H, 0, 0, false);
        let mir = slice_frame(&tag_left, FRAME_W, FRAME_H, 0, 0, true);
        assert!(plain[0][0].is_some());
        assert!(plain[0][FRAME_W as usize - 1].is_none());
        assert!(mir[0][0].is_none());
        assert!(mir[0][FRAME_W as usize - 1].is_some());
    }

    #[test]
    fn direction_picks_the_correct_view_row() {
        let (data, w, h) = synthetic_sheet(6);
        let e = slice_frame(&data, w, h, 0, ROW_SIDE, false);
        let w_ = slice_frame(&data, w, h, 0, ROW_SIDE, true);
        for y in 0..FRAME_H as usize {
            for x in 0..FRAME_W as usize {
                assert_eq!(e[y][x], w_[y][FRAME_W as usize - 1 - x]);
            }
        }
    }
}
