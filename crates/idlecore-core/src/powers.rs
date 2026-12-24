use crate::action_combat::{RARITY_EPIC, RARITY_LEGENDARY};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Power {
    Opener,
    Execute,
    Berserk,
    KillBlast,
    Ricochet,
    Storm,
    Frost,
    FireTrail,
    HealOnKill,
    BreathOnKill,
    HasteOnKill,
    LeechCrit,
    Thorns,
    LowGuard,
    LastStand,
    SkillEmpower,
    SkillHeal,
    GoldFind,
    DoubleGather,
    SafePack,
    Vitality,
    LightStep,
    Might,
    Precision,
    GiantSlayer,
    Finisher,
    Guard,
    Craftsman,
    GreenThumb,
    QuickBite,
    ExtraPortion,
    Homely,
    QuickGrowth,
    DoubleCatch,
    LongMeal,
    RareCatch,
    HeartyMeal,
    LightWork,
}

pub const COUNT: usize = 38;

pub const ALL: [Power; COUNT] = [
    Power::Opener,
    Power::Execute,
    Power::Berserk,
    Power::KillBlast,
    Power::Ricochet,
    Power::Storm,
    Power::Frost,
    Power::FireTrail,
    Power::HealOnKill,
    Power::BreathOnKill,
    Power::HasteOnKill,
    Power::LeechCrit,
    Power::Thorns,
    Power::LowGuard,
    Power::LastStand,
    Power::SkillEmpower,
    Power::SkillHeal,
    Power::GoldFind,
    Power::DoubleGather,
    Power::SafePack,
    Power::Vitality,
    Power::LightStep,
    Power::Might,
    Power::Precision,
    Power::GiantSlayer,
    Power::Finisher,
    Power::Guard,
    Power::Craftsman,
    Power::GreenThumb,
    Power::QuickBite,
    Power::ExtraPortion,
    Power::Homely,
    Power::QuickGrowth,
    Power::DoubleCatch,
    Power::LongMeal,
    Power::RareCatch,
    Power::HeartyMeal,
    Power::LightWork,
];

pub const EXECUTE_BELOW_PCT: u32 = 30;
pub const BERSERK_BELOW_PCT: u32 = 40;
pub const GUARD_BELOW_PCT: u32 = 50;
pub const BLAST_RADIUS: f64 = 5.0;
pub const RICOCHET_REACH: f64 = 9.0;
pub const STORM_REACH: f64 = 8.0;
pub const STORM_TARGETS: usize = 3;
pub const FIRE_RADIUS: f32 = 3.0;
pub const FIRE_MS: u64 = 3_000;
pub const FIRE_PULSE_MS: u64 = 500;
pub const LAST_STAND_GUARD_MS: u64 = 1_500;

