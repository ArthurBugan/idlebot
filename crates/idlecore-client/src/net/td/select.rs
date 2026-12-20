use super::*;

pub(super) fn structure_cursor_hit(
    cursor: Vec2,
    sx: f32,
    sy: f32,
    aspect: f32,
    height: f32,
) -> bool {
    let w = height * aspect;
    let y0 = sy + 0.4 - 0.55;
    let y1 = sy + 0.4 + height;
    let rect = cursor.x >= sx - w * 0.5
        && cursor.x <= sx + w * 0.5
        && cursor.y >= y0
        && cursor.y <= y1;
    rect || structure_hex_hit(cursor, sx, sy)
}

pub(super) fn structure_hex_hit(cursor: Vec2, sx: f32, sy: f32) -> bool {
    (cursor.x - sx).abs() <= WorldGenConfig::TILE_SIZE * 0.5
        && (cursor.y - sy).abs() <= WorldGenConfig::TILE_SIZE * 0.5
}

pub(super) fn range_square_side(range_hexes: i32) -> f32 {
    (2 * range_hexes.max(0) + 1) as f32 * WorldGenConfig::TILE_SIZE
}

pub(super) fn selection_ring_color(owner: Option<&str>, address: Option<&str>) -> Color {
    let mine = owner.is_some() && owner == address;
    if mine {
        Color::srgba(0.3, 1.0, 0.55, 0.85)
    } else {
        Color::srgba(0.75, 0.87, 0.95, 0.7)
    }
}

pub(super) fn remove_refund_preview(kind: &cfg::DefenseKind) -> String {
    let parts: Vec<String> = kind
        .cost
        .iter()
        .filter_map(|(item, qty)| {
            let half = *qty / 2;
            (half > 0).then(|| format!("{}×{}", item, half))
        })
        .collect();
    if parts.is_empty() {
        "Devolve: nada".to_string()
    } else {
        format!("Devolve: {}", parts.join(", "))
    }
}

pub(super) fn td_structure_pick(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    widgets: Query<&Interaction>,
    mode: Res<TdBuildMode>,
    panel: Res<CommandPanel>,
    rows: Res<TdStructRows>,
    mut select: ResMut<TdSelect>,
    td_tex: Res<TdTextures>,
    net: Res<Net>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        select.sid = None;
        select.confirm_remove = false;
        return;
    }
    if mode.kind.is_some() || panel.is_open(Tab::Build) {
        if select.sid.is_some() {
            select.sid = None;
            select.confirm_remove = false;
        }
        return;
    }
    if !(mouse.just_pressed(MouseButton::Left)) || net.address.is_none() {
        return;
    }
    let Ok(window) = windows.single() else { return };
    let Some(cursor) = window.cursor_position() else { return };
    if widgets.iter().any(|i| {
        matches!(i, Interaction::Hovered | Interaction::Pressed)
    }) {
        return;
    }
    let Ok((camera, cam_xf)) = cameras.single() else { return };
    let Ok(world) = camera.viewport_to_world_2d(cam_xf, cursor) else { return };
    let world = Vec2::new(world.x, world.y);
    let hit = rows
        .rows
        .iter()
        .filter(|row| {
            let Some(_def) = cfg::defense_kind(&row.kind) else { return false };
            let (_, aspect, _, height) = structure_sprite(&td_tex, &row.kind);
            structure_cursor_hit(world, row.x, row.y, aspect, height)
        })
        .min_by_key(|row| {
            let d = (Vec2::new(row.x, row.y) - world).length();
            (d * 1000.0) as u64
        })
        .map(|row| row.structure_id);
    match hit {
        Some(sid) if select.sid == Some(sid) => {
            select.sid = None;
        }
        Some(sid) => {
            select.sid = Some(sid);
            select.confirm_remove = false;
        }
        None => {
            select.sid = None;
        }
    }
}

pub(super) fn area_tint(kind: &cfg::DefenseKind) -> Color {
    match kind.name {
        cfg::ITEM_ARROW_TOWER => Color::srgba(0.5, 0.72, 1.0, 0.16),
        cfg::ITEM_BALLISTA => Color::srgba(0.9, 0.88, 0.75, 0.16),
        cfg::ITEM_LANTERN_TOWER => Color::srgba(1.0, 0.74, 0.35, 0.18),
        cfg::ITEM_COCONUT_TOWER => Color::srgba(0.45, 0.85, 0.42, 0.16),
        cfg::ITEM_FROST_TOWER => Color::srgba(0.55, 0.85, 1.0, 0.18),
        cfg::ITEM_FIRE_TRAP => Color::srgba(1.0, 0.55, 0.2, 0.2),
        cfg::ITEM_SPIKE_TRAP => Color::srgba(1.0, 0.35, 0.25, 0.2),
        cfg::ITEM_WEB_TRAP => Color::srgba(0.6, 0.9, 1.0, 0.14),
        _ => Color::srgba(0.3, 1.0, 0.55, 0.12),
    }
}

