use crate::zones::LEVEL_CAP;

pub const CURVE: u8 = 1;
pub const STEEP_FROM: u32 = 10;
pub const STEEP_PCT: u64 = 7;

pub fn xp_for_next_level(level: u32) -> u64 {
    (level as u64).pow(2) * (100 + STEEP_PCT * level.saturating_sub(STEEP_FROM) as u64)
}

fn first_curve(level: u32) -> u64 {
    100 * (level as u64).pow(2)
}

pub fn on_curve(total_xp: u64, curve: u8) -> u64 {
    if curve >= CURVE {
        return total_xp;
    }
    let (mut left, mut total) = (total_xp, 0u64);
    for level in 1..LEVEL_CAP {
        let (old, new) = (first_curve(level), xp_for_next_level(level));
        if left < old {
            return total + (u128::from(left) * u128::from(new) / u128::from(old)) as u64;
        }
        left -= old;
        total += new;
    }
    total.saturating_add(left)
}

pub fn calculate_level(total_xp: u64) -> u32 {
    let mut level = 1u32;
    let mut xp_needed = xp_for_next_level(1);
    let mut remaining = total_xp;
    while remaining >= xp_needed {
        remaining -= xp_needed;
        level += 1;
        xp_needed = xp_for_next_level(level);
    }
    level
}

pub fn xp_remaining_for_next_level(level: u32, total_xp: u64) -> u64 {
    let xp_needed = xp_for_next_level(level);
    let xp_to_reach_level: u64 = (1..level).map(|l| xp_for_next_level(l)).sum();
    let xp_used_at_level = total_xp.saturating_sub(xp_to_reach_level);
    xp_needed.saturating_sub(xp_used_at_level)
}

pub fn level_progress(total_xp: u64) -> (u32, u64, u64, f32) {
    let mut level = 1u32;
    let mut remaining = total_xp;
    let mut needed = xp_for_next_level(1);
    while remaining >= needed {
        remaining -= needed;
        level += 1;
        needed = xp_for_next_level(level);
    }
    let frac = remaining as f32 / needed as f32;
    (level, remaining, needed, frac.min(1.0))
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_xp_for_next_level() {
        assert_eq!(super::xp_for_next_level(1), 100);
        assert_eq!(super::xp_for_next_level(2), 400);
        assert_eq!(super::xp_for_next_level(3), 900);
        assert_eq!(super::xp_for_next_level(10), 10_000);
    }

    #[test]
    fn test_calculate_level() {
        assert_eq!(super::calculate_level(0), 1);
        assert_eq!(super::calculate_level(99), 1);
        assert_eq!(super::calculate_level(100), 2);
        assert_eq!(super::calculate_level(499), 2);
        assert_eq!(super::calculate_level(500), 3);
    }

    #[test]
    fn test_xp_remaining() {
        assert_eq!(super::xp_remaining_for_next_level(1, 0), 100);
        assert_eq!(super::xp_remaining_for_next_level(1, 100), 0);
        assert_eq!(super::xp_remaining_for_next_level(1, 150), 0);
        assert_eq!(super::xp_remaining_for_next_level(2, 300), 200);
        assert_eq!(super::xp_remaining_for_next_level(2, 500), 0);
    }
}

#[cfg(test)]
mod additional_tests {
    use super::*;

    fn before(total_xp: u64) -> (u32, f64) {
        let (mut level, mut left) = (1, total_xp);
        while level < LEVEL_CAP && left >= first_curve(level) {
            left -= first_curve(level);
            level += 1;
        }
        (level, left as f64 / first_curve(level) as f64)
    }

    #[test]
    fn the_new_curve_keeps_every_level_and_its_progress() {
        let cap: u64 = (1..LEVEL_CAP).map(first_curve).sum();
        for xp in (0..cap).step_by(977).chain((1..LEVEL_CAP).scan(0, |sum, l| { *sum += first_curve(l); Some(*sum) }).flat_map(|x| [x - 1, x])) {
            let (level, part) = before(xp);
            let (now, _, _, share) = level_progress(on_curve(xp, 0));
            assert_eq!(now, level, "{xp}");
            if level < LEVEL_CAP {
                assert!((f64::from(share) - part).abs() < 0.011, "{xp}: {share} {part}");
            }
        }
    }

    #[test]
    fn stars_and_players_already_moved_are_left_alone() {
        let old: u64 = (1..LEVEL_CAP).map(first_curve).sum();
        let new: u64 = (1..LEVEL_CAP).map(xp_for_next_level).sum();
        assert_eq!(on_curve(old + 123_456, 0), new + 123_456);
        assert_eq!(on_curve(old, 0), new);
        for xp in [0, 777, 90_000, old, u64::MAX] {
            assert_eq!(on_curve(xp, CURVE), xp);
            assert_eq!(on_curve(on_curve(xp, 0), CURVE), on_curve(xp, 0));
        }
    }

    #[test]
    fn only_the_later_levels_ask_for_more() {
        assert!((1..=STEEP_FROM).all(|l| xp_for_next_level(l) == first_curve(l)));
        assert!(xp_for_next_level(20) * 10 < first_curve(20) * 18);
        assert!(xp_for_next_level(59) > first_curve(59) * 4);
    }

    #[test]
    fn threshold_exactness() {
        assert_eq!(calculate_level(0), 1);
        assert_eq!(calculate_level(99), 1);
        assert_eq!(calculate_level(100), 2);
        assert_eq!(calculate_level(499), 2);
        assert_eq!(calculate_level(500), 3);
        assert_eq!(calculate_level(501), 3);
    }

    #[test]
    fn level_cap_at_100() {
        let huge = xp_for_next_level(99);
        let total = (1u32..=99).map(|l| xp_for_next_level(l)).sum::<u64>();
        assert_eq!(calculate_level(total - 1), 99);
        assert_eq!(calculate_level(total), 100);
        assert!(calculate_level(u64::MAX / 1000) > 100);
    }

    #[test]
    fn xp_remaining_boundaries() {
        assert_eq!(xp_remaining_for_next_level(1, 0), 100);
        assert_eq!(xp_remaining_for_next_level(1, 99), 1);
        assert_eq!(xp_remaining_for_next_level(1, 100), 0);
        assert_eq!(xp_remaining_for_next_level(3, 600), 800);
    }

    #[test]
    fn level_progress_tracks_the_ring_fill() {
        assert_eq!(level_progress(0), (1, 0, 100, 0.0));
        assert_eq!(level_progress(99), (1, 99, 100, 0.99));
        let (level, used, needed, frac) = level_progress(300);
        assert_eq!((level, used, needed), (2, 200, 400));
        assert!((frac - 0.5).abs() < 1e-6);
        assert_eq!(level_progress(500), (3, 0, 900, 0.0));
        let (level, used, needed, _) = level_progress(560);
        assert_eq!((level, used, needed), (3, 60, 900));
    }
}
