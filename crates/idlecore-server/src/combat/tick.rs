use super::*;

pub fn tick(ctx: &ReducerContext) {
    let now = now_secs(ctx);
    crate::roam::spawner_pass(ctx, now);
    player_pass(ctx, now);
    crate::presence::tick(ctx, now);
    crate::party::expire_invites(ctx, now);
    crate::world_boss::tick(ctx, now);
    crate::sites::tick(ctx, now);
    crate::shrines::tick(ctx, now);
    crate::scroll_market::expire(ctx, now);
    crate::corruption::tick(ctx, now);
    crate::depths::tick(ctx, now);
    crate::region_events::tick(ctx, now);
}

pub(super) fn blast_pass(ctx: &ReducerContext, now_ms: u64) {
    use crate::types::mob_blast;
    let due: Vec<crate::types::MobBlast> = ctx.db.mob_blast().iter().filter(|b| b.detonate_at_ms <= now_ms).collect();
    if due.is_empty() {
        return;
    }
    let mut online: Vec<Player> = crate::player::online_players(ctx).collect();
    for b in due {
        ctx.db.mob_blast().blast_id().delete(b.blast_id);
        let hit: Vec<usize> = (0..online.len())
            .filter(|&i| {
                let p = &online[i];
                is_alive(p, now_ms / 1000)
                    && p.grace_until <= now_ms / 1000
                    && (p.position_x - b.x).hypot(p.position_y - b.y) <= b.radius as f64 + ac::PLAYER_RADIUS as f64
                    && crate::housing::clear_shot(ctx, (b.x, b.y), (p.position_x, p.position_y))
            })
            .collect();
        for i in hit {
            let shove_from = (b.owner_mob != 0).then_some((b.x, b.y));
            crate::roam::hurt_player(ctx, &online[i], crate::roam::Blow { dmg: b.dmg, source: &b.kind, mob_id: 0, level: b.mob_level, affixes: 0, shove_from, rival: None }, now_ms);
            if let Some(fresh) = ctx.db.player().address().find(&online[i].address) {
                online[i] = fresh;
            }
        }
    }
}

pub fn combat_tick(ctx: &ReducerContext) {
    let now = clock_now(ctx);
    blast_pass(ctx, now);
    crate::hunt::tick_ms(ctx, now);
    crate::loot::pickup_pass(ctx, now);
    crate::bots::tick(ctx, now);
}

pub(super) fn clock_now(ctx: &ReducerContext) -> u64 {
    now_ms(ctx) / clock::COMBAT_TICK_MS * clock::COMBAT_TICK_MS
}
