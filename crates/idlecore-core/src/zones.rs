use crate::earth::Biome;

pub const LEVEL_CAP: u32 = 60;
pub const REGION_TILES: i32 = 64;
pub const STARTER_MAX_LEVEL: u32 = 4;

pub fn band(biome: Biome) -> (u32, u32) {
    match biome {
        Biome::Grass | Biome::Grassland => (1, 12),
        Biome::Forest => (8, 20),
        Biome::Desert => (18, 32),
        Biome::City => (22, 36),
        Biome::Taiga => (28, 40),
        Biome::Tundra | Biome::Mountain => (38, 50),
        Biome::Rainforest => (45, 56),
        Biome::PolarIce => (54, 60),
        Biome::Water | Biome::Lake => (1, 1),
    }
}

pub fn zone_name(biome: Biome) -> &'static str {
    match biome {
        Biome::Grass | Biome::Grassland => "Campos",
        Biome::Forest => "Floresta",
        Biome::Desert => "Deserto",
        Biome::City => "Ruínas",
        Biome::Taiga => "Taiga",
        Biome::Tundra => "Tundra",
        Biome::Mountain => "Montanhas",
        Biome::Rainforest => "Selva",
        Biome::PolarIce => "Gelo Eterno",
        Biome::Water | Biome::Lake => "Águas",
    }
}

