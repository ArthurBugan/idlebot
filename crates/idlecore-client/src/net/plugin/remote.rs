use super::*;

#[derive(Component)]
pub struct RemotePlayerMarker(pub String, pub String);

#[derive(Component)]
pub struct Nameplate;

pub const NAMEPLATE_SCALE: f32 = 0.034;
pub const LIVE_NAME_ZOOM: f32 = 20.0;

pub fn nameplate_scale(live: bool) -> f32 {
    if live { live_name_scale(LIVE_NAME_ZOOM) } else { NAMEPLATE_SCALE }
}

pub fn live_name_scale(zoom: f32) -> f32 {
    (NAMEPLATE_SCALE * LIVE_NAME_ZOOM / zoom.max(1.0)).clamp(0.026, 0.07)
}

pub fn nameplate(name: &str, level: u32) -> String {
    format!("{name} · Nv {}", level.max(1))
}

#[derive(Component, Clone)]
pub(crate) struct MarkerMove {
    pub(super) target: Vec3,
    pub(super) speed: f32,
    pub(super) last_seen: Instant,
    pub(super) gap: f32,
}

pub const GAP_START: f32 = 0.25;
pub const GAP_MAX: f32 = 0.6;
pub const GLIDE_SLACK: f32 = 1.15;
pub const SNAP_DIST: f32 = 400.0;

pub fn next_gap(prev: f32, observed: f32) -> f32 {
    let o = observed.clamp(INTERP_MIN_SECS, GAP_MAX);
    prev + (o - prev) * 0.3
}

pub fn glide_speed(dist: f32, gap: f32) -> f32 {
    dist / (gap.max(INTERP_MIN_SECS) * GLIDE_SLACK)
}

pub(crate) fn shift_origin_caches(
    mut shifted: MessageReader<crate::floating_origin::OriginShifted>,
    mut net: ResMut<Net>,
    mut pos_sync: ResMut<PositionSync>,
    mut markers: Query<&mut MarkerMove>,
) {
    for crate::floating_origin::OriginShifted { delta } in shifted.read().copied() {
        if let Some(p) = pos_sync.last_pos.as_mut() {
            *p += delta;
        }
        for snap in net.players.values_mut() {
            snap.x += delta.x;
            snap.y += delta.y;
        }
        for mut m in &mut markers {
            m.target += delta.extend(0.0);
        }
    }
}

pub(super) const INTERP_MIN_SECS: f32 = 0.05;


pub(super) fn animate_remote_markers(
    time: Res<Time>,
    mut markers: Query<(&mut Transform, &mut MarkerMove), With<RemotePlayerMarker>>,
) {
    let dt = time.delta_secs();
    for (mut transform, interp) in &mut markers {
        let delta = interp.target - transform.translation;
        let dist = delta.length();
        if dist <= 0.001 {
            continue;
        }
        let step = (interp.speed * dt).min(dist);
        transform.translation += delta / dist * step;
    }
}