pub(super) fn spawn_area(commands: &mut Commands, cx: f32, cy: f32, side: f32, color: Color, z: f32) {
    commands.spawn((
        TdSelectFx,
        Sprite {
            color,
            custom_size: Some(Vec2::splat(side)),
            ..default()
        },
        Transform::from_xyz(cx, cy, z),
    ));
}

pub(super) fn spawn_ring(
    commands: &mut Commands,
    cx: f32,
    cy: f32,
    side: f32,
    thickness: f32,
    color: Color,
    z: f32,
) {
    let half = side * 0.5;
    let spark = |commands: &mut Commands, x: f32, y: f32, w: f32, h: f32| {
        commands.spawn((
            TdSelectFx,
            Sprite {
                color,
                custom_size: Some(Vec2::new(w, h)),
                ..default()
            },
            Transform::from_xyz(x, y, z),
        ));
    };
    spark(commands, cx, cy + half, side, thickness);
    spark(commands, cx, cy - half, side, thickness);
    spark(commands, cx + half, cy, thickness, side);
    spark(commands, cx - half, cy, thickness, side);
}

pub(super) fn td_selection_fx(
    mut commands: Commands,
    time: Res<Time>,
    mut acc: Local<f32>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    rows: Res<TdStructRows>,
    select: Res<TdSelect>,
    net: Res<Net>,
    mode: Res<TdBuildMode>,
    player_xf: Res<PlayerTransform>,
    fxq: Query<Entity, With<TdSelectFx>>,
) {
    use idlecore_core::grid::world_pos_to_tile;
    *acc += time.delta_secs();
    if *acc < 0.25 {
        return;
    }
    *acc = 0.0;
    for e in fxq.iter() {
        commands.entity(e).despawn();
    }

    if let Some(sid) = select.sid {
        let Some(row) = rows.rows.iter().find(|r| r.structure_id == sid) else {
            return;
        };
        let z = prop_depth(row.y) + 0.07;
        spawn_ring(
            &mut commands,
            row.x,
            row.y,
            WorldGenConfig::TILE_SIZE + 0.6,
            0.35,
            selection_ring_color(Some(&row.owner), net.address.as_deref()),
            z,
        );
        if let Some(def) = cfg::defense_kind(&row.kind) {
            let pulse = if cfg::is_trap(def) {
                0.10 + 0.06 * (time.elapsed_secs() * 2.2).sin().abs()
            } else {
                0.0
            };
            if def.range_hexes > 0 && (def.dps > 0 || def.burn_secs > 0) {
                let mut tint = area_tint(def);
                if pulse > 0.0 {
                    tint.set_alpha(tint.alpha() + pulse);
                }
                spawn_area(
                    &mut commands,
                    row.x,
                    row.y,
                    range_square_side(def.range_hexes as i32),
                    tint,
                    z,
                );
            }
            if def.slow_radius > 0 {
                let side = range_square_side(def.slow_radius as i32);
                spawn_ring(&mut commands, row.x, row.y, side, 0.55, Color::srgba(0.6, 0.92, 1.0, 0.6), z);
            }
            if def.range_hexes == 0 && cfg::is_trap(def) {
                let mut tint = area_tint(def);
                if pulse > 0.0 {
                    tint.set_alpha(tint.alpha() + pulse);
                }
                spawn_area(&mut commands, row.x, row.y, WorldGenConfig::TILE_SIZE, tint, z);
            }
        }
    }

    let building = mode.kind.filter(|k| BUILDABLES.contains(k));
    let Some(kind) = building else { return };
    let cursor = windows
        .single()
        .ok()
        .and_then(|w| w.cursor_position())
        .and_then(|c| {
            let (cam, cam_xf) = cameras.single().ok()?;
            let wf = cam.viewport_to_world_2d(cam_xf, c).ok()?;
            Some(Vec2::new(wf.x, wf.y))
        });
    let placed_at: Vec2 = match cursor {
        Some(world) => {
            let (q, r) = world_pos_to_tile(world.x, world.y, WorldGenConfig::TILE_SIZE);
            let (cx, cy) = hex_center(q, r);
            Vec2::new(cx, cy)
        }
        None => Vec2::new(player_xf.translation.x, player_xf.translation.y),
    };
    let Some(def) = cfg::defense_kind(&kind) else { return };
    let z = prop_depth(placed_at.y) + 0.07;
    spawn_ring(
        &mut commands,
        placed_at.x,
        placed_at.y,
        WorldGenConfig::TILE_SIZE + 0.6,
        0.35,
        Color::srgba(0.3, 1.0, 0.55, 0.85),
        z,
    );
    if def.range_hexes > 0 && (def.dps > 0 || def.burn_secs > 0) {
        spawn_area(
            &mut commands,
            placed_at.x,
            placed_at.y,
            range_square_side(def.range_hexes as i32),
            area_tint(def),
            z,
        );
    }
    if def.slow_radius > 0 {
        spawn_ring(
            &mut commands,
            placed_at.x,
            placed_at.y,
            range_square_side(def.slow_radius as i32),
            0.55,
            Color::srgba(0.6, 0.92, 1.0, 0.6),
            z,
        );
    }
    if def.range_hexes == 0 && cfg::is_trap(def) {
        spawn_area(
            &mut commands,
            placed_at.x,
            placed_at.y,
            WorldGenConfig::TILE_SIZE,
            area_tint(def),
            z,
        );
    }
}

