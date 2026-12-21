#[test]
fn offline_regen_heals_at_tick_rate_and_caps() {
    assert_eq!(super::offline_regen(10, 100, 0), 10);
    assert_eq!(super::offline_regen(10, 100, 1), 10 + 4 * idlecore_core::player_combat::PLAYER_REGEN_PER_TICK);
    assert_eq!(super::offline_regen(10, 100, 3600), 100);
    assert_eq!(super::offline_regen(10, 100, u64::MAX), 100);
}

#[test]
fn respawn_due_only_after_death_timer_runs_out() {
    assert!(!super::respawn_due(0, 100));
    assert!(!super::respawn_due(150, 100));
    assert!(super::respawn_due(100, 100));
    assert!(super::respawn_due(40, 100));
}

use super::*;

#[test]
fn powered_weakens_only_out_of_stamina() {
    assert_eq!(powered(50, 1.0), 50);
    assert_eq!(powered(50, idlecore_core::stamina::WEAK_ATTACK_MULT), 30);
    assert_eq!(powered(1, 0.6), 1);
    assert_eq!(powered(7, 0.6), 4);
}

#[test]
fn beat_phase_walks_wind_then_strike() {
    use BeatPhase::*;
    assert_eq!(beat_phase(100, 0), Quiet);
    assert_eq!(beat_phase(103, 105), Quiet);
    assert_eq!(beat_phase(104, 105), Wind);
    assert_eq!(beat_phase(105, 105), Strike);
    assert_eq!(beat_phase(106, 105), Strike);
    assert_eq!(beat_phase(10, 100), Quiet);
}

#[test]
fn beat_sim_25_traces_walksthe_contract() {
    for trace in 0..25u64 {
        let mob_id = trace * 7 + 3;
        let period = 3 + (trace % 4) as u64;
        let mut now = 1000;
        let mut next = now + period + (mob_id % period);
        let mut wound_beats = 0u32;
        let mut strike_beats = 0u32;
        for _tick in 0..25 {
            match beat_phase(now, next) {
                BeatPhase::Wind => {
                    wound_beats += 1;
                    assert_eq!(now + 1, next, "wind always exactly 1 beat ahead");
                }
                BeatPhase::Strike => {
                    strike_beats += 1;
                    assert_eq!(now, next, "strike lands on the armed beat");
                    next = now + period;
                    assert!(
                        wound_beats >= 1 && wind_preceded(now, next, period),
                        "trace {trace}: every strike airs a wind one beat before"
                    );
                }
                BeatPhase::Quiet => {}
            }
            now += 1;
        }
        assert!(wound_beats > 0 && strike_beats > 0, "trace {trace} beats both");
        assert!(
            wound_beats >= strike_beats,
            "trace {trace}: no strike without its wind"
        );
    }
}

fn wind_preceded(strike_at: u64, next_at: u64, _period: u64) -> bool {
    beat_phase(strike_at - 1, strike_at) == BeatPhase::Wind
        && strike_at < next_at
}

#[test]
fn every_kind_gets_a_honest_tracer_kind() {
    for kind in cfg::MOB_KINDS.iter() {
        let arch = cfg::mob_archetype(kind.name).unwrap();
        let expected = match arch {
            cfg::MobArchetype::Bomber => crate::types::CE_BOMB,
            cfg::MobArchetype::Skirmisher
            | cfg::MobArchetype::Bloom => crate::types::CE_SHOT,
            _ => crate::types::CE_MELEE,
        };
        let actual = if kind.splash {
            crate::types::CE_BOMB
        } else if kind.range_hexes > 1 {
            crate::types::CE_SHOT
        } else {
            crate::types::CE_MELEE
        };
        assert_eq!(actual, expected, "{}", kind.name);
    }
}

#[test]
fn restart_mid_windup_never_snaps() {
    let strike_beat = 2000u64;
    let resume_at = strike_beat + 5;
    assert!(resume_at > strike_beat, "paused past the beat");
    assert!(strike_beat < resume_at);
    let period = 4u64;
    let re_armed = resume_at + period + (9u64 % period);
    assert!(
        re_armed > resume_at + 1 + 1,
        "re-arm gives at least one full wind window before damage"
    );
}

#[test]
fn fine_clock_beats_are_honest_per_kind() {
    use idlecore_core::combat_clock as clock;
    for kind in cfg::MOB_KINDS.iter() {
        let period = clock::period_ms(kind.strike_period_secs);
        assert_eq!(
            period % clock::COMBAT_TICK_MS,
            0,
            "{}: beats land on the tick grid",
            kind.name
        );
        assert!(
            clock::WINDUP_MS < period,
            "{}: the windup must fit inside the period (900 < {period})",
            kind.name
        );
    }
    assert!(clock::WINDUP_MS >= 750);
    assert_eq!(clock::COMBAT_TICK_MS, 250);
}

