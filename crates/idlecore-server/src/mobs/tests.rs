use super::*;

const NO_STRUCTS: [(u64, i32); 0] = [];

#[test]
fn mobs_melee_the_nearest_structure_before_the_capital() {
    let nearby = [(7u64, 1)];
    let (target, capital) = engagement_target(&nearby, 1, 1);
    assert_eq!(target, Some(7));
    assert!(!capital);
}

#[test]
fn mobs_only_melee_structures_within_one_hex() {
    let nearby = [(7u64, 2)];
    let (target, capital) = engagement_target(&nearby, 3, 1);
    assert_eq!(target, None);
    assert!(!capital, "capital 3 hexes away is not reachable");
}

#[test]
fn archers_hit_structures_their_measly_melee_kind_would_miss() {
    let nearby = [(7u64, 2)];
    assert_eq!(engagement_target(&nearby, 3, 1).0, None);
    let archer = cfg::mob_kind("Archer Goblin").unwrap();
    let (target, _) = engagement_target(&nearby, 3, archer.range_hexes);
    assert_eq!(target, Some(7), "ranged mobs open fire without closing");
    let far = [(7u64, 4)];
    assert_eq!(engagement_target(&far, 9, archer.range_hexes).0, None);
}

#[test]
fn mobs_hit_the_capital_when_adjacent_and_unobstructed() {
    let (target, capital) = engagement_target(&NO_STRUCTS, 1, 1);
    assert_eq!(target, None);
    assert!(capital);
    let (_, capital0) = engagement_target(&NO_STRUCTS, 0, 1);
    assert!(capital0);
    let (t, c) = engagement_target(&NO_STRUCTS, 4, 1);
    assert_eq!(t, None);
    assert!(!c);
    let (_, capital_far) = engagement_target(&NO_STRUCTS, 2, 3);
    assert!(!capital_far, "archers never snipe the capital at range");
}

#[test]
fn ties_pick_the_deterministic_structure() {
    let nearby = [(99u64, 1), (42u64, 1)];
    let (target, _) = engagement_target(&nearby, 1, 1);
    assert_eq!(target, Some(42));
    let near2 = [(1u64, 0), (2u64, 1)];
    let (target2, _) = engagement_target(&near2, 1, 1);
    assert_eq!(target2, Some(1));
}

#[test]
fn sapper_bonus_only_applies_to_walls() {
    let spear = cfg::mob_kind("Spear Goblin").unwrap();
    assert_eq!(engagement_dps(spear, true), spear.dps + spear.wall_dps);
    assert_eq!(engagement_dps(spear, false), spear.dps, "towers pay full");
    let slime = cfg::mob_kind("Slime").unwrap();
    assert_eq!(engagement_dps(slime, true), slime.dps);
}

#[test]
fn splash_hits_every_other_adjacent_structure() {
    let bomb = cfg::mob_kind("Bomb Goblin").unwrap();
    let nearby = [(42u64, 0), (7u64, 1), (99u64, 1), (100u64, 2)];
    let target = engagement_target(&nearby, 3, bomb.range_hexes).0.unwrap();
    assert_eq!(target, 42);
    assert_eq!(splash_targets(target, &nearby), vec![7, 99], "42 excluded, 100 out of reach");
    assert_eq!(splash_targets(42, &[(42u64, 0)]), Vec::<u64>::new());
}

#[test]
fn march_steps_strictly_toward_the_capital() {
    let mut q = 5;
    let mut r = 0;
    let dist0 = tile_distance(q, r, 0, 0);
    for _ in 0..dist0 {
        let before = tile_distance(q, r, 0, 0);
        let (nq, nr) = step_toward_hex(q, r, 0, 0);
        assert!(
            tile_distance(nq, nr, 0, 0) < before,
            "step ({q},{r}) -> ({nq},{nr}) must close the gap"
        );
        q = nq;
        r = nr;
    }
    assert_eq!((q, r), (0, 0), "march reaches the capital");
    let (mq, mr) = step_toward_hex(-3, 4, 0, 0);
    assert!(tile_distance(mq, mr, 0, 0) < tile_distance(-3, 4, 0, 0));
}

