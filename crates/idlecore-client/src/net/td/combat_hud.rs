use super::*;

#[derive(Component)]
pub struct TdWellnessRoot;

#[derive(Component)]
pub struct TdHpFill;

#[derive(Component)]
pub struct TdHpTxt;

#[derive(Component)]
pub struct TdWeaponTxt;

#[derive(Component)]
pub struct TdDashTxt;

#[derive(Component)]
pub struct TdVeilRoot;

#[derive(Component)]
pub struct TdVeilTxt;

pub(super) fn combat_hp_ratio(hp: u32, max: u32) -> f32 {
    clamp_ratio(hp as f32, max as f32)
}

pub(super) fn next_owned_tier(current: u8, owned_mask: u16) -> u8 {
    let owned = owned_mask | 0b1;
    if (current + 1..=5).find(|&t| owned & (1 << t) != 0).is_none() {
        (0..current).find(|&t| owned & (1 << t) != 0).unwrap_or(current)
    } else {
        (current + 1..=5).find(|&t| owned & (1 << t) != 0).unwrap() as u8
    }
}

pub(super) fn spawn_td_wellness(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: bevy::text::FontSource = asset_server.load("fonts/PixelifySans.ttf").into();

    commands
        .spawn((
            Name::new("td_wellness"),
            TdWellnessRoot,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(16.0),
                right: Val::Px(16.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: Val::Px(4.0),
                padding: UiRect::all(Val::Px(8.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.13, 0.09, 0.07, 0.85)),
            BorderColor::all(Color::srgb(0.6, 0.15, 0.15)),
        ))
        .with_children(|parent| {
            parent.spawn((
                TdWeaponTxt,
                Text::default(),
                TextFont { font: font.clone(), font_size: 12.0.into(), ..default() },
                TextColor(Color::srgb(1.0, 0.9, 0.5)),
            ));
            parent
                .spawn((
                    Node {
                        width: Val::Px(260.0),
                        height: Val::Px(16.0),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)),
                ))
                .with_child((
                    TdHpFill,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(16.0),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.25, 0.9, 0.3)),
                ));
            parent.spawn((
                TdHpTxt,
                Text::default(),
                TextFont { font: font.clone(), font_size: 15.0.into(), ..default() },
                TextColor(Color::WHITE),
            ));
            parent.spawn((
                TdDashTxt,
                Text::default(),
                TextFont { font: font.clone(), font_size: 12.0.into(), ..default() },
                TextColor(Color::srgb(0.55, 0.85, 1.0)),
            ));
        });

    commands
        .spawn((
            Name::new("td_death_veil"),
            TdVeilRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.0, 0.04, 0.65)),
            GlobalZIndex(50),
        ))
        .with_children(|parent| {
            parent.spawn((
                TdVeilTxt,
                Text::new("You fell."),
                TextFont { font, font_size: 26.0.into(), ..default() },
                TextColor(Color::WHITE),
                TextLayout::new(Justify::Center, bevy::text::LineBreak::NoWrap),
            ));
        });
}

