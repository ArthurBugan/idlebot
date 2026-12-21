use crate::action_combat::{self as ac, Shape, Swing, WeaponClass};
use crate::mastery::{self as ms, TYPE_AXE, TYPE_BOW, TYPE_COUNT, TYPE_FISTS, TYPE_HOE, TYPE_PICKAXE, TYPE_SHOVEL, TYPE_SICKLE, TYPE_SWORD};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Normal,
    Special,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Req {
    Mastery(u8, u32),
    Vigor(u32),
    Level(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Q = 0,
    E = 1,
    R = 2,
}

pub const SLOTS: [Slot; 3] = [Slot::Q, Slot::E, Slot::R];

impl Slot {
    pub fn from_u8(v: u8) -> Option<Slot> {
        SLOTS.get(v as usize).copied()
    }

    pub fn key(self) -> &'static str {
        match self {
            Slot::Q => "Q",
            Slot::E => "E",
            Slot::R => "R",
        }
    }

    pub fn kind(self) -> Kind {
        match self {
            Slot::R => Kind::Special,
            _ => Kind::Normal,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skill {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub kind: Kind,
    pub weapon: Option<u8>,
    pub reqs: &'static [Req],
    pub cooldown_ms: u64,
    pub stamina: f32,
    pub shape: Shape,
    pub size: f32,
    pub width: f32,
    pub reach: f32,
    pub dmg_mult: f32,
    pub knockback: f32,
    pub staggers: bool,
    pub single_target: bool,
    pub heal_pct: u32,
    pub guard_ms: u64,
    pub dash: bool,
    pub weapon_special: bool,
}

const BASE: Skill = Skill {
    id: "",
    name: "",
    desc: "",
    kind: Kind::Normal,
    weapon: None,
    reqs: &[],
    cooldown_ms: 4000,
    stamina: 10.0,
    shape: Shape::Cone,
    size: 5.0,
    width: 60.0,
    reach: 10.0,
    dmg_mult: 1.5,
    knockback: 2.0,
    staggers: false,
    single_target: false,
    heal_pct: 0,
    guard_ms: 0,
    dash: false,
    weapon_special: false,
};

pub const STARTER_NORMAL: &str = "golpe_firme";
pub const STARTER_SPECIAL: &str = "furia";
pub const RECOVERY_MS: u64 = 450;
pub const COMMIT_MS: u64 = 260;

pub const SKILLS: &[Skill] = &[
    Skill {
        id: "golpe_firme",
        name: "Golpe Firme",
        desc: "Um golpe concentrado que atordoa quem estiver à frente.",
        cooldown_ms: 4000,
        stamina: 10.0,
        shape: Shape::Cone,
        size: 5.5,
        width: 50.0,
        dmg_mult: 1.6,
        knockback: 3.0,
        staggers: true,
        ..BASE
    },
    Skill {
        id: "investida",
        name: "Investida",
        desc: "Avança em linha reta e acerta tudo no caminho.",
        reqs: &[Req::Vigor(2)],
        cooldown_ms: 6000,
        stamina: 15.0,
        shape: Shape::Line,
        size: 9.0,
        width: 2.4,
        dmg_mult: 1.3,
        knockback: 4.0,
        dash: true,
        guard_ms: 250,
        ..BASE
    },
    Skill {
        id: "furia",
        name: "Fúria",
        desc: "O ataque especial da sua arma: giro em área no corpo a corpo, rajada em cone no arco.",
        kind: Kind::Special,
        cooldown_ms: ac::SPECIAL_CD_MS,
        stamina: 25.0,
        guard_ms: ac::SPECIAL_IFRAME_MS,
        weapon_special: true,
        ..BASE
    },
    Skill {
        id: "grito_de_guerra",
        name: "Grito de Guerra",
        desc: "Empurra os inimigos próximos, recupera 20% da vida e fica invulnerável por um instante.",
        kind: Kind::Special,
        reqs: &[Req::Vigor(8), Req::Level(10)],
        cooldown_ms: 30_000,
        stamina: 30.0,
        shape: Shape::Ring,
        size: 6.0,
        width: 0.0,
        dmg_mult: 0.6,
        knockback: 8.0,
        staggers: true,
        heal_pct: 20,
        guard_ms: 1200,
        ..BASE
    },
    Skill {
        id: "rajada_de_socos",
        name: "Rajada de Socos",
        desc: "Uma sequência rápida de socos curtos.",
        weapon: Some(TYPE_FISTS),
        reqs: &[Req::Mastery(TYPE_FISTS, 2)],
        cooldown_ms: 3500,
        stamina: 8.0,
        size: 3.8,
        width: 45.0,
        dmg_mult: 2.0,
        knockback: 1.0,
        staggers: true,
        ..BASE
    },
    Skill {
        id: "punho_sismico",
        name: "Punho Sísmico",
        desc: "Soca o chão e faz a terra tremer à sua frente.",
        kind: Kind::Special,
        weapon: Some(TYPE_FISTS),
        reqs: &[Req::Mastery(TYPE_FISTS, 8), Req::Vigor(4)],
        cooldown_ms: 20_000,
        stamina: 30.0,
        shape: Shape::Circle,
        size: 4.5,
        reach: 3.0,
        dmg_mult: 3.0,
        knockback: 6.0,
        staggers: true,
        ..BASE
    },
    Skill {
        id: "corte_cruzado",
        name: "Corte Cruzado",
        desc: "Dois cortes rápidos em um arco largo.",
        weapon: Some(TYPE_SWORD),
        reqs: &[Req::Mastery(TYPE_SWORD, 2)],
        cooldown_ms: 4000,
        stamina: 10.0,
        size: 5.5,
        width: 70.0,
        dmg_mult: 1.8,
        knockback: 2.0,
        ..BASE
    },
    Skill {
        id: "estocada",
        name: "Estocada",
        desc: "Uma estocada precisa que perfura a fila de inimigos.",
        weapon: Some(TYPE_SWORD),
        reqs: &[Req::Mastery(TYPE_SWORD, 5), Req::Vigor(2)],
        cooldown_ms: 5000,
        stamina: 12.0,
        shape: Shape::Line,
        size: 8.0,
        width: 1.8,
        dmg_mult: 2.2,
        knockback: 3.0,
        staggers: true,
        ..BASE
    },
    Skill {
        id: "danca_das_laminas",
        name: "Dança das Lâminas",
        desc: "Gira com a espada cortando tudo ao redor, intocável durante o giro.",
        kind: Kind::Special,
        weapon: Some(TYPE_SWORD),
        reqs: &[Req::Mastery(TYPE_SWORD, 10), Req::Vigor(5)],
        cooldown_ms: 22_000,
        stamina: 35.0,
        shape: Shape::Ring,
        size: 6.5,
        width: 0.0,
        dmg_mult: 3.2,
        knockback: 5.0,
        staggers: true,
        guard_ms: 500,
        ..BASE
    },
    Skill {
        id: "machadada",
        name: "Machadada",
        desc: "Um golpe pesado de machado que desequilibra o alvo.",
        weapon: Some(TYPE_AXE),
        reqs: &[Req::Mastery(TYPE_AXE, 2), Req::Vigor(2)],
        cooldown_ms: 4500,
        stamina: 12.0,
        size: 5.0,
        width: 55.0,
        dmg_mult: 2.2,
        knockback: 4.0,
        staggers: true,
        ..BASE
    },
    Skill {
        id: "redemoinho",
        name: "Redemoinho",
        desc: "Gira o machado e atinge todos ao seu redor.",
        weapon: Some(TYPE_AXE),
        reqs: &[Req::Mastery(TYPE_AXE, 5)],
        cooldown_ms: 6000,
        stamina: 15.0,
        shape: Shape::Ring,
        size: 5.0,
        width: 0.0,
        dmg_mult: 1.5,
        knockback: 3.0,
        ..BASE
    },
    Skill {
        id: "furia_do_lenhador",
        name: "Fúria do Lenhador",
        desc: "Um golpe devastador em arco que derruba até os mais fortes.",
        kind: Kind::Special,
        weapon: Some(TYPE_AXE),
        reqs: &[Req::Mastery(TYPE_AXE, 10), Req::Vigor(6)],
        cooldown_ms: 25_000,
        stamina: 40.0,
        size: 7.0,
        width: 90.0,
        dmg_mult: 3.8,
        knockback: 8.0,
        staggers: true,
        ..BASE
    },
    Skill {
        id: "perfurar",
        name: "Perfurar",
        desc: "Crava a picareta à frente, rompendo a guarda do alvo.",
        weapon: Some(TYPE_PICKAXE),
        reqs: &[Req::Mastery(TYPE_PICKAXE, 2)],
        cooldown_ms: 4000,
        stamina: 10.0,
        shape: Shape::Line,
        size: 7.0,
        width: 1.6,
        dmg_mult: 2.0,
        knockback: 2.0,
        staggers: true,
        ..BASE
    },
    Skill {
        id: "estilhacar",
        name: "Estilhaçar",
        desc: "Golpeia o chão adiante e espalha estilhaços de pedra.",
        weapon: Some(TYPE_PICKAXE),
        reqs: &[Req::Mastery(TYPE_PICKAXE, 5), Req::Vigor(3)],
        cooldown_ms: 6000,
        stamina: 14.0,
        shape: Shape::Circle,
        size: 3.5,
        reach: 4.0,
        dmg_mult: 1.8,
        knockback: 4.0,
        ..BASE
    },
    Skill {
        id: "terremoto",
        name: "Terremoto",
        desc: "Abala o chão ao seu redor e atordoa todos por perto.",
        kind: Kind::Special,
        weapon: Some(TYPE_PICKAXE),
        reqs: &[Req::Mastery(TYPE_PICKAXE, 10), Req::Vigor(6)],
        cooldown_ms: 25_000,
        stamina: 40.0,
        shape: Shape::Ring,
        size: 8.0,
        width: 0.0,
        dmg_mult: 2.8,
        knockback: 6.0,
        staggers: true,
        ..BASE
    },
    Skill {
        id: "rasteira",
        name: "Rasteira",
        desc: "Varre o chão com a enxada e derruba quem estiver na frente.",
        weapon: Some(TYPE_HOE),
        reqs: &[Req::Mastery(TYPE_HOE, 2)],
        cooldown_ms: 4000,
        stamina: 9.0,
        shape: Shape::Line,
        size: 7.5,
        width: 2.2,
        dmg_mult: 1.6,
        knockback: 5.0,
        staggers: true,
        ..BASE
    },
    Skill {
        id: "sulco",
        name: "Sulco",
        desc: "Rasga um sulco comprido na terra atingindo a fila inteira.",
        weapon: Some(TYPE_HOE),
        reqs: &[Req::Mastery(TYPE_HOE, 5), Req::Vigor(2)],
        cooldown_ms: 5500,
        stamina: 12.0,
        shape: Shape::Line,
        size: 11.0,
        width: 3.0,
        dmg_mult: 1.7,
        knockback: 3.0,
        ..BASE
    },
    Skill {
        id: "arado_furioso",
        name: "Arado Furioso",
        desc: "Dispara para a frente arando tudo no caminho.",
        kind: Kind::Special,
        weapon: Some(TYPE_HOE),
        reqs: &[Req::Mastery(TYPE_HOE, 10), Req::Vigor(5)],
        cooldown_ms: 22_000,
        stamina: 35.0,
        shape: Shape::Line,
        size: 14.0,
        width: 4.0,
        dmg_mult: 3.0,
        knockback: 7.0,
        staggers: true,
        dash: true,
        guard_ms: 400,
        ..BASE
    },
    Skill {
        id: "pazada",
        name: "Pazada",
        desc: "Uma pancada de pá que arremessa os inimigos para longe.",
        weapon: Some(TYPE_SHOVEL),
        reqs: &[Req::Mastery(TYPE_SHOVEL, 2)],
        cooldown_ms: 4000,
        stamina: 10.0,
        size: 5.0,
        width: 60.0,
        dmg_mult: 1.7,
        knockback: 6.0,
        staggers: true,
        ..BASE
    },
    Skill {
        id: "nuvem_de_terra",
        name: "Nuvem de Terra",
        desc: "Joga terra nos olhos do inimigo e se protege por um instante.",
        weapon: Some(TYPE_SHOVEL),
        reqs: &[Req::Mastery(TYPE_SHOVEL, 5), Req::Vigor(3)],
        cooldown_ms: 7000,
        stamina: 12.0,
        shape: Shape::Circle,
        size: 4.0,
        reach: 5.0,
        dmg_mult: 1.2,
        knockback: 2.0,
        staggers: true,
        guard_ms: 400,
        ..BASE
    },
    Skill {
        id: "soterrar",
        name: "Soterrar",
        desc: "Desaba uma montanha de terra sobre a área escolhida.",
        kind: Kind::Special,
        weapon: Some(TYPE_SHOVEL),
        reqs: &[Req::Mastery(TYPE_SHOVEL, 10), Req::Vigor(6)],
        cooldown_ms: 24_000,
        stamina: 38.0,
        shape: Shape::Circle,
        size: 6.0,
        reach: 6.0,
        dmg_mult: 3.0,
        knockback: 4.0,
        staggers: true,
        ..BASE
    },
    Skill {
        id: "ceifar",
        name: "Ceifar",
        desc: "Um corte amplo de foice que alcança vários inimigos.",
        weapon: Some(TYPE_SICKLE),
        reqs: &[Req::Mastery(TYPE_SICKLE, 2)],
        cooldown_ms: 3500,
        stamina: 9.0,
        size: 5.0,
        width: 85.0,
        dmg_mult: 1.6,
        knockback: 1.0,
        ..BASE
    },
    Skill {
        id: "gancho",
        name: "Gancho",
        desc: "Engancha a foice no alvo e interrompe o ataque dele.",
        weapon: Some(TYPE_SICKLE),
        reqs: &[Req::Mastery(TYPE_SICKLE, 5), Req::Vigor(2)],
        cooldown_ms: 5000,
        stamina: 11.0,
        shape: Shape::Line,
        size: 8.0,
        width: 2.0,
        dmg_mult: 1.9,
        knockback: 0.0,
        staggers: true,
        single_target: true,
        ..BASE
    },
    Skill {
        id: "colheita_sangrenta",
        name: "Colheita Sangrenta",
        desc: "Gira a foice ao seu redor e recupera 10% da vida.",
        kind: Kind::Special,
        weapon: Some(TYPE_SICKLE),
        reqs: &[Req::Mastery(TYPE_SICKLE, 10), Req::Vigor(5)],
        cooldown_ms: 22_000,
        stamina: 35.0,
        shape: Shape::Ring,
        size: 6.0,
        width: 0.0,
        dmg_mult: 3.0,
        knockback: 3.0,
        heal_pct: 10,
        ..BASE
    },
    Skill {
        id: "tiro_perfurante",
        name: "Tiro Perfurante",
        desc: "Uma flecha que atravessa todos os inimigos em linha.",
        weapon: Some(TYPE_BOW),
        reqs: &[Req::Mastery(TYPE_BOW, 2)],
        cooldown_ms: 4500,
        stamina: 10.0,
        shape: Shape::Line,
        size: 26.0,
        width: 1.6,
        dmg_mult: 1.9,
        knockback: 2.0,
        ..BASE
    },
    Skill {
        id: "disparo_triplo",
        name: "Disparo Triplo",
        desc: "Três flechas em leque de uma só vez.",
        weapon: Some(TYPE_BOW),
        reqs: &[Req::Mastery(TYPE_BOW, 5), Req::Vigor(2)],
        cooldown_ms: 5500,
        stamina: 12.0,
        size: 20.0,
        width: 25.0,
        dmg_mult: 1.4,
        knockback: 1.0,
        ..BASE
    },
    Skill {
        id: "chuva_de_flechas",
        name: "Chuva de Flechas",
        desc: "Uma chuva de flechas cai sobre a área mirada.",
        kind: Kind::Special,
        weapon: Some(TYPE_BOW),
        reqs: &[Req::Mastery(TYPE_BOW, 10), Req::Vigor(6)],
        cooldown_ms: 25_000,
        stamina: 40.0,
        shape: Shape::Circle,
        size: 6.0,
        reach: 14.0,
        dmg_mult: 3.0,
        knockback: 2.0,
        staggers: true,
        ..BASE
    },
];

pub fn by_id(id: &str) -> Option<&'static Skill> {
    SKILLS.iter().find(|s| s.id == id)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Levels {
    pub mastery: [u32; TYPE_COUNT as usize],
    pub vigor: u32,
    pub player: u32,
}

impl Levels {
    pub fn of(&self, req: Req) -> u32 {
        match req {
            Req::Mastery(t, _) => self.mastery.get(t as usize).copied().unwrap_or(0),
            Req::Vigor(_) => self.vigor,
            Req::Level(_) => self.player,
        }
    }
}

pub fn needed(req: Req) -> u32 {
    match req {
        Req::Mastery(_, n) | Req::Vigor(n) | Req::Level(n) => n,
    }
}

pub fn req_met(req: Req, levels: &Levels) -> bool {
    levels.of(req) >= needed(req)
}

pub fn req_label(req: Req) -> String {
    match req {
        Req::Mastery(t, n) => format!("{} {n}", ms::type_label(t)),
        Req::Vigor(n) => format!("Vigor {n}"),
        Req::Level(n) => format!("Nível {n}"),
    }
}

pub fn req_progress(req: Req, levels: &Levels) -> String {
    format!("{} ({}/{})", req_label(req), levels.of(req).min(needed(req)), needed(req))
}

pub fn unlocked(skill: &Skill, levels: &Levels) -> bool {
    skill.reqs.iter().all(|r| req_met(*r, levels))
}

pub fn can_equip(slot: Slot, skill: &Skill) -> bool {
    slot.kind() == skill.kind
}

pub fn usable_with(skill: &Skill, weapon_type: u8) -> bool {
    skill.weapon.is_none_or(|w| w == weapon_type)
}

pub fn weapon_label(skill: &Skill) -> &'static str {
    match skill.weapon {
        Some(t) => ms::type_label(t),
        None => "Qualquer arma",
    }
}

pub fn requires_text(skill: &Skill) -> String {
    format!("Requer {}", weapon_label(skill))
}

pub fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Normal => "Normal",
        Kind::Special => "Especial",
    }
}

