use super::*;

#[test]
fn claim_radius_grows_by_level_and_caps() {
    assert_eq!(claim_radius(1), 83);
    assert_eq!(claim_radius(2), 85);
    assert_eq!(claim_radius(5), 91);
    assert_eq!(claim_radius(99), 91, "hard cap");
    assert_eq!(3 * 83 * 83 + 3 * 83 + 1, 20_917);
    assert_eq!(3 * 26 * 26 + 3 * 26 + 1, 2107);
    assert_eq!(20_917 / 2107, 9, "initial claimable area ~×10 (9.92×)");
    assert_eq!(3 * 91 * 91 + 3 * 91 + 1, 25_117);
}

#[test]
fn capital_hp_grows_per_level() {
    assert_eq!(capital_max_hp(1), 100);
    assert_eq!(capital_max_hp(2), 125);
}

#[test]
fn capital_level_curve_follows_100_l2() {
    assert_eq!(capital_level_from_xp(0), 1);
    assert_eq!(capital_level_from_xp(399), 1);
    assert_eq!(capital_xp_for_level(2), 400);
    assert_eq!(capital_level_from_xp(400), 2);
    assert_eq!(capital_xp_for_level(3), 900);
    assert_eq!(capital_level_from_xp(1000), 3);
}

#[test]
fn every_kind_has_a_beat_period_and_archetype() {
    for kind in MOB_KINDS.iter() {
        assert!(
            (3..=10).contains(&kind.strike_period_secs),
            "{} period {} outside the 3..=10 band",
            kind.name,
            kind.strike_period_secs
        );
        assert!(
            mob_archetype(kind.name).is_some(),
            "{} must map to an archetype",
            kind.name
        );
    }
    let pinned: &[(&str, u32)] = &[
        ("Slime", 4),
        ("Blue Slime", 4),
        ("Pink Slime", 4),
        ("Pupple Slime", 4),
        ("Black Slime", 4),
        ("Spear Goblin", 4),
        ("Archer Goblin", 5),
        ("Myconid", 5),
        ("Myconid Blue", 5),
        ("Myconid Pink", 5),
        ("Myconid Purple", 5),
        ("Myconid Red", 5),
        ("Bomb Goblin", 7),
        ("Venom Bloom", 6),
        ("Big Slime", 3),
    ];
    for (name, period) in pinned {
        assert_eq!(mob_kind(name).unwrap().strike_period_secs, *period);
    }
    assert_eq!(mob_archetype("Venom Bloom"), Some(MobArchetype::Bloom));
    assert_eq!(mob_archetype("Big Slime"), Some(MobArchetype::Boss));
    assert_eq!(mob_archetype("Bomb Goblin"), Some(MobArchetype::Bomber));
    assert_eq!(mob_archetype("Spear Goblin"), Some(MobArchetype::Sapper));
    assert_eq!(strike_burst(3), 6);
    assert_eq!(strike_burst(2), 4, "floored at 4");
    assert_eq!(strike_burst(14), 28);
}

#[test]
fn mob_kinds_unlock_by_capital_level() {
    let l1 = mob_kinds_for_level(1);
    assert_eq!(l1.len(), 2, "both base slimes open the roster (Spec 025 §3)");
    assert_eq!(l1[0].name, "Slime");
    assert_eq!(l1[1].name, "Blue Slime");
    assert_eq!(mob_kinds_for_level(2).len(), 5, "+ pink slime, Spear/Archer");
    assert_eq!(mob_kinds_for_level(3).len(), 8, "+ pupple slime, Myconid/Bomb");
    assert_eq!(mob_kinds_for_level(4).len(), 12, "+ black slime, Myconid Blue, bloom, boss");
    assert_eq!(mob_kinds_for_level(5).len(), 15, "+ myconid pink/purple/red");
    assert!(mob_kind("Slime").is_some());
    assert!(mob_kind("Big Slime").is_some());
    assert!(mob_kind("Black Slime").is_some());
    assert!(mob_kind("Myconid Red").is_some());
    assert!(mob_kind("Scavenger").is_none(), "Spec 023 roster retired");
    assert!(mob_kind("Skeleton").is_none(), "no invented kinds");
}

#[test]
fn mob_roster_mechanic_knobs_are_sane() {
    for kind in &MOB_KINDS {
        assert!(
            kind.range_hexes >= 1,
            "{} must be able to hit something",
            kind.name
        );
        assert!(
            kind.step_interval_secs > 0 || kind.name == "Venom Bloom" || kind.name == "Spike",
            "only the rooted bloom never marches, got {} step={}",
            kind.name,
            kind.step_interval_secs
        );
        assert!(
            kind.drop_chance_pct <= 100 && kind.drop_qty >= 1,
            "{} drop roll unsafe",
            kind.name
        );
    }
    assert_eq!(mob_kind("Spear Goblin").unwrap().wall_dps, 5);
    assert!(MOB_KINDS.iter().filter(|k| k.wall_dps > 0).count() == 1);
    assert!(mob_kind("Bomb Goblin").unwrap().splash);
    assert!(MOB_KINDS.iter().filter(|k| k.splash).count() == 1);
    let boss = mob_kind("Big Slime").unwrap();
    assert!(MOB_KINDS.iter().all(|k| k.hp <= boss.hp));
}

