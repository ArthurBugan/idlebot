use idlecore_core::combat_event::STATUS_ONLINE;
use spacetimedb::{ReducerContext, Table};
use std::collections::HashMap;

use idlecore_core::grid::TileCoord;
use idlecore_core::player_combat as combat;
use idlecore_core::defense_config as cfg;

use crate::objects::add_item;
use crate::types::{
    combat_event, mob_blast,
    capital as cap_table, defense_structure, hex_coords_of, hex_tile, mob, now_ms,
    now_secs,
    player, tile_center, tile_distance, tile_id_of, Capital, Mob, Player, CE_MOB_WIND,
    CE_PLAYER_DODGE, CE_PLAYER_HURT, CE_PLAYER_HIT,
};
use idlecore_core::combat_clock as clock;
use idlecore_core::action_combat as ac;
use idlecore_core::mastery as ms;
use crate::types::gear;

mod attack;
mod tick;
mod strikes;
mod vitals;
pub use attack::*;
pub use tick::*;
use strikes::*;
pub use vitals::*;

pub fn boss_enraged(hp: u32, full_hp: u32) -> bool {
    u64::from(hp) * 10 <= u64::from(full_hp) * 3
}

pub fn boss_slam_mult(enraged: bool) -> u32 {
    if enraged { 4 } else { 3 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeatPhase {
    Quiet,
    Wind,
    Strike,
}

pub fn beat_phase(now: u64, next_strike_at: u64) -> BeatPhase {
    if next_strike_at == 0 || now + 1 < next_strike_at {
        BeatPhase::Quiet
    } else if now + 1 == next_strike_at {
        BeatPhase::Wind
    } else {
        BeatPhase::Strike
    }
}

pub fn hp_of(p: &Player) -> u32 {
    if p.player_hp == 0 {
        max_hp_of(p)
    } else {
        p.player_hp
    }
}

pub fn max_hp_of(p: &Player) -> u32 {
    combat::player_max_hp(p.level).saturating_add(p.gear_hp)
}

pub fn is_alive(p: &Player, now: u64) -> bool {
    p.death_until <= now
}

pub fn respawn_due(death_until: u64, now: u64) -> bool {
    death_until != 0 && death_until <= now
}

pub fn pick_arc_target(
    candidates: &[(u64, i32, f32, f32)],
    dir: i32,
    range: i32,
) -> Option<u64> {
    candidates
        .iter()
        .copied()
        .filter(|(_, d, vx, vy)| {
            *d <= range && combat::heading_allows(*vx, *vy, dir)
        })
        .min_by_key(|id_general| (id_general.1, id_general.0))
        .map(|(id, _, _, _)| id)
}

pub fn pick_arc_victims(
    candidates: &[(u64, i32, f32, f32)],
    dir: i32,
    range: i32,
    ranged: bool,
) -> Vec<(u64, u32)> {
    let mut in_arc: Vec<(u64, i32, f32, f32)> = candidates
        .iter()
        .copied()
        .filter(|(_, d, vx, vy)| *d <= range && combat::heading_allows(*vx, *vy, dir))
        .collect();
    in_arc.sort_unstable_by_key(|&(id, d, _, _)| (d, id));
    if ranged {
        return in_arc
            .first()
            .map(|(id, _, _, _)| (*id, 0))
            .into_iter()
            .collect();
    }
    in_arc
        .into_iter()
        .take(3)
        .enumerate()
        .map(|(rank, (id, _, _, _))| (id, if rank == 0 { 0 } else { 1 }))
        .collect()
}

pub(crate) fn kill_or_wound(
    ctx: &ReducerContext,
    mob_row: &Mob,
    damage: u32,
    capitals: &HashMap<u64, Capital>,
    credit_fallback: Option<&str>,
) {
    let damage = if mob_row.capital_id == 0 {
        idlecore_core::affixes::taken_damage(mob_row.affixes, mob_row.hp, mob_row.max_hp.max(1), damage)
    } else {
        damage
    };
    if let Some(who) = credit_fallback {
        crate::world_boss::record_hit(ctx, mob_row.mob_id, who, damage.min(mob_row.hp));
    }
    if mob_row.hp > damage {
        let mut m = mob_row.clone();
        m.hp -= damage;
        ctx.db.mob().mob_id().update(m);
        return;
    }
    emit_player_event(
        ctx,
        crate::types::CE_MOB_FELL,
        mob_row.hex_id,
        0,
        mob_row.mob_id,
        &mob_row.kind,
        now_secs(ctx),
    );
    ctx.db.mob().mob_id().delete(mob_row.mob_id);
    let Some(kind) = cfg::mob_kind(&mob_row.kind) else { return };
    let now = now_secs(ctx);
    if idlecore_core::affixes::has(mob_row.affixes, idlecore_core::affixes::VOLATILE) {
        let base = idlecore_core::zones::mob_dmg_for_level(kind.dps.max(1), mob_row.mob_level, false);
        ctx.db.mob_blast().insert(crate::types::MobBlast {
            blast_id: 0,
            x: mob_row.position_x,
            y: mob_row.position_y,
            radius: idlecore_core::affixes::BLAST_RADIUS,
            dmg: (base as f32 * idlecore_core::affixes::BLAST_DMG_MULT).round() as u32,
            mob_level: mob_row.mob_level,
            kind: mob_row.kind.clone(),
            detonate_at_ms: clock_now(ctx) + idlecore_core::affixes::BLAST_DELAY_MS,
        });
    }

    if mob_row.capital_id == 0 {
        if let Some(credit) = credit_fallback {
            crate::loot::on_roamer_kill(ctx, mob_row, kind, credit, now);
        }
        tracing::info!("ROAMER-KILL kind={} drops={}", kind.name, kind.drop_item);
        return;
    }

    let Some(capital) = capitals.get(&mob_row.capital_id) else { return };
    if (u64::from(mob_row.mob_id) % 100) < u64::from(kind.drop_chance_pct) {
        add_item(ctx, &capital.owner, kind.drop_item, u64::from(kind.drop_qty));
    }
    crate::capital::capital_add_xp(ctx, capital, cfg::CAPITAL_XP_PER_MOB, now);
}

#[cfg(test)]
mod tests;
