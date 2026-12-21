use super::*;

pub(super) const SLOT_CENTER_X: i32 = -1;
pub(super) const SLOT_CENTER_Y: i32 = -1;

pub(crate) fn emit_tower_event(
    ctx: &ReducerContext,
    tower: &crate::types::DefenseStructure,
    target_hex_id: u64,
    now: u64,
    shot_dmg: u32,
) {
    let wave_id = ctx
        .db
        .raid_wave()
        .wave_by_capital()
        .filter(tower.capital_id)
        .find(|w| w.ended_at.is_none())
        .map(|w| w.wave_id)
        .unwrap_or(0);
    ctx.db.combat_event().insert(crate::types::CombatEvent {
        event_id: 0,
        capital_id: tower.capital_id,
        wave_id,
        tick_at: now,
        kind: CE_SHOT.to_string(),
        attacker_mob: 0,
        target_hex_id,
        target_slot_x: SLOT_CENTER_X,
        target_slot_y: SLOT_CENTER_Y,
        detail: format!("tower|{shot_dmg}"),
    });
}

pub(super) fn attack_kind_tag(kind: &cfg::MobKind, target_is_wall: bool) -> &'static str {
    let _ = target_is_wall;
    if kind.splash {
        CE_BOMB
    } else if kind.range_hexes > 1 {
        CE_SHOT
    } else {
        CE_MELEE
    }
}

pub(super) fn emit_event(
    ctx: &ReducerContext,
    capital_id: u64,
    wave_id: u64,
    now: u64,
    kind: &str,
    attacker_mob: u64,
    target_hex_id: u64,
    target_slot: (i32, i32),
    detail: &str,
) {
    ctx.db.combat_event().insert(crate::types::CombatEvent {
        event_id: 0,
        capital_id,
        wave_id,
        tick_at: now,
        kind: kind.to_string(),
        attacker_mob,
        target_hex_id,
        target_slot_x: target_slot.0,
        target_slot_y: target_slot.1,
        detail: detail.to_string(),
    });
}