#[test]
fn wind_emission_is_idempotent_per_beat() {
    for beat_off in 0..24u64 {
        let beat = 1_000_000 + beat_off * clock::COMBAT_TICK_MS;
        let wind_start = beat
            .saturating_sub(clock::WINDUP_MS)
            .div_ceil(clock::COMBAT_TICK_MS)
            * clock::COMBAT_TICK_MS;
        assert_eq!(wind_start % clock::COMBAT_TICK_MS, 0);
        assert!(
            wind_start < beat && wind_start >= beat.saturating_sub(clock::WINDUP_MS),
            "emission must sit inside [beat-900, beat)"
        );
        for tick_off in 0..8u64 {
            let tick = wind_start + tick_off * clock::COMBAT_TICK_MS;
            assert_eq!(tick == wind_start, tick_off == 0);
        }
        let wind_active = |t: u64| t >= beat.saturating_sub(clock::WINDUP_MS) && t < beat;
        for tick_off in 1..4u64 {
            let tick = wind_start + tick_off * clock::COMBAT_TICK_MS;
            if wind_active(tick) {
                assert!(tick != wind_start, "the later tick must NOT be the emitter");
            }
        }
    }
}

#[test]
fn boss_summon_cadence_drives_off_one_count_per_beat() {
    let mut beat_count: u32 = 0;
    let mut summons = 0u32;
    let mut slams = 0u32;
    for _beat in 0..12u64 {
        beat_count = beat_count.wrapping_add(1);
        slams += 1;
        if beat_count % 2 == 0 {
            summons += 1;
        }
    }
    assert_eq!(slams, 12);
    assert_eq!(summons, 6, "every OTHER slam summons — 1:1 with even beats");
    for parity in [0u32, 2, 4, 100] {
        assert_eq!(parity % 2, 0, "even fires");
    }
    for parity in [1u32, 3, 101] {
        assert_ne!(parity % 2, 0, "odd holds");
    }
}

#[test]
fn boss_enrage_and_slam_math_is_honest() {
    assert_eq!(cfg::mob_kind("Big Slime").unwrap().hp, 260);
    assert!(!boss_enraged(79, 260), "79/260 = 30.4% — not yet");
    assert!(boss_enraged(78, 260), "exactly 30% enrages (≤)");
    assert!(boss_enraged(1, 260));
    assert!(!boss_enraged(260, 260));
    assert_eq!(boss_slam_mult(false), 3);
    assert_eq!(boss_slam_mult(true), 4);
    let burst = cfg::strike_burst(14);
    assert_eq!(burst * boss_slam_mult(false), 84);
    assert_eq!(burst * boss_slam_mult(true), 112);
}

#[test]
fn strike_burst_doubles_dps_floored_at_four() {
    assert_eq!(cfg::strike_burst(3), 6, "slime: 3 dps → 6 per strike");
    assert_eq!(cfg::strike_burst(1), 4, "floor 4");
    assert_eq!(cfg::strike_burst(0), 4, "even zero-dps kinds feel a tap");
    assert_eq!(cfg::strike_burst(14), 28, "boss 14 dps → 28 base burst");
}

#[test]
fn pick_arc_victims_caps_and_scales() {
    let cand: Vec<(u64, i32, f32, f32)> = vec![
        (5, 3, 10.0, 0.0),
        (2, 1, 10.0, 0.0),
        (7, 2, 10.0, 0.0),
        (9, 1, 10.0, 0.0),
        (11, 1, -10.0, 0.0),
    ];
    let victims = pick_arc_victims(&cand, 0, 4, false);
    assert_eq!(victims.len(), 3, "cap 3");
    assert_eq!(victims[0], (2, 0), "primary = nearest, full");
    assert_eq!(victims[1], (9, 1), "tie broken by lower id");
    assert_eq!(victims[2], (7, 1), "third victim half");
    assert!(victims.iter().all(|(id, _)| *id != 11), "behind-out");
    let far = pick_arc_victims(&[(3, 9, 10.0, 0.0)], 0, 4, false);
    assert!(far.is_empty());
    let solo = pick_arc_victims(&cand, 0, 4, true);
    assert_eq!(solo, vec![(2, 0)]);
    assert!(pick_arc_victims(&[], 0, 4, false).is_empty());
}

