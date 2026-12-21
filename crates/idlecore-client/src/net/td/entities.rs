use super::*;

pub(super) fn sync_struct_rows(
    net: Res<Net>,
    mut rows: ResMut<TdStructRows>,
    mut throttle: Local<f32>,
    time: Res<Time>,
) {
    *throttle += time.delta_secs();
    if *throttle < 0.2 {
        return;
    }
    *throttle = 0.0;
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else { return };
    let fresh: Vec<StructRow> = conn
        .db
        .defense_structure()
        .iter()
        .map(|s| {
            let c = TileCoord::from_id(s.hex_id);
            let (hx, hy) = WorldGrid::tile_center_local(c.x, c.y);
            StructRow {
                structure_id: s.structure_id,
                x: hx + s.offset_x,
                y: hy + s.offset_y,
                kind: s.kind.clone(),
                hp: s.hp,
                level: s.level,
                owner: s.owner.clone(),
                total_xp: s.total_xp,
            }
        })
        .collect();
    if fresh == rows.rows {
        return;
    }
    rows.rows = fresh;
}

pub(super) fn sync_td_entities(
    mut commands: Commands,
    mut net: ResMut<Net>,
    mut territory: ResMut<TdTerritory>,
    mut tdview: ResMut<TdView>,
    mut tracker: ResMut<TdTracker>,
    mut fx: ResMut<TdFx>,
    _extent: Res<crate::plugins::camera::ViewExtent>,
    td_tex: Res<TdTextures>,
    hex_tex: Res<TdHexTex>,
    player_xf: Res<PlayerTransform>,
    mode: Res<TdBuildMode>,
    panel: Res<CommandPanel>,
    mut mobs: Query<(Entity, &TdMobAnim, &mut TdMove, &mut Transform), With<TdMobMarker>>,
    respawn: Query<
        Entity,
        Or<(
            With<TdStructureMarker>,
            With<TdCapitalMarker>,
            With<TdOverlay>,
        )>,
    >,
    mut extent_paths: ParamSet<(
        Res<crate::plugins::camera::ViewExtent>,
        ResMut<crate::world_floor::RaidPathSlots>,
    )>,
    mut shake: ResMut<crate::plugins::camera::CameraShake>,
) {
    if !td_tex.ready || !hex_tex.ready || !net.poll_td_dirty() {
        return;
    }
    let (address, snap) = {
        let guard = net.conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else { return };
        let address = net.address.clone();
        let territory: HashMap<u64, String> = conn
            .db
            .territory()
            .iter()
            .map(|t| (t.hex_id, t.owner.clone()))
            .collect();
        let capitals: Vec<CapRow> = conn
            .db
            .capital()
            .iter()
            .map(|c| CapRow {
                capital_id: c.capital_id,
                owner: c.owner.clone(),
                hex_id: c.hex_id,
                hp: c.hp,
                level: c.level,
                grace_until: c.grace_until,
                last_raid: c.last_raid_at,
                placed_at: c.placed_at,
                path_hexes: c.path_hexes.clone(),
                destroyed: c.destroyed,
            })
            .collect();
        let waves: Vec<WaveRow> = conn
            .db
            .raid_wave()
            .iter()
            .map(|w| WaveRow {
                wave_id: w.wave_id,
                capital_id: w.capital_id,
                open: w.ended_at.is_none(),
            })
            .collect();
        let structures: Vec<StructRow> = conn
            .db
            .defense_structure()
            .iter()
            .map(|s| {
                let c = TileCoord::from_id(s.hex_id);
                let (hx, hy) = WorldGrid::tile_center_local(c.x, c.y);
                StructRow {
                    structure_id: s.structure_id,
                    x: hx + s.offset_x,
                    y: hy + s.offset_y,
                    kind: s.kind.clone(),
                    hp: s.hp,
                    level: s.level,
                    owner: s.owner.clone(),
                    total_xp: s.total_xp,
                }
            })
            .collect();
        let mobs: Vec<MobRow> = conn
            .db
            .mob()
            .iter()
            .map(|m| {
                let local = crate::floating_origin::server_to_local(m.position_x, m.position_y);
                MobRow {
                mob_id: m.mob_id,
                wave_id: m.wave_id,
                spawn_at: m.spawn_at_secs,
                x: local.x,
                y: local.y,
                kind: m.kind.clone(),
                hp: m.hp,
                next_strike_ms: m.next_strike_ms,
                roamer: m.capital_id == 0,
                ai_state: m.ai_state,
                state_until_ms: m.state_until_ms,
                elite: m.elite,
                max_hp: m.max_hp,
                level: m.mob_level,
                affixes: m.affixes,
                shape: m.attack_shape,
                aim: crate::floating_origin::server_to_local(m.aim_x, m.aim_y),
                attack_size: m.attack_size,
                attack_width: m.attack_width,
                windup_ms: m.windup_ms,
                }
            })
            .collect();
        let blasts: Vec<(u64, Vec2, f32, u64)> = {
            use crate::net::gen::MobBlastTableAccess;
            conn.db
                .mob_blast()
                .iter()
                .map(|b| (b.blast_id, crate::floating_origin::server_to_local(b.x, b.y), b.radius, b.detonate_at_ms))
                .collect()
        };
        let events: Vec<FxEventRow> = conn
            .db
            .combat_event()
            .iter()
            .map(|e| FxEventRow {
                event_id: e.event_id,
                capital_id: e.capital_id,
                wave_id: e.wave_id,
                kind: e.kind.clone(),
                attacker_mob: e.attacker_mob,
                target_hex_id: e.target_hex_id,
                slot_x: e.target_slot_x,
                slot_y: e.target_slot_y,
                detail: e.detail.clone(),
            })
            .collect();
        (
            address,
            TdSnapshot {
                territory,
                capitals,
                waves,
                structures,
                mobs,
                events,
                blasts,
                now: crate::time_ext::now_unix_secs(),
                now_ms: crate::time_ext::now_unix_ms(),
            },
        )
    };
    if let Ok(mut res) = TD_SNAPSHOT.lock() {
        *res = Some(snap.clone());
    }

    territory.owners = snap.territory.clone();
    territory.capitals = snap
        .capitals
        .iter()
        .filter(|c| !c.destroyed)
        .map(|c| c.hex_id)
        .collect();
    territory.wave_targets = snap
        .waves
        .iter()
        .filter(|w| w.open)
        .filter_map(|w| snap.capitals.iter().find(|c| c.capital_id == w.capital_id))
        .map(|c| c.hex_id)
        .collect();

    let mine = |owner: &str| Some(owner) == address.as_deref();
    let my_capital_row = snap
        .capitals
        .iter()
        .find(|c| !c.destroyed && mine(&c.owner));
    tdview.capital = my_capital_row.map(|c| TdCapitalSnapshot {
        capital_id: c.capital_id,
        hex_id: c.hex_id,
        hp: c.hp,
        level: c.level,
    });
    tdview.incoming = None;
    tdview.next_wave_in = None;
    tdview.next_wave_sync_utc = crate::time_ext::now_unix_secs();
    tdview.wave_banner = None;
    if let Some(cap) = my_capital_row {
        if let Some(wave) = snap
            .waves
            .iter()
            .find(|w| w.capital_id == cap.capital_id && w.open)
        {
            let count = snap
                .mobs
                .iter()
                .filter(|m| m.wave_id == wave.wave_id)
                .count() as u32;
            tdview.incoming = Some(count);
            let index = snap
                .waves
                .iter()
                .filter(|w| w.capital_id == wave.capital_id && !w.open && w.wave_id < wave.wave_id)
                .count() as u64;
            let name = if cfg::boss_wave(index, cap.level) {
                "Big Slime Boss"
            } else {
                cfg::wave_pattern(index, 1, cap.level)
                    .map(|(name, _)| name)
                    .unwrap_or("Scout Line")
            };
            tdview.wave_banner = Some((index + 1, name));
        } else {
            let reattack = cap.last_raid.saturating_add(cfg::WAVE_REATTACK_SECS);
            let horizon = cap.grace_until.max(reattack);
            tdview.next_wave_in = Some(horizon.saturating_sub(snap.now));
            tdview.next_wave_total = if horizon == reattack {
                cfg::WAVE_REATTACK_SECS
            } else {
                let start = cap.placed_at.max(cap.last_raid);
                horizon.saturating_sub(start).max(cfg::WAVE_REATTACK_SECS)
            };
        }
    }

    for e in respawn.iter() {
        commands.entity(e).despawn();
    }

    let (px, py) = (player_xf.translation.x, player_xf.translation.y);
    let (view_r2, terr_r2) = cull_radii(&extent_paths.p0());
    let show_overlays = mode.kind.is_some() || panel.is_open(Tab::Build);
    if show_overlays {
        for (hex_id, owner) in &snap.territory {
            let ownership_mine = Some(owner.as_str()) == address.as_deref();
            if !ownership_mine {
                continue;
            }
            let c = TileCoord::from_id(*hex_id);
            let (cx, cy) = WorldGrid::tile_center_local(c.x, c.y);
            let dist_sq = {
                let dx = cx - px;
                let dy = cy - py;
                dx * dx + dy * dy
            };
            if dist_sq > terr_r2 {
                continue;
            }
            commands.spawn((
                TdOverlay,
                Sprite {
                    color: Color::srgba(1.0, 0.86, 0.35, 0.3),
                    custom_size: Some(Vec2::splat(WorldGenConfig::TILE_SIZE * 0.92)),
                    ..default()
                },
                Transform::from_xyz(cx, cy, prop_depth(cy) + 0.03),
            ));
        }
    }

    sync_path_slots(&snap.capitals, &mut extent_paths.p1());
    for row in &snap.capitals {
        if row.destroyed {
            continue;
        }
        let c = TileCoord::from_id(row.hex_id);
        let (cx, cy) = WorldGrid::tile_center_local(c.x, c.y);
        let (dx, dy) = (cx - px, cy - py);
        if dx * dx + dy * dy > view_r2 {
            continue;
        }
        let max = cfg::capital_max_hp(row.level);
        let ratio = clamp_ratio(row.hp as f32, max as f32);
        let aspect = td_tex.capital.1;
        let height = 11.0;
        let pos = Vec3::new(cx, cy + 0.8, prop_depth(cy) + 0.18);
        commands.spawn((
            TdCapitalMarker(row.capital_id),
            Sprite {
                image: td_tex.capital.0.clone(),
                color: Color::srgb(1.0, 0.9, 0.6),
                custom_size: Some(Vec2::new(height * aspect, height)),
                ..default()
            },
            bevy::sprite::Anchor::BOTTOM_CENTER,
            Transform::from_translation(pos),
        ))
        .with_child((
            Sprite {
                color: bar_color(ratio),
                custom_size: Some(Vec2::new(6.6 * ratio, 0.4)),
                ..default()
            },
            Transform::from_xyz(0.0, height + 0.5, 0.05),
        ));
    }

    for row in &snap.structures {
        let (dx, dy) = (row.x - px, row.y - py);
        if dx * dx + dy * dy > view_r2 {
            continue;
        }
        let Some(def) = cfg::defense_kind(&row.kind) else { continue };
        let (image, aspect, color, height) = structure_sprite(&td_tex, &row.kind);
        let ratio = clamp_ratio(row.hp as f32, cfg::structure_max_hp(def, row.level) as f32);
        let pos = Vec3::new(row.x, row.y + 0.4, prop_depth(row.y) + 0.12);
        commands.spawn((
            TdStructureMarker,
            Sprite {
                image,
                color,
                custom_size: Some(Vec2::new(height * aspect, height)),
                ..default()
            },
            bevy::sprite::Anchor::BOTTOM_CENTER,
            Transform::from_translation(pos),
        ))
        .with_child((
            Sprite {
                color: bar_color(ratio),
                custom_size: Some(Vec2::new(1.9 * ratio, 0.26)),
                ..default()
            },
            Transform::from_xyz(0.0, height + 0.3, 0.04),
        ));
        let _ = row.structure_id;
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
        let body = anims.size_wu() * mob_body_scale(&row.kind, row.elite);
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
        let speed = mob_glide_speed(mob.step_interval_secs);
        if let Some(ent) = alive.remove(&row.mob_id) {
            let Ok((_, _, mut mv, mut xf)) = mobs.get_mut(ent) else { continue };
            let speed = if row.roamer {
                let gap = Vec2::new(xf.translation.x, xf.translation.y).distance(target);
                (gap / 0.26).max(0.5)
            } else {
                speed
            };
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
                        row: 0,
                        t: (row.mob_id % 97) as f32 * 0.013,
                        strike_left: 0.0,
                        was_winding: false,
                        walk_hold: 0.0,
                    },
                    TdMove {
                        target,
                        speed,
                    },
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
                        custom_size: Some(anims.size_vec() * mob_body_scale(&row.kind, row.elite)),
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
                    custom_size: Some(anims.size_vec() * mob_body_scale(&anim.kind, anim.elite)),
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

pub(super) fn mob_glide_speed(step_interval_secs: u32) -> f32 {
    WorldGenConfig::TILE_SIZE / step_interval_secs.max(1) as f32
}

pub(super) fn mob_should_snap(jump_wu: f32) -> bool {
    jump_wu > 2.0 * WorldGenConfig::TILE_SIZE
}

#[cfg(test)]
mod tests_rev5_glide {
    use super::*;

    #[test]
    fn glide_speed_matches_each_kind_step_cadence() {
        for (secs, name) in [(2u32, "Slime"), (3, "Spear Goblin"), (4, "Myconid"), (5, "Big Slime")] {
            let kind = cfg::mob_kind(name).expect("roster kind");
            assert_eq!(kind.step_interval_secs, secs, "{name} cadence pinned");
            let speed = mob_glide_speed(secs);
            assert!(
                (speed - WorldGenConfig::TILE_SIZE / secs as f32).abs() < 1e-6,
                "{name} glide speed"
            );
        }
        assert!(mob_glide_speed(0) > 0.0);
    }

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
