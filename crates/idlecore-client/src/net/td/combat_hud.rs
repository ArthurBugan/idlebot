use super::*;

#[derive(Component)]
pub struct TdVeilRoot;

#[derive(Component)]
pub struct TdVeilTxt;

#[derive(Component)]
pub struct TdVeilLoss;

#[derive(Component)]
pub struct TdVeilBar;

const BAND_H: f32 = 232.0;

pub(super) fn spawn_td_wellness(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font: bevy::text::FontSource = crate::ui::panel::ui_font().into();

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
            BackgroundColor(Color::srgba(0.10, 0.0, 0.03, 0.35)),
            BackgroundGradient::from(RadialGradient::new(
                UiPosition::CENTER,
                RadialGradientShape::FarthestCorner,
                vec![ColorStop::auto(Color::srgba(0.05, 0.0, 0.02, 0.45)), ColorStop::auto(Color::srgba(0.12, 0.0, 0.02, 0.9))],
            )),
            GlobalZIndex(50),
        ))
        .with_children(|parent| {
            use crate::ui::theme;
            let red = Color::srgb(1.0, 0.5, 0.45);
            parent.spawn((
                Node { position_type: PositionType::Absolute, left: Val::ZERO, right: Val::ZERO, top: Val::Percent(50.0), height: Val::Px(BAND_H), margin: UiRect::top(Val::Px(-BAND_H / 2.0)), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: Val::Px(theme::SPACE_3), border: UiRect::vertical(Val::Px(1.0)), ..default() },
                theme::vgrad(Color::srgb(0.09, 0.02, 0.04), Color::srgb(0.05, 0.01, 0.03)),
                BorderColor::all(red.with_alpha(0.45)),
            ))
            .with_children(|col| {
                col.spawn((
                    Text::new("Você caiu"),
                    TextFont { font: font.clone(), font_size: 46.0.into(), ..default() },
                    TextShadow { color: Color::srgba(0.0, 0.0, 0.0, 0.95), offset: Vec2::new(3.0, 4.0) },
                    TextColor(Color::srgb(1.0, 0.80, 0.74)),
                ));
                col.spawn(Node { width: Val::Px(360.0), align_items: AlignItems::Center, column_gap: Val::Px(theme::SPACE_3), ..default() }).with_children(|o| {
                    o.spawn((Node { flex_grow: 1.0, height: Val::Px(1.0), ..default() }, theme::hgrad(red.with_alpha(0.0), red.with_alpha(0.8))));
                    o.spawn((Node { width: Val::Px(7.0), height: Val::Px(7.0), ..default() }, BackgroundColor(red), UiTransform::from_rotation(Rot2::degrees(45.0))));
                    o.spawn((Node { flex_grow: 1.0, height: Val::Px(1.0), ..default() }, theme::hgrad(red.with_alpha(0.8), red.with_alpha(0.0))));
                });
                col.spawn((TdVeilLoss, theme::text("", theme::FONT_HEADING, theme::TEXT_BODY), TextLayout::justify(Justify::Center)));
                col.spawn(Node { width: Val::Px(360.0), flex_direction: FlexDirection::Column, margin: UiRect::top(Val::Px(theme::SPACE_2)), ..default() }).with_children(|w| {
                    w.spawn(theme::bar_track(12.0)).with_child((TdVeilBar, theme::bar_fill(Color::srgb(1.0, 0.62, 0.45), Color::srgb(0.72, 0.18, 0.20), 0.0)));
                });
                col.spawn((TdVeilTxt, theme::text("", theme::FONT_BODY, theme::TEXT_TITLE)));
                col.spawn(theme::text("Um amigo do grupo pode levantar você antes disso", theme::FONT_LABEL, theme::TEXT_MUTED));
            });
        });
}

fn still_down(hp: u32, until: u64, now: u64) -> bool {
    until > now || (hp == 0 && until != 0)
}

pub fn loss_line(level: u32, kept: u32) -> String {
    match idlecore_core::powers::death_loss_pct(level, kept) {
        0 => "Você não perdeu nada".to_string(),
        n => format!("{n}% dos materiais ficaram no chão onde você caiu"),
    }
}

pub fn return_line(left: u64) -> String {
    format!("Voltando ao último lugar seguro em {left} s")
}