pub fn ready(ready_at_ms: u64, now_ms: u64) -> bool {
    ready_at_ms <= now_ms
}

pub fn remaining_ms(ready_at_ms: u64, now_ms: u64) -> u64 {
    ready_at_ms.saturating_sub(now_ms)
}

pub fn cooldown_label(ms: u64) -> String {
    if ms % 1000 == 0 {
        format!("{}s", ms / 1000)
    } else {
        format!("{:.1}s", ms as f32 / 1000.0)
    }
}

pub fn unlocked_ids(levels: &Levels) -> Vec<&'static str> {
    SKILLS.iter().filter(|s| unlocked(s, levels)).map(|s| s.id).collect()
}

pub fn newly_unlocked(before: &Levels, after: &Levels) -> Vec<&'static Skill> {
    SKILLS.iter().filter(|s| !unlocked(s, before) && unlocked(s, after)).collect()
}

pub fn unlock_message(skill: &Skill) -> String {
    format!("Nova habilidade desbloqueada: {}!", skill.name)
}

pub fn grouped() -> Vec<(Option<u8>, Vec<&'static Skill>)> {
    let mut groups: Vec<(Option<u8>, Vec<&'static Skill>)> = vec![(None, Vec::new())];
    for t in 0..TYPE_COUNT {
        groups.push((Some(t), Vec::new()));
    }
    for s in SKILLS {
        if let Some(g) = groups.iter_mut().find(|(w, _)| *w == s.weapon) {
            g.1.push(s);
        }
    }
    groups.retain(|(_, v)| !v.is_empty());
    groups
}

pub fn swing(skill: &Skill, class: WeaponClass) -> Swing {
    if skill.weapon_special {
        return ac::special_swing(class);
    }
    Swing {
        shape: skill.shape,
        size: skill.size,
        width: skill.width,
        dmg_mult: skill.dmg_mult,
        knockback: skill.knockback,
        recovery_ms: RECOVERY_MS,
        commit_ms: if skill.dash { 0 } else { COMMIT_MS },
        staggers: skill.staggers,
        single_target: skill.single_target,
    }
}

pub fn aim_reach(skill: &Skill) -> f32 {
    if skill.shape == Shape::Circle && !skill.weapon_special {
        skill.reach
    } else {
        10.0
    }
}

pub fn needs_ammo(skill: &Skill, ranged_weapon: bool) -> bool {
    ranged_weapon && (skill.weapon == Some(TYPE_BOW) || skill.weapon_special)
}

pub fn heal_amount(max_hp: u32, pct: u32) -> u32 {
    (max_hp as u64 * pct.min(100) as u64 / 100) as u32
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Loadout {
    pub ids: [String; 3],
    pub ready_ms: [u64; 3],
}

impl Loadout {
    pub fn starter() -> Loadout {
        Loadout { ids: [STARTER_NORMAL.to_string(), String::new(), STARTER_SPECIAL.to_string()], ready_ms: [0; 3] }
    }

    pub fn skill(&self, slot: Slot) -> Option<&'static Skill> {
        by_id(&self.ids[slot as usize])
    }

    pub fn slot_of(&self, id: &str) -> Option<Slot> {
        SLOTS.iter().copied().find(|s| !id.is_empty() && self.ids[*s as usize] == id)
    }
}

pub fn equip(loadout: &Loadout, slot: Slot, id: &str, levels: &Levels) -> Result<Loadout, &'static str> {
    let mut next = loadout.clone();
    if id.is_empty() {
        next.ids[slot as usize] = String::new();
        return Ok(next);
    }
    let skill = by_id(id).ok_or("Habilidade desconhecida")?;
    if !can_equip(slot, skill) {
        return Err(match slot {
            Slot::R => "R só aceita habilidades especiais",
            _ => "Q e E só aceitam habilidades normais",
        });
    }
    if !unlocked(skill, levels) {
        return Err("Habilidade ainda bloqueada");
    }
    if let Some(prev) = loadout.slot_of(id) {
        if prev == slot {
            return Ok(next);
        }
        next.ids[prev as usize] = loadout.ids[slot as usize].clone();
        next.ready_ms[prev as usize] = loadout.ready_ms[slot as usize];
        next.ready_ms[slot as usize] = loadout.ready_ms[prev as usize];
        if next.ids[prev as usize].is_empty() {
            next.ready_ms[prev as usize] = 0;
        }
    }
    next.ids[slot as usize] = id.to_string();
    Ok(next)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    Empty,
    Locked,
    WrongWeapon(Option<u8>),
    Cooldown(u64),
}

