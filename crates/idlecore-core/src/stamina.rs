pub const BASE_MAX: f32 = 100.0;
pub const MAX_PER_LEVEL: f32 = 2.0;
pub const REGEN_DELAY_MS: u64 = 800;
pub const BASE_REGEN_PER_SEC: f32 = 20.0;
pub const REGEN_PCT_PER_LEVEL: f32 = 2.0;
pub const RESTED_REGEN_MULT: f32 = 2.0;
pub const COST_CUT_PCT_PER_LEVEL: f32 = 1.0;
pub const MIN_COST_MULT: f32 = 0.5;
pub const EXHAUST_RECOVER_FRAC: f32 = 0.25;
pub const WEAK_ATTACK_MULT: f32 = 0.6;
pub const SPRINT_MULT: f32 = 2.0;
pub const SPRINT_SPEED_FACTOR: f32 = 1.3;
pub const MAX_SPRINT_STEP_MS: u64 = 250;
pub const FOOD_STAMINA_PER_HEAL: f32 = 1.0;

pub const MAX_LEVEL: u32 = 50;
pub const XP_PER_LEVEL_SQ: u64 = 200;
pub const XP_PER_POINT: f32 = 1.0;

pub const EMPTY_MSG: &str = "Sem fôlego — descanse um pouco";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    Sprint,
    Strike,
    Special,
    Dodge,
    Gather,
    Chop,
    Mine,
    FishCast,
    Till,
    Dig,
    Plant,
    Forage,
    Skill,
}

impl Use {
    pub fn base_cost(self) -> f32 {
        match self {
            Use::Sprint => 12.0,
            Use::Strike => 6.0,
            Use::Special => 25.0,
            Use::Dodge => 18.0,
            Use::Gather => 3.0,
            Use::Chop => 4.0,
            Use::Mine => 5.0,
            Use::FishCast => 2.0,
            Use::Till => 4.0,
            Use::Dig => 8.0,
            Use::Plant => 2.0,
            Use::Forage => 2.0,
            Use::Skill => 12.0,
        }
    }

    pub fn is_burst(self) -> bool {
        matches!(self, Use::Sprint | Use::Special | Use::Dodge | Use::Skill)
    }
}

pub fn xp_for_level(level: u32) -> u64 {
    let l = level.min(MAX_LEVEL) as u64;
    XP_PER_LEVEL_SQ * l * l
}

pub fn level_for(xp: u64) -> u32 {
    let mut level = 0;
    while level < MAX_LEVEL && xp >= xp_for_level(level + 1) {
        level += 1;
    }
    level
}

pub fn progress(xp: u64) -> f32 {
    let level = level_for(xp);
    if level >= MAX_LEVEL {
        return 1.0;
    }
    let lo = xp_for_level(level);
    let hi = xp_for_level(level + 1);
    ((xp - lo) as f32 / (hi - lo) as f32).clamp(0.0, 1.0)
}

pub fn bumped_xp(current: u64, gain: u64) -> u64 {
    current.saturating_add(gain).min(xp_for_level(MAX_LEVEL))
}

pub fn xp_for_spent(spent: f32) -> u64 {
    if spent <= 0.0 {
        return 0;
    }
    ((spent * XP_PER_POINT).round() as u64).max(1)
}

pub fn max_stamina(level: u32) -> f32 {
    BASE_MAX + MAX_PER_LEVEL * level.min(MAX_LEVEL) as f32
}

pub fn cost_mult(level: u32) -> f32 {
    (1.0 - COST_CUT_PCT_PER_LEVEL * level.min(MAX_LEVEL) as f32 / 100.0).max(MIN_COST_MULT)
}

pub fn regen_mult(level: u32) -> f32 {
    1.0 + REGEN_PCT_PER_LEVEL * level.min(MAX_LEVEL) as f32 / 100.0
}

pub fn regen_per_sec(level: u32, rested: bool) -> f32 {
    BASE_REGEN_PER_SEC * regen_mult(level) * if rested { RESTED_REGEN_MULT } else { 1.0 }
}

pub fn cost_of(kind: Use, level: u32) -> f32 {
    kind.base_cost() * cost_mult(level)
}

pub fn skill_cost(base: f32, level: u32) -> f32 {
    base.max(0.0) * cost_mult(level)
}