#[test]
fn march_steps_around_walls_and_report_walled_in() {
    use std::collections::HashSet;
    let mut blocked = HashSet::new();
    blocked.insert((4, 0));
    let mut q = 5;
    let mut r = 0;
    for _ in 0..5 {
        let before = tile_distance(q, r, 0, 0);
        let next = step_toward_hex_avoiding(q, r, 0, 0, &blocked);
        let (nq, nr) = next.expect("an open strictly-closing tile exists");
        assert!(tile_distance(nq, nr, 0, 0) < before);
        assert!(
            !blocked.contains(&(nq, nr)),
            "march never steps onto a wall"
        );
        q = nq;
        r = nr;
    }
    assert_eq!((q, r), (0, 0));
    let mut wallring = HashSet::new();
    for dq in -1..=1 {
        for dr in -1..=1 {
            if (dq, dr) != (0, 0) {
                wallring.insert((dq, dr));
            }
        }
    }
    assert_eq!(step_toward_hex_avoiding(0, 0, 0, 5, &wallring), None);
    let walls = [(42u64, 1, 0), (7u64, 1, 0), (99u64, 3, 0)];
    assert_eq!(nearest_wall_target(&walls, (0, 0), (0, 5), 1), Some(7));
    assert_eq!(
        nearest_wall_target(&walls, (0, 0), (0, 5), 2),
        Some(7),
        "3 out is beyond chew range even when nearest overall"
    );
    assert_eq!(nearest_wall_target(&walls, (0, 0), (0, 5), 0), None);
}

#[test]
fn encircle_ring_spots_are_deterministic_by_rank() {
    assert_eq!(encircle_spot(0), (-1, -1));
    assert_eq!(encircle_spot(1), (1, -1));
    assert_eq!(encircle_spot(7), (0, 1));
    assert_eq!(encircle_spot(8), (-1, -1), "wraps");
    assert_eq!(encircle_spot(16), (-1, -1), "wraps plurally");
    for rank in 0..16u32 {
        let (dx, dy) = encircle_spot(rank);
        assert_eq!(dx.abs().max(dy.abs()), 1, "spot {rank} is ring-adjacent");
    }
}

fn capital_at(grace_until: u64, last_raid_at: u64) -> Capital {
    Capital {
        capital_id: 1,
        owner: "addr-A".to_string(),
        hex_id: 0,
        hp: 100,
        level: 1,
        total_xp: 0,
        grace_until,
        placed_at: 0,
        last_raid_at,
        destroyed: false,
        spawn_q: i32::MIN,
        spawn_r: i32::MIN,
        path_hexes: Vec::new(),
    }
}

#[test]
fn wave_grace_suppresses_spawns() {
    let cap = capital_at(5_000, 0);
    assert!(!wave_eligible(4_999, cap.grace_until, cap.last_raid_at, false));
    assert!(wave_eligible(5_000, cap.grace_until, cap.last_raid_at, false));
}

#[test]
fn path_target_walks_the_line_node_by_node() {
    let (sq, sr, cq, cr) = (0, 0, 6, 2);
    let line = idlecore_core::grid::hex_line(sq, sr, cq, cr);
    assert_eq!(raid_lane_target(sq, sr, &line, 1), (1, line[1]));
    let mid = line[3];
    assert_eq!(raid_lane_target(mid.0, mid.1, &line, 4), (4, line[4]));
    let near = line[line.len() - 2];
    assert_eq!(raid_lane_target(near.0, near.1, &line, (line.len() - 1) as u32), (line.len() - 1, (cq, cr)));
    assert_eq!(raid_lane_target(cq, cr, &line, (line.len() - 1) as u32), (line.len() - 1, (cq, cr)));
}