pub(super) fn sync_remote_players(
    mut net: ResMut<Net>,
    mut player: Query<&mut ClientPlayer>,
    mut bodies: Query<&mut Transform, (With<PhysicsBody>, Without<RemotePlayerMarker>)>,
    mut skins: ResMut<crate::skins::PlayerSkins>,
    mut player_transform: ResMut<crate::player::PlayerTransform>,
    mut pos_sync: ResMut<PositionSync>,
    mut commands: Commands,
    mut markers: Query<(
        Entity,
        &RemotePlayerMarker,
        &mut Transform,
        Option<&mut MarkerMove>,
        Option<&mut crate::skins::RemoteSkin>,
    )>,
) {
    let Some(mine) = net.address.clone() else {
        if let Some(mut p) = player.single_mut().ok().filter(|p| p.position_restored) {
            p.position_restored = false;
            p.velocity = Vec2::ZERO;
        }
        for (e, ..) in &markers {
            commands.entity(e).despawn();
        }
        return;
    };

    if !net.poll_players_dirty() && !net.players.is_empty() {
        return;
    }
    let own_hex = player.single().ok().filter(|p| p.position_restored && !crate::stream::on()).map(|p| idlecore_core::grid::world_pos_to_tile(p.position.x, p.position.y, WorldGenConfig::TILE_SIZE));
    let (rows, casting): (Vec<Player>, std::collections::HashSet<String>) = {
        let conn_guard = net.conn.lock().unwrap();
        let Some(conn) = conn_guard.as_ref() else {
            return;
        };
        use crate::net::gen::FishingCastTableAccess;
        (conn.db.player().iter().collect(), conn.db.fishing_cast().iter().map(|c| c.address).collect())
    };
    let tx = net.sender();
    let mut known: std::collections::HashSet<String> = std::collections::HashSet::new();
    for row in &rows {
        if row.address.eq_ignore_ascii_case(mine.as_str()) {
            if let Ok(mut p) = player.single_mut() {
                let old_level = if p.position_restored { p.level } else { row.level };
                if row.last_action_at > p.last_action_seen {
                    p.last_action_seen = row.last_action_at;
                    p.action_cd_until_utc = row.last_action_at
                        + idlecore_core::actions::ACTION_COOLDOWN_SECS;
                }
                p.gold = row.gold;
                p.xp = idlecore_core::progression::on_curve(row.total_xp, row.xp_curve);
                p.level = row.level;
                p.eco_points = row.eco_points as u64;
                p.hp = row.player_hp;
                p.weapon = row.weapon;
                p.weapons_owned = row.weapons_owned;
                p.attack_cd_until_utc = row.attack_cd_until;
                p.dash_cd_until_utc = row.dash_cd_until;
                p.dash_until_utc = row.dash_until;
                p.hostile_until_utc = row.hostile_until;
                p.death_until_utc = row.death_until;
                p.grace_until_utc = row.grace_until;
                p.rested_until_utc = row.rested_until;
                p.poisoned_until_utc = row.poisoned_until;
                p.move_lock_until_ms = row.move_lock_until_ms;
                p.dodge_until_ms = row.dodge_until_ms;
                p.empowered_until_ms = row.empowered_until_ms;
                p.attack_cd_until_ms = p.attack_cd_until_ms.max(row.attack_cd_until_ms);
                if row.combo_until_ms >= p.combo_until_ms {
                    p.combo_step = row.combo_step;
                    p.combo_until_ms = row.combo_until_ms;
                }
                p.special_cd_until_ms = p.special_cd_until_ms.max(row.special_cd_until_ms);
                p.dodge_cd_until_ms = p.dodge_cd_until_ms.max(row.dodge_cd_until_ms);
                p.gear_dmg = row.gear_dmg;
                p.gear_def = row.gear_def;
                p.gear_hp = row.gear_hp;
                p.gear_crit = row.gear_crit;
                let mount = crate::mounts::of_name(&row.vehicle);
                if crate::mounts::must_snap(p.owned_vehicle.as_ref(), mount.as_ref(), crate::mounts::afloat(p.position.truncate())) {
                    p.position_restored = false;
                    p.velocity = Vec2::ZERO;
                    crate::places::travel::release();
                }
                p.owned_vehicle = mount;
                p.avatar = row.avatar.clone();
                crate::skins::set_skin_by_name(&mut skins, idlecore_core::social::hero_of(&row.address, &row.avatar));
                if !p.position_restored {
                    let local = crate::floating_origin::server_to_local(
                        row.position_x,
                        row.position_y,
                    );
                    if let Ok(mut t) = bodies.single_mut() {
                        t.translation = Vec3::new(
                            local.x,
                            local.y,
                            crate::world_floor::prop_depth(local.y) + 0.5,
                        );
                    }
                    p.position = local.extend(0.0);
                    p.current_hex = Some(crate::player::CurrentHex {
                        x: row.hex_q,
                        y: row.hex_r,
                    });
                    player_transform.translation = p.position;
                    p.position_restored = true;
                    pos_sync.last_send = Instant::now();
                    pos_sync.last_pos = Some(local);
                    let _ = tx.send(NetEvent::ServerMessage(format!(
                        "session restored: position ({:.0},{:.0}) hex ({},{})",
                        row.position_x, row.position_y, row.hex_q, row.hex_r
                    )));
                }
                if row.level > old_level {
                    let _ = tx.send(NetEvent::Notice(format!(
                        "Você subiu para o nível {}!",
                        row.level
                    )));
                }
            }
            continue;
        }
        let there = TileCoord::from_id(row.hex_id);
        if idlecore_core::live::is_camera(&row.address) || !shown(own_hex, (there.x, there.y), &row.status) {
            continue;
        }
        known.insert(row.address.clone());
        let local = crate::floating_origin::server_to_local(row.position_x, row.position_y);
        net.players.insert(
            row.address.clone(),
            ServerPlayerSnapshot {
                x: local.x,
                y: local.y,
                online: idlecore_core::combat_event::PlayerStatus::is_online(&row.status),
            },
        );
        let pos = Vec3::new(
            local.x,
            local.y,
            crate::world_floor::prop_depth(local.y) + 0.4,
        );
        let mut found = false;
        for (entity, marker, mut transform, interp_slot, remote_skin) in markers.iter_mut() {
            if marker.0 == row.address {
                if marker.1 != nameplate(row.display_name.as_deref().unwrap_or(&row.address), row.level) {
                    commands.entity(entity).despawn();
                    break;
                }
                if let Some(mut rs) = remote_skin {
                    let hero = idlecore_core::social::hero_of(&row.address, &row.avatar);
                    if rs.character != hero {
                        rs.character = hero.to_string();
                        rs.applied = false;
                    }
                    if rs.look != row.armor_look {
                        rs.look = row.armor_look;
                    }
                    let mount = crate::mounts::of_name(&row.vehicle);
                    if rs.mount != mount {
                        rs.mount = mount;
                        rs.applied = false;
                    }
                    let dead = row.death_until > crate::time_ext::now_unix_secs();
                    if rs.dead != dead {
                        rs.dead = dead;
                    }
                    let fishing = casting.contains(&row.address);
                    if rs.fishing != fishing {
                        rs.fishing = fishing;
                    }
                    if row.attack_cd_until_ms > rs.attack_mark {
                        if rs.attack_mark != 0 && !dead {
                            let w = idlecore_core::player_combat::weapon(row.weapon)
                                .unwrap_or(&idlecore_core::player_combat::weapons()[0]);
                            rs.attack = Some((crate::skins::AttackAnim::of_weapon(w.anim), 0.0));
                            rs.aim = row.strike_angle;
                            rs.attack_span = idlecore_core::action_combat::weapon_swing(w.anim, row.combo_step).recovery_ms as f32 / 1000.0;
                        }
                        rs.attack_mark = row.attack_cd_until_ms;
                    }
                }
                let now = Instant::now();
                let mut interp = match &interp_slot {
                    Some(i) => (**i).clone(),
                    None => MarkerMove {
                        target: pos,
                        speed: 0.0,
                        last_seen: now,
                        gap: GAP_START,
                    },
                };
                if interp_slot.is_some() && (pos.xy() - interp.target.xy()).length() < 1e-3 {
                    if let Some(mut slot) = interp_slot {
                        slot.target.z = pos.z;
                    }
                    found = true;
                    break;
                }
                let dist = (pos - transform.translation).length();
                let since = now.saturating_duration_since(interp.last_seen).as_secs_f32();
                interp.gap = next_gap(interp.gap, since);
                interp.speed = glide_speed(dist, interp.gap);
                if dist > SNAP_DIST {
                    transform.translation = pos;
                }
                interp.target = pos;
                interp.last_seen = now;
                if let Some(mut slot) = interp_slot {
                    *slot = interp;
                } else {
                    commands.entity(entity).insert(interp);
                }
                found = true;
                break;
            }
        }
        if found {
            continue;
        }
        let name = nameplate(row.display_name.as_deref().unwrap_or(&row.address), row.level);
        commands
            .spawn((
                RemotePlayerMarker(row.address.clone(), name.clone()),
                MarkerMove {
                    target: pos,
                    speed: 0.0,
                    last_seen: Instant::now(),
                    gap: GAP_START,
                },
                Sprite {
                    color: Color::NONE,
                    custom_size: Some(Vec2::splat(1.0)),
                    ..default()
                },
                bevy::sprite::Anchor::default(),
                crate::skins::RemoteSkin { look: row.armor_look, ..crate::skins::RemoteSkin::for_player(&row.address, &row.avatar) },
                Transform::from_translation(pos),
            ))
            .with_children(|c| {
                c.spawn((
                    Nameplate,
                    Text2d::new(name),
                    TextFont { font_size: bevy::text::FontSize::Px(28.0), ..default() },
                    TextColor(Color::srgb(0.85, 0.95, 1.0)),
                    Transform::from_xyz(0.0, crate::player::PLAYER_SIZE * 0.78, 1.0).with_scale(Vec3::splat(nameplate_scale(crate::stream::on()))),
                ));
            });
    }

    net.players.retain(|k, _| known.contains(k));

    for (entity, marker, _, _, _) in markers.iter_mut() {
        if !known.contains(&marker.0) {
            commands.entity(entity).despawn();
        }
    }
}