impl Power {
    pub fn describe(self, n: u32) -> String {
        match self {
            Power::Opener => format!("+{n}% de dano em inimigos com a vida cheia"),
            Power::Execute => format!("+{n}% de dano em inimigos com menos de {EXECUTE_BELOW_PCT}% de vida"),
            Power::Berserk => format!("+{n}% de dano quando sua vida está abaixo de {BERSERK_BELOW_PCT}%"),
            Power::KillBlast => format!("O inimigo derrotado explode e causa {n}% do golpe em volta"),
            Power::Ricochet => format!("O golpe ricocheteia em mais um inimigo com {n}% do dano"),
            Power::Storm => format!("O último golpe da sequência solta raios em até {STORM_TARGETS} inimigos com {n}% do dano"),
            Power::Frost => format!("O último golpe da sequência congela os passos do inimigo por {} s", tenths(n)),
            Power::FireTrail => format!("A esquiva deixa fogo no chão: {n}% do seu dano a cada meio segundo"),
            Power::HealOnKill => format!("Derrotar um inimigo cura {n}% da vida"),
            Power::BreathOnKill => format!("Derrotar um inimigo devolve {n} de fôlego"),
            Power::HasteOnKill => format!("Derrotar um inimigo adianta as habilidades em {} s", tenths(n)),
            Power::LeechCrit => format!("Golpes críticos curam {n}% da vida"),
            Power::Thorns => format!("Quem te acerta recebe {n}% do dano de volta"),
            Power::LowGuard => format!("{n}% menos dano recebido quando sua vida está abaixo de {GUARD_BELOW_PCT}%"),
            Power::LastStand => format!("Sobrevive a um golpe mortal, uma vez a cada {} s", last_stand_secs(n)),
            Power::SkillEmpower => format!("Depois de usar uma habilidade, o próximo golpe causa +{n}% de dano"),
            Power::SkillHeal => format!("Usar uma habilidade cura {n}% da vida"),
            Power::GoldFind => format!("+{n}% de ouro dos monstros"),
            Power::DoubleGather => format!("{n}% de chance de coletar em dobro"),
            Power::SafePack => format!("Perde {n}% menos itens ao cair em combate"),
            Power::Vitality => format!("+{n}% de vida máxima"),
            Power::LightStep => format!("A esquiva gasta {n}% menos fôlego"),
            Power::Might => format!("+{n}% de dano em todos os golpes"),
            Power::Precision => format!("+{n}% de chance de acerto crítico"),
            Power::GiantSlayer => format!("+{n}% de dano em elites e chefes"),
            Power::Finisher => format!("O último golpe da sequência causa +{n}% de dano"),
            Power::Guard => format!("{n}% menos dano recebido"),
            Power::Craftsman => format!("+{n}% de XP nas profissões"),
            Power::GreenThumb => format!("{n}% de chance de colher a plantação em dobro"),
            Power::QuickBite => format!("O peixe morde {n}% mais rápido"),
            Power::ExtraPortion => format!("{n}% de chance de render uma porção a mais ao cozinhar"),
            Power::Homely => format!("Descansar na casa que você construiu dá +{n}% de XP a mais"),
            Power::QuickGrowth => format!("O que você planta cresce {n}% mais rápido"),
            Power::DoubleCatch => format!("{n}% de chance de pescar dois peixes de uma vez"),
            Power::LongMeal => format!("O efeito das comidas dura {n}% mais"),
            Power::RareCatch => format!("+{n}% de chance de fisgar um peixe mais raro"),
            Power::HeartyMeal => format!("Comidas e poções curam {n}% mais"),
            Power::LightWork => format!("Coletar, plantar e pescar gasta {n}% menos fôlego"),
        }
    }

    pub fn cap(self) -> u32 {
        match self {
            Power::LastStand => 100,
            Power::Thorns | Power::KillBlast | Power::Ricochet | Power::Storm | Power::FireTrail | Power::SkillEmpower => 150,
            Power::Frost | Power::HasteOnKill => 40,
            Power::BreathOnKill => 60,
            Power::LowGuard | Power::LeechCrit | Power::HealOnKill | Power::SkillHeal | Power::Vitality => 30,
            Power::LightStep | Power::DoubleGather => 60,
            Power::SafePack | Power::LongMeal | Power::HeartyMeal => 100,
            Power::Homely => 10,
            Power::Guard | Power::Precision => 20,
            Power::Might => 25,
            Power::GreenThumb | Power::QuickGrowth | Power::GiantSlayer => 40,
            Power::QuickBite | Power::DoubleCatch | Power::ExtraPortion | Power::LightWork => 50,
            Power::Finisher | Power::RareCatch | Power::Craftsman => 60,
            _ => 80,
        }
    }
}

fn tenths(n: u32) -> String {
    if n % 10 == 0 { (n / 10).to_string() } else { format!("{},{}", n / 10, n % 10) }
}

