pub const COMBAT_TICK_MS: u64 = 250;

pub const DODGE_IFRAME_MS: u64 = 600;

pub const DODGE_CD_MS: u64 = 900;

pub fn weapon_commit_ms(anim: crate::player_combat::WeaponAnim) -> u64 {
    use crate::player_combat::WeaponAnim as W;
    match anim {
        W::Sword => 550,
        W::Bow => 700,
        W::Axe => 800,
        W::Sickle => 450,
        W::Pickaxe => 650,
        W::Hoe => 500,
        W::Shovel => 500,
        W::Fists => 260,
    }
}

#[inline]
pub fn due(now_ms: u64, target_ms: u64) -> bool {
    target_ms != 0 && now_ms >= target_ms
}

pub const WINDUP_MS: u64 = 900;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dodge_window_matches_the_client_burst() {
        assert_eq!(DODGE_IFRAME_MS, 600, "the client's 0.6 s step — server window mirrors it");
        assert_eq!(DODGE_CD_MS, 900, "dodge chained twice, never spammed");
        assert_eq!(COMBAT_TICK_MS, 250, "the fine clock");
    }

    #[test]
    fn weapon_commitment_is_real_but_tiny() {
        assert_eq!(weapon_commit_ms(crate::player_combat::WeaponAnim::Fists), 260);
        assert_eq!(weapon_commit_ms(crate::player_combat::WeaponAnim::Sword), 550);
        assert_eq!(weapon_commit_ms(crate::player_combat::WeaponAnim::Axe), 800);
        for anim in [
            crate::player_combat::WeaponAnim::Sword,
            crate::player_combat::WeaponAnim::Bow,
            crate::player_combat::WeaponAnim::Axe,
            crate::player_combat::WeaponAnim::Sickle,
            crate::player_combat::WeaponAnim::Pickaxe,
            crate::player_combat::WeaponAnim::Hoe,
            crate::player_combat::WeaponAnim::Shovel,
            crate::player_combat::WeaponAnim::Fists,
        ] {
            assert!(weapon_commit_ms(anim) >= 200, "commitment always real");
            assert!(weapon_commit_ms(anim) <= 800, "never a stun");
        }
    }

    #[test]
    fn due_is_truthy_only_when_armed() {
        assert!(!due(1_000, 0));
        assert!(!due(999, 1_000));
        assert!(due(1_000, 1_000));
        assert!(due(1_500, 1_000));
    }

}