pub(super) const SEE_PLAYERS_TILES: i32 = crate::net::region::REGION_RADIUS;

pub(super) fn shown(me: Option<(i32, i32)>, there: (i32, i32), status: &str) -> bool {
    idlecore_core::combat_event::PlayerStatus::is_online(status)
        && me.is_none_or(|m| (m.0 - there.0).abs().max((m.1 - there.1).abs()) <= SEE_PLAYERS_TILES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_names_are_bigger_so_phones_can_read_them() {
        assert!(live_name_scale(10.0) > live_name_scale(25.0));
        assert!(live_name_scale(25.0) <= NAMEPLATE_SCALE);
        assert!(live_name_scale(0.0) <= 0.07);
        assert_eq!(nameplate("Ana", 0), "Ana · Nv 1");
    }
}

#[cfg(test)]
mod glide_tests {
    use super::*;

    #[test]
    fn the_glide_learns_the_update_rhythm_and_never_rushes_ahead() {
        let mut g = GAP_START;
        for _ in 0..20 {
            g = next_gap(g, 0.3);
        }
        assert!((g - 0.3).abs() < 0.01);
        assert!(next_gap(g, 0.001) > 0.2, "one fast update does not make everyone sprint");
        assert!(next_gap(g, 5.0) <= GAP_MAX);
        let speed = glide_speed(3.0, 0.25);
        assert!(3.0 / speed > 0.25, "it arrives a little after the next update, so it keeps moving");
    }
}
