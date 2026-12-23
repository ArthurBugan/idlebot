use super::*;
use std::collections::HashSet;

fn maxed() -> Levels {
    Levels { mastery: [ms::MAX_LEVEL; TYPE_COUNT as usize], vigor: 50, player: 99 }
}

fn lv(mastery: &[(u8, u32)], vigor: u32, player: u32) -> Levels {
    let mut l = Levels { vigor, player, ..Levels::default() };
    for (t, n) in mastery {
        l.mastery[*t as usize] = *n;
    }
    l
}

#[test]
fn ids_are_unique_and_lookup_works() {
    let ids: HashSet<&str> = SKILLS.iter().map(|s| s.id).collect();
    assert_eq!(ids.len(), SKILLS.len());
    for s in SKILLS {
        assert_eq!(by_id(s.id).unwrap().id, s.id);
        assert!(!s.id.is_empty() && s.id.chars().all(|c| c.is_ascii_lowercase() || c == '_'), "{}", s.id);
    }
    assert!(by_id("nada").is_none());
    assert!(by_id("").is_none());
}

#[test]
fn catalogue_size_and_coverage() {
    assert!((16..=30).contains(&SKILLS.len()), "{}", SKILLS.len());
    for t in TYPE_SWORD..TYPE_COUNT {
        let normals = SKILLS.iter().filter(|s| s.weapon == Some(t) && s.kind == Kind::Normal).count();
        let specials = SKILLS.iter().filter(|s| s.weapon == Some(t) && s.kind == Kind::Special).count();
        assert_eq!(normals, 2, "{}", ms::type_label(t));
        assert_eq!(specials, 1, "{}", ms::type_label(t));
    }
    assert!(SKILLS.iter().filter(|s| s.weapon.is_none()).count() >= 2);
    assert!(SKILLS.iter().any(|s| s.weapon == Some(TYPE_FISTS)));
}

#[test]
fn every_weapon_skill_requires_its_own_mastery() {
    for s in SKILLS {
        assert!(s.weapon.is_none_or(|w| w < TYPE_COUNT), "{}", s.id);
        for r in s.reqs {
            assert!(needed(*r) > 0, "{}", s.id);
            if let Req::Mastery(t, n) = r {
                assert_eq!(Some(*t), s.weapon, "{} pede maestria de outra arma", s.id);
                assert!(*n <= ms::MAX_LEVEL);
            }
            if let Req::Vigor(n) = r {
                assert!(*n <= crate::stamina::MAX_LEVEL);
            }
        }
        if let Some(w) = s.weapon {
            assert!(s.reqs.iter().any(|r| matches!(r, Req::Mastery(t, _) if *t == w)), "{} sem maestria", s.id);
        }
    }
}

#[test]
fn skills_are_well_formed() {
    for s in SKILLS {
        assert!(!s.name.is_empty() && !s.desc.is_empty(), "{}", s.id);
        assert!(s.cooldown_ms >= 3000 && s.cooldown_ms <= 60_000, "{}", s.id);
        assert!(s.stamina > 0.0 && s.stamina <= 50.0, "{}", s.id);
        assert!(s.dmg_mult > 0.0, "{}", s.id);
        assert!(s.heal_pct <= 50, "{}", s.id);
        if !s.weapon_special {
            assert!(s.shape != Shape::None && s.size > 0.0, "{}", s.id);
        }
    }
}

#[test]
fn specials_cost_more_and_cool_down_longer() {
    let avg = |k: Kind, f: fn(&Skill) -> f32| {
        let v: Vec<f32> = SKILLS.iter().filter(|s| s.kind == k).map(f).collect();
        v.iter().sum::<f32>() / v.len() as f32
    };
    assert!(avg(Kind::Special, |s| s.stamina) > avg(Kind::Normal, |s| s.stamina));
    assert!(avg(Kind::Special, |s| s.cooldown_ms as f32) > avg(Kind::Normal, |s| s.cooldown_ms as f32));
    for s in SKILLS.iter().filter(|s| s.kind == Kind::Special && !s.weapon_special) {
        assert!(s.dmg_mult >= 2.5 || s.heal_pct > 0, "{}", s.id);
    }
}