pub fn sprint_cost(elapsed_ms: u64, level: u32) -> f32 {
    cost_of(Use::Sprint, level) * elapsed_ms.min(MAX_SPRINT_STEP_MS) as f32 / 1000.0
}

pub const TRAVEL_COST_MULT: f32 = 0.1;
pub const FIGHT_LINGER_MS: u64 = 4_000;

pub fn in_fight(hostile_until_secs: u64, attack_cd_until_ms: u64, now_ms: u64) -> bool {
    hostile_until_secs > now_ms / 1000 || attack_cd_until_ms != 0 && attack_cd_until_ms + FIGHT_LINGER_MS > now_ms
}

pub fn run_cost(elapsed_ms: u64, level: u32, fighting: bool) -> f32 {
    sprint_cost(elapsed_ms, level) * if fighting { 1.0 } else { TRAVEL_COST_MULT }
}

pub fn cost_cut_pct(level: u32) -> u32 {
    ((1.0 - cost_mult(level)) * 100.0).round() as u32
}

pub fn regen_bonus_pct(level: u32) -> u32 {
    ((regen_mult(level) - 1.0) * 100.0).round() as u32
}

pub fn is_sprinting(intended_speed: f32, walk_speed: f32) -> bool {
    intended_speed > walk_speed * SPRINT_SPEED_FACTOR
}

pub fn food_stamina(heal: u32) -> f32 {
    heal as f32 * FOOD_STAMINA_PER_HEAL
}

pub fn bonus_line(level: u32) -> String {
    format!("−{}% gasto de fôlego · +{}% recuperação", cost_cut_pct(level), regen_bonus_pct(level))
}

