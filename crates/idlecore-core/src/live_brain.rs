use crate::live as lv;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Fighter,
    Gatherer,
    Fisher,
    Explorer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Flee,
    Heal,
    Loot,
    Fight,
    Gather,
    Fish,
    Roam,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sight {
    pub hp: f64,
    pub level: u32,
    pub mob: Option<(f64, u32)>,
    pub drop: Option<f64>,
    pub node: Option<f64>,
    pub water: Option<f64>,
    pub rod: bool,
    pub fishing: bool,
    pub can_heal: bool,
}

pub const FLEE_HP: f64 = 0.35;
pub const HEAL_HP: f64 = 0.5;
pub const BRAVE_HP: f64 = 0.55;
pub const FLEE_NEAR: f64 = 14.0;
pub const LOOT_REACH: f64 = 70.0;
pub const NODE_REACH: f64 = 80.0;
pub const WATER_REACH: f64 = 90.0;
pub const ROAM_MIN: f64 = 40.0;
pub const ROAM_STEP: f64 = 90.0;

fn hash(id: &str) -> u64 {
    id.bytes().fold(1469598103934665603u64, |h, b| (h ^ u64::from(b)).wrapping_mul(1099511628211))
}

pub fn style_of(id: &str) -> Style {
    match hash(id) % 10 {
        0..=3 => Style::Fighter,
        4..=6 => Style::Gatherer,
        7..=8 => Style::Fisher,
        _ => Style::Explorer,
    }
}

pub fn style_for(id: &str, order: u8) -> Style {
    match order {
        lv::ORDER_FIGHT => Style::Fighter,
        lv::ORDER_GATHER | lv::ORDER_CRAFT => Style::Gatherer,
        _ => style_of(id),
    }
}

pub fn sense(style: Style, order: u8) -> f64 {
    if order == lv::ORDER_FIGHT {
        return 170.0;
    }
    match style {
        Style::Fighter => 120.0,
        Style::Gatherer | Style::Explorer => 60.0,
        Style::Fisher => 40.0,
    }
}

pub fn bravery(style: Style) -> u32 {
    match style {
        Style::Fighter => 2,
        Style::Fisher => 0,
        _ => 1,
    }
}

fn wants(plan: Plan, s: &Sight, style: Style, order: u8) -> bool {
    match plan {
        Plan::Loot => s.drop.is_some_and(|d| d <= LOOT_REACH),
        Plan::Fight => order != lv::ORDER_GATHER && s.hp >= BRAVE_HP && s.mob.is_some_and(|(d, lvl)| d <= sense(style, order) && lvl <= s.level + bravery(style)),
        Plan::Gather => s.node.is_some_and(|d| d <= if style == Style::Explorer { 40.0 } else { NODE_REACH }),
        Plan::Fish => order != lv::ORDER_FIGHT && s.rod && s.water.is_some_and(|d| d <= WATER_REACH),
        _ => true,
    }
}

pub fn order_of_plans(style: Style) -> [Plan; 5] {
    match style {
        Style::Fighter => [Plan::Fight, Plan::Loot, Plan::Gather, Plan::Fish, Plan::Roam],
        Style::Gatherer => [Plan::Loot, Plan::Gather, Plan::Fight, Plan::Fish, Plan::Roam],
        Style::Fisher => [Plan::Loot, Plan::Fish, Plan::Gather, Plan::Fight, Plan::Roam],
        Style::Explorer => [Plan::Loot, Plan::Fight, Plan::Gather, Plan::Roam, Plan::Fish],
    }
}

pub fn plan(s: &Sight, style: Style, order: u8) -> Plan {
    if s.hp < FLEE_HP && s.mob.is_some_and(|(d, _)| d <= FLEE_NEAR) {
        return Plan::Flee;
    }
    if s.hp < HEAL_HP && s.can_heal {
        return Plan::Heal;
    }
    if s.fishing {
        return Plan::Fish;
    }
    if s.drop.is_some_and(|d| d <= LOOT_NEAR) {
        return Plan::Loot;
    }
    order_of_plans(style).into_iter().find(|p| wants(*p, s, style, order)).unwrap_or(Plan::Roam)
}

pub fn flee_spot(at: (f64, f64), danger: (f64, f64)) -> (f64, f64) {
    let (dx, dy) = (at.0 - danger.0, at.1 - danger.1);
    let d = dx.hypot(dy).max(1e-6);
    (at.0 + dx / d * 25.0, at.1 + dy / d * 25.0)
}