#[test]
fn starters_need_nothing_and_fit_their_slots() {
    let none = Levels::default();
    let q = by_id(STARTER_NORMAL).unwrap();
    let r = by_id(STARTER_SPECIAL).unwrap();
    assert!(unlocked(q, &none) && unlocked(r, &none));
    assert!(can_equip(Slot::Q, q) && can_equip(Slot::R, r));
    assert!(q.weapon.is_none() && r.weapon.is_none());
    let start = Loadout::starter();
    assert_eq!(start.skill(Slot::Q).unwrap().id, STARTER_NORMAL);
    assert!(start.skill(Slot::E).is_none());
    assert_eq!(start.skill(Slot::R).unwrap().id, STARTER_SPECIAL);
    assert_eq!(unlocked_ids(&none), vec![STARTER_NORMAL, STARTER_SPECIAL]);
}

#[test]
fn special_starter_keeps_the_old_special() {
    let r = by_id(STARTER_SPECIAL).unwrap();
    assert_eq!(swing(r, WeaponClass::Arc), ac::special_swing(WeaponClass::Arc));
    assert_eq!(swing(r, WeaponClass::Ranged), ac::special_swing(WeaponClass::Ranged));
    assert_eq!(r.cooldown_ms, ac::SPECIAL_CD_MS);
    assert_eq!(r.stamina, crate::stamina::Use::Special.base_cost());
}

#[test]
fn slot_rules() {
    for s in SKILLS {
        assert_eq!(can_equip(Slot::R, s), s.kind == Kind::Special, "{}", s.id);
        assert_eq!(can_equip(Slot::Q, s), s.kind == Kind::Normal, "{}", s.id);
        assert_eq!(can_equip(Slot::E, s), s.kind == Kind::Normal, "{}", s.id);
    }
    assert_eq!(Slot::from_u8(0), Some(Slot::Q));
    assert_eq!(Slot::from_u8(2), Some(Slot::R));
    assert_eq!(Slot::from_u8(3), None);
    assert_eq!(SLOTS.map(|s| s.key()), ["Q", "E", "R"]);
}

#[test]
fn weapon_gating() {
    let axe = by_id("machadada").unwrap();
    assert!(usable_with(axe, TYPE_AXE));
    for t in [TYPE_FISTS, TYPE_SWORD, TYPE_PICKAXE, TYPE_HOE, TYPE_SHOVEL, TYPE_SICKLE, TYPE_BOW] {
        assert!(!usable_with(axe, t), "{t}");
    }
    let any = by_id("investida").unwrap();
    assert!((0..TYPE_COUNT).all(|t| usable_with(any, t)));
    assert_eq!(requires_text(axe), "Requer Machado");
    assert_eq!(weapon_label(any), "Qualquer arma");
}

#[test]
fn unlock_thresholds() {
    let axe = by_id("machadada").unwrap();
    assert!(!unlocked(axe, &lv(&[(TYPE_AXE, 1)], 2, 1)));
    assert!(!unlocked(axe, &lv(&[(TYPE_AXE, 2)], 1, 1)));
    assert!(!unlocked(axe, &lv(&[(TYPE_SWORD, 9)], 9, 1)));
    assert!(unlocked(axe, &lv(&[(TYPE_AXE, 2)], 2, 1)));
    let shout = by_id("grito_de_guerra").unwrap();
    assert!(!unlocked(shout, &lv(&[], 8, 9)));
    assert!(unlocked(shout, &lv(&[], 8, 10)));
    assert!(SKILLS.iter().all(|s| unlocked(s, &maxed())));
}

