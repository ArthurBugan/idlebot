use super::*;

pub(super) fn kind_display(kind: &str) -> &'static str {
    if let Some(label) = idlecore_core::blueprints::build_label(kind) {
        return label;
    }
    match kind {
        cfg::ITEM_BONE_BARRICADE => "Barricade",
        cfg::ITEM_ARROW_TOWER => "Arrow Tower",
        cfg::ITEM_BALLISTA => "Ballista",
        cfg::ITEM_STORAGE_CHEST => "Chest",
        cfg::ITEM_WOOD_WALL => "Wood Wall",
        cfg::ITEM_IRON_WALL => "Iron Wall",
        cfg::ITEM_LANTERN_TOWER => "Lantern Tower",
        cfg::ITEM_COCONUT_TOWER => "Coconut Tower",
        cfg::ITEM_FROST_TOWER => "Frost Tower",
        cfg::ITEM_SPIKE_TRAP => "Spike Trap",
        cfg::ITEM_WEB_TRAP => "Web Trap",
        cfg::ITEM_FIRE_TRAP => "Fire Trap",
        _ => "Estrutura",
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update_td_hud(
    tdview: Res<TdView>,
    time: Res<Time>,
    player: Query<&crate::player::ClientPlayer>,
    mut throttle: Local<f32>,
    mut nodes: ParamSet<(
        Query<&mut Node, With<TdBannerRoot>>,
        Query<(&mut Node, &mut BorderColor), With<TdNextRaidRoot>>,
        Query<(&mut Node, &mut BackgroundColor), With<TdNextRaidBar>>,
        Query<&mut Node, With<TdStatsRoot>>,
        Query<(&mut Node, &mut BackgroundColor), With<TdCapHpBar>>,
    )>,
    mut spans: ParamSet<(
        Query<&mut TextSpan, With<TdBannerText>>,
        Query<(&mut Text, &mut TextColor), With<TdNextRaidText>>,
        Query<&mut Text, With<TdStatGoldVal>>,
        Query<&mut Text, With<TdCapLevelVal>>,
        Query<&mut Text, With<TdCapHpVal>>,
    )>,
) {
    *throttle += time.delta_secs();
    if *throttle < 0.4 {
        return;
    }
    *throttle = 0.0;

    if let Ok(mut node) = nodes.p0().single_mut() {
        let want = if tdview.incoming.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != want {
            node.display = want;
        }
    }
    if tdview.incoming.is_some() {
        if let Ok(mut text) = spans.p0().single_mut() {
            let count = tdview.incoming.unwrap_or(0);
            **text = match tdview.wave_banner {
                Some((n, pattern)) => {
                    format!("Onda {n} · {pattern}: {count} invasores marcham até sua capital")
                }
                None => format!("Ataque! {count} invasores marcham até sua capital"),
            };
        }
    }

    let (countdown, bar_fill, accent) = {
        let elapsed = crate::time_ext::now_unix_secs().saturating_sub(tdview.next_wave_sync_utc);
        let remaining = tdview
            .next_wave_in
            .map(|s| s.saturating_sub(elapsed))
            .or(tdview.incoming.map(|_| 0));
        if tdview.incoming.is_some() {
            ("ATAQUE AGORA".to_string(), 1.0, Color::srgb(1.0, 0.4, 0.35))
        } else {
            match remaining {
                Some(secs) => {
                    let label = fmt_countdown(secs);
                    let total = tdview.next_wave_total.max(cfg::WAVE_REATTACK_SECS) as f32;
                    let frac = (secs as f32 / total).clamp(0.0, 1.0);
                    (label, frac, Color::srgb(1.0, 0.78, 0.15))
                }
                None => ("--:--".to_string(), 0.0, Color::srgb(0.6, 0.6, 0.6)),
            }
        }
    };
    let raided = tdview.incoming.is_some();
    if let Ok((mut root, mut root_border)) = nodes.p1().single_mut() {
        let want = if tdview.capital.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if root.display != want {
            root.display = want;
        }
        root_border.set_all(if raided {
            Color::srgb(0.85, 0.25, 0.2)
        } else {
            Color::srgb(0.55, 0.4, 0.0)
        });
    }
    if let Ok((mut text, mut color)) = spans.p1().single_mut() {
        text.set_if_neq(Text(countdown));
        color.0 = if raided {
            Color::srgb(1.0, 0.4, 0.35)
        } else {
            Color::WHITE
        };
    }
    if let Ok((mut bar, mut bar_color)) = nodes.p2().single_mut() {
        if bar.width != Val::Px((NEXT_RAID_BAR_W * bar_fill).max(2.0)) {
            bar.width = Val::Px((NEXT_RAID_BAR_W * bar_fill).max(2.0));
        }
        bar_color.0 = accent;
    }

    if let Ok(mut root) = nodes.p3().single_mut() {
        if root.display != Display::None {
            root.display = Display::None;
        }
    }
    let gold = player.single().map(|p| p.gold).unwrap_or(0);
    if let Ok(mut text) = spans.p2().single_mut() {
        text.set_if_neq(Text(fmt_short(gold)));
    }
    if let Some(cap) = tdview.capital.as_ref() {
        let max_hp = cfg::capital_max_hp(cap.level);
        let ratio = clamp_ratio(cap.hp as f32, max_hp as f32);
        if let Ok(mut text) = spans.p3().single_mut() {
            text.set_if_neq(Text(format!("L{}", cap.level)));
        }
        if let Ok(mut text) = spans.p4().single_mut() {
            text.set_if_neq(Text(format!("{} / {}", cap.hp, max_hp)));
        }
        if let Ok((mut bar, mut bar_color)) = nodes.p4().single_mut() {
            if bar.width != Val::Percent(100.0 * ratio) {
                bar.width = Val::Percent(100.0 * ratio);
            }
            bar_color.0 = hp_bar_color(ratio);
        }
    } else if let Ok((mut bar, mut bar_color)) = nodes.p4().single_mut() {
        if bar.width != Val::Px(2.0) {
            bar.width = Val::Px(2.0);
        }
        bar_color.0 = hp_bar_color(0.0);
    }
}

pub(super) fn fmt_short(n: u64) -> String {
    if n >= 10_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 10_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

pub(super) fn hp_bar_color(ratio: f32) -> Color {
    if ratio > 0.6 {
        Color::srgb(0.25, 0.9, 0.3)
    } else if ratio > 0.3 {
        Color::srgb(0.95, 0.75, 0.2)
    } else {
        Color::srgb(1.0, 0.3, 0.25)
    }
}

pub(super) fn fmt_countdown(secs: u64) -> String {
    if secs < 600 {
        format!("{}:{:02}", secs / 60, secs % 60)
    } else if secs < 7200 {
        format!("{}m{:02}", secs / 60, secs % 60)
    } else {
        format!("{}h{:02}m", secs / 3600, secs % 3600 / 60)
    }
}

#[cfg(test)]
mod stat_tests {
    use super::*;

    #[test]
    fn fmt_short_scales_at_the_readout_breaks() {
        assert_eq!(fmt_short(0), "0");
        assert_eq!(fmt_short(9_999), "9999");
        assert_eq!(fmt_short(10_000), "10.0k");
        assert_eq!(fmt_short(1_200_000), "1200.0k");
        assert_eq!(fmt_short(10_000_000), "10.0M");
        assert_eq!(fmt_short(24_300_000), "24.3M");
    }

    #[test]
    fn hp_bar_color_matches_the_world_health_bars() {
        assert_eq!(hp_bar_color(1.0), Color::srgb(0.25, 0.9, 0.3));
        assert_eq!(hp_bar_color(0.45), Color::srgb(0.95, 0.75, 0.2));
        assert_eq!(hp_bar_color(0.1), Color::srgb(1.0, 0.3, 0.25));
    }

    #[test]
    fn structure_level_pip_hides_for_level_1_and_legacy_rows() {
        assert_eq!(structure_level_label(0), None, "legacy (0) = L1, no pip");
        assert_eq!(structure_level_label(1), None);
        assert_eq!(structure_level_label(2).as_deref(), Some("L2"));
        assert_eq!(structure_level_label(5).as_deref(), Some("L5"));
        assert_eq!(
            structure_level_label(9).as_deref(),
            Some("L5"),
            "over-cap rows read as the top level"
        );
    }

    #[test]
    fn upgrade_target_only_picks_own_neighbor_structures() {
        let rows = vec![
            (7u64, "other".to_string(), 0, 1),
            (11u64, "me".to_string(), 0, 1),
            (12u64, "me".to_string(), 3, 0),
            (13u64, "me".to_string(), 1, 0),
        ];
        let me = TileCoord::new(0, 0);
        assert_eq!(
            choose_upgrade_target("me", me, &rows),
            Some(11),
            "nearest own neighbor wins (tie > lowest id), enemies ignored"
        );
        assert_eq!(choose_upgrade_target("me", TileCoord::new(9, 9), &rows), None);
        assert_eq!(choose_upgrade_target("nobody", me, &rows), None);
    }

    #[test]
    fn every_roster_kind_has_a_sprite_map_entry() {
        let mut names: Vec<&str> = MOB_ATLAS.iter().map(|(name, ..)| *name).collect();
        names.sort_unstable();
        let mut roster: Vec<&str> = cfg::MOB_KINDS.iter().map(|k| k.name).collect();
        roster.sort_unstable();
        assert_eq!(names, roster);
        let (_, venom_idle, venom_w0, venom_w1) = mob_atlas_row("Venom Bloom");
        assert_eq!(venom_idle, venom_w0);
        assert_eq!(venom_w0, venom_w1);
    }

    #[test]
    fn walk_flip_cadence_alternates_two_frames() {
        for (elapsed, want) in [(0.0, 0), (0.24, 0), (0.25, 1), (0.49, 1), (0.52, 0), (1.0, 0)] {
            assert_eq!((elapsed / 0.25) as usize % 2, want, "at {elapsed}s");
        }
    }

    fn mob_atlas_row(name: &str) -> (&'static str, &'static str, &'static str, &'static str) {
        *MOB_ATLAS.iter().find(|(n, ..)| *n == name).unwrap()
    }

    #[test]
    fn fmt_countdown_scales_with_window_length() {
        assert_eq!(fmt_countdown(0), "0:00");
        assert_eq!(fmt_countdown(45), "0:45");
        assert_eq!(fmt_countdown(599), "9:59");
        assert_eq!(fmt_countdown(600), "10m00");
        assert_eq!(fmt_countdown(7199), "119m59");
        assert_eq!(fmt_countdown(7200), "2h00m");
        assert_eq!(fmt_countdown(79_978), "22h12m");
    }
}