pub fn last_stand_secs(n: u32) -> u64 {
    240 - u64::from(n.min(100)) * 12 / 10
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Powers([u32; COUNT]);

impl Default for Powers {
    fn default() -> Self {
        Powers([0; COUNT])
    }
}

impl Powers {
    pub fn add(&mut self, p: Power, n: u32) {
        self.0[p as usize] += n;
    }

    pub fn of(&self, p: Power) -> u32 {
        self.0[p as usize].min(p.cap())
    }

    pub fn has(&self, p: Power) -> bool {
        self.0[p as usize] > 0
    }

    pub fn pct(&self, p: Power) -> f32 {
        self.of(p) as f32 / 100.0
    }

    pub fn damage_mult(&self, foe_hp: u32, foe_max: u32, my_hp: u32, my_max: u32) -> f32 {
        let below = |hp: u32, max: u32, pct: u32| u64::from(hp) * 100 < u64::from(max) * u64::from(pct);
        let mut more = 0.0;
        if foe_hp >= foe_max {
            more += self.pct(Power::Opener);
        }
        if below(foe_hp, foe_max, EXECUTE_BELOW_PCT) {
            more += self.pct(Power::Execute);
        }
        if below(my_hp, my_max, BERSERK_BELOW_PCT) {
            more += self.pct(Power::Berserk);
        }
        1.0 + more
    }

    pub fn swing_mult(&self, big: bool, finisher: bool) -> f32 {
        let when = |on: bool, p: Power| if on { self.pct(p) } else { 0.0 };
        1.0 + self.pct(Power::Might) + when(big, Power::GiantSlayer) + when(finisher, Power::Finisher)
    }

    pub fn guard_pct(&self, my_hp: u32, my_max: u32) -> u32 {
        let low = u64::from(my_hp) * 100 < u64::from(my_max) * u64::from(GUARD_BELOW_PCT);
        self.of(Power::Guard) + if low { self.of(Power::LowGuard) } else { 0 }
    }

    pub fn hits(&self, p: Power, roll: u32) -> bool {
        roll % 100 < self.of(p)
    }

    pub fn list(&self) -> Vec<(Power, u32)> {
        ALL.into_iter().filter(|p| self.has(*p)).map(|p| (p, self.of(p))).collect()
    }
}

pub fn part_of(dmg: u32, pct: u32) -> u32 {
    ((u64::from(dmg) * u64::from(pct) / 100) as u32).max(1)
}

pub struct Mark {
    pub suffix: &'static str,
    pub label: &'static str,
    pub power: Power,
    pub epic: u32,
    pub legendary: u32,
}

const fn mark(suffix: &'static str, label: &'static str, power: Power, epic: u32, legendary: u32) -> Mark {
    Mark { suffix, label, power, epic, legendary }
}

pub const MARKS: [Mark; 14] = [
    mark("of Fury", "da Fúria", Power::Berserk, 20, 35),
    mark("of the Bear", "do Urso", Power::LowGuard, 10, 18),
    mark("of Embers", "das Brasas", Power::FireTrail, 30, 55),
    mark("of the Fox", "da Raposa", Power::Ricochet, 35, 60),
    mark("of Storms", "das Tempestades", Power::Storm, 35, 60),
    mark("of Thorns", "dos Espinhos", Power::Thorns, 40, 80),
    mark("of Dawn", "da Aurora", Power::HealOnKill, 4, 8),
    mark("of the Deep", "do Abismo", Power::Frost, 15, 25),
    mark("of Ruin", "da Ruína", Power::KillBlast, 40, 70),
    mark("of the Reaper", "do Ceifador", Power::Execute, 20, 35),
    mark("of Echoes", "dos Ecos", Power::SkillEmpower, 25, 45),
    mark("of the Vampire", "do Vampiro", Power::LeechCrit, 2, 4),
    mark("of the Wind", "do Vento", Power::HasteOnKill, 5, 10),
    mark("of the Phoenix", "da Fênix", Power::LastStand, 20, 100),
];

pub fn mark_of(name: &str) -> Option<&'static Mark> {
    MARKS.iter().find(|m| name.strip_suffix(m.suffix).is_some_and(|b| b.ends_with(' ')))
}

pub fn item_power(name: &str, rarity: u8) -> Option<(Power, u32)> {
    let m = mark_of(name)?;
    match rarity {
        RARITY_EPIC => Some((m.power, m.epic)),
        RARITY_LEGENDARY => Some((m.power, m.legendary)),
        _ => None,
    }
}

pub fn item_name(name: &str) -> String {
    match mark_of(name) {
        Some(m) => format!("{}{}", name.strip_suffix(m.suffix).unwrap_or(name), m.label),
        None => name.to_string(),
    }
}

pub const SAFE_DEATH_LEVEL: u32 = 10;
pub const SOFT_DEATH_LEVEL: u32 = 30;