pub fn level_up_message(level: u32) -> String {
    format!("Vigor subiu para nível {level}!")
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stamina {
    pub value: f32,
    pub updated_ms: u64,
    pub exhausted: bool,
    pub extra: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Strike {
    Full(Stamina, f32),
    Weak,
}

impl Stamina {
    pub fn full(level: u32, now_ms: u64) -> Stamina {
        Stamina { value: max_stamina(level), updated_ms: now_ms, exhausted: false, extra: 0.0 }
    }

    pub fn max(&self, level: u32) -> f32 {
        max_stamina(level) + self.extra
    }

    pub fn current(&self, now_ms: u64, level: u32, rested: bool) -> f32 {
        let max = self.max(level);
        let idle = now_ms.saturating_sub(self.updated_ms);
        if idle <= REGEN_DELAY_MS {
            return self.value.clamp(0.0, max);
        }
        let secs = (idle - REGEN_DELAY_MS) as f32 / 1000.0;
        (self.value + secs * regen_per_sec(level, rested)).clamp(0.0, max)
    }

    pub fn exhausted_at(&self, now_ms: u64, level: u32, rested: bool) -> bool {
        self.exhausted && self.current(now_ms, level, rested) < self.max(level) * EXHAUST_RECOVER_FRAC
    }

    pub fn fraction(&self, now_ms: u64, level: u32, rested: bool) -> f32 {
        self.current(now_ms, level, rested) / self.max(level)
    }

    pub fn allows(&self, kind: Use, now_ms: u64, level: u32, rested: bool) -> bool {
        if self.current(now_ms, level, rested) <= 0.0 {
            return false;
        }
        !(kind.is_burst() && self.exhausted_at(now_ms, level, rested))
    }

    pub fn drained(&self, cost: f32, now_ms: u64, level: u32, rested: bool) -> (Stamina, f32) {
        let cur = self.current(now_ms, level, rested);
        let spent = cost.max(0.0).min(cur);
        let value = cur - spent;
        let exhausted = value <= 0.0 || self.exhausted_at(now_ms, level, rested);
        (Stamina { value, updated_ms: now_ms, exhausted, extra: self.extra }, spent)
    }

    pub fn try_spend(&self, kind: Use, cost: f32, now_ms: u64, level: u32, rested: bool) -> Result<(Stamina, f32), &'static str> {
        if !self.allows(kind, now_ms, level, rested) {
            return Err(EMPTY_MSG);
        }
        Ok(self.drained(cost, now_ms, level, rested))
    }

    pub fn spend_or_weaken(&self, cost: f32, now_ms: u64, level: u32, rested: bool) -> Strike {
        match self.try_spend(Use::Strike, cost, now_ms, level, rested) {
            Ok((next, spent)) => Strike::Full(next, spent),
            Err(_) => Strike::Weak,
        }
    }

    pub fn restored(&self, amount: f32, now_ms: u64, level: u32, rested: bool) -> Stamina {
        let max = self.max(level);
        let value = (self.current(now_ms, level, rested) + amount.max(0.0)).min(max);
        Stamina { value, updated_ms: self.updated_ms.min(now_ms.saturating_sub(REGEN_DELAY_MS)), exhausted: self.exhausted && value < max * EXHAUST_RECOVER_FRAC, extra: self.extra }
    }
}

pub fn weak_damage(dmg: u32) -> u32 {
    ((dmg as f32 * WEAK_ATTACK_MULT).round() as u32).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: u64 = 1_000_000;

    fn at(value: f32, exhausted: bool) -> Stamina {
        Stamina { value, updated_ms: T, exhausted, extra: 0.0 }
    }

    #[test]
    fn max_grows_two_per_level_and_caps() {
        assert_eq!(max_stamina(0), 100.0);
        assert_eq!(max_stamina(10), 120.0);
        assert_eq!(max_stamina(50), 200.0);
        assert_eq!(max_stamina(99), 200.0);
    }

    #[test]
    fn cost_mult_drops_one_percent_per_level_with_floor() {
        assert_eq!(cost_mult(0), 1.0);
        assert!((cost_mult(10) - 0.9).abs() < 1e-6);
        assert!((cost_mult(50) - 0.5).abs() < 1e-6);
        assert!((cost_mult(200) - MIN_COST_MULT).abs() < 1e-6);
        assert_eq!(cost_cut_pct(0), 0);
        assert_eq!(cost_cut_pct(25), 25);
        assert_eq!(cost_cut_pct(50), 50);
    }

    #[test]
    fn regen_scales_with_vigor_and_rest() {
        assert_eq!(regen_per_sec(0, false), 20.0);
        assert!((regen_per_sec(25, false) - 30.0).abs() < 1e-4);
        assert!((regen_per_sec(50, false) - 40.0).abs() < 1e-4);
        assert!((regen_per_sec(0, true) - 40.0).abs() < 1e-4);
        assert_eq!(regen_bonus_pct(0), 0);
        assert_eq!(regen_bonus_pct(50), 100);
    }

    #[test]
    fn costs_are_ordered_by_effort() {
        assert!(Use::Dodge.base_cost() > Use::Strike.base_cost());
        assert!(Use::Special.base_cost() > Use::Dodge.base_cost());
        for small in [Use::Gather, Use::Chop, Use::Mine, Use::FishCast, Use::Till, Use::Plant, Use::Forage] {
            assert!(small.base_cost() < Use::Strike.base_cost(), "{small:?}");
            assert!(!small.is_burst());
        }
        assert!(Use::Sprint.is_burst() && Use::Dodge.is_burst() && Use::Special.is_burst());
        assert!(!Use::Strike.is_burst());
        assert!((cost_of(Use::Dodge, 50) - 9.0).abs() < 1e-6);
    }

    #[test]
    fn sprint_cost_follows_elapsed_time_and_caps_steps() {
        assert!((sprint_cost(1000, 0) - 3.0).abs() < 1e-6);
        assert!((sprint_cost(100, 0) - 1.2).abs() < 1e-6);
        assert!((sprint_cost(5000, 0) - 3.0).abs() < 1e-6);
        assert!((sprint_cost(250, 50) - 1.5).abs() < 1e-6);
        assert_eq!(sprint_cost(0, 0), 0.0);
    }

    #[test]
    fn full_sprint_lasts_about_eight_seconds_at_level_zero() {
        let mut s = Stamina::full(0, T);
        let mut t = T;
        let mut ms = 0;
        while s.allows(Use::Sprint, t, 0, false) {
            t += 100;
            ms += 100;
            s = s.drained(sprint_cost(100, 0), t, 0, false).0;
        }
        assert!((8000..=8500).contains(&ms), "{ms}");
        assert!(s.exhausted);
    }

    #[test]
    fn running_is_almost_free_away_from_fights() {
        assert_eq!(run_cost(250, 0, true), sprint_cost(250, 0));
        assert!((run_cost(250, 0, false) - 0.3).abs() < 1e-6);
        assert!(BASE_MAX / (Use::Sprint.base_cost() * TRAVEL_COST_MULT) > 60.0);
        assert!(!in_fight(0, 0, 100_000) && !in_fight(100, 0, 100_000) && in_fight(101, 0, 100_000));
        assert!(in_fight(0, 97_000, 100_000) && !in_fight(0, 96_000, 100_000));
    }

    #[test]
    fn regen_waits_for_the_delay() {
        let s = at(10.0, false);
        assert_eq!(s.current(T, 0, false), 10.0);
        assert_eq!(s.current(T + REGEN_DELAY_MS, 0, false), 10.0);
        assert!((s.current(T + REGEN_DELAY_MS + 1000, 0, false) - 30.0).abs() < 1e-4);
        assert!((s.current(T + REGEN_DELAY_MS + 1000, 0, true) - 50.0).abs() < 1e-4);
        assert_eq!(s.current(T + 60_000, 0, false), 100.0);
        assert_eq!(s.current(T + 600_000, 50, false), 200.0);
    }

    #[test]
    fn current_never_goes_negative_or_back_in_time() {
        let s = at(-5.0, false);
        assert_eq!(s.current(T, 0, false), 0.0);
        assert_eq!(at(40.0, false).current(T - 5000, 0, false), 40.0);
    }

    #[test]
    fn spending_drains_and_resets_the_delay() {
        let s = at(50.0, false);
        let (next, spent) = s.try_spend(Use::Strike, 6.0, T + 5000, 0, false).unwrap();
        assert!((spent - 6.0).abs() < 1e-4);
        assert!((next.value - 94.0).abs() < 1e-3);
        let (mid, _) = s.try_spend(Use::Strike, 6.0, T + 1300, 0, false).unwrap();
        assert!((mid.value - 54.0).abs() < 1e-3);
        assert_eq!(next.updated_ms, T + 5000);
        assert!(!next.exhausted);
    }

    #[test]
    fn spending_clamps_at_zero_and_exhausts() {
        let (next, spent) = at(5.0, false).try_spend(Use::Dodge, 18.0, T, 0, false).unwrap();
        assert_eq!(spent, 5.0);
        assert_eq!(next.value, 0.0);
        assert!(next.exhausted);
    }

    #[test]
    fn empty_stamina_blocks_everything_but_weak_attacks() {
        let s = at(0.0, true);
        for k in [Use::Sprint, Use::Dodge, Use::Special, Use::Gather, Use::Chop, Use::FishCast] {
            assert_eq!(s.try_spend(k, 1.0, T, 0, false), Err(EMPTY_MSG), "{k:?}");
        }
        assert_eq!(s.spend_or_weaken(6.0, T, 0, false), Strike::Weak);
        assert_eq!(EMPTY_MSG, "Sem fôlego — descanse um pouco");
    }

    #[test]
    fn exhaustion_lasts_until_a_quarter_is_back() {
        let s = at(0.0, true);
        let almost = T + REGEN_DELAY_MS + 1200;
        assert!((s.current(almost, 0, false) - 24.0).abs() < 1e-3);
        assert!(s.exhausted_at(almost, 0, false));
        assert!(!s.allows(Use::Sprint, almost, 0, false));
        assert!(!s.allows(Use::Dodge, almost, 0, false));
        assert!(!s.allows(Use::Special, almost, 0, false));
        assert!(s.allows(Use::Gather, almost, 0, false));
        assert!(s.allows(Use::Strike, almost, 0, false));
        let back = T + REGEN_DELAY_MS + 1300;
        assert!(!s.exhausted_at(back, 0, false));
        assert!(s.allows(Use::Sprint, back, 0, false));
    }

    #[test]
    fn exhausted_flag_survives_a_spend_below_the_threshold() {
        let s = at(0.0, true);
        let t = T + REGEN_DELAY_MS + 500;
        let (next, _) = s.try_spend(Use::Gather, 3.0, t, 0, false).unwrap();
        assert!(next.exhausted);
        let fresh = at(80.0, false).drained(3.0, T, 0, false).0;
        assert!(!fresh.exhausted);
    }

    #[test]
    fn strike_spends_when_possible() {
        match at(30.0, false).spend_or_weaken(6.0, T, 0, false) {
            Strike::Full(next, spent) => {
                assert_eq!(spent, 6.0);
                assert_eq!(next.value, 24.0);
            }
            Strike::Weak => panic!("should spend"),
        }
        assert_eq!(weak_damage(100), 60);
        assert_eq!(weak_damage(1), 1);
        assert_eq!(weak_damage(7), 4);
    }

    #[test]
    fn food_restores_without_resetting_regen() {
        let s = at(10.0, true);
        let r = s.restored(food_stamina(30), T, 0, false);
        assert_eq!(r.value, 40.0);
        assert!(!r.exhausted);
        assert!(r.current(T + 1000, 0, false) > 40.0);
        assert_eq!(at(90.0, false).restored(60.0, T, 0, false).value, 100.0);
        assert_eq!(food_stamina(25), 25.0);
    }

    #[test]
    fn vigor_curve_is_quadratic_and_slow() {
        assert_eq!(xp_for_level(1), 200);
        assert_eq!(xp_for_level(10), 20_000);
        assert_eq!(xp_for_level(50), 500_000);
        assert_eq!(xp_for_level(80), 500_000);
        assert_eq!(level_for(0), 0);
        assert_eq!(level_for(199), 0);
        assert_eq!(level_for(200), 1);
        assert_eq!(level_for(799), 1);
        assert_eq!(level_for(800), 2);
        assert_eq!(level_for(u64::MAX), MAX_LEVEL);
        let sprint_hours = xp_for_level(MAX_LEVEL) as f32 / (Use::Sprint.base_cost() * 0.75) / 3600.0;
        assert!(sprint_hours > 10.0, "{sprint_hours}");
    }

    #[test]
    fn progress_and_xp_helpers() {
        assert_eq!(progress(0), 0.0);
        assert!((progress(100) - 0.5).abs() < 1e-6);
        assert_eq!(progress(u64::MAX), 1.0);
        assert_eq!(bumped_xp(10, 5), 15);
        assert_eq!(bumped_xp(u64::MAX, 5), xp_for_level(MAX_LEVEL));
        assert_eq!(xp_for_spent(0.0), 0);
        assert_eq!(xp_for_spent(0.3), 1);
        assert_eq!(xp_for_spent(6.4), 6);
        assert_eq!(xp_for_spent(-2.0), 0);
    }

    #[test]
    fn skills_are_burst_and_scale_with_vigor() {
        assert!(Use::Skill.is_burst());
        assert_eq!(skill_cost(20.0, 0), 20.0);
        assert!((skill_cost(20.0, 50) - 10.0).abs() < 1e-6);
        assert_eq!(skill_cost(-3.0, 0), 0.0);
        let s = at(0.0, true);
        assert_eq!(s.try_spend(Use::Skill, 10.0, T, 0, false), Err(EMPTY_MSG));
    }

    #[test]
    fn sprint_detection_needs_clear_margin() {
        assert!(!is_sprinting(10.0, 10.0));
        assert!(!is_sprinting(12.5, 10.0));
        assert!(is_sprinting(20.0, 10.0));
        assert!(is_sprinting(40.0, 20.0));
    }

    #[test]
    fn texts_are_portuguese() {
        assert_eq!(bonus_line(0), "−0% gasto de fôlego · +0% recuperação");
        assert_eq!(bonus_line(20), "−20% gasto de fôlego · +40% recuperação");
        assert_eq!(level_up_message(7), "Vigor subiu para nível 7!");
    }

    #[test]
    fn stars_stretch_the_bar_without_changing_the_level() {
        let s = Stamina { extra: 20.0, ..Stamina::full(0, 0) };
        assert_eq!((s.max(0), s.current(60_000, 0, false)), (120.0, 120.0));
        let (next, spent) = s.drained(50.0, 60_000, 0, false);
        assert_eq!((next.value, next.extra, spent), (70.0, 20.0, 50.0));
        assert_eq!(s.restored(500.0, 60_000, 0, false).value, 120.0);
    }
}