pub(super) fn update_select_panel(
    mut throttle: Local<f32>,
    time: Res<Time>,
    select: Res<TdSelect>,
    rows: Res<TdStructRows>,
    net: Res<Net>,
    player: Query<&ClientPlayer>,
    mut ps: ParamSet<(
        Query<&mut Node, With<TdSelPanelRoot>>,
        Query<&mut Node, With<TdSelActions>>,
        Query<&mut Node, With<TdSelHpBar>>,
        Query<&mut Text, With<TdSelHeader>>,
        Query<&mut Text, With<TdSelStats>>,
        Query<&mut Text, With<TdSelXp>>,
        Query<&mut Text, With<TdSelUpgradeTxt>>,
        Query<&mut Text, With<TdSelRemoveTxt>>,
    )>,
) {
    *throttle += time.delta_secs();
    if *throttle < 0.4 {
        return;
    }
    let Some(sid) = select.sid else {
        if let Ok(mut node) = ps.p0().single_mut() {
            if node.display != Display::None {
                node.display = Display::None;
            }
        }
        return;
    };
    let Some(row) = rows.rows.iter().find(|r| r.structure_id == sid) else {
        if let Ok(mut node) = ps.p0().single_mut() {
            if node.display != Display::None {
                node.display = Display::None;
            }
        }
        return;
    };
    *throttle = 0.0;
    let Some(def) = cfg::defense_kind(&row.kind) else { return };
    let is_mine = net.address.as_deref() == Some(row.owner.as_str());
    let max = cfg::structure_max_hp(def, row.level);
    if let Ok(mut node) = ps.p0().single_mut() {
        if node.display != Display::Flex {
            node.display = Display::Flex;
        }
    }
    if let Ok(mut text) = ps.p3().single_mut() {
        text.set_if_neq(Text(format!(
            "{}{}",
            kind_display(&row.kind),
            structure_level_label(row.level)
                .map(|l| format!(" [{l}]"))
                .unwrap_or_default(),
        )));
    }
    let ratio = clamp_ratio(row.hp as f32, max as f32);
    if let Ok(mut node) = ps.p2().single_mut() {
        if node.width != Val::Percent(ratio * 100.0) {
            node.width = Val::Percent(ratio * 100.0);
        }
    }
    let hp_txt = format!("Vida {}/{}", row.hp, max);
    let stat = if def.dps > 0 && def.burn_secs > 0 {
        format!(
            "{hp_txt} · queima {}/s por {}s (gasta vida)",
            cfg::structure_dps(def, row.level),
            def.burn_secs
        )
    } else if def.trap_dmg > 0 {
        format!("{hp_txt} · estouro {} de dano", def.trap_dmg)
    } else if def.pin_secs > 0 {
        format!("{hp_txt} · prende {}s", def.pin_secs)
    } else if def.dps > 0 {
        format!(
            "{hp_txt} · dano {}/s · alcance {}",
            cfg::structure_dps(def, row.level),
            def.range_hexes
        )
    } else {
        hp_txt
    };
    if let Ok(mut text) = ps.p4().single_mut() {
        text.set_if_neq(Text(stat));
    }
    let spendable = player
        .single()
        .ok()
        .map(|p| idlecore_core::progression::level_progress(p.xp).1)
        .unwrap_or(0);
    if let Ok(mut text) = ps.p5().single_mut() {
        text.set_if_neq(Text(if !is_mine {
            String::new()
        } else if row.level >= cfg::STRUCTURE_LEVEL_MAX {
            "Nível máximo".to_string()
        } else if spendable == 0 {
            "Sem XP sobrando no seu nível, ganhe mais XP".to_string()
        } else {
            format!(
                "XP {}/{} · sobra {} · {}",
                row.total_xp,
                cfg::structure_xp_for_next_level(row.level),
                spendable,
                upgrade_delta_line(def, row.level).unwrap_or_default(),
            )
        }));
    }
    let cooling = player
        .single()
        .ok()
        .map(|p| p.action_cd_until_utc.saturating_sub(unix_now_secs()))
        .unwrap_or(0);
    if let Ok(mut text) = ps.p6().single_mut() {
        text.set_if_neq(Text(if !is_mine {
            "Melhorar (não é sua)".to_string()
        } else if row.level >= cfg::STRUCTURE_LEVEL_MAX {
            "Melhorar (máximo)".to_string()
        } else if cooling > 0 {
            format!("Melhorar ({cooling}s)")
        } else {
            format!("Melhorar para Nv {}", row.level + 1)
        }));
    }
    if let Ok(mut text) = ps.p7().single_mut() {
        text.set_if_neq(Text(if select.confirm_remove { "Certeza?".to_string() } else { "Remover".to_string() }));
    }
    if let Ok(mut node) = ps.p1().single_mut() {
        let want = if is_mine { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
}

pub(super) fn update_select_refund(
    select: Res<TdSelect>,
    rows: Res<TdStructRows>,
    net: Res<Net>,
    mut text: Query<&mut Text, With<TdSelRefund>>,
) {
    if !select.is_changed() && !rows.is_changed() && !net.is_changed() {
        return;
    }
    let Ok(mut text) = text.single_mut() else { return };
    text.set_if_neq(Text(match select
        .sid
        .and_then(|sid| rows.rows.iter().find(|r| r.structure_id == sid))
    {
        Some(row) => match (cfg::defense_kind(&row.kind), net.address.as_deref()) {
            (Some(def), Some(addr)) if addr == row.owner => {
                remove_refund_preview(def)
            }
            _ => String::new(),
        },
        None => String::new(),
    }));
}

pub(super) fn upgrade_delta_line(def: &cfg::DefenseKind, level: u8) -> Option<String> {
    if level >= cfg::STRUCTURE_LEVEL_MAX {
        return None;
    }
    let next = level + 1;
    let mut parts = vec![format!(
        "hp {}>{}",
        cfg::structure_max_hp(def, level),
        cfg::structure_max_hp(def, next)
    )];
    if def.dps > 0 && def.burn_secs > 0 {
        parts.push(format!(
            "burn {}>{}",
            cfg::structure_dps(def, level),
            cfg::structure_dps(def, next)
        ));
    } else if def.dps > 0 {
        parts.push(format!(
            "dps {}>{}",
            cfg::structure_dps(def, level),
            cfg::structure_dps(def, next)
        ));
    }
    Some(parts.join(" "))
}

pub(super) fn td_select_buttons(
    mut upg: Query<&Interaction, (Changed<Interaction>, With<TdSelUpgrade>)>,
    mut rem: Query<&Interaction, (Changed<Interaction>, With<TdSelRemove>)>,
    mut select: ResMut<TdSelect>,
    rows: Res<TdStructRows>,
    mut net: ResMut<Net>,
    player: Query<&ClientPlayer>,
) {
    let upgrade = upg.iter_mut().any(|i| *i == Interaction::Pressed);
    let remove = rem.iter_mut().any(|i| *i == Interaction::Pressed);
    if !upgrade && !remove {
        if select.confirm_remove {
            if rem.iter().all(|i| *i != Interaction::Pressed)
                && upg.iter().all(|i| *i != Interaction::Pressed)
            {
                select.confirm_remove = false;
            }
        }
        return;
    }
    let Some(sid) = select.sid else { return };
    let Some(row) = rows.rows.iter().find(|r| r.structure_id == sid) else {
        return;
    };
    let Some(def) = cfg::defense_kind(&row.kind) else { return };
    let _ = def;
    let is_mine = net.address.as_deref() == Some(row.owner.as_str());
    let cooling = player
        .single()
        .ok()
        .is_some_and(|p| p.action_cd_until_utc > unix_now_secs());
    if !is_mine || cooling {
        return;
    }
    if upgrade && row.level < cfg::STRUCTURE_LEVEL_MAX {
        let tx = net.sender();
        send_reducer(&mut net, |r| {
            r.transfer_building_xp_then(
                row.structure_id,
                reducer_report("transfer_building_xp", tx.clone(), 0),
            )
        });
    }
    if remove {
        if !select.confirm_remove {
            select.confirm_remove = true;
        } else {
            let tx = net.sender();
            let target = row.structure_id;
            send_reducer(&mut net, |r| {
                r.remove_defense_then(target, reducer_report("remove_defense", tx.clone(), 0))
            });
            select.sid = None;
            select.confirm_remove = false;
        }
    }
}
