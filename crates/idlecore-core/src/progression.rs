pub fn xp_for_next_level(level: u32) -> u64 {
    100 * (level as u64).pow(2)
}

pub fn calculate_level(total_xp: u64) -> u32 {
    let mut level = 1u32;
    let mut xp_needed = 100u64;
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
