use super::*;

#[test]
fn healing_is_the_same_online_and_offline() {
    let per_sec = idlecore_core::player_combat::PLAYER_REGEN_PER_TICK;
    assert_eq!(offline_regen(10, 100, 50, 0, 50), 10);
    assert_eq!(offline_regen(10, 100, 50, 0, 51), 10 + per_sec);
    assert_eq!(offline_regen(10, 100, 50, 60, 55), 10);
    assert_eq!(offline_regen(10, 100, 50, 60, 62), 10 + 2 * per_sec);
    assert_eq!(offline_regen(10, 100, 0, 0, u64::MAX), 100);
}

#[test]
fn respawn_due_only_after_death_timer_runs_out() {
    assert!(!respawn_due(0, 100));
    assert!(!respawn_due(150, 100));
    assert!(respawn_due(100, 100));
    assert!(respawn_due(40, 100));
}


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
fn windup_lands_mid_grid() {
    assert_eq!(clock::WINDUP_MS % clock::COMBAT_TICK_MS, 150, "windup lands mid-grid (by design)");
    assert!(ac::DODGE_CD_MS - ac::DODGE_IFRAME_MS >= clock::COMBAT_TICK_MS, "a dodger is always open for one tick");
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
    let mut p = crate::player::resolve_login(None, "arthur", "id", 0).unwrap().player;
    (p.player_hp, p.level) = (hp, level);
    p
}
