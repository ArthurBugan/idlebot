use super::*;
use idlecore_core::combat_event::{detail_actor, detail_body, detail_damage, detail_is_crit, CE_MOB_FELL, CE_MOB_WIND, CE_PLAYER_HIT, CE_PLAYER_HURT, CE_SHOVE};

pub(super) fn glide_td_markers(time: Res<Time>, mut markers: Query<(&mut Transform, &mut TdMove)>) {
    let dt = time.delta_secs();
    for (mut transform, interp) in &mut markers {
        let (tx, ty) = (interp.target.x, interp.target.y);
        let (mx, my) = (transform.translation.x, transform.translation.y);
        let (dx, dy) = (tx - mx, ty - my);
        let dist = (dx * dx + dy * dy).sqrt();
        if dist <= 0.001 {
            continue;
        }
        let step = (interp.speed * dt).min(dist);
        if step <= 0.0 {
            continue;
        }
        transform.translation.x += dx / dist * step;
        transform.translation.y += dy / dist * step;
    }
}

pub fn mob_beat_telegraph(mut fx: ResMut<TdFx>) {
    let guard = match TD_SNAPSHOT.lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    let Some(snap) = guard.as_ref() else { return };
    for m in snap.mobs.iter().filter(|m| m.ai_state == idlecore_core::action_combat::AI_WINDUP) {
        let left = m.state_until_ms.saturating_sub(crate::time_ext::now_unix_ms());
        if left > 0 {
            fx.winding.insert(m.mob_id, left as f32 / 1000.0);
        }
    }
}