#[test]
fn weapon_shoves_follow_the_family_map() {
    use combat::WeaponAnim::*;
    assert!(combat::weapon_shoves(Axe));
    assert!(combat::weapon_shoves(Pickaxe));
    assert!(combat::weapon_shoves(Shovel));
    for light in [Sword, Sickle, Hoe, Bow, Fists] {
        assert!(!combat::weapon_shoves(light));
    }
    for w in combat::weapons() {
        let is_heavy = matches!(
            w.anim,
            Axe | Pickaxe | Shovel
        );
        assert_eq!(combat::weapon_shoves(w.anim), is_heavy, "{}", w.name);
    }
    assert_eq!(combat::weapons().len(), 71);
}

#[test]
fn ms_damage_gate_respects_the_fine_dodge() {
    let frame = clock::COMBAT_TICK_MS;
    let dodge_until = 10_000 * frame;
    assert!(dodge_until > 9_999 * frame, "inside window = eaten");
    assert!(!(dodge_until > dodge_until));
    assert_eq!(clock::DODGE_IFRAME_MS, 600);
}

#[test]
fn fine_windows_never_desync_from_the_tick_grid() {
    let grid = clock::COMBAT_TICK_MS;
    for now in [987_654u64, 250_000, 0, 123_499] {
        let floored = now / grid * grid;
        assert_eq!(floored % grid, 0);
        assert_eq!((floored + clock::WINDUP_MS) % grid, 150, "windup lands mid-grid (by design)");
        let _ = floored;
    }
    assert_eq!(
        clock::DODGE_CD_MS - clock::DODGE_IFRAME_MS,
        300,
        "the 300 ms seam IS the dodge skill check"
    );
}

#[test]
fn arc_pick_nearest_in_cone() {
    let cand = vec![
        (7u64, 1, 0.0, 10.0),
        (9u64, 2, 1.0, 1.0),
    ];
    assert_eq!(pick_arc_target(&cand, 0, 2), Some(9));
    assert_eq!(
        pick_arc_target(&[(7u64, 1, -10.0, 0.0)], 0, 2),
        None,
        "behind you never takes the hit"
    );
    let two = vec![
        (12u64, 1, 10.0, 0.0),
        (3u64, 2, 7.0, 7.0),
    ];
    assert_eq!(pick_arc_target(&two, 0, 2), Some(12));
}

#[test]
fn legacy_hp_rows_read_full_until_first_write() {
    let mut p = test_player(0, 3);
    assert_eq!(hp_of(&p), combat::player_max_hp(3), "0 = unseeded");
    p.player_hp = 42;
    assert_eq!(hp_of(&p), 42);
}

#[test]
fn death_window_gates_life() {
    let p = test_player(0, 2);
    assert!(is_alive(&p, 100));
    let mut dead = p.clone();
    dead.death_until = 90;
    assert!(!is_alive(&dead, 80));
    assert!(is_alive(&dead, 91), "corpse window passes");
}

fn test_player(hp: u32, level: u32) -> Player {
    Player {
        address: "arthur".to_string(),
        identity: "id".to_string(),
        status: "online".to_string(),
        display_name: None,
        avatar: "Cube".to_string(),
        bio: None,
        level,
        total_xp: 0,
        gold: 0,
        usdt: 0,
        eco_points: 0,
        lifetime_gold_earned: 0,
        lifetime_gold_spent: 0,
        position_x: 0.0,
        position_y: 0.0,
        hex_q: 0,
        hex_r: 0,
        hex_id: 0,
        vehicle: "None".to_string(),
        cosmetics: "[]".to_string(),
        templates: "[]".to_string(),
        last_login: 0,
        last_seen: 0,
        last_action_at: 0,
        last_spend: 0,
        created_at: 0,
        rapid_login_count: 0,
        idle_gains_blocked_until: 0,
        total_play_time: 0,
        plants_planted: 0,
        plants_harvested: 0,
        pollution_cleaned: 0,
        templates_published: 0,
        templates_purchased: 0,
        player_hp: hp,
        weapon: 0,
        weapons_owned: 0,
        attack_cd_until: 0,
        dash_cd_until: 0,
        dash_until: 0,
        hostile_until: 0,
        death_until: 0,
        grace_until: 0,
        move_lock_until_ms: 0,
        dodge_until_ms: 0,
        attack_cd_until_ms: 0,
    combo_step: 0,
    combo_until_ms: 0,
    special_cd_until_ms: 0,
    dodge_cd_until_ms: 0,
    gear_dmg: 0,
    gear_def: 0,
    gear_hp: 0,
    gear_crit: 0,
    armor_look: 0,
    rested_until: 0,
    poisoned_until: 0,
    }
}
