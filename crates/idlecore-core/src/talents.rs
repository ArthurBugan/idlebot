use crate::powers::{Power, Powers};

pub const EVERY: u32 = 5;
pub const TIERS: usize = 12;
pub const OPTIONS: usize = 3;
pub const RESET_BASE_GOLD: u64 = 100;
pub const RESET_GOLD_PER_PICK: u64 = 75;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Talent {
    pub name: &'static str,
    pub power: Power,
    pub amount: u32,
}

const fn t(name: &'static str, power: Power, amount: u32) -> Talent {
    Talent { name, power, amount }
}

pub const TALENTS: [[Talent; OPTIONS]; TIERS] = [
    [t("Primeiro golpe", Power::Opener, 25), t("Pele de ouriço", Power::Thorns, 30), t("Mãos cheias", Power::DoubleGather, 10)],
    [t("Olho afiado", Power::Precision, 5), t("Sede de vitória", Power::HealOnKill, 4), t("Faro para ouro", Power::GoldFind, 15)],
    [t("Golpe final", Power::Execute, 20), t("Casca grossa", Power::LowGuard, 10), t("Aprendiz dedicado", Power::Craftsman, 25)],
    [t("Rastro de fogo", Power::FireTrail, 40), t("Mochila firme", Power::SafePack, 50), t("Dedo verde", Power::GreenThumb, 15)],
    [t("Ricochete", Power::Ricochet, 40), t("Passo gelado", Power::Frost, 20), t("Isca esperta", Power::QuickBite, 25)],
    [t("Sangue quente", Power::Berserk, 25), t("Magia que cura", Power::SkillHeal, 4), t("Panela cheia", Power::ExtraPortion, 15)],
    [t("Explosão", Power::KillBlast, 50), t("Fôlego de caçador", Power::BreathOnKill, 15), t("Lar doce lar", Power::Homely, 5)],
    [t("Tempestade", Power::Storm, 40), t("Última chance", Power::LastStand, 40), t("Terra viva", Power::QuickGrowth, 20)],
    [t("Caça-gigantes", Power::GiantSlayer, 20), t("Fome de batalha", Power::LeechCrit, 3), t("Rede dupla", Power::DoubleCatch, 20)],
    [t("Embalo", Power::SkillEmpower, 45), t("Coração de pedra", Power::Vitality, 12), t("Tempero forte", Power::LongMeal, 50)],
    [t("Mente rápida", Power::HasteOnKill, 12), t("Pés leves", Power::LightStep, 40), t("Olho de pescador", Power::RareCatch, 30)],
    [t("Fúria do herói", Power::Finisher, 40), t("Muralha", Power::Guard, 10), t("Banquete", Power::HeartyMeal, 50)],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Path {
    Fury = 0,
    Guardian = 1,
    Craft = 2,
}

pub const PATHS: [Path; OPTIONS] = [Path::Fury, Path::Guardian, Path::Craft];
pub const STEPS: [usize; 3] = [3, 6, 9];

impl Path {
    pub fn label(self) -> &'static str {
        match self {
            Path::Fury => "Fúria",
            Path::Guardian => "Guardião",
            Path::Craft => "Ofícios",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Path::Fury => "Derrubar inimigos mais rápido",
            Path::Guardian => "Aguentar mais e cair menos",
            Path::Craft => "Fazenda, pesca, cozinha e casa",
        }
    }

    pub fn power(self) -> Power {
        match self {
            Path::Fury => Power::Might,
            Path::Guardian => Power::Vitality,
            Path::Craft => Power::LightWork,
        }
    }

    pub fn amounts(self) -> [u32; STEPS.len()] {
        match self {
            Path::Fury => [3, 6, 10],
            Path::Guardian => [4, 7, 12],
            Path::Craft => [15, 25, 40],
        }
    }

    pub fn walked(self, picks: &[u8]) -> usize {
        (0..TIERS).filter(|t| picked(picks, *t) == Some(self as usize)).count()
    }

    pub fn bonus(self, picks: &[u8]) -> Option<(Power, u32)> {
        let step = STEPS.iter().filter(|s| **s <= self.walked(picks)).count();
        Some((self.power(), self.amounts()[step.checked_sub(1)?]))
    }

    pub fn next(self, picks: &[u8]) -> Option<(usize, u32)> {
        let i = STEPS.iter().position(|s| *s > self.walked(picks))?;
        Some((STEPS[i], self.amounts()[i]))
    }
}