pub(super) fn mob_spawn_pop(
    time: Res<Time>,
    mut commands: Commands,
    mut pops: Query<(Entity, &mut TdSpawnPop, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (ent, mut pop, mut xf) in &mut pops {
        pop.left -= dt;
        if pop.left <= 0.0 {
            xf.scale = Vec3::ONE;
            commands.entity(ent).remove::<TdSpawnPop>();
            continue;
        }
        let k = (pop.left / 0.3).clamp(0.0, 1.0);
        xf.scale = Vec3::splat(1.0 + 0.3 * k);
    }
}

pub(super) fn mob_fade_tick(
    time: Res<Time>,
    mut commands: Commands,
    mut fades: Query<(Entity, &mut Sprite, &mut TdMobFade)>,
) {
    let dt = time.delta_secs();
    for (ent, mut sprite, mut fade) in &mut fades {
        fade.secs -= dt;
        if fade.secs <= 0.0 {
            commands.entity(ent).despawn();
            continue;
        }
        if let Some((clip, row)) = &fade.clip {
            let elapsed = fade.total - fade.secs;
            let col = (elapsed / MOB_DEATH_FRAME) as usize;
            if let Some(atlas) = sprite.texture_atlas.as_mut() {
                atlas.index = clip.index(col.min(clip.cols - 1), *row);
            }
            sprite.color.set_alpha((fade.secs / 0.35).clamp(0.0, 1.0));
            continue;
        }
        let k = (fade.secs / fade.total).clamp(0.0, 1.0);
        if let Some(size) = sprite.custom_size {
            sprite.custom_size = Some(size * (0.4 + 0.6 * k));
        }
        sprite.color.set_alpha(k);
    }
}

pub(super) fn animate_mobs(
    time: Res<Time>,
    td_tex: Res<TdTextures>,
    mut tracker: ResMut<TdTracker>,
    fx: Res<TdFx>,
    mut mobs: Query<(&mut TdMobAnim, &TdMove, &mut Sprite, &mut Transform), With<TdMobMarker>>,
) {
    let dt = time.delta_secs();
    tracker.flash.retain(|_, left| {
        *left -= dt;
        *left > 0.0
    });
    let aims: HashMap<u64, Vec2> = roamer_telegraphs().into_iter().map(|t| (t.mob_id, t.aim)).collect();
    let states = roamer_states();
    let faces = roamer_faces();
    let wall = time.elapsed_secs();
    for (mut anim, mv, mut sprite, mut xf) in &mut mobs {
        let Some(set) = td_tex.anims.get(&anim.kind) else { continue };
        let here = Vec2::new(xf.translation.x, xf.translation.y);
        let to_target = mv.target - here;
        if to_target.length() > 0.05 {
            anim.walk_hold = 0.2;
        } else {
            anim.walk_hold = (anim.walk_hold - dt).max(0.0);
        }
        let moving = anim.walk_hold > 0.0;
        let winding = fx.winding.get(&anim.mob_id).copied();
        let flash_on = tracker.flash.get(&anim.mob_id).copied();

        if let Some(aim) = aims.get(&anim.mob_id) {
            let d = *aim - here;
            if d.length() > 0.05 {
                anim.row = crate::net::mob_anim::facing_row(d);
            }
        } else if let Some(at) = faces.get(&anim.mob_id) {
            anim.row = crate::net::mob_anim::facing_row(*at - here);
        } else if to_target.length() > 0.12 {
            anim.row = crate::net::mob_anim::facing_row(to_target);
        }
        if anim.was_winding && winding.is_none() {
            anim.strike_left = 0.3;
            anim.t = 0.0;
        }
        anim.was_winding = winding.is_some();
        anim.t += dt;
        anim.strike_left = (anim.strike_left - dt).max(0.0);

        let ai = states.get(&anim.mob_id).copied().unwrap_or(0);
        let staggered = ai == idlecore_core::action_combat::AI_STAGGER;
        let vulnerable = ai == idlecore_core::action_combat::AI_RECOVER;
        let (clip, col) = if staggered && flash_on.is_none() {
            let c = &set.hurt;
            (c, c.cols.saturating_sub(1))
        } else if let Some(left) = flash_on {
            let c = &set.hurt;
            let k = 1.0 - (left / 0.25).clamp(0.0, 1.0);
            (c, (k * c.cols as f32) as usize)
        } else if anim.strike_left > 0.0 {
            let c = &set.attack;
            let span = c.cols.saturating_sub(set.strike_col).max(1);
            let k = 1.0 - anim.strike_left / 0.3;
            (c, set.strike_col + (k * span as f32) as usize)
        } else if winding.is_some() {
            let c = &set.attack;
            let hold = set.strike_col.max(1);
            (c, ((anim.t / 0.12) as usize) % hold)
        } else if moving {
            let c = &set.walk;
            let frame = if ai == idlecore_core::action_combat::AI_IDLE { 0.16 } else { 0.1 };
            (c, ((anim.t / frame) as usize) % c.cols)
        } else {
            let c = &set.idle;
            (c, ((anim.t / 0.16) as usize) % c.cols)
        };
        if sprite.image.id() != clip.image.id() {
            sprite.image = clip.image.clone();
        }
        let index = clip.index(col.min(clip.cols - 1), anim.row);
        match sprite.texture_atlas.as_mut() {
            Some(a) if a.layout == clip.layout => a.index = index,
            _ => sprite.texture_atlas = Some(TextureAtlas { layout: clip.layout.clone(), index }),
        }
        if sprite.flip_x {
            sprite.flip_x = false;
        }

        let is_boss = idlecore_core::action_combat::is_colossal(&anim.kind);
        let color = if flash_on.is_some() {
            Color::srgb(1.0, 0.45, 0.4)
        } else if let Some(left) = winding {
            let urgency = 1.0 + (1.0 - (left / 0.9).clamp(0.0, 1.0)) * 5.0;
            let period = (0.45 / urgency).clamp(0.03, 0.45);
            if (time.elapsed_secs() / period) as usize % 2 == 0 {
                Color::srgb(1.6, 1.5, 1.5)
            } else if anim.elite {
                Color::srgb(1.25, 1.05, 0.45)
            } else {
                Color::WHITE
            }
        } else if vulnerable {
            let k = 0.5 + 0.5 * (wall * 9.0).sin();
            Color::srgb(0.8 + 0.1 * k, 0.9 + 0.1 * k, 1.25 + 0.25 * k)
        } else if tracker.slow.get(&anim.mob_id).is_some_and(|until| *until > super::combat_hud::unix_ms()) {
            Color::srgb(0.55, 0.85, 1.35)
        } else if anim.elite {
            Color::srgb(1.25, 1.05, 0.45)
        } else {
            Color::WHITE
        };
        let want_rot = if staggered { (wall * 38.0).sin() * 0.14 } else { 0.0 };
        xf.rotation = Quat::from_rotation_z(want_rot);
        if sprite.color != color {
            sprite.color = color;
        }
        if is_boss {
            let want = if winding.is_some() { WIND_BOSS_SWELL } else { 1.0 };
            let s = xf.scale.x;
            let ns = s + (want - s) * dt.min(1.0) * 8.0;
            xf.scale = Vec3::splat(ns);
        }
    }
}

pub(super) fn mob_anchor_pos(
    mobs_live: &Query<(Entity, &TdMobAnim, &mut TdMove, &mut Transform), With<TdMobMarker>>,
    mob_id: u64,
) -> Option<(f32, f32)> {
    mobs_live
        .iter()
        .find(|(_, anim, _, _)| anim.mob_id == mob_id)
        .map(|(_, _, _, t)| (t.translation.x, t.translation.y))
}

pub(super) fn is_mine(me: Option<&str>, kind: &str, detail: &str, mob: u64, mine: &mut HashSet<u64>) -> bool {
    if kind == CE_MOB_FELL {
        return mine.remove(&mob);
    }
    let own = me.is_some_and(|m| detail_actor(detail).is_some_and(|a| a.eq_ignore_ascii_case(m)));
    if kind == CE_PLAYER_HIT && mob > 0 {
        if own {
            mine.insert(mob);
        } else {
            mine.remove(&mob);
        }
    }
    own
}

pub(super) fn process_combat_events(
    me: Option<&str>,
    snap: &TdSnapshot,
    fx: &mut TdFx,
    commands: &mut Commands,
    player_xf: &PlayerTransform,
    shake: &mut crate::plugins::camera::CameraShake,
    mobs_live: &Query<(Entity, &TdMobAnim, &mut TdMove, &mut Transform), With<TdMobMarker>>,
    mut hero: Option<&mut crate::player::ClientPlayer>,
) {
    let finisher = hero.as_ref().is_some_and(|h| h.combo_step + 1 == idlecore_core::action_combat::COMBO_LEN);
    let heavy = hero.as_ref().is_some_and(|h| idlecore_core::action_combat::is_heavy(h.weapon_def().anim));
    for row in &snap.events {
        if row.event_id <= fx.last_event_id {
            continue;
        }
        fx.last_event_id = fx.last_event_id.max(row.event_id);
        if row.kind == CE_SHOVE {
            let mine = me.is_some_and(|m| detail_actor(&row.detail).is_some_and(|a| a.eq_ignore_ascii_case(m)));
            if let (true, Some(h), Some((x, y))) = (mine, hero.as_deref_mut(), idlecore_core::fight::parse_shove(&row.detail)) {
                h.shove_dir = Vec2::new(x, y);
                h.shove_until = crate::time_ext::now_unix_ms() as f64 / 1000.0 + idlecore_core::fight::SHOVE_SECS;
            }
            continue;
        }
        let Some(plan) = fx_plan(&row.kind) else { continue };
        let own = is_mine(me, &row.kind, &row.detail, row.attacker_mob, &mut fx.my_marks);
        if row.attacker_mob > 0 && row.kind != CE_PLAYER_HIT {
            fx.posing.insert(row.attacker_mob, 0.55);
        }
        if row.kind == CE_MOB_WIND && row.attacker_mob > 0 {
            let boss = snap
                .mobs
                .iter()
                .find(|m| m.mob_id == row.attacker_mob)
                .is_some_and(|m| idlecore_core::action_combat::is_colossal(&m.kind));
            fx.winding.insert(
                row.attacker_mob,
                if boss { WIND_POSE_BOSS_SECS } else { WIND_POSE_SECS },
            );
        }
        if own && row.kind == CE_PLAYER_HIT {
            fx.player_swing = 0.35;
        }
        if own && row.kind == CE_PLAYER_HURT {
            shake.shake(SHAKE_HURT);
            fx.hurt_flash = 0.45;
        }
        let (tx, ty) = fx_target_pos(row);
        match plan {
            FxBirth::Bolt(color) => {
                let from = (row.attacker_mob != 0)
                    .then(|| snap.mobs.iter().find(|m| m.mob_id == row.attacker_mob))
                    .flatten()
                    .map(|m| Vec2::new(m.x, m.y - 0.4));
                if let Some(from) = from {
                    let dist = (Vec2::new(tx, ty) - from).length();
                    commands.spawn((
                        TdBolt {
                            t: 0.0,
                            ttl: (dist / 22.0).clamp(0.15, 0.6),
                            from,
                            to: Vec2::new(tx, ty),
                        },
                        Sprite {
                            color: Color::srgb(color[0], color[1], color[2]),
                            custom_size: Some(Vec2::new(0.7, 0.18)),
                            ..default()
                        },
                        Transform::from_xyz(from.x, from.y, prop_depth(ty) + 41.0),
                    ));
                    commands.spawn((
                        TdImpact { t: -0.3, ttl: 0.3, size: 0.9 },
                        Sprite {
                            color: Color::srgba(color[0], color[1], color[2], 0.9),
                            custom_size: Some(Vec2::splat(0.4)),
                            ..default()
                        },
                        Transform::from_xyz(tx, ty, prop_depth(ty) + 42.0),
                    ));
                } else {
                    impact_sprite(commands, color, tx, ty, 0.9);
                    if let Some(dmg) = detail_damage(&row.detail) {
                        let jitter = dmg_jitter(fx.dmg_salt);
                        fx.dmg_salt = fx.dmg_salt.wrapping_add(1);
                        spawn_float_number(
                            commands,
                            zelda_font(fx),
                            tx,
                            ty,
                            &dmg.to_string(),
                            Color::srgba(1.0, 0.85, 0.7, 0.95),
                            jitter,
                            0.72,
                            0.6,
                            0.02,
                            Color::srgba(0.12, 0.07, 0.04, 0.9),
                        );
                    }
                }
            }
            FxBirth::Impact(color) => {
                impact_sprite(commands, color, tx, ty, 1.0);
                if let Some(dmg) = detail_damage(&row.detail) {
                    let jitter = dmg_jitter(fx.dmg_salt);
                    fx.dmg_salt = fx.dmg_salt.wrapping_add(1);
                    spawn_float_number(
                        commands,
                        zelda_font(fx),
                        tx,
                        ty,
                        &dmg.to_string(),
                        Color::srgba(1.0, 0.85, 0.7, 0.95),
                        jitter,
                        0.72,
                        0.6,
                        0.02,
                        Color::srgba(0.12, 0.07, 0.04, 0.9),
                    );
                }
            }
            FxBirth::PlayerHurt => {
                impact_sprite(commands, [1.0, 0.2, 0.15], tx, ty, 1.0);
                if own {
                    let (sx, sy) = crate::floating_origin::local_to_server(Vec2::new(
                        player_xf.translation.x,
                        player_xf.translation.y,
                    ));
                    info!("HURT-CLIENT {} screen_srv=({sx:.2},{sy:.2}) event={}", row.detail, row.event_id);
                }
            }
            FxBirth::PlayerHit => {
                if own {
                    let (stop, jolt) = hit_feel(finisher || detail_is_crit(&row.detail), heavy);
                    fx.hitstop_left = fx.hitstop_left.max(stop);
                    shake.shake(jolt);
                }
                if row.attacker_mob == 0 {
                    continue;
                }
                let (tx, ty) = mob_anchor_pos(mobs_live, row.attacker_mob).map_or((tx, ty), |(x, y)| (x, y + 1.6));
                let to = Vec2::new(tx, ty);
                let ranged = own && event_weapon_is_ranged(&row.detail);
                if ranged {
                    let from = Vec2::new(player_xf.translation.x, player_xf.translation.y - 0.4);
                    let dist = to.distance(from);
                    if dist > 0.4 {
                        let dir = (to - from) / dist.max(1e-3);
                        commands.spawn((
                            TdBolt {
                                t: 0.0,
                                ttl: (dist / 26.0).clamp(0.12, 0.45),
                                from,
                                to,
                            },
                            Sprite {
                                color: Color::srgba(1.0, 0.9, 0.5, 1.0),
                                custom_size: Some(Vec2::new(0.9, 0.22)),
                                ..default()
                            },
                            Transform::from_xyz(from.x, from.y, prop_depth(ty) + 43.0),
                        ));
                        impact_sprite(
                            commands,
                            [1.0, 0.9, 0.5],
                            tx + dir.x * 0.25,
                            ty + dir.y * 0.25,
                            1.0,
                        );
                    } else {
                        impact_sprite(commands, [1.0, 0.9, 0.5], tx, ty, 0.9);
                    }
                } else {
                    impact_sprite(commands, [1.0, 0.9, 0.5], tx, ty, 0.9);
                }
            }
            FxBirth::MobFall => {
                impact_sprite(commands, [1.0, 0.85, 0.4], tx, ty, 1.7);
                impact_sprite(commands, [1.0, 1.0, 1.0], tx, ty + 0.1, 1.1);
                if own {
                    fx.hitstop_left = fx.hitstop_left.max(HITSTOP_LONG);
                    if mobs_live.iter().any(|(_, a, ..)| a.mob_id == row.attacker_mob && (a.boss || idlecore_core::action_combat::is_colossal(&a.kind))) {
                        shake.shake(SHAKE_BOSS);
                    }
                }
            }
            FxBirth::MobWind => {
                let (wx, wy) = mob_anchor_pos(mobs_live, row.attacker_mob).unwrap_or((tx, ty));
                let boss = snap
                    .mobs
                    .iter()
                    .find(|m| m.mob_id == row.attacker_mob)
                    .is_some_and(|m| idlecore_core::action_combat::is_colossal(&m.kind));
                impact_sprite(commands, [0.95, 0.95, 0.95], wx, wy, if boss { 1.6 } else { 1.0 });
            }
            FxBirth::PlayerDodge if !own => {}
            FxBirth::PlayerDodge => {
                let perfect = detail_body(&row.detail).ends_with('!');
                spawn_zelda_number(
                    commands,
                    zelda_font(fx),
                    player_xf.translation.x,
                    player_xf.translation.y,
                    if perfect { "Esquiva perfeita!" } else { "Esquivou!" },
                    if perfect { Color::srgb(1.0, 0.86, 0.35) } else { Color::srgb(0.75, 0.75, 0.78) },
                    0.0,
                );
            }
        }
    }
}

pub(super) const HITSTOP: f32 = 0.07;
pub(super) const HITSTOP_LONG: f32 = 0.13;
const SHAKE_HURT: f32 = 0.55;
const SHAKE_STRONG: f32 = 0.5;
const SHAKE_HEAVY: f32 = 0.7;
const SHAKE_BOSS: f32 = 0.85;

pub(super) fn hit_feel(strong: bool, heavy: bool) -> (f32, f32) {
    match (strong, heavy) {
        (false, _) => (HITSTOP, 0.0),
        (true, false) => (HITSTOP_LONG, SHAKE_STRONG),
        (true, true) => (HITSTOP_LONG, SHAKE_HEAVY),
    }
}

pub(super) fn impact_sprite(commands: &mut Commands, color: [f32; 3], x: f32, y: f32, size: f32) {
    commands.spawn((
        TdImpact { t: 0.0, ttl: 0.38, size },
        Sprite {
            color: Color::srgba(color[0], color[1], color[2], 0.85),
            custom_size: Some(Vec2::splat(0.5)),
            ..default()
        },
        Transform::from_xyz(x, y, prop_depth(y) + 42.0),
    ));
}

pub(super) fn event_weapon_is_ranged(detail: &str) -> bool {
    let Some(name) = detail.split_once('|').map(|(w, _)| w.trim()) else {
        return false;
    };
    name.rsplit(' ').next().is_some_and(|last| last.eq_ignore_ascii_case("Bow"))
}

#[derive(Component)]
pub(crate) struct TdFloatText {
    pub(super) t: f32,
    pub(super) base: Vec2,
    pub(super) rise: f32,
}

pub(super) fn dmg_jitter(salt: u32) -> f32 {
    let h = salt.wrapping_mul(0x9E37_79B9).wrapping_mul(0x9E37_79B9);
    let tap = (h >> 16) % 9;
    (tap as f32 - 4.0) * 0.088
}

pub(super) fn spawn_zelda_number(
    commands: &mut Commands,
    font: Option<&Handle<Font>>,
    x: f32,
    y: f32,
    text: &str,
    fill: Color,
    jitter: f32,
) {
    spawn_float_number(
        commands,
        font,
        x,
        y,
        text,
        fill,
        jitter,
        1.15,
        1.15,
        0.034,
        Color::srgb(0.3, 0.06, 0.03),
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_float_number(
    commands: &mut Commands,
    font: Option<&Handle<Font>>,
    x: f32,
    y: f32,
    text: &str,
    fill: Color,
    jitter: f32,
    font_size: f32,
    rise: f32,
    shadow_offset: f32,
    shadow_color: Color,
) {
    let base = Vec2::new(x + jitter, y + 0.55);
    commands.spawn((
        TdFloatText { t: 0.0, base, rise },
        Text2d::new(text),
        TextFont {
            font: font.map(bevy::text::FontSource::from).unwrap_or_default(),
            font_size: font_size.into(),
            ..default()
        },
        TextColor(fill),
        TextShadow {
            color: shadow_color,
            offset: Vec2::new(shadow_offset, shadow_offset),
        },
        Transform::from_translation(Vec3::new(base.x, base.y, prop_depth(y) + 60.0))
            .with_scale(Vec3::ZERO),
    ));
}

pub(super) fn load_dmg_font(mut fx: ResMut<TdFx>, asset: Res<AssetServer>) {
    if fx.font_dmg.is_none() {
        fx.font_dmg = Some(crate::ui::panel::ui_font());
    }
}

pub(super) fn zelda_font(fx: &TdFx) -> Option<&Handle<Font>> {
    fx.font_dmg.as_ref()
}

pub(super) fn fx_target_pos(row: &FxEventRow) -> (f32, f32) {
    if row.slot_x >= 0 && row.slot_y >= 0 {
        let (x, y) = idlecore_core::slots::slot_center(row.slot_x, row.slot_y);
        return (x, y);
    }
    let c = TileCoord::from_id(row.target_hex_id);
    WorldGrid::tile_center_local(c.x, c.y)
}

#[allow(clippy::type_complexity)]
pub(super) fn combat_fx_tick(
    (time, real): (Res<Time>, Res<Time<Real>>),
    mut ftime: ResMut<Time<Virtual>>,
    mut fx: ResMut<TdFx>,
    mut commands: Commands,
    mut bolts: Query<(Entity, &mut TdBolt, &mut Transform), (Without<TdMobMarker>, Without<TdFloatText>)>,
    mut impacts: Query<(Entity, &mut TdImpact, &mut Sprite), Without<TdMobMarker>>,
    mut floats: Query<
        (Entity, &mut TdFloatText, &mut Transform, &mut TextColor),
        (Without<TdMobMarker>, Without<TdBolt>),
    >,
) {
    if fx.hitstop_left > 0.0 {
        fx.hitstop_left -= real.delta_secs();
        ftime.set_relative_speed(0.3);
    } else if ftime.relative_speed() != 1.0 {
        ftime.set_relative_speed(1.0);
    }
    let dt = time.delta_secs();
    fx.posing.retain(|_, left| {
        *left -= dt;
        *left > 0.0
    });
    fx.winding.retain(|_, left| {
        *left -= dt;
        *left > 0.0
    });
    fx.hurt_flash = (fx.hurt_flash - dt).max(0.0);

    for (entity, mut bolt, mut transform) in bolts.iter_mut() {
        bolt.t += dt;
        if bolt.t >= bolt.ttl {
            commands.entity(entity).despawn();
            continue;
        }
        let k = (bolt.t / bolt.ttl).clamp(0.0, 1.0);
        let pos = bolt.from.lerp(bolt.to, k);
        transform.translation.x = pos.x;
        transform.translation.y = pos.y + 0.25 * (k * std::f32::consts::PI).sin();
    }

    for (entity, mut impact, mut sprite) in impacts.iter_mut() {
        impact.t += dt;
        if impact.t < 0.0 {
            sprite.color.set_alpha(0.0);
            continue;
        }
        if impact.t >= impact.ttl {
            commands.entity(entity).despawn();
            continue;
        }
        let k = (impact.t / impact.ttl).clamp(0.0, 1.0);
        sprite.custom_size = Some(Vec2::splat(impact.size * (0.5 + k)));
        let base = sprite.color.to_srgba();
        sprite.color.set_alpha(0.85 * (1.0 - k));
        let _ = base;
    }

    for (entity, mut float, mut transform, mut text_color) in floats.iter_mut() {
        float.t += dt;
        const T_POP: f32 = 0.14;
        const T_LIFE: f32 = 0.95;
        if float.t >= T_LIFE {
            commands.entity(entity).despawn();
            continue;
        }
        let k = (float.t / T_LIFE).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - k) * (1.0 - k);
        transform.translation.x = float.base.x;
        transform.translation.y = float.base.y + float.rise * eased;
        let scale = if float.t < T_POP {
            let p = float.t / T_POP;
            p * (1.0 + 0.18 * (p * std::f32::consts::PI).sin())
        } else {
            1.0
        };
        transform.scale = Vec3::splat(scale);
        let fade_k = ((k - 0.65) / 0.35).clamp(0.0, 1.0);
        text_color.0.set_alpha(1.0 - fade_k);
    }
}

#[cfg(test)]
mod own_fight_tests {
    use super::*;
    use idlecore_core::combat_event::{dodge_detail, strike_detail, CE_PLAYER_DODGE};

    #[test]
    fn only_my_own_fight_moves_my_screen() {
        let mut marks = HashSet::new();
        let hit = |who: &str| strike_detail("Iron Sword", false, 5, Some(who));
        assert!(is_mine(Some("ana"), CE_PLAYER_HIT, &hit("Ana"), 7, &mut marks));
        assert!(!is_mine(Some("ana"), CE_PLAYER_HIT, &hit("bia"), 8, &mut marks));
        assert!(is_mine(Some("ana"), CE_MOB_FELL, "Slime", 7, &mut marks));
        assert!(!is_mine(Some("ana"), CE_MOB_FELL, "Slime", 7, &mut marks));
        assert!(!is_mine(Some("ana"), CE_MOB_FELL, "Slime", 8, &mut marks));
        assert!(!is_mine(Some("ana"), CE_PLAYER_HURT, &hit("bia"), 9, &mut marks));
        assert!(is_mine(Some("ana"), CE_PLAYER_DODGE, &dodge_detail("Slime", "ana"), 9, &mut marks));
        assert!(!is_mine(Some("ana"), CE_PLAYER_DODGE, "Slime", 9, &mut marks));
        assert!(!is_mine(None, CE_PLAYER_HURT, &hit("ana"), 9, &mut marks));
    }

    #[test]
    fn only_strong_moments_shake_the_screen() {
        assert_eq!(hit_feel(false, true), (HITSTOP, 0.0));
        let (light, heavy) = (hit_feel(true, false), hit_feel(true, true));
        assert!(light.0 > HITSTOP && light.1 > 0.0 && heavy.1 > light.1);
    }

    #[test]
    fn archers_shoot_and_bombers_throw() {
        use idlecore_core::action_combat::Shape;
        assert_eq!(missile_of("Archer Goblin", Shape::Line as u8), Missile::Arrow);
        assert_eq!(missile_of("Bomb Goblin", Shape::Circle as u8), Missile::Bomb);
        assert_eq!(missile_of("Spear Goblin", Shape::Line as u8), Missile::None);
    }

    #[test]
    fn the_resistance_bar_empties_with_the_blows() {
        assert!(poise_bar(10).0 > poise_bar(80).0);
        assert!(poise_bar(100).0 < 0.1);
        assert!(poised("Slime", true) && poised("Giant Slime", false) && !poised("Slime", false));
    }

    #[test]
    fn a_kill_belongs_to_the_last_one_to_hit() {
        let mut marks = HashSet::new();
        let hit = |who: &str| strike_detail("Bow", true, 5, Some(who));
        is_mine(Some("ana"), CE_PLAYER_HIT, &hit("ana"), 3, &mut marks);
        is_mine(Some("ana"), CE_PLAYER_HIT, &hit("bia"), 3, &mut marks);
        assert!(!is_mine(Some("ana"), CE_MOB_FELL, "Slime", 3, &mut marks));
    }
}