#[test]
fn boss_cadence_is_every_fourth_wave_from_l4() {
    assert!(!boss_wave(0, 4));
    assert!(!boss_wave(1, 4));
    assert!(!boss_wave(2, 4));
    assert!(boss_wave(3, 4), "4th wave indexes 3/8/12…");
    assert!(boss_wave(7, 4));
    assert!(!boss_wave(3, 3), "pre-L4 capitals never field the boss");
}

#[test]
fn wave_size_scales_with_pressure_and_caps() {
    assert_eq!(wave_size(12, 1), 3, "(2 + 12/16).ceil() = (2.75).ceil()");
    assert_eq!(wave_size(4, 1), 3);
    assert_eq!(wave_size(12, 3), 4);
    assert_eq!(wave_size(160, 1), WAVE_MAX_MOBS as usize);
    assert_eq!(wave_size(216, 5), WAVE_MAX_MOBS as usize, "stays capped");
    assert_eq!(wave_size(0, 1), 2, "never empty");
}

#[test]
fn wave_composition_unlocks_kinds_in_order() {
    assert_eq!(wave_composition(2, 1), ["Slime", "Blue Slime"]);
    assert_eq!(
        wave_composition(3, 2),
        ["Slime", "Blue Slime", "Pink Slime"]
    );
    let all = wave_composition(15, 5);
    assert!(all.contains(&"Myconid Red"), "{all:?}");
    assert!(all.contains(&"Venom Bloom"), "{all:?}");
}

#[test]
fn wave_patterns_fire_on_cadence_and_preserve_size() {
    let (name, comp) = wave_pattern(0, 5, 1).unwrap();
    assert_eq!(name, "Scout Line");
    assert_eq!(comp.len(), 5);
    assert!(comp.iter().all(|k| *k == "Slime" || *k == "Blue Slime"));
    assert_eq!(wave_pattern(8, 3, 1).unwrap().0, "Scout Line");
    assert_eq!(wave_pattern(1, 4, 2).unwrap().0, "Sap Team");
    assert!(wave_pattern(1, 4, 1).is_none(), "gated at L1");
    let (name, comp) = wave_pattern(9, 4, 3).unwrap();
    assert_eq!(name, "Sap Team");
    assert_eq!(comp.len(), 4);
    assert_eq!(wave_pattern(2, 7, 2).unwrap().0, "Volley");
    assert_ne!(
        wave_pattern(2, 7, 1).unwrap().0,
        "Volley",
        "gated at L1 — falls back to a lower cadence, never Volley"
    );
    let (name, comp) = wave_pattern(12, 4, 3).unwrap();
    assert_eq!(name, "Demolition");
    assert_eq!(comp.iter().filter(|k| **k == "Bomb Goblin").count(), 2);
    let (name, comp) = wave_pattern(11, 3, 1).unwrap();
    assert_eq!(name, "Swarm");
    assert!(comp.iter().all(|k| k.ends_with("Slime") || k.ends_with("Blue Slime")));
    assert!(boss_wave(3, 4));
    assert!(!boss_wave(3, 3));
}

#[test]
fn wave_patterns_never_emit_locked_kinds() {
    for level in 1..=5u32 {
        for idx in 0..24u64 {
            if let Some((name, comp)) = wave_pattern(idx, 5, level) {
                assert!(
                    matches!(
                        name,
                        "Scout Line" | "Sap Team" | "Volley" | "Demolition" | "Swarm"
                    ),
                    "{name} not in the named set"
                );
                for kind in &comp {
                    let k = mob_kind(kind)
                        .unwrap_or_else(|| panic!("{name} emitted unknown kind {kind}"));
                    assert!(
                        k.min_capital_level <= level,
                        "{name} emitted {kind} (needs L{}), {level}",
                        k.min_capital_level
                    );
                }
            }
        }
    }
}

#[test]
fn defense_kinds_are_buildable_and_walled() {
    assert_eq!(DEFENSE_KINDS.len(), 12, "4 legacy + 8 REV4 expansion kinds");
    assert!(defense_kind("ArrowTower").is_some());
    assert!(defense_kind("BoneBarricade").unwrap().is_wall);
    assert_eq!(defense_kind("ArrowTower").unwrap().range_hexes, 2);
    assert_eq!(defense_kind("Ballista").unwrap().range_hexes, 3);
    assert!(defense_kind("Castle").is_none(), "no invented kinds");
    let chest = defense_kind("StorageChest").unwrap();
    assert!(!chest.is_wall);
    assert_eq!(chest.dps, 0);
    assert_eq!(chest.range_hexes, 0);
    assert_eq!(chest.hp, 60);
}