#[test]
fn requirement_texts() {
    let l = lv(&[(TYPE_AXE, 1)], 5, 3);
    assert_eq!(req_label(Req::Mastery(TYPE_AXE, 2)), "Machado 2");
    assert_eq!(req_label(Req::Vigor(2)), "Vigor 2");
    assert_eq!(req_label(Req::Level(10)), "Nível 10");
    assert_eq!(req_progress(Req::Mastery(TYPE_AXE, 2), &l), "Machado 2 (1/2)");
    assert_eq!(req_progress(Req::Vigor(2), &l), "Vigor 2 (2/2)");
    assert!(!req_met(Req::Mastery(TYPE_AXE, 2), &l));
    assert!(req_met(Req::Vigor(2), &l));
    assert!(!req_met(Req::Level(10), &l));
    assert_eq!(l.of(Req::Mastery(200, 1)), 0);
}

#[test]
fn newly_unlocked_reports_only_crossings() {
    let before = lv(&[(TYPE_AXE, 1)], 2, 1);
    let after = lv(&[(TYPE_AXE, 2)], 2, 1);
    let fresh: Vec<&str> = newly_unlocked(&before, &after).iter().map(|s| s.id).collect();
    assert_eq!(fresh, vec!["machadada"]);
    assert!(newly_unlocked(&after, &after).is_empty());
    assert!(newly_unlocked(&after, &before).is_empty());
    assert_eq!(unlock_message(by_id("machadada").unwrap()), "Nova habilidade desbloqueada: Machadada!");
}

#[test]
fn equip_validates_slot_kind_and_unlock() {
    let start = Loadout::starter();
    let all = maxed();
    assert_eq!(equip(&start, Slot::R, "machadada", &all), Err("R só aceita habilidades especiais"));
    assert_eq!(equip(&start, Slot::Q, "furia", &all), Err("Q e E só aceitam habilidades normais"));
    assert_eq!(equip(&start, Slot::E, "machadada", &Levels::default()), Err("Habilidade ainda bloqueada"));
    assert_eq!(equip(&start, Slot::E, "xyz", &all), Err("Habilidade desconhecida"));
    let next = equip(&start, Slot::E, "machadada", &all).unwrap();
    assert_eq!(next.ids[1], "machadada");
    let cleared = equip(&next, Slot::E, "", &Levels::default()).unwrap();
    assert_eq!(cleared.ids[1], "");
}

#[test]
fn moving_a_skill_swaps_slots_and_carries_its_cooldown() {
    let all = maxed();
    let mut l = Loadout::starter();
    l.ready_ms = [9_000, 0, 0];
    let moved = equip(&l, Slot::E, STARTER_NORMAL, &all).unwrap();
    assert_eq!(moved.ids[0], "");
    assert_eq!(moved.ids[1], STARTER_NORMAL);
    assert_eq!(moved.ready_ms[1], 9_000);
    assert_eq!(moved.ready_ms[0], 0);
    l.ids[1] = "investida".to_string();
    l.ready_ms[1] = 4_000;
    let swapped = equip(&l, Slot::E, STARTER_NORMAL, &all).unwrap();
    assert_eq!(swapped.ids, [String::from("investida"), String::from(STARTER_NORMAL), String::from(STARTER_SPECIAL)]);
    assert_eq!(swapped.ready_ms[0], 4_000);
    assert_eq!(swapped.ready_ms[1], 9_000);
    let same = equip(&l, Slot::Q, STARTER_NORMAL, &all).unwrap();
    assert_eq!(same, l);
}