pub fn roam_spot(anchor: (f64, f64), at: (f64, f64), angle: f64, step: f64) -> (f64, f64) {
    let want = (at.0 + angle.cos() * step, at.1 + angle.sin() * step);
    let (dx, dy) = (want.0 - anchor.0, want.1 - anchor.1);
    let d = dx.hypot(dy);
    let far = lv::LEASH - 20.0;
    if d > far {
        let back = angle + std::f64::consts::PI;
        let turned = (at.0 + back.cos() * step, at.1 + back.sin() * step);
        return lv::leash(anchor, turned);
    }
    if d < ROAM_MIN * 0.5 {
        let a = dy.atan2(dx);
        return (anchor.0 + a.cos() * ROAM_MIN, anchor.1 + a.sin() * ROAM_MIN);
    }
    want
}

pub fn keep_roaming(goal: (f64, f64), at: (f64, f64), anchor: (f64, f64)) -> bool {
    let (gx, gy) = goal;
    (gx - at.0).hypot(gy - at.1) > 1.5 && (gx - anchor.0).hypot(gy - anchor.1) <= lv::LEASH
}

pub fn gear_score(dmg: u32, def: u32, hp: u32, crit: u32) -> u32 {
    dmg * 3 + def * 2 + hp + crit * 2
}

pub const LOOT_NEAR: f64 = 25.0;
pub const MELEE_REACH: f64 = 4.0;
pub const BOW_REACH: f64 = 16.0;
pub const FIGHT_STOP: f64 = 3.0;
pub const WALK_SHARE: f64 = 0.85;
pub const CHASE_SHARE: f64 = 1.1;

pub fn strike_reach(ranged: bool) -> f64 {
    if ranged { BOW_REACH } else { MELEE_REACH }
}

pub fn pace(fighting: bool) -> f64 {
    if fighting { CHASE_SHARE } else { WALK_SHARE }
}

pub const BLOCKED_TICKS: u32 = 4;
pub const DETOUR_STEP: f64 = 12.0;
pub const DETOUR_MS: u64 = 2500;
pub const STUCK_DETOURS: u32 = 2;
pub const STUCK_WINDOW_MS: u64 = 60_000;

pub fn blocked(moved: f64, wanted: f64) -> bool {
    wanted > 0.05 && moved < wanted * 0.25
}