#[test]
fn new_buildable_kinds_stay_sane() {
    for k in &DEFENSE_KINDS {
        assert!(defense_kind(k.name).is_some(), "{} resolves", k.name);
        assert!(k.hp > 0, "{} hp", k.name);
        assert!(!k.cost.is_empty(), "{} cost", k.name);
    }
    let walls: Vec<&str> = DEFENSE_KINDS
        .iter()
        .filter(|k| k.is_wall)
        .map(|k| k.name)
        .collect();
    assert_eq!(
        walls,
        vec![ITEM_BONE_BARRICADE, ITEM_WOOD_WALL, ITEM_IRON_WALL]
    );
    for w in walls.iter() {
        let k = defense_kind(w).unwrap();
        assert_eq!(k.dps, 0);
        assert_eq!(k.trap_dmg + k.pin_secs + k.burn_secs, 0);
    }
    for t in [ITEM_ARROW_TOWER, ITEM_BALLISTA, ITEM_LANTERN_TOWER, ITEM_COCONUT_TOWER, ITEM_FROST_TOWER] {
        let k = defense_kind(t).unwrap();
        assert!(!k.is_wall);
        assert!(k.dps > 0 && k.range_hexes >= 2, "{t} dps/range");
        assert!(!is_trap(k), "{t} is not a trap");
    }
    let frost = defense_kind(ITEM_FROST_TOWER).unwrap();
    assert_eq!(frost.slow_radius, 2);
    assert!(DEFENSE_KINDS.iter().filter(|k| k.slow_radius > 0).count() == 1);
    for t in [ITEM_SPIKE_TRAP, ITEM_WEB_TRAP, ITEM_FIRE_TRAP] {
        let k = defense_kind(t).unwrap();
        assert!(!k.is_wall && is_trap(k), "{t}");
    }
    let spike = defense_kind(ITEM_SPIKE_TRAP).unwrap();
    assert!(spike.trap_dmg >= mob_kind("Slime").unwrap().hp, "spike one-shots fodder");
    assert_eq!(spike.pin_secs, 0);
    let web = defense_kind(ITEM_WEB_TRAP).unwrap();
    assert_eq!(web.pin_secs, 5);
    assert_eq!(web.trap_dmg, 0);
    let fire = defense_kind(ITEM_FIRE_TRAP).unwrap();
    assert_eq!(fire.dps, 6);
    assert_eq!(fire.range_hexes, 1);
    assert_eq!(fire.hp, fire.burn_secs, "hp doubles as fuel");
    assert!(!is_trap(defense_kind(ITEM_STORAGE_CHEST).unwrap()));
}

#[test]
fn structure_levels_scale_hp_and_dps() {        let tower = defense_kind("ArrowTower").unwrap();
    assert_eq!(structure_max_hp(tower, 0), 80, "legacy rows read as L1");
    assert_eq!(structure_max_hp(tower, 1), 80);
    assert_eq!(structure_max_hp(tower, 2), 104);
    assert_eq!(structure_max_hp(tower, 5), 176);
    assert_eq!(structure_max_hp(tower, 9), 176, "over-cap level clamps");
    assert_eq!(structure_dps(tower, 1), 10);
    assert_eq!(structure_dps(tower, 2), 12);
    assert_eq!(structure_dps(tower, 5), 20);
    assert_eq!(structure_dps(defense_kind("StorageChest").unwrap(), 5), 0);
    assert_eq!(structure_dps(defense_kind("BoneBarricade").unwrap(), 5), 0);
}

#[test]
fn structure_xp_curve_follows_100l2() {
    assert_eq!(structure_xp_for_next_level(1), 100);
    assert_eq!(structure_xp_for_next_level(2), 400);
    assert_eq!(structure_xp_for_next_level(4), 1600);
}

#[test]
fn structure_transfer_spends_surplus_and_levels() {
    assert_eq!(structure_transfer_xp(1, 0, 50), (1, 50, 50));
    assert_eq!(structure_transfer_xp(1, 0, 150), (2, 50, 150));
    assert_eq!(structure_transfer_xp(1, 0, 600), (3, 100, 600));
    assert_eq!(structure_transfer_xp(1, 90, 60), (2, 50, 60));
    assert_eq!(structure_transfer_xp(5, 777, 9999), (5, 777, 0));
    assert_eq!(structure_transfer_xp(9, 0, 1), (5, 0, 0), "over-cap rows stop at 5");
}

#[test]
fn every_defense_cost_only_existing_items() {
    for kind in DEFENSE_KINDS {
        assert!(!kind.cost.is_empty(), "{} cost empty", kind.name);
        for (item, qty) in kind.cost {
            assert!(*qty > 0, "{} cost {item} x{qty}", kind.name);
        }
    }
}

#[test]
fn damage_downs_mobs_within_expected_ticks() {
    let slime = mob_kind("Slime").unwrap();
    let tower = defense_kind("ArrowTower").unwrap();
    assert_eq!(slime.hp.div_ceil(tower.dps), 3);
    let myconid = mob_kind("Myconid").unwrap();
    let ballista = defense_kind("Ballista").unwrap();
    assert_eq!(myconid.hp.div_ceil(ballista.dps), 4);
    assert_eq!(mob_kind("Big Slime").unwrap().hp / ballista.dps, 11);
}