pub fn death_loss_pct(level: u32, kept: u32) -> u64 {
    let base = match level {
        0..SAFE_DEATH_LEVEL => 0,
        SAFE_DEATH_LEVEL..SOFT_DEATH_LEVEL => 25,
        _ => 50,
    };
    base * u64::from(100 - kept.min(100)) / 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_power_has_its_own_place_and_words() {
        let mut texts = std::collections::HashSet::new();
        for (i, p) in ALL.into_iter().enumerate() {
            assert_eq!(p as usize, i);
            assert!(texts.insert(p.describe(10)));
            assert!(p.cap() > 0);
        }
    }

    #[test]
    fn amounts_add_up_to_a_limit() {
        let mut p = Powers::default();
        assert!(!p.has(Power::Frost) && p.list().is_empty());
        p.add(Power::LowGuard, 18);
        p.add(Power::LowGuard, 18);
        assert_eq!(p.of(Power::LowGuard), 30);
        assert_eq!(p.list(), vec![(Power::LowGuard, 30)]);
    }

    #[test]
    fn damage_depends_on_both_lives() {
        let mut p = Powers::default();
        p.add(Power::Opener, 20);
        p.add(Power::Execute, 30);
        p.add(Power::Berserk, 40);
        assert!((p.damage_mult(100, 100, 100, 100) - 1.2).abs() < 1e-5);
        assert!((p.damage_mult(50, 100, 100, 100) - 1.0).abs() < 1e-5);
        assert!((p.damage_mult(20, 100, 10, 100) - 1.7).abs() < 1e-5);
        assert_eq!(p.guard_pct(10, 100), 0);
    }

    #[test]
    fn steady_strength_adds_to_the_special_moments() {
        let mut p = Powers::default();
        assert_eq!(p.swing_mult(true, true), 1.0);
        for (power, n) in [(Power::Might, 10), (Power::GiantSlayer, 20), (Power::Finisher, 40)] {
            p.add(power, n);
        }
        assert!((p.swing_mult(false, false) - 1.1).abs() < 1e-5);
        assert!((p.swing_mult(true, false) - 1.3).abs() < 1e-5);
        assert!((p.swing_mult(true, true) - 1.7).abs() < 1e-5);
    }

    #[test]
    fn plain_guard_always_works_and_joins_the_low_life_one() {
        let mut p = Powers::default();
        p.add(Power::Guard, 90);
        assert_eq!(p.guard_pct(100, 100), 20);
        p.add(Power::LowGuard, 12);
        assert_eq!((p.guard_pct(100, 100), p.guard_pct(10, 100)), (20, 32));
        assert!(p.hits(Power::Guard, 119) && !p.hits(Power::Guard, 120) && !p.hits(Power::Homely, 0));
    }

    #[test]
    fn only_epic_and_legendary_marks_give_powers() {
        assert_eq!(item_power("Iron Bow of the Fox", RARITY_EPIC), Some((Power::Ricochet, 35)));
        assert_eq!(item_power("Iron Bow of the Fox", RARITY_LEGENDARY), Some((Power::Ricochet, 60)));
        assert_eq!(item_power("Iron Bow of the Fox", 1), None);
        assert_eq!(item_power("Iron Bow", RARITY_LEGENDARY), None);
        assert_eq!(item_name("Iron Bow of the Fox"), "Iron Bow da Raposa");
        assert_eq!(item_name("Iron Bow"), "Iron Bow");
        assert!(MARKS.iter().all(|m| m.legendary > m.epic && m.legendary <= m.power.cap()));
    }

    #[test]
    fn beginners_keep_everything_when_they_fall() {
        assert_eq!(death_loss_pct(1, 0), 0);
        assert_eq!(death_loss_pct(9, 0), 0);
        assert_eq!(death_loss_pct(10, 0), 25);
        assert_eq!(death_loss_pct(30, 0), 50);
        assert_eq!(death_loss_pct(60, 50), 25);
        assert_eq!(death_loss_pct(60, 100), 0);
    }

    #[test]
    fn the_last_stand_comes_back_sooner_when_stronger() {
        assert_eq!(last_stand_secs(100), 120);
        assert!(last_stand_secs(20) > last_stand_secs(60));
    }
}
