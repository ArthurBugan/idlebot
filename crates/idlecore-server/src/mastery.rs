use spacetimedb::{ReducerContext, Table};

use idlecore_core::mastery as ms;

use crate::types::{weapon_mastery, WeaponMastery};

pub fn xp_of(ctx: &ReducerContext, player: &str, weapon_type: u8) -> u64 {
    ctx.db.weapon_mastery().key().find(ms::row_key(player, weapon_type)).map(|r| r.xp).unwrap_or(0)
}

pub fn level_of(ctx: &ReducerContext, player: &str, weapon_id: u8) -> u32 {
    ms::level_for(xp_of(ctx, player, ms::weapon_type(weapon_id)))
}

pub fn grant(ctx: &ReducerContext, player: &str, weapon_id: u8, xp: u64) {
    if xp == 0 {
        return;
    }
    let weapon_type = ms::weapon_type(weapon_id);
    let key = ms::row_key(player, weapon_type);
    match ctx.db.weapon_mastery().key().find(&key) {
        Some(mut row) => {
            row.xp = bumped(row.xp, xp);
            ctx.db.weapon_mastery().key().update(row);
        }
        None => {
            ctx.db.weapon_mastery().insert(WeaponMastery { key, player: player.to_string(), weapon_type, xp: bumped(0, xp) });
        }
    }
}

pub fn bumped(current: u64, gain: u64) -> u64 {
    current.saturating_add(gain).min(ms::xp_for_level(ms::MAX_LEVEL))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bumped_adds_and_caps_at_max_level() {
        assert_eq!(bumped(0, 7), 7);
        assert_eq!(bumped(ms::xp_for_level(ms::MAX_LEVEL) - 1, 7), ms::xp_for_level(ms::MAX_LEVEL));
        assert_eq!(bumped(u64::MAX, 1), ms::xp_for_level(ms::MAX_LEVEL));
    }
}