#[test]
fn check_use_gates_weapon_cooldown_and_lock() {
    let all = maxed();
    let mut l = equip(&Loadout::starter(), Slot::E, "machadada", &all).unwrap();
    assert_eq!(check_use(&l, Slot::E, TYPE_AXE, &all, 100).unwrap().id, "machadada");
    assert_eq!(check_use(&l, Slot::E, TYPE_SICKLE, &all, 100), Err(Block::WrongWeapon(Some(TYPE_AXE))));
    assert_eq!(check_use(&l, Slot::E, TYPE_AXE, &Levels::default(), 100), Err(Block::Locked));
    l.ids[1] = String::new();
    assert_eq!(check_use(&l, Slot::E, TYPE_AXE, &all, 100), Err(Block::Empty));
    let r = l.skill(Slot::R).unwrap();
    let used = after_use(&l, Slot::R, r, 1_000, 0);
    assert_eq!(after_use(&l, Slot::R, r, 0, 10).ready_ms[2], r.cooldown_ms * 9 / 10);
    assert_eq!(used.ready_ms[2], 1_000 + r.cooldown_ms);
    assert_eq!(check_use(&used, Slot::R, TYPE_BOW, &all, 1_500), Err(Block::Cooldown(r.cooldown_ms - 500)));
    assert!(check_use(&used, Slot::R, TYPE_BOW, &all, 1_000 + r.cooldown_ms).is_ok());
    let mut wrong = Loadout::starter();
    wrong.ids[0] = STARTER_SPECIAL.to_string();
    assert_eq!(check_use(&wrong, Slot::Q, 0, &all, 0), Err(Block::Locked));
}

#[test]
fn block_messages_are_portuguese() {
    assert_eq!(block_message(Block::WrongWeapon(Some(TYPE_AXE))), "Requer Machado");
    assert_eq!(block_message(Block::Empty), "Nenhuma habilidade equipada");
    assert_eq!(block_message(Block::Cooldown(2_340)), "Recarregando (2.4s)");
    assert_eq!(block_message(Block::Locked), "Habilidade ainda bloqueada");
}

#[test]
fn cooldown_helpers() {
    assert!(ready(100, 100));
    assert!(!ready(101, 100));
    assert_eq!(remaining_ms(500, 200), 300);
    assert_eq!(remaining_ms(100, 200), 0);
    assert_eq!(cooldown_label(4000), "4s");
    assert_eq!(cooldown_label(5500), "5.5s");
}

#[test]
fn swings_follow_the_catalogue() {
    let s = by_id("estocada").unwrap();
    let sw = swing(s, WeaponClass::Arc);
    assert_eq!(sw.shape, Shape::Line);
    assert_eq!(sw.size, 8.0);
    assert_eq!(sw.dmg_mult, 2.2);
    assert!(sw.staggers);
    assert_eq!(sw.recovery_ms, RECOVERY_MS);
    assert_eq!(swing(by_id("investida").unwrap(), WeaponClass::Arc).commit_ms, 0);
    assert_eq!(aim_reach(by_id("chuva_de_flechas").unwrap()), 14.0);
    assert_eq!(aim_reach(s), 10.0);
}

#[test]
fn only_bow_shots_spend_arrows() {
    assert!(needs_ammo(by_id("tiro_perfurante").unwrap(), true));
    assert!(needs_ammo(by_id(STARTER_SPECIAL).unwrap(), true));
    assert!(!needs_ammo(by_id("investida").unwrap(), true));
    assert!(!needs_ammo(by_id(STARTER_SPECIAL).unwrap(), false));
}

#[test]
fn heal_amount_is_a_capped_percentage() {
    assert_eq!(heal_amount(200, 20), 40);
    assert_eq!(heal_amount(99, 10), 9);
    assert_eq!(heal_amount(100, 250), 100);
}

#[test]
fn grouping_keeps_every_skill_once() {
    let groups = grouped();
    assert_eq!(groups[0].0, None);
    assert_eq!(groups.iter().map(|g| g.1.len()).sum::<usize>(), SKILLS.len());
    assert!(groups.iter().all(|(w, v)| v.iter().all(|s| s.weapon == *w)));
    assert_eq!(kind_label(Kind::Special), "Especial");
}
