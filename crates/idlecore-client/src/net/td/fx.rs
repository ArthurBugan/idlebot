use super::*;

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
    let now_ms = snap.now_ms;
    let windup = idlecore_core::combat_clock::WINDUP_MS;
    for m in &snap.mobs {
        if m.roamer {
            if m.ai_state == idlecore_core::action_combat::AI_WINDUP {
                let left = m.state_until_ms.saturating_sub(crate::time_ext::now_unix_ms());
                if left > 0 {
                    fx.winding.insert(m.mob_id, left as f32 / 1000.0);
                }
            }
            continue;
        }
        if m.next_strike_ms == 0 {
            continue;
        }
        let remaining_ms = m.next_strike_ms.saturating_sub(now_ms);
        if remaining_ms > 0 && remaining_ms <= windup {
            fx.winding.insert(
                m.mob_id,
                remaining_ms as f32 / 1000.0,
            );
        }
    }
}

#[derive(Component)]
pub struct TdWindRing {
    pub mob_id: u64,
}

pub fn wind_ring_pass(
    mut commands: Commands,
    mut fx: ResMut<TdFx>,
    time: Res<Time>,
    markers: Query<(&TdMobAnim, &Transform), With<TdMobMarker>>,
    mut rings: Query<(&TdWindRing, &mut Transform, &mut Sprite), Without<TdMobMarker>>,
    rings_all: Query<(Entity, &TdWindRing)>,
) {
    let roamers: std::collections::HashSet<u64> = TD_SNAPSHOT
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.mobs.iter().filter(|m| m.roamer).map(|m| m.mob_id).collect()))
        .unwrap_or_default();
    let winding_ids: std::collections::HashSet<u64> = fx
        .winding
        .keys()
        .copied()
        .filter(|id| !roamers.contains(id))
        .collect();
    for id in winding_ids.iter().copied() {
        if fx.wind_rings.contains_key(&id) {
            continue;
        }
        let Some((_, xf)) = markers.iter().find(|(a, _)| a.mob_id == id) else {
            continue;
        };
        let (x, y) = (xf.translation.x, xf.translation.y);
        let ring = commands
            .spawn((
                TdWindRing { mob_id: id },
                Sprite {
                    color: Color::srgba(1.0, 0.45, 0.12, 0.0),
                    custom_size: Some(Vec2::new(1.5, 0.55)),
                    ..default()
                },
                Transform::from_xyz(x, y + 0.34, prop_depth(y) + 38.0),
            ))
            .id();
        fx.wind_rings.insert(id, ring);
    }
    fx.wind_rings.retain(|id, ent| {
        let keep = winding_ids.contains(id);
        if !keep {
            commands.entity(*ent).try_despawn();
        }
        keep
    });
    let tracked: std::collections::HashSet<Entity> = fx.wind_rings.values().copied().collect();
    for (ent, _ring) in rings_all.iter() {
        if !tracked.contains(&ent) {
            commands.entity(ent).try_despawn();
        }
    }
    for (ring, mut xf, mut sprite) in rings.iter_mut() {
        let Some((_, mxf)) = markers.iter().find(|(a, _)| a.mob_id == ring.mob_id) else {
            continue;
        };
        let y = mxf.translation.y;
        xf.translation.x = mxf.translation.x;
        xf.translation.y = y + 0.34;
        if let Some(left) = fx.winding.get(&ring.mob_id) {
            let closeness = 1.0 - (left / 0.9).clamp(0.0, 1.0);
            let blink = (time.elapsed_secs() * (2.0 + closeness * 8.0)).sin();
            let a = 0.32 + closeness * 0.38 + 0.08 * blink;
            sprite
                .color
                .set_alpha(a.clamp(0.25, 0.82));
            let s = 1.0 - closeness * 0.3;
            sprite.custom_size = Some(Vec2::new(1.5 * s, 0.55 * s));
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

        let is_boss = anim.kind == "Big Slime";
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

pub(super) fn process_combat_events(
    snap: &TdSnapshot,
    fx: &mut TdFx,
    commands: &mut Commands,
    player_xf: &PlayerTransform,
    shake: &mut crate::plugins::camera::CameraShake,
    mobs_live: &Query<(Entity, &TdMobAnim, &mut TdMove, &mut Transform), With<TdMobMarker>>,
) {
    for row in &snap.events {
        if row.event_id <= fx.last_event_id {
            continue;
        }
        fx.last_event_id = fx.last_event_id.max(row.event_id);
        let Some(plan) = fx_plan(&row.kind) else { continue };
        if row.attacker_mob > 0 && row.kind != "player_hit" {
            fx.posing.insert(row.attacker_mob, 0.55);
        }
        if row.kind == "mob_wind" && row.attacker_mob > 0 {
            let boss = snap
                .mobs
                .iter()
                .find(|m| m.mob_id == row.attacker_mob)
                .is_some_and(|m| m.kind == "Big Slime");
            fx.winding.insert(
                row.attacker_mob,
                if boss { WIND_POSE_BOSS_SECS } else { WIND_POSE_SECS },
            );
        }
        if row.kind == "player_hit" {
            fx.player_swing = 0.35;
        }
        if row.kind == "player_hurt" {
            shake.shake(0.3);
            fx.hitstop_left = fx.hitstop_left.max(0.05);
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
                    if let Some(dmg) = strike_damage(&row.detail) {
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
                let size = if row.kind == "struct_fell" { 1.6 } else { 1.0 };
                impact_sprite(commands, color, tx, ty, size);
                if let Some(dmg) = strike_damage(&row.detail) {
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
                {
                    let (sx, sy) = crate::floating_origin::local_to_server(Vec2::new(
                        player_xf.translation.x,
                        player_xf.translation.y,
                    ));
                    info!("HURT-CLIENT {} screen_srv=({sx:.2},{sy:.2}) event={}", row.detail, row.event_id);
                }
            }
            FxBirth::CapitalHit => {                fx.capital_hit.insert(row.capital_id, 0.5);
                if row.wave_id != 0 && fx.toasted_waves.insert(row.wave_id) {
                    commands.spawn((
                        TdWorldToast { t: 0.0 },
                        Text2d::new("⚑ Capital under attack!"),
                        TextFont { font_size: 22.0.into(), ..default() },
                        TextColor(Color::srgb(1.0, 0.35, 0.3)),
                        TextShadow {
                            color: Color::BLACK,
                            offset: Vec2::new(1.0, 1.0),
                        },
                        Transform::from_xyz(tx, ty + 2.0, prop_depth(ty) + 60.0),
                    ));
                }
            }
            FxBirth::PlayerHit => {
                let to = Vec2::new(tx, ty);
                let ranged = event_weapon_is_ranged(&row.detail);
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
                let (nx, ny) = mob_anchor_pos(mobs_live, row.attacker_mob)
                    .unwrap_or((tx, ty));
                let _ = (nx, ny);
                fx.hitstop_left = fx.hitstop_left.max(0.07);
                shake.shake(0.18);
            }
            FxBirth::MobFall => {
                impact_sprite(commands, [1.0, 0.85, 0.4], tx, ty, 1.7);
                impact_sprite(commands, [1.0, 1.0, 1.0], tx, ty + 0.1, 1.1);
                fx.hitstop_left = fx.hitstop_left.max(0.09);
                shake.shake(0.32);
            }
            FxBirth::MobWind => {
                let (wx, wy) = mob_anchor_pos(mobs_live, row.attacker_mob).unwrap_or((tx, ty));
                let boss = snap
                    .mobs
                    .iter()
                    .find(|m| m.mob_id == row.attacker_mob)
                    .is_some_and(|m| m.kind == "Big Slime");
                impact_sprite(commands, [0.95, 0.95, 0.95], wx, wy, if boss { 1.6 } else { 1.0 });
            }
            FxBirth::PlayerDodge => {
                spawn_zelda_number(
                    commands,
                    zelda_font(fx),
                    player_xf.translation.x,
                    player_xf.translation.y,
                    "DODGED!",
                    Color::srgb(0.75, 0.75, 0.78),
                    0.0,
                );
            }
        }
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

pub(super) fn strike_damage(detail: &str) -> Option<u32> {
    strip_actor(detail).rsplit_once('|')?.1.trim().parse::<u32>().ok()
}

pub(crate) fn event_actor(detail: &str) -> Option<&str> {
    detail.rsplit_once("|@").map(|(_, a)| a)
}

pub(super) fn strip_actor(detail: &str) -> &str {
    detail.rsplit_once("|@").map(|(d, _)| d).unwrap_or(detail)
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
        fx.font_dmg = Some(asset.load("fonts/FiraSans-Bold.ttf"));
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
    hex_center(c.x, c.y)
}

#[allow(clippy::type_complexity)]
pub(super) fn combat_fx_tick(
    time: Res<Time>,
    mut ftime: ResMut<Time<Virtual>>,
    mut fx: ResMut<TdFx>,
    mut commands: Commands,
    mut bolts: Query<(Entity, &mut TdBolt, &mut Transform), (Without<TdMobMarker>, Without<TdFloatText>)>,
    mut impacts: Query<(Entity, &mut TdImpact, &mut Sprite), (Without<TdMobMarker>, Without<TdCapitalMarker>)>,
    mut toasts: Query<(Entity, &mut TdWorldToast, &mut TextColor), Without<TdFloatText>>,
    mut floats: Query<
        (Entity, &mut TdFloatText, &mut Transform, &mut TextColor),
        (Without<TdMobMarker>, Without<TdWorldToast>, Without<TdBolt>),
    >,
    mut capitals: Query<(Entity, &TdCapitalMarker, &mut Sprite), (Without<TdMobMarker>, Without<TdImpact>)>,
) {
    if fx.hitstop_left > 0.0 {
        fx.hitstop_left -= ftime.delta_secs();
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
    fx.capital_hit.retain(|_, left| {
        *left -= dt;
        *left > 0.0
    });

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

    for (entity, mut toast, mut text_color) in toasts.iter_mut() {
        toast.t += dt;
        if toast.t >= 2.0 {
            commands.entity(entity).despawn();
            continue;
        }
        text_color.0.set_alpha((1.0 - toast.t / 2.0).max(0.0));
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

    for (_entity, marker, mut sprite) in capitals.iter_mut() {
        let flash = fx.capital_hit.get(&marker.0).copied().unwrap_or(0.0);
        let color = if flash > 0.0 && (flash * 18.0) as usize % 2 == 0 {
            Color::srgb(1.0, 0.25, 0.2)
        } else if flash > 0.0 {
            Color::srgb(1.0, 0.65, 0.4)
        } else {
            Color::srgb(1.0, 0.9, 0.6)
        };
        if sprite.color != color {
            sprite.color = color;
        }
    }
}

pub(super) fn td_pulse(
    time: Res<Time>,
    tdview: Res<TdView>,
    mut overlays: Query<&mut Sprite, With<TdOverlay>>,
) {
    if tdview.incoming.is_none() {
        return;
    }
    let alpha = 0.10 + 0.10 * (time.elapsed_secs() * 2.5).sin().abs();
    for mut sprite in &mut overlays {
        if sprite.color.alpha() > 0.05 {
            sprite.color.set_alpha(alpha);
        }
    }
}
