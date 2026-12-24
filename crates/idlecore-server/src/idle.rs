use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};

use idlecore_core::idle_config as ic;

use crate::economy::{add_gold, add_xp, find_player};
use crate::types::{idle_gain, now_secs, IdleGain, Player};

fn fresh(p: &Player) -> IdleGain {
    IdleGain { player: p.address.clone(), pending_xp: 0, pending_gold: 0, last_calculated_at: p.last_seen, claimed_at: None, away_secs: 0, cut_pct: 0 }
}

fn save(ctx: &ReducerContext, row: IdleGain) {
    if ctx.db.idle_gain().player().find(&row.player).is_some() {
        ctx.db.idle_gain().player().update(row);
    } else {
        ctx.db.idle_gain().insert(row);
    }
}

pub fn grown(mut row: IdleGain, p: &Player, now: u64) -> IdleGain {
    let raw = ic::accrued_since(p.last_seen, row.last_calculated_at, now);
    let pct = p.saving_cut_pct(now);
    row.pending_xp = row.pending_xp.saturating_add(ic::after_cut(raw.xp, pct));
    row.pending_gold = row.pending_gold.saturating_add(ic::after_cut(raw.gold, pct));
    if raw.xp > 0 || raw.gold > 0 {
        row.cut_pct = row.cut_pct.max(pct);
    }
    row.last_calculated_at = now;
    row
}

pub fn returned(row: IdleGain, p: &Player, now: u64) -> IdleGain {
    let mut row = grown(row, p, now);
    row.away_secs = row.away_secs.saturating_add(now.saturating_sub(p.last_seen));
    row
}

fn row_of(ctx: &ReducerContext, p: &Player) -> IdleGain {
    ctx.db.idle_gain().player().find(&p.address).unwrap_or_else(|| fresh(p))
}

pub fn accrue(ctx: &ReducerContext, address: &str) {
    let Some(p) = find_player(ctx, &address.to_lowercase()) else { return };
    save(ctx, grown(row_of(ctx, &p), &p, now_secs(ctx)));
}

pub fn settle(ctx: &ReducerContext, before: &Player, now: u64) {
    if before.address.starts_with("bot-") || !ic::settles_at_login(now.saturating_sub(before.last_seen)) {
        return;
    }
    let row = returned(row_of(ctx, before), before, now);
    tracing::info!("IDLE-GAIN: {} back after {}s, pending {} XP {} G", row.player, row.away_secs, row.pending_xp, row.pending_gold);
    save(ctx, row);
}

pub fn claim(ctx: &ReducerContext, address: &str) -> Result<(u64, u64), String> {
    let mut p = find_player(ctx, &address.to_lowercase()).ok_or(nt::NO_PLAYER)?;
    let row = ctx.db.idle_gain().player().find(&p.address).ok_or(nt::NO_GAINS)?;
    let (xp, gold) = (row.pending_xp, row.pending_gold);
    if xp == 0 && gold == 0 {
        return Err(nt::NO_GAINS.wire());
    }
    save(ctx, IdleGain { pending_xp: 0, pending_gold: 0, away_secs: 0, cut_pct: 0, claimed_at: Some(now_secs(ctx)), ..row });
    add_gold(ctx, &mut p, gold, "idle_gain");
    add_xp(ctx, &mut p, xp, "idle_gain");
    Ok((xp, gold))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: u64 = 1_000_000;

    fn away(blocked_until: u64, last_spend: u64) -> Player {
        let mut p = crate::player::resolve_login(None, "ana", "id", LEFT).unwrap().player;
        p.idle_gains_blocked_until = blocked_until;
        p.last_spend = last_spend;
        p
    }

    #[test]
    fn an_old_block_no_longer_stops_the_gain() {
        let p = away(u64::MAX, LEFT);
        let row = returned(fresh(&p), &p, LEFT + 7_200);
        assert_eq!((row.pending_xp, row.pending_gold, row.away_secs, row.cut_pct), (60, 30, 7_200, 0));
    }

    #[test]
    fn the_job_and_the_login_never_pay_the_same_hours_twice() {
        let p = away(0, LEFT);
        let mut row = fresh(&p);
        for t in (300..13 * 3_600).step_by(300) {
            row = grown(row, &p, LEFT + t);
        }
        let row = returned(row, &p, LEFT + 13 * 3_600);
        assert_eq!((row.pending_xp, row.pending_gold), (150, 75));
    }

    #[test]
    fn the_cut_is_applied_and_remembered_until_the_claim() {
        let p = away(0, LEFT - 10 * 86_400);
        let row = returned(fresh(&p), &p, LEFT + 7_200);
        assert_eq!((row.pending_xp, row.pending_gold, row.cut_pct), (54, 27, 10));
        let mut spent = p.clone();
        (spent.last_seen, spent.last_spend) = (LEFT + 9_000, LEFT + 9_000);
        let again = returned(row, &spent, LEFT + 9_000 + 3_600);
        assert_eq!((again.pending_xp, again.cut_pct, again.away_secs), (114, 10, 10_800));
    }
}
