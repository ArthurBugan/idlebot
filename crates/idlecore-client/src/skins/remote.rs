use super::*;

#[derive(Component)]
pub struct RemoteSkin {
    pub character: String,
    pub facing: f32,
    pub frame: usize,
    pub time: f32,
    pub last: Vec2,
    pub moving: f32,
    pub applied: bool,
    pub look: u32,
    pub attack: Option<(AttackAnim, f32)>,
    pub attack_mark: u64,
    pub attack_span: f32,
    pub aim: f32,
    pub dead: bool,
    pub mount: Option<idlecore_core::Vehicle>,
    pub fishing: bool,
}

pub fn shows_fishing(fishing: bool, moving: f32, attacking: bool, mounted: bool) -> bool {
    fishing && moving <= 0.0 && !attacking && !mounted
}

impl RemoteSkin {
    pub fn for_player(address: &str, avatar: &str) -> Self {
        let character = idlecore_core::social::hero_of(address, avatar).to_string();
        Self { character, facing: -std::f32::consts::FRAC_PI_2, frame: 0, time: 0.0, last: Vec2::NAN, moving: 0.0, applied: false, look: 0, attack: None, attack_mark: 0, attack_span: 0.0, aim: 0.0, dead: false, mount: None, fishing: false }
    }
}

pub fn dressed<'a>(skins: &'a PlayerSkins, rs: &RemoteSkin, bare: &'a IsoCharacter) -> &'a IsoCharacter {
    if rs.look == 0 {
        return bare;
    }
    skins.remote_armored.get(&(rs.character.clone(), rs.look)).map_or(bare, |a| &a.character)
}

pub fn animate_remote_skins(
    time: Res<Time>,
    skins: Res<PlayerSkins>,
    mut q: Query<(&mut Transform, &mut Sprite, &mut Anchor, &mut RemoteSkin)>,
) {
    let dt = time.delta_secs();
    for (mut t, mut sprite, mut anchor, mut rs) in &mut q {
        let Some(bare) = skins.characters.get(&rs.character) else { continue };
        let ch = dressed(&skins, &rs, bare);
        if !rs.applied {
            sprite.custom_size = Some(if rs.mount == Some(idlecore_core::Vehicle::Bicycle) { mount_sprite_size() } else { Vec2::splat(TINY_FIGURE_HEIGHT) });
            sprite.color = Color::WHITE;
            *anchor = PLAYER_FOOT_ANCHOR;
            rs.applied = true;
        }
        let pos = t.translation.truncate();
        let step = if rs.last.is_nan() { Vec2::ZERO } else { pos - rs.last };
        rs.last = pos;
        if step.length() > 0.001 && step.length() < 40.0 {
            if step.length() > 0.05 {
                rs.facing = step.y.atan2(step.x);
            }
            rs.moving = 0.15;
        } else {
            rs.moving = (rs.moving - dt).max(0.0);
        }
        if rs.attack.is_some() {
            rs.facing = rs.aim;
        }
        let d = direction_index(Facing::from_angle(rs.facing));
        let dead_tint = Color::srgba(0.8, 0.8, 0.85, 0.85);
        if rs.dead {
            let frames = AttackAnim::Dead.frames_of(ch);
            let per_dir = frames.len() / DIRECTIONS;
            if per_dir > 0 {
                let h = &frames[d * per_dir + per_dir - 1];
                if sprite.image != *h {
                    sprite.image = h.clone();
                }
            } else {
                t.rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
            }
            if sprite.color != dead_tint {
                sprite.color = dead_tint;
            }
            continue;
        }
        if sprite.color == dead_tint {
            sprite.color = Color::WHITE;
            t.rotation = Quat::IDENTITY;
        }
        if crate::mounts::swims(rs.mount.as_ref(), pos) {
            rs.attack = None;
            let speed = if rs.moving > 0.0 { BASE_SPEED * idlecore_core::mounts::SWIM_SPEED } else { 0.0 };
            (rs.time, rs.frame) = swim_step(rs.time, rs.frame, dt, speed);
            if let Some(h) = ch.actions[SWIM_SHEET].get(d * SWIM_FRAMES + rs.frame) {
                if sprite.image != *h {
                    sprite.image = h.clone();
                }
            }
            anchor.set_if_neq(SWIM_ANCHOR);
            continue;
        }
        if let Some((anim, at)) = rs.attack {
            let frames = anim.frames_of(ch);
            let per_dir = frames.len() / DIRECTIONS;
            let at = at + dt;
            let idx = (at / swing_frame_time(rs.attack_span, per_dir)) as usize;
            if per_dir == 0 || idx >= per_dir {
                rs.attack = None;
            } else {
                rs.attack = Some((anim, at));
                if let Some(h) = frames.get(d * per_dir + idx) {
                    show_frame(&mut sprite, &mut anchor, h.clone(), anim.big());
                }
                continue;
            }
        }
        if shows_fishing(rs.fishing, rs.moving, rs.attack.is_some(), rs.mount.is_some()) {
            let frames = AttackAnim::FishWait.frames_of(ch);
            let per_dir = frames.len() / DIRECTIONS;
            if per_dir > 0 {
                rs.time += dt;
                if rs.time >= AttackAnim::FishWait.frame_time() {
                    rs.time = 0.0;
                    rs.frame = (rs.frame + 1) % per_dir;
                }
                if let Some(h) = frames.get(d * per_dir + rs.frame % per_dir) {
                    show_frame(&mut sprite, &mut anchor, h.clone(), AttackAnim::FishWait.big());
                }
                continue;
            }
        }
        let size = if rs.mount == Some(idlecore_core::Vehicle::Bicycle) { mount_sprite_size() } else { Vec2::splat(TINY_FIGURE_HEIGHT) };
        if sprite.custom_size != Some(size) {
            sprite.custom_size = Some(size);
        }
        anchor.set_if_neq(PLAYER_FOOT_ANCHOR);
        if crate::mounts::sailing(rs.mount.as_ref()) {
            rs.moving = 0.0;
        }
        rs.time += dt;
        let (frames, count, ft) = if rs.mount == Some(idlecore_core::Vehicle::Bicycle) {
            if rs.moving > 0.0 { (&ch.horse_run, HORSE_RUN_FRAMES, HORSE_RUN_FRAME_TIME) } else { (&ch.horse_idle, HORSE_IDLE_FRAMES, HORSE_IDLE_FRAME_TIME) }
        } else if rs.moving > 0.0 {
            (&ch.walk, WALK_FRAMES, WALK_FRAME_TIME)
        } else {
            (&ch.idle, IDLE_FRAMES, IDLE_FRAME_TIME)
        };
        if rs.time >= ft {
            rs.time = 0.0;
            rs.frame = (rs.frame + 1) % count;
        }
        let f = rs.frame % count;
        if let Some(h) = frames.get(d * count + f) {
            if sprite.image != *h {
                sprite.image = h.clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn someone_with_a_line_in_the_water_shows_the_rod_while_standing() {
        assert!(shows_fishing(true, 0.0, false, false));
        assert!(!shows_fishing(true, 0.1, false, false));
        assert!(!shows_fishing(true, 0.0, true, false));
        assert!(!shows_fishing(true, 0.0, false, true));
        assert!(!shows_fishing(false, 0.0, false, false));
    }
}
