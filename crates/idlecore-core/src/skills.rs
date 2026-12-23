use crate::action_combat::{self as ac, Shape, Swing, WeaponClass};
use crate::mastery::{self as ms, TYPE_AXE, TYPE_BOW, TYPE_COUNT, TYPE_FISTS, TYPE_HOE, TYPE_PICKAXE, TYPE_SHOVEL, TYPE_SICKLE, TYPE_SWORD};

mod catalog;
pub use catalog::*;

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

pub fn after_use(loadout: &Loadout, slot: Slot, skill: &Skill, now_ms: u64, cut_pct: u32) -> Loadout {
    let mut next = loadout.clone();
    next.ready_ms[slot as usize] = now_ms + crate::constellation::cut(skill.cooldown_ms, cut_pct);
    next
}

#[cfg(test)]
mod tests;