pub const BOARD: u8 = 1;
const KEPT: [[u8; OPTIONS]; TIERS] = [
    [1, 2, 3],
    [2, 0, 3],
    [1, 2, 0],
    [1, 0, 2],
    [1, 2, 0],
    [1, 2, 0],
    [1, 0, 0],
    [1, 2, 0],
    [0, 2, 0],
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
];

pub fn on_board(picks: &[u8], board: u8) -> (Vec<u8>, usize) {
    if board >= BOARD {
        return (picks.to_vec(), 0);
    }
    let next: Vec<u8> = (0..picks.len().min(TIERS)).map(|t| picked(picks, t).map_or(0, |i| KEPT[t][i])).collect();
    let back = count(picks) - count(&next);
    (next, back)
}

pub fn moved_letter(back: usize) -> String {
    let choices = if back == 1 { "1 escolha sua voltou".to_string() } else { format!("{back} escolhas suas voltaram") };
    format!("Os talentos mudaram e agora formam três caminhos: {choices} de graça. Abra Talentos e escolha de novo.")
}

pub fn level_of(tier: usize) -> u32 {
    (tier as u32 + 1) * EVERY
}

pub fn open_tiers(level: u32) -> usize {
    ((level / EVERY) as usize).min(TIERS)
}

pub fn picked(picks: &[u8], tier: usize) -> Option<usize> {
    let n = *picks.get(tier)? as usize;
    (1..=OPTIONS).contains(&n).then(|| n - 1)
}

pub fn count(picks: &[u8]) -> usize {
    (0..TIERS).filter(|t| picked(picks, *t).is_some()).count()
}

pub fn waiting(level: u32, picks: &[u8]) -> usize {
    (0..open_tiers(level)).filter(|t| picked(picks, *t).is_none()).count()
}

pub fn pick(level: u32, picks: &[u8], tier: usize, option: usize) -> Result<Vec<u8>, &'static str> {
    if tier >= TIERS || option >= OPTIONS {
        return Err("Talento desconhecido");
    }
    if tier >= open_tiers(level) {
        return Err("Seu nível ainda não abriu este talento");
    }
    if picked(picks, tier).is_some() {
        return Err("Você já escolheu um talento deste nível");
    }
    let mut next: Vec<u8> = (0..TIERS).map(|t| picks.get(t).copied().unwrap_or(0)).collect();
    next[tier] = option as u8 + 1;
    Ok(next)
}

pub fn grant(picks: &[u8], powers: &mut Powers) {
    for (tier, row) in TALENTS.iter().enumerate() {
        if let Some(i) = picked(picks, tier) {
            powers.add(row[i].power, row[i].amount);
        }
    }
    for (power, n) in PATHS.iter().filter_map(|p| p.bonus(picks)) {
        powers.add(power, n);
    }
}

pub fn reset_cost(picks: &[u8]) -> u64 {
    RESET_BASE_GOLD + RESET_GOLD_PER_PICK * count(picks) as u64
}

pub fn level_gold(level: u32) -> u64 {
    20 * u64::from(level)
}