#[test]
fn lane_reentry_never_skips_past_the_claim() {
    let line = idlecore_core::grid::hex_line(0, 0, 6, 0);
    let (cq, cr) = (6, 0);
    let (idx, target) = raid_lane_target(5, -1, &line, 2);
    assert!(idx <= 2, "off-trace re-entry may not claim beyond {idx}");
    assert!(target != (cq, cr) || idx <= 2);
    let (idx, target) = raid_lane_target(2, -1, &line, 3);
    let (d, i) = line[..=3]
        .iter()
        .enumerate()
        .map(|(i, &(nq, nr))| (tile_distance(2, -1, nq, nr), i))
        .min()
        .unwrap();
    assert_eq!(idx, i);
    assert_eq!(target, line[i]);
    assert_eq!(d, tile_distance(2, -1, target.0, target.1));
}

#[test]
fn off_trace_claim_walks_back_instead_of_forward() {
    let line = idlecore_core::grid::hex_line(0, 0, 6, 0);
    let (idx, target) = raid_lane_target(9, 9, &line, 3);
    assert!(idx <= 3, "target index {idx} never beyond the claim");
    assert_eq!(target, line[idx]);
    let (idx, target) = raid_lane_target(4, -1, &line, 3);
    assert_eq!(idx, 3);
    assert_eq!(target, line[3]);
}

#[test]
fn legacy_capital_without_spawn_keeps_free_march() {
    assert_eq!(raid_lane_target(2, 3, &[], 0), (0, (2, 3)));
}

#[test]
fn landing_past_the_claim_re_treads_the_bend() {
    let line = idlecore_core::grid::hex_line(0, 0, 6, 0);
    assert_eq!(raid_lane_target(line[2].0, line[2].1, &line, 1), (1, line[1]));
    let (idx, target) = raid_lane_target(line[3].0, line[3].1, &line, 1);
    assert_eq!(idx, 1, "claim never jumps past a shove");
    assert_eq!(target, line[2]);
    assert_eq!(raid_lane_target(line[1].0, line[1].1, &line, 1), (2, line[2]));
}

#[test]
fn knockback_never_lets_a_raider_skip_a_bend() {
    for seed in 1..25u64 {
        let mut s = seed * 9_317;
        let mut rand = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        let path = crate::capital::generate_raid_path(8, 4, 0, 0, |_, _| true, &mut rand);
        let cap = *path.last().unwrap();
        let blocked: std::collections::HashSet<(i32, i32)> =
            [(cap.0, cap.1)].into_iter().collect();
        let mut mob = path[0];
        let mut claim: u32 = 1;
        let mut steps = 0;
        while steps < 300 {
            if steps == 6 {
                let side = [(0, -1), (-1, 0), (1, 0), (0, 1), (-1, -1), (1, 1)]
                    [((rand() >> 4) % 6) as usize];
                mob = (mob.0 + side.0, mob.1 + side.1);
            }
            let (mq, mr) = mob;
            let old_claim = claim;
            let (idx, (tq, tr)) = raid_lane_target(mq, mr, &path, claim);
            claim = idx as u32;
            assert!(
                idx as u32 <= old_claim + 1,
                "seed {seed}: claim jumped from a shove (idx {idx} > old {old_claim})"
            );
            if (tq, tr) == (mq, mr) {
                break;
            }
            let Some(next) = step_toward_hex_avoiding(mq, mr, tq, tr, &blocked) else {
                break;
            };
            mob = next;
            steps += 1;
        }
        let d = tile_distance(mob.0, mob.1, cap.0, cap.1);
        assert!(
            d <= 1,
            "seed {seed}: knocked raider ended {d} hexes from its capital (path {path:?})"
        );
    }
}

#[test]
fn path_target_at_the_capital_stays_put() {
    let line = idlecore_core::grid::hex_line(0, 0, 4, 2);
    assert_eq!(raid_lane_target(4, 2, &line, (line.len() - 1) as u32), (line.len() - 1, (4, 2)));
}