pub(super) fn update_combat_hud(
    time: Res<Time>,
    inv: Res<crate::inventory::Inventory>,
    player: Query<&crate::player::ClientPlayer>,
    net: Option<Res<crate::net::plugin::Net>>,
    mut throttle: Local<f32>,
    mut ps: ParamSet<(
        Query<(&mut Node, &mut BackgroundColor), With<TdHpFill>>,
        Query<&mut Node, With<TdVeilRoot>>,
        Query<&mut Text, With<TdHpTxt>>,
        Query<&mut Text, With<TdWeaponTxt>>,
        Query<&mut Text, With<TdDashTxt>>,
        Query<&mut Text, With<TdVeilTxt>>,
    )>,
) {
    *throttle += time.delta_secs();
    if *throttle < 0.1 {
        return;
    }
    *throttle = 0.0;
    let Ok(p) = player.single() else { return };
    let now = unix_now_secs();

    let known = net
        .as_ref()
        .map(|n| n.address.is_some())
        .unwrap_or(false);
    if !known {
        if let Ok(mut text) = ps.p2().single_mut() {
            **text = String::new();
        }
        if let Ok(mut text) = ps.p3().single_mut() {
            **text = String::new();
        }
        if let Ok(mut node) = ps.p1().single_mut() {
            if node.display != Display::None {
                node.display = Display::None;
            }
        }
        return;
    }

    if p.death_until_utc > now {
        if let Ok(mut node) = ps.p1().single_mut() {
            if node.display != Display::Flex {
                node.display = Display::Flex;
            }
        }
        if let Ok(mut text) = ps.p5().single_mut() {
            **text = format!("You fell. Respawning in {}s", p.death_until_utc - now);
        }
        return;
    }
    if let Ok(mut node) = ps.p1().single_mut() {
        if node.display != Display::None {
            node.display = Display::None;
        }
    }

    let max = idlecore_core::player_combat::player_max_hp(p.level) + p.gear_hp;
    let hp = if p.hp == 0 { max } else { p.hp };
    let ratio = combat_hp_ratio(hp, max);
    if let Ok((mut node, mut bg)) = ps.p0().single_mut() {
        if node.width != Val::Percent(ratio * 100.0) {
            node.width = Val::Percent(ratio * 100.0);
        }
        *bg = BackgroundColor(hp_bar_color(ratio));
    }
    let in_combat = p.hostile_until_utc > now;
    if let Ok(mut text) = ps.p2().single_mut() {
        **text = format!(
            "Vida {hp} / {max}{}",
            if in_combat { "  (em combate)" } else { "  +" }
        );
    }
    if let Ok(mut text) = ps.p3().single_mut() {
        let arrows = match p.weapon_def().ammo {
            Some(ammo) => inv.counts.get(ammo).copied().unwrap_or(0).to_string(),
            None => String::new(),
        };
        let ammo_note = if arrows.is_empty() {
            String::new()
        } else {
            format!(" · {arrows} {}", p.weapon_def().ammo.unwrap_or(""))
        };
        **text = format!("Wpn: {}{}", p.weapon_def().name, ammo_note);
    }
    if let Ok(mut text) = ps.p4().single_mut() {
        let fine_left = p.dodge_cd_until_ms.saturating_sub(unix_ms());
        **text = if fine_left > 0 {
            format!("Esquiva [Espaço] · {}ms", fine_left)
        } else {
            "Esquiva [Espaço]".to_string()
        };
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn td_combat_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    widgets: Query<&Interaction>,
    mut mode_panel: ParamSet<(Res<TdBuildMode>, Res<CommandPanel>, Res<crate::plugins::camera::CameraZoom>)>,
    mobs: Query<(&TdMobAnim, &Transform), With<TdMobMarker>>,
    mut net: ResMut<Net>,
    player_xf: Res<PlayerTransform>,
    mut orientation: ResMut<crate::player::PlayerOrientation>,
    mut p: Query<&mut crate::player::ClientPlayer>,
    rows: Res<TdStructRows>,
    td_tex: Res<TdTextures>,
    mut skins: ResMut<crate::skins::PlayerSkins>,
    minimap_state: Res<crate::minimap::MinimapState>,
    _fx: ResMut<TdFx>,
) {
    if net.address.is_none() {
        return;
    }
    let armed_build = mode_panel.p0().kind.is_some();
    let panel_open = mode_panel.p1().open || mode_panel.p1().is_open(Tab::Build);
    let Ok(mut player) = p.single_mut() else { return };
    let now = unix_now_secs();
    if player.death_until_utc > now {
        return;
    }

    let ground_zoom = mode_panel.p2().scale >= crate::world_map::SHOW_BELOW_ZOOM;
    let now_ms = unix_ms();
    let swing_busy = now_ms < player.attack_cd_until_ms;
    if let Some((angle, queued_at)) = skins.buffered_attack {
        if (now_ms as f64 / 1000.0) - queued_at > 0.5 {
            skins.buffered_attack = None;
        } else if !armed_build && !panel_open && !swing_busy {
            skins.buffered_attack = None;
            fire_player_strike(
                &mut skins,
                &mut orientation,
                &mut net,
                &mut *player,
                angle,
            );
        }
    }

    let special_pressed = keys.just_pressed(KeyCode::KeyQ)
        || (ground_zoom && mouse.just_pressed(MouseButton::Right));
    if special_pressed && !armed_build && !panel_open && player.special_cd_until_ms <= now_ms {
        let angle = cursor_angle(&windows, &cameras, &player_xf).unwrap_or(orientation.facing_angle);
        fire_player_special(&mut skins, &mut orientation, &mut net, &mut player, angle);
    }

    if keys.just_pressed(KeyCode::KeyF) && !armed_build {
        let angle = orientation.facing_angle;
        if swing_busy {
            skins.buffered_attack = Some((angle, now_ms as f64 / 1000.0));
        } else {
            fire_player_strike(
                &mut skins,
                &mut orientation,
                &mut net,
                &mut *player,
                angle,
            );
        }
    }

    if keys.just_pressed(KeyCode::KeyC) {
        let owned = player.weapons_owned | 0b1;
        let next = next_owned_tier(player.weapon, owned);
        let tx = net.sender();
        send_reducer(&mut net, |r| {
            r.equip_weapon_then(next, reducer_report("equip", tx.clone(), 0))
        });
    }
    if keys.just_pressed(KeyCode::KeyV) && player.weapon < 5 {
        let next = player.weapon + 1;
        let tx = net.sender();
        send_reducer(&mut net, |r| {
            r.equip_weapon_then(next, reducer_report("equip", tx.clone(), 0))
        });
    }

    if armed_build || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    if panel_open {
        return;
    }
    if widgets.iter().any(|i| matches!(i, Interaction::Hovered | Interaction::Pressed)) {
        return;
    }
    if crate::minimap::cursor_on_minimap(&windows, &minimap_state) {
        return;
    }
    let Ok(window) = windows.single() else { return };
    let Some(cursor) = window.cursor_position() else { return };
    let Ok((camera, cam_xf)) = cameras.single() else { return };
    let Ok(world) = camera.viewport_to_world_2d(cam_xf, cursor) else { return };
    let world = Vec2::new(world.x, world.y);
    let me = Vec2::new(player_xf.translation.x, player_xf.translation.y);
    let structure_hit = rows.rows.iter().any(|row| {
        cfg::defense_kind(&row.kind).is_some()
            && {
                let (_, aspect, _, height) = structure_sprite(&td_tex, &row.kind);
                structure_cursor_hit(world, row.x, row.y, aspect, height)
            }
    });
    if structure_hit {
        return;
    }
    let reach =
        (player.weapon_def().range_hexes.max(1) as f32) * WorldGenConfig::TILE_SIZE * 1.6;
    let target = mobs
        .iter()
        .map(|(a, t)| (a.mob_id, Vec2::new(t.translation.x, t.translation.y + 1.6)))
        .min_by(|a, b| (a.1 - world).length().total_cmp(&(b.1 - world).length()))
        .filter(|(_, mob_pos)| {
            (mob_pos - world).length() < 2.4
                && (mob_pos - me).length() <= reach + WorldGenConfig::TILE_SIZE
        })
        .map(|(_, pos)| pos)
        .unwrap_or(world);
    let angle = (target - me).y.atan2((target - me).x);
    orientation.facing_angle = angle;
    if swing_busy {
        skins.buffered_attack = Some((angle, now_ms as f64 / 1000.0));
    } else {
        fire_player_strike(
            &mut skins,
            &mut orientation,
            &mut net,
            &mut *player,
            angle,
        );
    }
}

pub(super) fn fire_player_strike(
    skins: &mut crate::skins::PlayerSkins,
    orientation: &mut crate::player::PlayerOrientation,
    net: &mut Net,
    player: &mut crate::player::ClientPlayer,
    angle: f32,
) {
    if out_of_ammo(net, player) {
        return;
    }
    orientation.facing_angle = angle;
    crate::skins::start_attack(
        skins,
        crate::skins::AttackAnim::of_weapon(player.weapon_def().anim),
    );
    let now_ms = unix_ms();
    let w = player.weapon_def();
    let class = idlecore_core::action_combat::weapon_class(w.anim);
    let step = idlecore_core::action_combat::next_combo_step(player.combo_step, player.combo_until_ms, now_ms);
    let sw = idlecore_core::action_combat::combo_swing(class, step, w.cd_secs >= 2);
    player.combo_step = step;
    player.move_lock_until_ms = now_ms + sw.commit_ms;
    player.attack_cd_until_ms = now_ms + sw.recovery_ms;
    player.combo_until_ms = now_ms + sw.recovery_ms + idlecore_core::action_combat::COMBO_WINDOW_MS;
    crate::net::telegraph::queue_swing(Vec2::new(player.position.x, player.position.y), angle, sw, step);
    let tx = net.sender();
    if class != idlecore_core::action_combat::WeaponClass::Ranged {
        let me = Vec2::new(player.position.x, player.position.y);
        if let Some((sx, sy)) = crate::net::plugin::scenery_tree_in_swing(net, me, angle) {
            let chop_tx = tx.clone();
            send_reducer(net, |r| r.chop_scenery_then(sx, sy, reducer_report("chop", chop_tx, 0)));
        }
    }
    send_reducer(net, |r| {
        r.player_strike_then(angle, reducer_report("attack", tx, 0))
    });
}

pub(super) fn out_of_ammo(net: &mut Net, player: &crate::player::ClientPlayer) -> bool {
    let Some(ammo) = player.weapon_def().ammo else { return false };
    if crate::inventory::ammo_count(ammo) > 0 {
        return false;
    }
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let now = unix_ms();
    if now.saturating_sub(LAST.load(std::sync::atomic::Ordering::Relaxed)) > 1500 {
        LAST.store(now, std::sync::atomic::Ordering::Relaxed);
        net.push(crate::net::plugin::NetEvent::ServerMessage(format!(
            "Sem {ammo}s! Crie na forja (G) ou troque de arma na hotbar."
        )));
    }
    true
}

pub(super) fn fire_player_special(
    skins: &mut crate::skins::PlayerSkins,
    orientation: &mut crate::player::PlayerOrientation,
    net: &mut Net,
    player: &mut crate::player::ClientPlayer,
    angle: f32,
) {
    if out_of_ammo(net, player) {
        return;
    }
    orientation.facing_angle = angle;
    crate::skins::start_attack(
        skins,
        crate::skins::AttackAnim::of_weapon(player.weapon_def().anim),
    );
    let now_ms = unix_ms();
    let class = idlecore_core::action_combat::weapon_class(player.weapon_def().anim);
    let sw = idlecore_core::action_combat::special_swing(class);
    player.special_cd_until_ms = now_ms + idlecore_core::action_combat::SPECIAL_CD_MS;
    player.attack_cd_until_ms = now_ms + sw.recovery_ms;
    player.move_lock_until_ms = now_ms + sw.commit_ms;
    player.dodge_until_ms = player.dodge_until_ms.max(now_ms + idlecore_core::action_combat::SPECIAL_IFRAME_MS);
    player.combo_step = 0;
    player.combo_until_ms = 0;
    crate::net::telegraph::queue_swing(Vec2::new(player.position.x, player.position.y), angle, sw, 9);
    let tx = net.sender();
    send_reducer(net, |r| {
        r.player_special_then(angle, reducer_report("special", tx, 0))
    });
}

pub(super) fn cursor_angle(
    windows: &Query<&Window>,
    cameras: &Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    player_xf: &PlayerTransform,
) -> Option<f32> {
    let window = windows.single().ok()?;
    let cursor = window.cursor_position()?;
    let (camera, cam_xf) = cameras.single().ok()?;
    let world = camera.viewport_to_world_2d(cam_xf, cursor).ok()?;
    let d = world - Vec2::new(player_xf.translation.x, player_xf.translation.y);
    (d.length() > 0.01).then(|| d.y.atan2(d.x))
}

pub(super) fn unix_ms() -> u64 {
    crate::time_ext::now_unix_ms()
}