pub(super) fn update_combat_hud(
    time: Res<Time>,
    player: Query<&crate::player::ClientPlayer>,
    net: Option<Res<crate::net::plugin::Net>>,
    mut throttle: Local<f32>,
    mut veil: Query<&mut Node, With<TdVeilRoot>>,
    mut veil_text: Query<&mut Text, (With<TdVeilTxt>, Without<TdVeilLoss>)>,
    mut loss: Query<&mut Text, With<TdVeilLoss>>,
    mut bar: Query<&mut crate::ui::theme::SmoothFill, With<TdVeilBar>>,
    themes: Res<crate::themes::Themes>,
    mut fell: Local<Option<(u64, u64)>>,
) {
    *throttle += time.delta_secs();
    if *throttle < 0.1 {
        return;
    }
    *throttle = 0.0;
    let Ok(p) = player.single() else { return };
    let now = crate::time_ext::now_unix_secs();
    let known = net.as_ref().is_some_and(|n| n.address.is_some());
    let dead = known && still_down(p.hp, p.death_until_utc, now);
    if let Ok(mut node) = veil.single_mut() {
        let want = if dead { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    if dead {
        if let Ok(mut text) = veil_text.single_mut() {
            text.set_if_neq(Text(return_line(p.death_until_utc.saturating_sub(now))));
        }
        if let Ok(mut text) = loss.single_mut() {
            text.set_if_neq(Text(loss_line(p.level, themes.powers.of(idlecore_core::powers::Power::SafePack))));
        }
        let since = fell.get_or_insert((p.death_until_utc, now)).1;
        if let Ok(mut fill) = bar.single_mut() {
            fill.set((now.saturating_sub(since)) as f32 / p.death_until_utc.saturating_sub(since).max(1) as f32);
        }
    } else {
        *fell = None;
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn td_combat_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<crate::plugins::camera::MainCam>>,
    widgets: Query<&Interaction>,
    (panel, zoom): (Res<crate::ui::panel::CommandPanel>, Res<crate::plugins::camera::CameraZoom>),
    mobs: Query<(&TdMobAnim, &Transform), With<TdMobMarker>>,
    mut net: ResMut<Net>,
    player_xf: Res<PlayerTransform>,
    mut orientation: ResMut<crate::player::PlayerOrientation>,
    mut p: Query<&mut crate::player::ClientPlayer>,
    (mut skins, mut stamina, mut skills): (ResMut<crate::skins::PlayerSkins>, Option<ResMut<crate::stamina_hud::StaminaPrediction>>, ResMut<crate::skills_ui::SkillState>),
    minimap_state: Res<crate::minimap::MinimapState>,
    _fx: ResMut<TdFx>,
    (house, mut touch): (Res<crate::housing::HouseBuild>, ResMut<crate::touch::TouchControls>),
) {
    let aim = touch.aim.take();
    if net.address.is_none() {
        return;
    }
    let armed_build = house.active;
    let panel_open = panel.open;
    let Ok(mut player) = p.single_mut() else { return };
    let now = crate::time_ext::now_unix_secs();
    if player.death_until_utc > now {
        return;
    }

    let ground_zoom = zoom.scale >= crate::world_map::SHOW_BELOW_ZOOM;
    let now_ms = unix_ms();
    let swing_busy = now_ms < player.attack_cd_until_ms;
    if let Some((angle, queued_at)) = skins.buffered_attack {
        if (now_ms as f64 / 1000.0) - queued_at > 0.5 {
            skins.buffered_attack = None;
        } else if !armed_build && !panel_open && !swing_busy {
            skins.buffered_attack = None;
            if let Some(s) = stamina.as_mut() {
                s.strike(now_ms);
            }
            fire_player_strike(
                &mut skins,
                &mut orientation,
                &mut net,
                &mut *player,
                &skills.levels,
                angle,
            );
        }
    }

    let skill_slot = crate::skills_ui::slot_pressed(
        keys.just_pressed(KeyCode::KeyQ),
        keys.just_pressed(KeyCode::KeyE),
        keys.just_pressed(KeyCode::KeyR),
        ground_zoom && mouse.just_pressed(MouseButton::Right),
    );
    if let Some(slot) = skill_slot.filter(|_| !armed_build && !panel_open) {
        let angle = aim.or_else(|| cursor_angle(&windows, &cameras, &player_xf)).unwrap_or(orientation.facing_angle);
        crate::skills_ui::fire_skill(slot, angle, &mut skills, &mut player, stamina.as_deref_mut(), &mut net, &mut skins, &mut orientation);
    }

    let hold = crate::settings::live().hold_attack;
    if wants_strike(keys.just_pressed(KeyCode::KeyF), keys.pressed(KeyCode::KeyF), hold, swing_busy) && !armed_build && !panel_open {
        let angle = aim.unwrap_or(orientation.facing_angle);
        if swing_busy {
            skins.buffered_attack = Some((angle, now_ms as f64 / 1000.0));
        } else {
            if let Some(s) = stamina.as_mut() {
                s.strike(now_ms);
            }
            fire_player_strike(
                &mut skins,
                &mut orientation,
                &mut net,
                &mut *player,
                &skills.levels,
                angle,
            );
        }
    }

    if armed_build || !wants_strike(mouse.just_pressed(MouseButton::Left), mouse.pressed(MouseButton::Left), hold, swing_busy) {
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
        if let Some(s) = stamina.as_mut() {
            s.strike(now_ms);
        }
        fire_player_strike(
            &mut skins,
            &mut orientation,
            &mut net,
            &mut *player,
            &skills.levels,
            angle,
        );
    }
}

pub(super) fn swing_volume(anim: idlecore_core::player_combat::WeaponAnim, finisher: bool) -> f32 {
    let base = if idlecore_core::action_combat::is_heavy(anim) { 0.7 } else { 0.5 };
    if finisher { base + 0.2 } else { base }
}

pub(super) fn wants_strike(pressed_now: bool, held: bool, hold_option: bool, busy: bool) -> bool {
    pressed_now || hold_option && held && !busy
}

pub(crate) fn strike_recovery(levels: &idlecore_core::skills::Levels, weapon: u8, base_ms: u64) -> u64 {
    use idlecore_core::mastery as ms;
    ms::recovery_ms(levels.mastery[ms::weapon_type(weapon) as usize], base_ms)
}

pub(super) fn fire_player_strike(
    skins: &mut crate::skins::PlayerSkins,
    orientation: &mut crate::player::PlayerOrientation,
    net: &mut Net,
    player: &mut crate::player::ClientPlayer,
    levels: &idlecore_core::skills::Levels,
    angle: f32,
) {
    if crate::mounts::refuses_fight(net, player) || out_of_ammo(net, player) {
        return;
    }
    orientation.facing_angle = angle;
    let now_ms = unix_ms();
    let w = player.weapon_def();
    let class = idlecore_core::action_combat::weapon_class(w.anim);
    let step = idlecore_core::action_combat::next_combo_step(player.combo_step, player.combo_until_ms, now_ms);
    let sw = idlecore_core::action_combat::weapon_swing(w.anim, step);
    let recovery_ms = strike_recovery(levels, w.id, sw.recovery_ms);
    crate::skins::start_swing(skins, crate::skins::AttackAnim::of_weapon(w.anim), recovery_ms as f32 / 1000.0);
    crate::audio::emit(crate::audio::swing_cue(w.anim), swing_volume(w.anim, sw.staggers));
    let glow = if player.empowered_until_ms > now_ms { 8 } else { step };
    player.empowered_until_ms = 0;
    player.combo_step = step;
    player.move_lock_until_ms = now_ms + sw.commit_ms;
    player.attack_cd_until_ms = now_ms + recovery_ms;
    player.combo_until_ms = now_ms + recovery_ms + idlecore_core::action_combat::COMBO_WINDOW_MS;
    crate::net::telegraph::queue_swing(Vec2::new(player.position.x, player.position.y), angle, sw, glow, w.id);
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
            "Sem {ammo}s! Crie na forja [G] ou troque de arma na hotbar."
        )));
    }
    true
}