fn hash2(x: i32, y: i32) -> f32 {
    let mut h = (x as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (y as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    (h >> 40) as f32 / (1u64 << 24) as f32
}

pub fn region_noise(q: i32, r: i32) -> f32 {
    let fx = q.div_euclid(REGION_TILES);
    let fy = r.div_euclid(REGION_TILES);
    let tx = q.rem_euclid(REGION_TILES) as f32 / REGION_TILES as f32;
    let ty = r.rem_euclid(REGION_TILES) as f32 / REGION_TILES as f32;
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (sx, sy) = (s(tx), s(ty));
    let a = hash2(fx, fy) + (hash2(fx + 1, fy) - hash2(fx, fy)) * sx;
    let b = hash2(fx, fy + 1) + (hash2(fx + 1, fy + 1) - hash2(fx, fy + 1)) * sx;
    a + (b - a) * sy
}

pub fn level_in_band(biome: Biome, noise: f32) -> u32 {
    let (lo, hi) = band(biome);
    let t = noise.clamp(0.0, 1.0);
    (lo as f32 + (hi - lo) as f32 * t).round() as u32
}

pub fn zone_level(q: i32, r: i32) -> u32 {
    let Some(biome) = crate::earth::biome_at_tile(q, r) else { return 1 };
    level_in_band(biome, region_noise(q, r))
}

pub fn is_starter_tile(q: i32, r: i32) -> bool {
    crate::earth::is_spawnable_tile(q, r) && zone_level(q, r) <= STARTER_MAX_LEVEL && !crate::slots::tile_slots(q, r).any(|(x, y)| crate::landmarks::covers(x, y))
}

pub fn random_starter_tile(mut next_u64: impl FnMut() -> u64, attempts: u32) -> (i32, i32) {
    let mut unit = || (next_u64() >> 11) as f64 / (1u64 << 53) as f64;
    let mut fallback = None;
    for _ in 0..attempts {
        let lon = unit() * 360.0 - 180.0;
        let lat = (unit() * 2.0 - 1.0).asin().to_degrees();
        let (q, r) = crate::earth::lonlat_to_tile(lon, lat);
        if is_starter_tile(q, r) {
            return (q, r);
        }
        if fallback.is_none() && crate::earth::is_spawnable_tile(q, r) && zone_level(q, r) <= 12 {
            fallback = Some((q, r));
        }
    }
    fallback.unwrap_or_else(crate::earth::resolve_spawn_tile)
}

pub fn mob_dmg_for_level(base: u32, level: u32, elite: bool) -> u32 {
    let scaled = base as f32 * (1.0 + 0.14 * level.saturating_sub(1) as f32);
    let d = if elite { scaled * 1.4 } else { scaled };
    (d.round() as u32).max(1)
}

pub fn outgoing_gap_mult(mob_level: u32, player_level: u32) -> f32 {
    let gap = mob_level as i32 - player_level as i32;
    if gap <= 2 {
        1.0
    } else {
        0.85f32.powi(gap - 2).max(0.06)
    }
}

pub fn incoming_gap_mult(mob_level: u32, player_level: u32) -> f32 {
    let gap = mob_level as i32 - player_level as i32;
    if gap <= 2 {
        1.0
    } else {
        (1.0 + 0.1 * (gap - 2) as f32).min(3.5)
    }
}

pub fn windup_scale(mob_level: u32) -> f32 {
    1.0 - 0.3 * (mob_level.saturating_sub(1) as f32 / (LEVEL_CAP - 1) as f32).min(1.0)
}

pub const SAFE_MARGIN: u32 = 2;
pub const SAFE_SEARCH_RADIUS: i32 = 48;

pub fn is_safe_for(q: i32, r: i32, level: u32) -> bool {
    crate::earth::is_spawnable_tile(q, r) && zone_level(q, r) <= level.max(STARTER_MAX_LEVEL).saturating_sub(SAFE_MARGIN).max(STARTER_MAX_LEVEL)
}

pub fn nearest_safe_tile(q: i32, r: i32, level: u32, radius: i32) -> Option<(i32, i32)> {
    if is_safe_for(q, r, level) {
        return Some((q, r));
    }
    for ring in (2..=radius).step_by(2) {
        let mut best: Option<((i32, i32), i32)> = None;
        for d in (-ring..=ring).step_by(2) {
            for (dq, dr) in [(d, -ring), (d, ring), (-ring, d), (ring, d)] {
                let (tq, tr) = (q + dq, r + dr);
                if is_safe_for(tq, tr, level) {
                    let cost = dq * dq + dr * dr;
                    if best.is_none_or(|(_, c)| cost < c) {
                        best = Some(((tq, tr), cost));
                    }
                }
            }
        }
        if let Some((t, _)) = best {
            return Some(t);
        }
    }
    None
}

pub fn kill_gold(mob_level: u32, mult: u64) -> u64 {
    (2 + mob_level as u64 / 2) * mult
}

pub fn base_kill_xp(mob_level: u32) -> u64 {
    12 + 6 * mob_level as u64
}

pub fn level_gap_factor(mob_level: u32, player_level: u32) -> f32 {
    let gap = mob_level as i32 - player_level as i32;
    match gap {
        g if g <= -8 => 0.05,
        g if g <= -5 => 0.25,
        g if g < 0 => 1.0 + 0.1 * g as f32,
        g => (1.0 + 0.1 * g as f32).min(1.5),
    }
}

pub fn kill_xp(mob_level: u32, player_level: u32, mult: u64) -> u64 {
    let xp = base_kill_xp(mob_level) as f32 * level_gap_factor(mob_level, player_level);
    ((xp.round() as u64).max(1)) * mult.max(1)
}

pub fn gear_level_ok(item_level: u32, player_level: u32) -> bool {
    item_level <= player_level + 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progression::{calculate_level, xp_for_next_level};

    #[test]
    fn a_huge_level_gap_is_not_winnable() {
        assert_eq!(outgoing_gap_mult(5, 7), 1.0);
        assert!(outgoing_gap_mult(12, 7) < 0.65);
        assert!(outgoing_gap_mult(50, 7) <= 0.06 + f32::EPSILON);
        assert!(incoming_gap_mult(50, 7) >= 3.5 - f32::EPSILON);
        assert_eq!(incoming_gap_mult(7, 50), 1.0);
        let hits_to_kill = |mob: u32, me: u32| {
            let hp = crate::action_combat::mob_hp_for_level(40, mob, false) as f32;
            let swing = 14.0 * outgoing_gap_mult(mob, me);
            (hp / swing).ceil()
        };
        assert!(hits_to_kill(7, 7) <= 8.0);
        assert!(hits_to_kill(50, 7) >= 300.0);
        let hit = mob_dmg_for_level(5, 50, false) as f32 * incoming_gap_mult(50, 7);
        assert!(hit >= 100.0);
        assert!(windup_scale(60) < windup_scale(1));
    }

    #[test]
    fn safe_respawn_avoids_dangerous_zones() {
        let mut seed = 0x1234_5678_9abc_def0u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for _ in 0..20 {
            let (q, r) = random_starter_tile(&mut next, 512);
            assert_eq!(nearest_safe_tile(q, r, 1, 4), Some((q, r)));
            let (fq, fr) = (q + 9, r - 7);
            let (sq, sr) = nearest_safe_tile(fq, fr, 7, SAFE_SEARCH_RADIUS).expect("a safe tile near a starter tile");
            assert!(is_safe_for(sq, sr, 7));
            assert!(zone_level(sq, sr) <= 5);
        }
    }

    #[test]
    fn bands_climb_with_danger_and_stay_under_the_cap() {
        let order = [Biome::Grassland, Biome::Forest, Biome::Desert, Biome::Taiga, Biome::Tundra, Biome::Rainforest, Biome::PolarIce];
        for w in order.windows(2) {
            assert!(band(w[1]).0 > band(w[0]).0);
        }
        for b in order {
            let (lo, hi) = band(b);
            assert!(lo >= 1 && hi <= LEVEL_CAP && lo < hi);
        }
        assert_eq!(level_in_band(Biome::Grassland, 0.0), 1);
        assert_eq!(level_in_band(Biome::PolarIce, 1.0), LEVEL_CAP);
    }

    #[test]
    fn new_players_start_in_low_zones() {
        let mut seed = 42u64;
        for _ in 0..20 {
            let (q, r) = random_starter_tile(|| { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); seed }, 512);
            assert!(zone_level(q, r) <= 12, "spawned in a level {} zone", zone_level(q, r));
        }
    }

    #[test]
    fn region_noise_is_smooth_and_bounded() {
        for q in (-500..500).step_by(7) {
            let a = region_noise(q, 33);
            let b = region_noise(q + 1, 33);
            assert!((0.0..=1.0).contains(&a));
            assert!((a - b).abs() < 0.08, "jump at {q}: {a} -> {b}");
        }
    }

    #[test]
    fn farming_far_below_your_level_is_pointless() {
        assert!(kill_xp(10, 10, 1) > kill_xp(5, 10, 1) * 3);
        assert!(kill_xp(1, 20, 1) <= 1);
        assert!(kill_xp(14, 10, 1) > kill_xp(10, 10, 1));
        assert!(kill_xp(60, LEVEL_CAP, 1) > 0 && kill_xp(20, LEVEL_CAP, 1) < 10);
    }

    #[test]
    fn mobs_hit_harder_in_deeper_zones() {
        assert!(mob_dmg_for_level(6, 30, false) > 3 * mob_dmg_for_level(6, 1, false));
        assert!(mob_dmg_for_level(6, 10, true) > mob_dmg_for_level(6, 10, false));
    }

    pub const KILLS_PER_HOUR: f64 = 140.0;

    pub fn hours_to(level: u32) -> f64 {
        let mut hours = 0.0;
        for l in 1..level {
            let per_kill = kill_xp(l, l, 1) as f64;
            hours += xp_for_next_level(l) as f64 / per_kill / KILLS_PER_HOUR;
        }
        hours
    }

    #[test]
    fn progression_takes_months_for_a_daily_player() {
        let first_zone = hours_to(12);
        let cap = hours_to(LEVEL_CAP);
        assert!(first_zone < 8.0, "leaving the starter fields took {first_zone:.1}h");
        assert!((570.0..=630.0).contains(&cap), "cap took {cap:.0}h");
        assert_eq!(calculate_level(0), 1);
    }

    #[test]
    fn other_rewards_do_not_shorten_the_road_much() {
        let per_hour = |l: u32| KILLS_PER_HOUR * kill_xp(l, l, 1) as f64;
        let chapters: f64 = crate::quests::CHAPTERS.iter().map(|c| c.reward().xp as f64 / per_hour(c.band().1)).sum();
        assert!((10.0..=36.0).contains(&chapters), "chapters give {chapters:.1}h");
        for l in 1..LEVEL_CAP {
            let day = 3.0 * crate::quests::Task::Hunt.reward(l).xp as f64;
            assert!(day < per_hour(l) * 0.35, "level {l}: {day}");
            let away = crate::idle_config::gains_for_time(std::time::Duration::from_secs(86_400)).xp as f64;
            assert!(away < per_hour(l) * 0.07, "level {l}: {away}");
        }
    }
}
