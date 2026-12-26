pub const STEEP_FROM: u32 = 10;
pub const STEEP_PCT: u64 = 7;

pub fn xp_for_next_level(level: u32) -> u64 {
    (level as u64).pow(2) * (100 + STEEP_PCT * level.saturating_sub(STEEP_FROM) as u64)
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
    use super::*;
    use crate::zones::LEVEL_CAP;

    #[test]
    fn xp_for_next_level_grows_with_the_square() {
        assert_eq!(xp_for_next_level(1), 100);
        assert_eq!(xp_for_next_level(2), 400);
        assert_eq!(xp_for_next_level(3), 900);
        assert_eq!(xp_for_next_level(10), 10_000);
    }

    fn first_curve(level: u32) -> u64 {
        100 * (level as u64).pow(2)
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
    fn the_level_reaches_the_cap_at_the_cap_xp_and_agrees_with_the_ring() {
        let total: u64 = (1..LEVEL_CAP).map(xp_for_next_level).sum();
        assert_eq!(calculate_level(total - 1), LEVEL_CAP - 1);
        assert_eq!(calculate_level(total), LEVEL_CAP);
        for xp in (0..total + 50_000).step_by(7_919) {
            assert_eq!(calculate_level(xp), level_progress(xp).0, "{xp}");
        }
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