pub fn block_message(block: Block) -> String {
    match block {
        Block::Empty => "Nenhuma habilidade equipada".to_string(),
        Block::Locked => "Habilidade ainda bloqueada".to_string(),
        Block::WrongWeapon(Some(t)) => format!("Requer {}", ms::type_label(t)),
        Block::WrongWeapon(None) => "Arma incompatível".to_string(),
        Block::Cooldown(ms) => format!("Recarregando ({})", cooldown_label(ms.div_ceil(100) * 100)),
    }
}

pub fn check_use(loadout: &Loadout, slot: Slot, weapon_type: u8, levels: &Levels, now_ms: u64) -> Result<&'static Skill, Block> {
    let skill = loadout.skill(slot).ok_or(Block::Empty)?;
    if !can_equip(slot, skill) || !unlocked(skill, levels) {
        return Err(Block::Locked);
    }
    if !usable_with(skill, weapon_type) {
        return Err(Block::WrongWeapon(skill.weapon));
    }
    let ready_at = loadout.ready_ms[slot as usize];
    if !ready(ready_at, now_ms) {
        return Err(Block::Cooldown(remaining_ms(ready_at, now_ms)));
    }
    Ok(skill)
}

pub fn after_use(loadout: &Loadout, slot: Slot, skill: &Skill, now_ms: u64) -> Loadout {
    let mut next = loadout.clone();
    next.ready_ms[slot as usize] = now_ms + skill.cooldown_ms;
    next
}

#[cfg(test)]
mod tests {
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
        let used = after_use(&l, Slot::R, r, 1_000);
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
}
