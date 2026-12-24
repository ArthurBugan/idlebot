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
    [t("Sede de vitória", Power::HealOnKill, 4), t("Fôlego de caçador", Power::BreathOnKill, 12), t("Faro para ouro", Power::GoldFind, 15)],
    [t("Golpe final", Power::Execute, 20), t("Casca grossa", Power::LowGuard, 10), t("Pés leves", Power::LightStep, 25)],
    [t("Rastro de fogo", Power::FireTrail, 40), t("Embalo", Power::SkillEmpower, 30), t("Mochila firme", Power::SafePack, 50)],
    [t("Ricochete", Power::Ricochet, 40), t("Passo gelado", Power::Frost, 20), t("Corpo forte", Power::Vitality, 8)],
    [t("Sangue quente", Power::Berserk, 25), t("Magia que cura", Power::SkillHeal, 4), t("Colheita farta", Power::DoubleGather, 15)],
    [t("Explosão", Power::KillBlast, 50), t("Mente rápida", Power::HasteOnKill, 8), t("Caçador de tesouros", Power::GoldFind, 25)],
    [t("Tempestade", Power::Storm, 40), t("Última chance", Power::LastStand, 40), t("Dança", Power::LightStep, 30)],
    [t("Emboscada", Power::Opener, 35), t("Fome de batalha", Power::LeechCrit, 3), t("Coração de pedra", Power::Vitality, 10)],
    [t("Carrasco", Power::Execute, 30), t("Muralha", Power::LowGuard, 12), t("Terra queimada", Power::FireTrail, 50)],
    [t("Corrente", Power::Ricochet, 50), t("Espinheiro", Power::Thorns, 60), t("Nada se perde", Power::SafePack, 50)],
    [t("Olho do furacão", Power::Storm, 60), t("Renascer", Power::LastStand, 60), t("Fúria do herói", Power::Berserk, 40)],
];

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
    fn every_step_offers_three_different_paths() {
        let mut names = std::collections::HashSet::new();
        for row in &TALENTS {
            assert!(row[0].power != row[1].power && row[1].power != row[2].power && row[0].power != row[2].power);
            assert!(row.iter().all(|t| names.insert(t.name) && t.amount <= t.power.cap()));
        }
    }

    #[test]
    fn starting_over_costs_more_with_more_talents() {
        assert!(reset_cost(&[1, 1, 1]) > reset_cost(&[1]));
    }
}