pub fn brings_gift(level: u32) -> bool {
    level > 0 && level % EVERY == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_opens_every_five_levels() {
        assert_eq!((open_tiers(4), open_tiers(5), open_tiers(60), open_tiers(99)), (0, 1, 12, 12));
        assert_eq!(level_of(TIERS - 1), crate::zones::LEVEL_CAP);
        assert!(brings_gift(5) && brings_gift(60) && !brings_gift(6) && !brings_gift(0));
    }

    #[test]
    fn one_talent_per_step_and_never_early() {
        assert!(pick(4, &[], 0, 0).is_err());
        let one = pick(5, &[], 0, 2).unwrap();
        assert_eq!((one.len(), picked(&one, 0), count(&one)), (TIERS, Some(2), 1));
        assert!(pick(60, &one, 0, 1).is_err());
        assert!(pick(60, &one, 12, 0).is_err() && pick(60, &one, 1, 3).is_err());
        assert_eq!((waiting(5, &one), waiting(20, &one)), (0, 3));
    }

    #[test]
    fn picks_turn_into_powers() {
        let picks = pick(25, &pick(25, &[], 4, 0).unwrap(), 0, 0).unwrap();
        let mut p = Powers::default();
        grant(&picks, &mut p);
        assert_eq!((p.of(Power::Ricochet), p.of(Power::Opener)), (40, 25));
        grant(&[9, 9], &mut p);
        assert_eq!(p.list().len(), 2);
    }

    #[test]
    fn no_effect_or_name_appears_twice() {
        let (mut names, mut powers) = (std::collections::HashSet::new(), std::collections::HashSet::new());
        for t in TALENTS.iter().flatten() {
            assert!(names.insert(t.name) && powers.insert(t.power) && t.amount <= t.power.cap(), "{}", t.name);
        }
        assert_eq!(powers.len(), TIERS * OPTIONS);
    }

    #[test]
    fn following_one_path_pays_at_three_six_and_nine() {
        let walk = |n: usize, path: Path| vec![path as u8 + 1; n];
        assert_eq!(Path::Fury.bonus(&walk(2, Path::Fury)), None);
        assert_eq!(Path::Fury.bonus(&walk(3, Path::Fury)), Some((Power::Might, 3)));
        assert_eq!(Path::Guardian.bonus(&walk(8, Path::Guardian)), Some((Power::Vitality, 7)));
        assert_eq!(Path::Craft.bonus(&walk(12, Path::Craft)), Some((Power::LightWork, 40)));
        assert_eq!((Path::Fury.next(&walk(4, Path::Fury)), Path::Fury.next(&walk(9, Path::Fury))), (Some((6, 6)), None));
        let mut p = Powers::default();
        grant(&walk(12, Path::Guardian), &mut p);
        assert_eq!((p.of(Power::Vitality), p.of(Power::Guard), p.has(Power::Might)), (24, 10, false));
        let mut mixed = Powers::default();
        grant(&[1, 2, 3, 1, 2, 3], &mut mixed);
        assert_eq!(mixed.list().len(), 6);
        for path in PATHS {
            assert!(path.amounts().windows(2).all(|w| w[0] < w[1]) && path.amounts()[2] <= path.power().cap());
        }
    }

    const FIRST_BOARD: [[(Power, u32); OPTIONS]; TIERS] = [
        [(Power::Opener, 25), (Power::Thorns, 30), (Power::DoubleGather, 10)],
        [(Power::HealOnKill, 4), (Power::BreathOnKill, 12), (Power::GoldFind, 15)],
        [(Power::Execute, 20), (Power::LowGuard, 10), (Power::LightStep, 25)],
        [(Power::FireTrail, 40), (Power::SkillEmpower, 30), (Power::SafePack, 50)],
        [(Power::Ricochet, 40), (Power::Frost, 20), (Power::Vitality, 8)],
        [(Power::Berserk, 25), (Power::SkillHeal, 4), (Power::DoubleGather, 15)],
        [(Power::KillBlast, 50), (Power::HasteOnKill, 8), (Power::GoldFind, 25)],
        [(Power::Storm, 40), (Power::LastStand, 40), (Power::LightStep, 30)],
        [(Power::Opener, 35), (Power::LeechCrit, 3), (Power::Vitality, 10)],
        [(Power::Execute, 30), (Power::LowGuard, 12), (Power::FireTrail, 50)],
        [(Power::Ricochet, 50), (Power::Thorns, 60), (Power::SafePack, 50)],
        [(Power::Storm, 60), (Power::LastStand, 60), (Power::Berserk, 40)],
    ];

    #[test]
    fn old_picks_keep_their_meaning_or_come_back() {
        for tier in 0..TIERS {
            for i in 0..OPTIONS {
                let mut old = vec![0; TIERS];
                old[tier] = i as u8 + 1;
                let (new, back) = on_board(&old, 0);
                let same = TALENTS[tier].iter().position(|t| (t.power, t.amount) == FIRST_BOARD[tier][i]);
                assert_eq!(picked(&new, tier), same, "{tier} {i}");
                assert_eq!(back, usize::from(same.is_none()));
            }
        }
    }

    #[test]
    fn choices_come_back_only_once() {
        let (new, back) = on_board(&[3; TIERS], 0);
        assert_eq!((count(&new), back), (3, 9));
        assert_eq!(on_board(&new, BOARD), (new.clone(), 0));
        assert_eq!(on_board(&[], 0), (Vec::new(), 0));
        assert!(moved_letter(1).contains("1 escolha sua") && moved_letter(9).contains("9 escolhas suas"));
    }

    #[test]
    fn starting_over_costs_more_with_more_talents() {
        assert!(reset_cost(&[1, 1, 1]) > reset_cost(&[1]));
    }
}
