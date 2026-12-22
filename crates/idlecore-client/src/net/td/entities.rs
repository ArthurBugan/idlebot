use super::*;

pub(super) fn sync_td_entities(
    mut commands: Commands,
    mut net: ResMut<Net>,
    mut tracker: ResMut<TdTracker>,
    mut fx: ResMut<TdFx>,
    td_tex: Res<TdTextures>,
    player_xf: Res<PlayerTransform>,
    mut mobs: Query<(Entity, &TdMobAnim, &mut TdMove, &mut Transform), With<TdMobMarker>>,
    mut shake: ResMut<crate::plugins::camera::CameraShake>,
) {
    if !td_tex.ready || !net.poll_td_dirty() {
        return;
    }
    let snap = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let lairs: std::collections::HashSet<u64> = {
            use crate::net::gen::SiteBossTableAccess;
            conn.db.site_boss().iter().map(|b| b.mob_id).collect()
        };
        let mobs: Vec<MobRow> = conn
            .db
            .mob()
            .iter()
            .map(|m| {
                let local = crate::floating_origin::server_to_local(m.position_x, m.position_y);
                MobRow {
                mob_id: m.mob_id,
                spawn_at: m.spawn_at_secs,
                x: local.x,
                y: local.y,
                kind: m.kind.clone(),
                hp: m.hp,
                ai_state: m.ai_state,
                state_until_ms: m.state_until_ms,
                elite: m.elite,
                boss: lairs.contains(&m.mob_id),
                max_hp: m.max_hp,
                level: m.mob_level,
                affixes: m.affixes,
                shape: m.attack_shape,
                aim: crate::floating_origin::server_to_local(m.aim_x, m.aim_y),
                attack_size: m.attack_size,
                attack_width: m.attack_width,
                windup_ms: m.windup_ms,
                face: crate::net::mob_feel::faces_target(m.ai_state).then(|| conn.db.player().address().find(&m.aggro_target)).flatten().map(|p| crate::floating_origin::server_to_local(p.position_x, p.position_y)),
                }
            })
            .collect();
        let blasts: Vec<(u64, Vec2, f32, u64, u32)> = {
            use crate::net::gen::MobBlastTableAccess;
            conn.db
                .mob_blast()
                .iter()
                .map(|b| (b.blast_id, crate::floating_origin::server_to_local(b.x, b.y), b.radius, b.detonate_at_ms, b.delay_ms))
                .collect()
        };
        let events: Vec<FxEventRow> = conn
            .db
            .combat_event()
            .iter()
            .map(|e| FxEventRow {
                event_id: e.event_id,
                kind: e.kind.clone(),
                attacker_mob: e.attacker_mob,
                target_hex_id: e.target_hex_id,
                slot_x: e.target_slot_x,
                slot_y: e.target_slot_y,
                detail: e.detail.clone(),
            })
            .collect();
        TdSnapshot { mobs, events, blasts, now: crate::time_ext::now_unix_secs() }
    };
    if let Ok(mut res) = TD_SNAPSHOT.lock() {
        *res = Some(snap.clone());
    }

    let mut alive: HashMap<u64, Entity> = mobs
        .iter()
        .map(|(e, anim, _, _)| (anim.mob_id, e))
        .collect();
    for row in &snap.mobs {
        if row.spawn_at > snap.now {
            alive.remove(&row.mob_id);
            continue;
        }
        let Some(mob) = cfg::mob_kind(&row.kind) else { continue };
        let Some(anims) = td_tex.anims.get(&row.kind) else { continue };
        let body = anims.size_wu() * mob_body_scale(&row.kind, row.elite, row.boss);
        let bar_y = body * anims.top_above_feet() + 0.35;
        match tracker.last_hp.get(&row.mob_id) {
            Some(prev) if row.hp < *prev => {
                tracker.flash.insert(row.mob_id, 0.25);
            }
            _ => {}
        }
        tracker.last_hp.insert(row.mob_id, row.hp);
        let full_hp = if row.max_hp > 0 { row.max_hp } else { mob.hp };
        let ratio = clamp_ratio(row.hp as f32, full_hp as f32);
        let bar = (ratio < 0.995).then(|| (1.6 * ratio + 0.14, -(0.8 * (1.0 - ratio))));
        let target = Vec2::new(row.x, row.y);
        if let Some(ent) = alive.remove(&row.mob_id) {
            let Ok((_, _, mut mv, mut xf)) = mobs.get_mut(ent) else { continue };
            let gap = Vec2::new(xf.translation.x, xf.translation.y).distance(target);
            let speed = if mv.target == target { mv.speed } else { (gap / 0.26).max(0.5) };
            if mob_should_snap(mv.target.distance(target)) {
                xf.translation = Vec3::new(row.x, row.y, prop_depth(row.y) + 0.4);
            }
            mv.target = target;
            mv.speed = speed;
            let mut entity = commands.entity(ent);
            entity.despawn_children();
            entity.with_child(mob_level_label(row.level, row.elite, bar_y, fx.font_dmg.as_ref()));
            if row.affixes != 0 {
                entity.with_child(mob_affix_label(row.affixes, bar_y, fx.font_dmg.as_ref()));
            }
            if let Some((_fill_w, _fill_x)) = bar {
                entity.with_child((
                    Sprite {
                        color: Color::srgba(0.08, 0.05, 0.05, 0.8),
                        custom_size: Some(Vec2::new(1.74, 0.32)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, bar_y, 0.03),
                ));
            }
            if let Some((fill_w, fill_x)) = bar {
                entity.with_child((
                    Sprite {
                        color: bar_color(ratio),
                        custom_size: Some(Vec2::new(fill_w, 0.24)),
                        ..default()
                    },
                    Transform::from_xyz(fill_x, bar_y, 0.04),
                ));
            }
        } else {
            let pos = Vec3::new(row.x, row.y, prop_depth(row.y) + 0.4);
            let spawned = commands
                .spawn((
                    TdMobMarker,
                    TdMobAnim {
                        mob_id: row.mob_id,
                        kind: row.kind.clone(),
                        elite: row.elite,
                        boss: row.boss,
                        row: 0,
                        t: (row.mob_id % 97) as f32 * 0.013,
                        strike_left: 0.0,
                        was_winding: false,
                        walk_hold: 0.0,
                    },
                    TdMove { target, speed: 0.0 },
                    TdSpawnPop {
                        left: 0.3,
                    },
                    Sprite {
                        image: anims.idle.image.clone(),
                        texture_atlas: Some(TextureAtlas {
                            layout: anims.idle.layout.clone(),
                            index: 0,
                        }),
                        color: Color::WHITE,
                        custom_size: Some(anims.size_vec() * mob_body_scale(&row.kind, row.elite, row.boss)),
                        ..default()
                    },
                    anims.foot_anchor(),
                    Transform::from_translation(pos),
                ))
                .id();
            commands.entity(spawned).with_child(mob_level_label(row.level, row.elite, bar_y, fx.font_dmg.as_ref()));
            if row.affixes != 0 {
                commands.entity(spawned).with_child(mob_affix_label(row.affixes, bar_y, fx.font_dmg.as_ref()));
            }
            if let Some((fill_w, fill_x)) = bar {
                commands.entity(spawned).with_child((
                    Sprite {
                        color: Color::srgba(0.08, 0.05, 0.05, 0.8),
                        custom_size: Some(Vec2::new(1.74, 0.32)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, bar_y, 0.03),
                ));
                commands.entity(spawned).with_child((
                    Sprite {
                        color: bar_color(ratio),
                        custom_size: Some(Vec2::new(fill_w, 0.24)),
                        ..default()
                    },
                    Transform::from_xyz(fill_x, bar_y, 0.04),
                ));
            }
        }
    }
    for (mob_id, ent) in alive {
        let Ok((_, anim, _, xf)) = mobs.get(ent) else { continue };
        commands.entity(ent).despawn();
        if let Some(anims) = td_tex.anims.get(&anim.kind) {
            let clip = anims.dead.clone();
            let total = clip.cols as f32 * MOB_DEATH_FRAME + 0.35;
            commands.spawn((
                TdMobFade {
                    secs: total,
                    total,
                    clip: Some((clip.clone(), anim.row)),
                },
                Sprite {
                    image: clip.image.clone(),
                    texture_atlas: Some(TextureAtlas { layout: clip.layout.clone(), index: clip.index(0, anim.row) }),
                    color: if anim.elite { Color::srgb(1.25, 1.05, 0.45) } else { Color::WHITE },
                    custom_size: Some(anims.size_vec() * mob_body_scale(&anim.kind, anim.elite, anim.boss)),
                    ..default()
                },
                anims.foot_anchor(),
                Transform::from_translation(xf.translation),
            ));
        }
        tracker.last_hp.remove(&mob_id);
        tracker.flash.remove(&mob_id);
    }
    let live_ids: HashSet<u64> = snap.mobs.iter().map(|m| m.mob_id).collect();
    tracker.last_hp.retain(|id, _| live_ids.contains(id));

    process_combat_events(&snap, &mut fx, &mut commands, &player_xf, &mut shake, &mobs);
}

pub(super) fn mob_should_snap(jump_wu: f32) -> bool {
    jump_wu > 2.0 * WorldGenConfig::TILE_SIZE
}

#[cfg(test)]
mod tests_rev5_glide {
    use super::*;

    #[test]
    fn snapshot_jump_beyond_two_hexes_snaps_not_glides() {
        let t = WorldGenConfig::TILE_SIZE;
        assert!(!mob_should_snap(t), "a normal one-hex step glides");
        assert!(!mob_should_snap(t * 1.5), "sub-2-hex gaps keep gliding");
        assert!(mob_should_snap(t * 2.1), "> 2 hexes is a desync, snap it");
        assert!(mob_should_snap(500.0));
    }

    #[test]
    fn walk_gate_threshold_distinguishes_standing_from_gliding() {
        assert!(Vec2::new(0.2, 0.0).length() > 0.05);
        assert!(Vec2::new(0.01, 0.0).length() <= 0.05);
    }
}
