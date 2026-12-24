use idlecore_core::ledger as lg;
use spacetimedb::{ReducerContext, Table};

use crate::types::{gain_log, now_secs, transaction, GainLog};

pub fn note(ctx: &ReducerContext, player: &str, what: &str, why: &str, change: i64, left: u64) {
    if change == 0 || player.starts_with('@') || !crate::quests::takes_part(player) {
        return;
    }
    let now = now_secs(ctx);
    let key = lg::key(player, what, why, now);
    let old = ctx.db.gain_log().key().find(&key);
    let sum = old.as_ref().map_or_else(lg::Sum::default, |o| lg::Sum { gained: o.gained, lost: o.lost, times: o.times }).add(change);
    let row = GainLog { key, player: player.to_string(), at: lg::hour(now), what: what.to_string(), why: why.to_string(), gained: sum.gained, lost: sum.lost, times: sum.times, left };
    if old.is_some() {
        ctx.db.gain_log().key().update(row);
    } else {
        ctx.db.gain_log().insert(row);
    }
}

pub fn gear(ctx: &ReducerContext, owner: &str, name: &str, change: i64) {
    note(ctx, owner, lg::GEAR, name, change, 0);
}

pub fn prune(ctx: &ReducerContext) {
    let old: Vec<String> = ctx.db.gain_log().gains_by_time().filter(..lg::oldest_kept(now_secs(ctx))).take(lg::PRUNE_ROWS).map(|g| g.key).collect();
    for key in old {
        ctx.db.gain_log().key().delete(key);
    }
}

pub fn prune_transactions(ctx: &ReducerContext) -> usize {
    let now = now_secs(ctx);
    let old: Vec<u64> = ctx.db.transaction().iter().filter(|t| lg::too_old(t.timestamp, now)).map(|t| t.tx_id).take(lg::PRUNE_ROWS).collect();
    for id in &old {
        ctx.db.transaction().tx_id().delete(id);
    }
    old.len()
}