pub(super) fn cursor_angle(
    windows: &Query<&Window>,
    cameras: &Query<(&Camera, &GlobalTransform), With<crate::plugins::camera::MainCam>>,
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

#[cfg(test)]
mod strike_tests {
    use super::*;
    use idlecore_core::player_combat::WeaponAnim;

    #[test]
    fn the_fallen_notice_stays_until_the_server_answers() {
        assert!(still_down(0, 110, 100) && still_down(0, 100, 100));
        assert!(!still_down(318, 0, 100) && !still_down(0, 0, 100));
    }

    #[test]
    fn holding_strikes_again_only_with_the_option_on() {
        assert!(wants_strike(true, true, false, true));
        assert!(!wants_strike(false, true, false, false));
        assert!(wants_strike(false, true, true, false) && !wants_strike(false, true, true, true) && !wants_strike(false, false, true, false));
    }

    #[test]
    fn heavy_weapons_and_finishers_sound_stronger() {
        assert!(swing_volume(WeaponAnim::Axe, false) > swing_volume(WeaponAnim::Sword, false));
        assert!(swing_volume(WeaponAnim::Sword, true) > swing_volume(WeaponAnim::Sword, false));
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::strike_recovery;
    use idlecore_core::{mastery as ms, skills::Levels};

    #[test]
    fn a_trained_weapon_swings_as_fast_as_the_server_allows() {
        let mut levels = Levels::default();
        assert_eq!(strike_recovery(&levels, 1, 500), 500);
        levels.mastery[ms::weapon_type(1) as usize] = ms::SPEED_LEVEL;
        assert_eq!(strike_recovery(&levels, 1, 500), ms::recovery_ms(ms::SPEED_LEVEL, 500));
        assert!(strike_recovery(&levels, 1, 500) < 500);
    }
}

#[cfg(test)]
mod veil_tests {
    use super::*;

    #[test]
    fn falling_tells_exactly_what_was_lost() {
        assert_eq!(loss_line(5, 0), "Você não perdeu nada");
        assert!(loss_line(20, 0).starts_with("25%"));
        assert!(loss_line(40, 0).starts_with("50%"));
        assert_eq!(loss_line(40, 100), "Você não perdeu nada");
        assert!(return_line(7).ends_with("7 s"));
    }
}
