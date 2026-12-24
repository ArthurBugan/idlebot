use spacetimedb::{rand::Rng, ReducerContext, Table};

use idlecore_core::world_boss as wb;

use crate::types::{boss_clock, boss_hit, mob, world_boss, BossClock, BossHit, Mob, Player, WorldBoss};

pub fn is_boss(ctx: &ReducerContext, mob_id: u64) -> bool {
    ctx.db.world_boss().mob_id().find(mob_id).is_some()
}

pub fn clear_hits(ctx: &ReducerContext, mob_id: u64) {
    let keys: Vec<String> = ctx.db.boss_hit().hits_by_boss().filter(mob_id).map(|h| h.key).collect();
    for k in keys {
        ctx.db.boss_hit().key().delete(k);
    }
}

pub fn record_hit(ctx: &ReducerContext, mob_id: u64, player: &str, dmg: u32) {
    if dmg == 0 || !is_boss(ctx, mob_id) && !crate::sites::is_boss(ctx, mob_id) {
        return;
    }
    let key = format!("{mob_id}|{player}");
    match ctx.db.boss_hit().key().find(&key) {
        Some(mut row) => {
            row.dmg = row.dmg.saturating_add(dmg as u64);
            ctx.db.boss_hit().key().update(row);
        }
        None => {
            ctx.db.boss_hit().insert(BossHit { key, mob_id, player: player.to_string(), dmg: dmg as u64 });
        }
    }
}

pub fn contributors(ctx: &ReducerContext, mob_id: u64) -> Vec<String> {
    let mut hits: Vec<BossHit> = ctx.db.boss_hit().hits_by_boss().filter(mob_id).collect();
    hits.sort_by_key(|h| std::cmp::Reverse(h.dmg));
    let total: u64 = hits.iter().map(|h| h.dmg).sum();
    hits.into_iter().filter(|h| wb::eligible(h.dmg, total)).map(|h| h.player).collect()
}

fn clear(ctx: &ReducerContext, mob_id: u64, killed: bool, now: u64) {
    ctx.db.world_boss().mob_id().delete(mob_id);
    clear_hits(ctx, mob_id);
    set_next(ctx, wb::next_spawn_at(now, killed));
}

fn set_next(ctx: &ReducerContext, at: u64) {
    let row = BossClock { id: 0, next_at: at };
    if ctx.db.boss_clock().id().find(0).is_some() {
        ctx.db.boss_clock().id().update(row);
    } else {
        ctx.db.boss_clock().insert(row);
    }
}

pub fn on_killed(ctx: &ReducerContext, m: &Mob, now: u64) -> Vec<String> {
    let winners = contributors(ctx, m.mob_id);
    if let Some(b) = ctx.db.world_boss().mob_id().find(m.mob_id) {
        crate::announce::boss_fell(ctx, &b.name, &winners);
    }
    clear(ctx, m.mob_id, true, now);
    tracing::info!("WORLD-BOSS-DOWN {} winners={}", m.mob_id, winners.len());
    winners
}

pub fn leaves(hp: u32, max_hp: u32, expires_at: u64, now: u64) -> bool {
    now >= expires_at && hp >= max_hp
}

pub fn tick(ctx: &ReducerContext, now: u64) {
    let live: Vec<WorldBoss> = ctx.db.world_boss().iter().collect();
    for b in &live {
        let row = ctx.db.mob().mob_id().find(b.mob_id);
        if row.is_none_or(|m| leaves(m.hp, m.max_hp, b.expires_at, now)) {
            ctx.db.mob().mob_id().delete(b.mob_id);
            clear(ctx, b.mob_id, false, now);
            tracing::info!("WORLD-BOSS-LEFT {}", b.mob_id);
        }
    }
    if !live.is_empty() {
        return;
    }
    let Some(clock) = ctx.db.boss_clock().id().find(0) else {
        set_next(ctx, now + wb::FIRST_DELAY_SECS);
        return;
    };
    if now < clock.next_at {
        return;
    }
    let online: Vec<Player> = crate::player::online_players(ctx)
        .filter(|p| crate::combat::is_alive(p, now) && !p.address.starts_with("bot-"))
        .collect();
    if online.is_empty() {
        set_next(ctx, now + 60);
        return;
    }
    let mut rng = ctx.rng();
    let anchor = &online[rng.gen_range(0..online.len())];
    for _ in 0..12 {
        let (dx, dy) = wb::spawn_offset(rng.gen_range(0.0..std::f64::consts::TAU), rng.gen_range(0.0..1.0));
        let at = (anchor.position_x + dx, anchor.position_y + dy);
        if !idlecore_core::earth::is_land_global(at.0, at.1) {
            continue;
        }
        let (q, r) = idlecore_core::grid::global_to_tile(at.0, at.1);
        if idlecore_core::zones::zone_level(q, r) <= idlecore_core::zones::STARTER_MAX_LEVEL {
            continue;
        }
        let biome = idlecore_core::earth::biome_at_tile(q, r);
        let level = wb::boss_level(idlecore_core::zones::zone_level(q, r));
        let affixes = idlecore_core::affixes::roll(30, |n| rng.gen_range(0..n)) & !idlecore_core::affixes::SUMMONER;
        let Some(row) = crate::roam::spawn_one(ctx, wb::KIND, at, level, true, affixes, 0, now) else { return };
        let mut m = row.clone();
        m.max_hp = wb::boss_hp(row.max_hp);
        m.hp = m.max_hp;
        m.pack_id = m.mob_id;
        ctx.db.mob().mob_id().update(m);
        ctx.db.world_boss().insert(WorldBoss {
            mob_id: row.mob_id,
            name: wb::boss_name(biome),
            level,
            x: at.0,
            y: at.1,
            spawned_at: now,
            expires_at: now + wb::LIFETIME_SECS,
        });
        tracing::info!("WORLD-BOSS-SPAWN {} lvl {level} near {}", row.mob_id, anchor.address);
        return;
    }
    set_next(ctx, now + 60);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_boss_stays_while_the_fight_goes_on() {
        assert!(!leaves(100, 100, 50, 49));
        assert!(leaves(100, 100, 50, 50));
        assert!(!leaves(99, 100, 50, 5_000));
    }
}