pub fn detour_angles(heading: f64, left_first: bool) -> [f64; 4] {
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
    let s = if left_first { 1.0 } else { -1.0 };
    [heading + FRAC_PI_2 * s, heading - FRAC_PI_2 * s, heading + (PI - FRAC_PI_4) * s, heading - (PI - FRAC_PI_4) * s]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calm() -> Sight {
        Sight { hp: 1.0, level: 3, ..Sight::default() }
    }

    #[test]
    fn styles_spread_over_a_crowd() {
        let names: Vec<String> = (0..400).map(|i| format!("tt-viewer{i}")).collect();
        for st in [Style::Fighter, Style::Gatherer, Style::Fisher, Style::Explorer] {
            let n = names.iter().filter(|n| style_of(n) == st).count();
            assert!(n > 20, "{st:?} {n}");
        }
        assert_eq!(style_of("tt-a"), style_of("tt-a"));
        assert_eq!(style_for("tt-a", lv::ORDER_FIGHT), Style::Fighter);
    }

    #[test]
    fn hurt_characters_run_then_heal() {
        let mut s = Sight { hp: 0.2, mob: Some((5.0, 1)), can_heal: true, ..calm() };
        assert_eq!(plan(&s, Style::Fighter, lv::ORDER_FREE), Plan::Flee);
        s.mob = None;
        assert_eq!(plan(&s, Style::Fighter, lv::ORDER_FREE), Plan::Heal);
        s.can_heal = false;
        assert_eq!(plan(&s, Style::Fighter, lv::ORDER_FREE), Plan::Roam);
    }

    #[test]
    fn fighters_hunt_and_others_pick_up_first() {
        let s = Sight { mob: Some((80.0, 4)), drop: Some(30.0), node: Some(20.0), ..calm() };
        assert_eq!(plan(&s, Style::Fighter, lv::ORDER_FREE), Plan::Fight);
        assert_eq!(plan(&s, Style::Gatherer, lv::ORDER_FREE), Plan::Loot);
        let strong = Sight { mob: Some((20.0, 9)), ..calm() };
        assert_eq!(plan(&strong, Style::Fighter, lv::ORDER_FREE), Plan::Roam);
    }

    #[test]
    fn fishers_fish_when_they_have_a_rod() {
        let mut s = Sight { water: Some(50.0), node: Some(10.0), ..calm() };
        assert_eq!(plan(&s, Style::Fisher, lv::ORDER_FREE), Plan::Gather);
        s.rod = true;
        assert_eq!(plan(&s, Style::Fisher, lv::ORDER_FREE), Plan::Fish);
        assert_eq!(plan(&Sight { fishing: true, mob: Some((30.0, 1)), ..calm() }, Style::Fighter, lv::ORDER_FREE), Plan::Fish);
    }

    #[test]
    fn orders_bend_the_plan() {
        let s = Sight { mob: Some((150.0, 3)), node: Some(10.0), ..calm() };
        assert_eq!(plan(&s, style_for("x", lv::ORDER_FIGHT), lv::ORDER_FIGHT), Plan::Fight);
        let near = Sight { mob: Some((5.0, 1)), node: Some(10.0), ..calm() };
        assert_eq!(plan(&near, style_for("x", lv::ORDER_GATHER), lv::ORDER_GATHER), Plan::Gather);
    }

    #[test]
    fn roaming_stays_on_the_leash_and_keeps_its_goal() {
        let anchor = (0.0, 0.0);
        for i in 0..64 {
            let a = i as f64 * 0.37;
            for at in [(0.0, 0.0), (150.0, 0.0), (-100.0, 90.0)] {
                let g = roam_spot(anchor, at, a, ROAM_STEP);
                assert!(g.0.hypot(g.1) <= lv::LEASH + 1e-6, "{g:?}");
            }
        }
        assert!(keep_roaming((50.0, 0.0), (0.0, 0.0), anchor));
        assert!(!keep_roaming((0.5, 0.0), (0.0, 0.0), anchor));
        assert!(!keep_roaming((lv::LEASH + 100.0, 0.0), (0.0, 0.0), anchor));
    }

    #[test]
    fn running_away_goes_away() {
        let s = flee_spot((10.0, 0.0), (0.0, 0.0));
        assert!(s.0 > 10.0 && s.1.abs() < 1e-9);
        assert!(gear_score(10, 0, 0, 0) > gear_score(0, 10, 0, 0));
    }

    #[test]
    fn fighters_strike_from_inside_their_swing_and_never_shove() {
        use crate::action_combat::{weapon_swing, MOB_RADIUS};
        use crate::player_combat::WeaponAnim;
        for anim in [WeaponAnim::Fists, WeaponAnim::Axe, WeaponAnim::Sword] {
            let reach = weapon_swing(anim, 0).size as f64 + MOB_RADIUS as f64;
            assert!(strike_reach(false) < reach, "{anim:?}");
        }
        assert!(FIGHT_STOP < MELEE_REACH && FIGHT_STOP > 2.0);
        assert!(strike_reach(true) < weapon_swing(WeaponAnim::Bow, 0).size as f64);
        assert!(pace(true) > 1.0 && pace(false) < 1.0);
    }

    #[test]
    fn a_drop_close_by_is_picked_up_before_the_next_fight() {
        let s = Sight { hp: 1.0, level: 3, mob: Some((10.0, 1)), drop: Some(LOOT_NEAR - 1.0), node: None, water: None, rod: false, fishing: false, can_heal: false };
        assert_eq!(plan(&s, Style::Fighter, crate::live::ORDER_FREE), Plan::Loot);
        let far = Sight { drop: Some(LOOT_NEAR + 30.0), ..s };
        assert_eq!(plan(&far, Style::Fighter, crate::live::ORDER_FREE), Plan::Fight);
    }

    #[test]
    fn a_wall_is_noticed_and_walked_around_sideways() {
        assert!(blocked(0.0, 2.0));
        assert!(!blocked(1.5, 2.0));
        assert!(!blocked(0.0, 0.0));
        let a = detour_angles(0.0, true);
        assert!((a[0] - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        assert!((a[1] + std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        assert!(a.iter().all(|x| x.cos() < 0.9));
    }
}
