use crate::progression::xp_for_next_level;
use crate::zones::LEVEL_CAP;

pub const MAX_STARS: u32 = 60;
pub const STAR_BASE_XP: u64 = 50_000;
pub const STAR_STEP_XP: u64 = 2_500;
pub const RESET_BASE_GOLD: u64 = 200;
pub const RESET_GOLD_PER_STAR: u64 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    Blade,
    Shield,
    Wind,
    Harvest,
}

pub const BRANCHES: [Branch; 4] = [Branch::Blade, Branch::Shield, Branch::Wind, Branch::Harvest];

impl Branch {
    pub fn label(self) -> &'static str {
        match self {
            Branch::Blade => "Lâmina",
            Branch::Shield => "Escudo",
            Branch::Wind => "Vento",
            Branch::Harvest => "Colheita",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub branch: Branch,
    pub name: &'static str,
    pub what: &'static str,
    pub unit: &'static str,
    pub per_rank: u32,
    pub ranks: u8,
    pub needs: &'static [(usize, u8)],
    pub rival: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
const fn node(branch: Branch, name: &'static str, what: &'static str, unit: &'static str, per_rank: u32, needs: &'static [(usize, u8)], rival: Option<usize>) -> Node {
    Node { branch, name, what, unit, per_rank, ranks: 5, needs, rival }
}

pub const EDGE: usize = 0;
pub const PRECISION: usize = 1;
pub const FURY: usize = 2;
pub const SWEEP: usize = 3;
pub const GUARD: usize = 4;
pub const VITALITY: usize = 5;
pub const RESOLVE: usize = 6;
pub const BREATH: usize = 7;
pub const RHYTHM: usize = 8;
pub const STRIDE: usize = 9;
pub const PLENTY: usize = 10;
pub const FORTUNE: usize = 11;
pub const DAWN: usize = 12;

pub const NODES: [Node; 13] = [
    node(Branch::Blade, "Gume", "dano", "", 1, &[], None),
    node(Branch::Blade, "Precisão", "chance de crítico", "%", 1, &[(EDGE, 2)], None),
    node(Branch::Blade, "Fúria", "dano das habilidades", "%", 4, &[(EDGE, 3), (PRECISION, 2)], Some(SWEEP)),
    node(Branch::Blade, "Varredura", "área das habilidades", "%", 4, &[(EDGE, 3), (PRECISION, 2)], Some(FURY)),
    node(Branch::Shield, "Guarda", "defesa", "", 1, &[], None),
    node(Branch::Shield, "Vitalidade", "vida", "", 10, &[(GUARD, 2)], None),
    node(Branch::Shield, "Firmeza", "menos dano recebido", "%", 1, &[(GUARD, 3), (VITALITY, 2)], None),
    node(Branch::Wind, "Pulmões", "fôlego máximo", "", 4, &[], None),
    node(Branch::Wind, "Ritmo", "menos espera das habilidades", "%", 2, &[(BREATH, 2)], None),
    node(Branch::Wind, "Passada", "menos fôlego ao correr", "%", 4, &[(BREATH, 3), (RHYTHM, 2)], None),
    node(Branch::Harvest, "Fartura", "chance de coletar em dobro", "%", 3, &[], None),
    node(Branch::Harvest, "Fortuna", "ouro dos monstros", "%", 4, &[(PLENTY, 2)], None),
    node(Branch::Harvest, "Aurora", "força para purificar", "%", 6, &[(PLENTY, 3), (FORTUNE, 2)], None),
];

pub type Chart = Vec<u8>;

pub fn rank(chart: &[u8], n: usize) -> u32 {
    u32::from(chart.get(n).copied().unwrap_or(0).min(NODES.get(n).map_or(0, |x| x.ranks)))
}

pub fn bonus(chart: &[u8], n: usize) -> u32 {
    NODES.get(n).map_or(0, |x| x.per_rank * rank(chart, n))
}

pub fn cap_xp() -> u64 {
    (1..LEVEL_CAP).map(xp_for_next_level).sum()
}

pub fn star_cost(n: u32) -> u64 {
    STAR_BASE_XP + STAR_STEP_XP * u64::from(n)
}

pub fn progress(total_xp: u64) -> (u32, u64, u64) {
    let mut left = total_xp.saturating_sub(cap_xp());
    let mut stars = 0;
    while stars < MAX_STARS && left >= star_cost(stars) {
        left -= star_cost(stars);
        stars += 1;
    }
    if stars == MAX_STARS { (stars, 0, 0) } else { (stars, left, star_cost(stars)) }
}

pub fn earned(total_xp: u64) -> u32 {
    progress(total_xp).0
}

pub fn spent(chart: &[u8]) -> u32 {
    (0..NODES.len()).map(|n| rank(chart, n)).sum()
}

pub fn free(total_xp: u64, chart: &[u8]) -> u32 {
    earned(total_xp).saturating_sub(spent(chart))
}

pub fn blocked(total_xp: u64, chart: &[u8], n: usize) -> Option<String> {
    let Some(x) = NODES.get(n) else { return Some("Estrela desconhecida".to_string()) };
    if rank(chart, n) >= u32::from(x.ranks) {
        return Some("Esta estrela já brilha no máximo".to_string());
    }
    if let Some(r) = x.rival.filter(|r| rank(chart, *r) > 0) {
        return Some(format!("Você já escolheu {}", NODES[r].name));
    }
    if let Some((i, need)) = x.needs.iter().find(|(i, need)| rank(chart, *i) < u32::from(*need)) {
        return Some(format!("Requer {} {need}", NODES[*i].name));
    }
    (free(total_xp, chart) == 0).then(|| "Nenhuma estrela livre".to_string())
}

pub fn light(total_xp: u64, chart: &[u8], n: usize) -> Result<Chart, String> {
    if let Some(why) = blocked(total_xp, chart, n) {
        return Err(why);
    }
    let mut next = chart.to_vec();
    next.resize(NODES.len(), 0);
    next[n] += 1;
    Ok(next)
}

pub fn reset_cost(chart: &[u8]) -> u64 {
    RESET_BASE_GOLD + RESET_GOLD_PER_STAR * u64::from(spent(chart))
}

pub fn effect(chart: &[u8], n: usize) -> String {
    let x = &NODES[n];
    let r = rank(chart, n).max(1);
    let sign = if x.what.starts_with("menos") { "" } else { "+" };
    format!("{sign}{}{} {}", x.per_rank * r, x.unit, x.what)
}

pub fn cut(value: u64, pct: u32) -> u64 {
    value - value * u64::from(pct.min(90)) / 100
}

pub fn raise(value: u64, pct: u32) -> u64 {
    value + (value * u64::from(pct)).div_ceil(100)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rich() -> u64 {
        cap_xp() + (0..MAX_STARS).map(star_cost).sum::<u64>()
    }

    fn fill(picks: &[(usize, u8)]) -> Chart {
        let mut c = Chart::new();
        for (n, times) in picks {
            for _ in 0..*times {
                c = light(rich(), &c, *n).unwrap();
            }
        }
        c
    }

    #[test]
    fn the_first_star_comes_right_after_level_sixty() {
        assert_eq!(crate::progression::calculate_level(cap_xp()), LEVEL_CAP);
        assert_eq!(crate::progression::calculate_level(cap_xp() - 1), LEVEL_CAP - 1);
        assert_eq!(progress(0), (0, 0, STAR_BASE_XP));
        assert_eq!(progress(cap_xp() + STAR_BASE_XP), (1, 0, star_cost(1)));
        assert_eq!(progress(rich()), (MAX_STARS, 0, 0));
        assert_eq!(earned(u64::MAX), MAX_STARS);
    }

    #[test]
    fn filling_the_sky_takes_months_of_hunting() {
        let xp = rich() - cap_xp();
        let kills = xp / crate::zones::base_kill_xp(LEVEL_CAP);
        assert!((15_000..40_000).contains(&kills), "{kills}");
        assert!(crate::zones::kill_xp(LEVEL_CAP, LEVEL_CAP, 1) > 0);
    }

    #[test]
    fn stars_need_their_neighbours_first() {
        let xp = rich();
        assert!(light(xp, &[], PRECISION).unwrap_err().contains("Gume 2"));
        let c = fill(&[(EDGE, 2)]);
        assert!(light(xp, &c, PRECISION).is_ok());
        assert!(light(xp, &c, FURY).is_err());
        assert!(light(xp, &c, 99).is_err());
        let full = fill(&[(EDGE, 5)]);
        assert!(light(xp, &full, EDGE).unwrap_err().contains("máximo"));
    }

    #[test]
    fn fury_and_sweep_are_a_choice() {
        let c = fill(&[(EDGE, 3), (PRECISION, 2), (FURY, 1)]);
        assert!(light(rich(), &c, SWEEP).unwrap_err().contains("Fúria"));
        assert!(light(rich(), &c, FURY).is_ok());
        for (i, n) in NODES.iter().enumerate() {
            if let Some(r) = n.rival {
                assert_eq!(NODES[r].rival, Some(i));
            }
            assert!(n.needs.iter().all(|(j, need)| *j < i && *need <= NODES[*j].ranks && NODES[*j].branch == n.branch));
        }
    }

    #[test]
    fn stars_cannot_be_overspent() {
        let one = cap_xp() + STAR_BASE_XP;
        let c = light(one, &[], EDGE).unwrap();
        assert_eq!((free(one, &c), spent(&c)), (0, 1));
        assert!(light(one, &c, EDGE).unwrap_err().contains("livre"));
        assert!(light(0, &[], EDGE).is_err());
    }

    #[test]
    fn a_whole_sky_holds_every_star_of_one_choice() {
        let most: u32 = NODES.iter().map(|n| u32::from(n.ranks)).sum::<u32>() - 5;
        assert_eq!(most, MAX_STARS);
    }

    #[test]
    fn bonuses_stay_small_beside_real_gear() {
        let all = vec![200u8; NODES.len()];
        assert!(bonus(&all, EDGE) <= 5 && bonus(&all, GUARD) <= 5 && bonus(&all, PRECISION) <= 5);
        assert!(bonus(&all, VITALITY) * 100 <= crate::player_combat::player_max_hp(LEVEL_CAP) * 10);
        assert!(bonus(&all, RESOLVE) <= 5 && bonus(&all, RHYTHM) <= 10 && bonus(&all, FURY) <= 20);
        assert_eq!(bonus(&[], EDGE), 0);
        assert_eq!(bonus(&all, 400), 0);
    }

    #[test]
    fn resetting_costs_more_with_more_stars() {
        assert_eq!(reset_cost(&[]), RESET_BASE_GOLD);
        assert!(reset_cost(&fill(&[(EDGE, 5)])) > reset_cost(&fill(&[(EDGE, 1)])));
    }

    #[test]
    fn texts_and_rounding() {
        assert_eq!(effect(&[], EDGE), "+1 dano");
        assert_eq!(effect(&fill(&[(BREATH, 3), (RHYTHM, 2)]), RHYTHM), "4% menos espera das habilidades");
        assert_eq!((cut(1000, 10), cut(10, 500), raise(3, 4), raise(100, 0)), (900, 1, 4, 100));
    }
}