#[test]
fn stamped_trace_marches_arrive_at_the_capital_ring() {
    for seed in 1..25u64 {
        let mut s = seed * 3_771;
        let mut rand = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        let path = crate::capital::generate_raid_path(8, 4, 0, 0, |_, _| true, &mut rand);
        let cap = *path.last().unwrap();
        let blocked: std::collections::HashSet<(i32, i32)> =
            [(cap.0, cap.1)].into_iter().collect();
        let mut mob = path[0];
        let mut claim: u32 = 1;
        let mut steps = 0;
        let on_trace = true;
        while steps < 200 {
            let (mq, mr) = mob;
            let (idx, (tq, tr)) = raid_lane_target(mq, mr, &path, claim);
            claim = idx as u32;
            if (tq, tr) == (mq, mr) {
                break;
            }
            let Some(next) = step_toward_hex_avoiding(mq, mr, tq, tr, &blocked) else {
                break;
            };
            assert!(
                path.contains(&next),
                "seed {seed}: mob left the trace at {next:?} (target {tq},{tr}) path {path:?}"
            );
            mob = next;
            steps += 1;
            if mob == cap {
                break;
            }
        }
        let d = tile_distance(mob.0, mob.1, cap.0, cap.1);
        assert!(
            d <= 1,
            "seed {seed}: mob ended {d} hexes from its capital, never touching it (path {path:?})"
        );
        assert!(steps > 0, "seed {seed}: mob never moved");
        let _ = on_trace;
    }
}

#[test]
fn single_wave_is_an_invariant() {
    let cap = capital_at(0, 0);
    assert!(!wave_eligible(999_999, cap.grace_until, cap.last_raid_at, true));
    assert!(wave_eligible(cfg::WAVE_REATTACK_SECS, cap.grace_until, 0, false));
}

#[test]
fn wave_reattack_window_counts_from_last_raid() {
    let cap = capital_at(0, cfg::WAVE_REATTACK_SECS);
    assert!(!wave_eligible(
        2 * cfg::WAVE_REATTACK_SECS - 1,
        cap.grace_until,
        cap.last_raid_at,
        false
    ));
    assert!(wave_eligible(
        2 * cfg::WAVE_REATTACK_SECS,
        cap.grace_until,
        cap.last_raid_at,
        false
    ));
    assert!(wave_eligible(
        cfg::WAVE_REATTACK_SECS.max(60),
        cap.grace_until,
        capital_at(60, 0).last_raid_at,
        false
    ));
}

#[test]
fn frontier_tiles_skip_water_unowned_unmaterialized_and_duplicates() {
    use std::collections::HashSet;
    let owned: HashSet<u64> = [tile_id_of(0, 0), tile_id_of(1, 0)]
        .into_iter()
        .collect();
    let terrain = |id: u64| -> Option<bool> {
        let c = TileCoord::from_id(id);
        if (c.x, c.y) == (0, 1) {
            return Some(true);
        }
        if (c.x, c.y) == (1, 1) {
            return None;
        }
        Some(false)
    };
    let borders = frontier_tiles(&owned, terrain);
    let frontier_expected = vec![
        (-1, -1), (-1, 0), (-1, 1), (0, -1), (1, -1), (2, -1), (2, 0), (2, 1),
    ];
    assert_eq!(
        borders,
        frontier_expected,
        "sorted, water and unmaterialized skipped, shared frontier deduped"
    );
    for &(q, r) in &borders {
        assert!(!owned.contains(&tile_id_of(q, r)), "border ({q},{r}) must be unowned");
        let is_adjacent = TileCoord::new(q, r)
            .neighbors()
            .iter()
            .any(|&(nq, nr)| owned.contains(&tile_id_of(nq, nr)));
        assert!(is_adjacent, "border ({q},{r}) not adjacent to owned land");
    }
}

#[test]
fn pick_border_points_strides_two_ends() {
    assert_eq!(pick_border_points(&[(3, 4)]), vec![(3, 4)]);
    assert_eq!(pick_border_points(&[(0, 2), (2, 0)]), vec![(0, 2), (2, 0)]);
    let five: Vec<(i32, i32)> = (0..5).map(|i| (i, 0)).collect();
    assert_eq!(pick_border_points(&five), vec![(0, 0), (3, 0)]);
    assert_eq!(pick_border_points(&[]), Vec::<(i32, i32)>::new());
}
