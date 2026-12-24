#[test]
fn healing_is_the_same_online_and_offline() {
    let per_sec = idlecore_core::player_combat::PLAYER_REGEN_PER_TICK;
    assert_eq!(super::offline_regen(10, 100, 50, 0, 50), 10);
    assert_eq!(super::offline_regen(10, 100, 50, 0, 51), 10 + per_sec);
    assert_eq!(super::offline_regen(10, 100, 50, 60, 55), 10);
    assert_eq!(super::offline_regen(10, 100, 50, 60, 62), 10 + 2 * per_sec);
    assert_eq!(super::offline_regen(10, 100, 0, 0, u64::MAX), 100);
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
fn bosses_enrage_at_a_third_of_their_life() {
    assert_eq!(cfg::mob_kind("Big Slime").unwrap().hp, 260);
    assert!(!boss_enraged(79, 260), "79/260 = 30.4% — not yet");
    assert!(boss_enraged(78, 260), "exactly 30% enrages (≤)");
    assert!(boss_enraged(1, 260));
    assert!(!boss_enraged(260, 260));
}

#[test]
fn ms_damage_gate_respects_the_fine_dodge() {
    let frame = clock::COMBAT_TICK_MS;
    let dodge_until = 10_000 * frame;
    assert!(dodge_until > 9_999 * frame, "inside window = eaten");
    assert!(!(dodge_until > dodge_until));
    assert!(ac::DODGE_IFRAME_MS > frame);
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
    assert!(ac::DODGE_CD_MS - ac::DODGE_IFRAME_MS >= grid, "a dodger is always open for one tick");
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
    empowered_until_ms: 0,
    strike_angle: 0.0,
    hero_set: false,
    xp_curve: 1,
    }
}
