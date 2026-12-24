use spacetimedb::{rand::Rng, ReducerContext, Table};

use idlecore_core::action_combat::{self as ac, dist};
use idlecore_core::region_events::{self as ev, Kind};
use idlecore_core::{earth, grid::global_to_tile, zones};

use crate::economy::{add_gold, add_xp, find_player};
use crate::types::{event_clock, event_deed, mob, region_event, EventClock, EventDeed, Mob, Player, RegionEvent};

const OPEN_LAND_TRIES: usize = 14;

fn set_next(ctx: &ReducerContext, at: u64) {
    let row = EventClock { id: 0, next_at: at };
    if ctx.db.event_clock().id().find(0).is_some() {
        ctx.db.event_clock().id().update(row);
    } else {
        ctx.db.event_clock().insert(row);
    }
}

fn present(ctx: &ReducerContext, at: (f64, f64), now: u64) -> Vec<Player> {
    crate::player::online_players(ctx).filter(|p| crate::combat::is_alive(p, now) && dist(at, (p.position_x, p.position_y)) <= ev::NEAR).collect()
}

pub fn tick(ctx: &ReducerContext, now: u64) {
    let live: Vec<RegionEvent> = ctx.db.region_event().iter().collect();
    if !live.is_empty() {
        for e in live {
            if now >= e.ends_at {
                close(ctx, &e);
                set_next(ctx, ev::next_at(now));
            } else {
                refill(ctx, &e, now);
            }
        }
        return;
    }
    match ctx.db.event_clock().id().find(0) {
        None => set_next(ctx, now + ev::FIRST_DELAY_SECS),
        Some(c) if now >= c.next_at => {
            if !open(ctx, now) {
                set_next(ctx, now + 60);
            }
        }
        _ => {}
    }
}

fn open(ctx: &ReducerContext, now: u64) -> bool {
    let online: Vec<Player> = crate::player::online_players(ctx)
        .filter(|p| crate::combat::is_alive(p, now) && crate::quests::takes_part(&p.address) && !idlecore_core::depths::inside(p.position_x, p.position_y))
        .collect();
    if online.is_empty() {
        return false;
    }
    let mut rng = ctx.rng();
    let anchor = &online[rng.gen_range(0..online.len())];
    for _ in 0..OPEN_LAND_TRIES {
        let (a, d): (f64, f64) = (rng.gen_range(0.0..std::f64::consts::TAU), rng.gen_range(ev::MIN_DIST..ev::MAX_DIST));
        let at = (anchor.position_x + a.cos() * d, anchor.position_y + a.sin() * d);
        if !earth::is_land_global(at.0, at.1) || crate::housing::built_near(ctx, at) || idlecore_core::villages::safe(at.0, at.1) {
            continue;
        }
        let (q, r) = global_to_tile(at.0, at.1);
        let Some(biome) = earth::biome_at_tile(q, r) else { continue };
        let kind = Kind::ALL[rng.gen_range(0..Kind::ALL.len())];
        let mob = if kind == Kind::Golden { ac::GOLDEN_SLIME } else { ev::horde_kind(biome, rng.gen_range(0..64)) };
        let people = present(ctx, at, now).len();
        let row = ctx.db.region_event().insert(RegionEvent {
            event_id: 0,
            kind: kind as u8,
            mob: mob.to_string(),
            title: kind.title(mob, zones::zone_name(biome)),
            level: zones::zone_level(q, r),
            x: at.0,
            y: at.1,
            need: kind.need(people),
            done: 0,
            ends_at: now + ev::LIFETIME_SECS,
        });
        tracing::info!("EVENT-OPEN {} {} lvl {}", row.event_id, row.title, row.level);
        refill(ctx, &row, now);
        return true;
    }
    false
}

pub fn missing(alive: usize, at_once: usize, need: u32, done: u32) -> usize {
    at_once.min(need.saturating_sub(done) as usize).saturating_sub(alive)
}

fn refill(ctx: &ReducerContext, e: &RegionEvent, now: u64) {
    let here = present(ctx, (e.x, e.y), now);
    if here.is_empty() {
        return;
    }
    let kind = Kind::from_u8(e.kind);
    let pack = ev::pack(e.event_id);
    let alive = ctx.db.mob().iter().filter(|m| m.pack_id == pack).count();
    let mut rng = ctx.rng();
    for _ in 0..missing(alive, kind.at_once(here.len()), e.need, e.done) {
        let (a, d): (f64, f64) = (rng.gen_range(0.0..std::f64::consts::TAU), rng.gen_range(6.0..ev::RADIUS));
        let at = (e.x + a.cos() * d, e.y + a.sin() * d);
        if !earth::is_land_global(at.0, at.1) || here.iter().any(|p| dist(at, (p.position_x, p.position_y)) < 9.0) {
            continue;
        }
        let affixes = if kind.elite() { idlecore_core::affixes::roll(e.level, |n| rng.gen_range(0..n)) } else { 0 };
        crate::roam::spawn_one(ctx, &e.mob, at, e.level, kind.elite(), affixes, pack, now);
    }
}

fn close(ctx: &ReducerContext, e: &RegionEvent) {
    let pack = ev::pack(e.event_id);
    let left: Vec<u64> = ctx.db.mob().iter().filter(|m| m.pack_id == pack).map(|m| m.mob_id).collect();
    for id in left {
        ctx.db.mob().mob_id().delete(id);
    }
    let deeds: Vec<String> = ctx.db.event_deed().deeds_by_event().filter(e.event_id).map(|d| d.key).collect();
    for key in deeds {
        ctx.db.event_deed().key().delete(key);
    }
    ctx.db.region_event().event_id().delete(e.event_id);
}

pub fn owns(ctx: &ReducerContext, pack: u64) -> bool {
    ctx.db.region_event().iter().any(|e| ev::pack(e.event_id) == pack)
}

pub fn on_kill(ctx: &ReducerContext, m: &Mob, helpers: &[String], now: u64) {
    let Some(mut e) = ctx.db.region_event().iter().find(|e| ev::pack(e.event_id) == m.pack_id) else { return };
    for who in helpers.iter().filter(|w| crate::quests::takes_part(w)) {
        let key = format!("{}|{who}", e.event_id);
        match ctx.db.event_deed().key().find(&key) {
            Some(mut d) => {
                d.deeds += 1;
                ctx.db.event_deed().key().update(d);
            }
            None => {
                ctx.db.event_deed().insert(EventDeed { key, event_id: e.event_id, player: who.clone(), deeds: 1 });
            }
        }
    }
    e.done += 1;
    if e.done < e.need {
        ctx.db.region_event().event_id().update(e);
        return;
    }
    let deeds: Vec<EventDeed> = ctx.db.event_deed().deeds_by_event().filter(e.event_id).collect();
    for d in deeds {
        let Some(prize) = ev::prize(e.level, d.deeds) else { continue };
        let Some(mut p) = find_player(ctx, &d.player) else { continue };
        let grade = idlecore_core::upgrade::drop_grade(e.level.max(1));
        add_gold(ctx, &mut p, prize.gold, "region_event");
        add_xp(ctx, &mut p, prize.xp, "region_event");
        crate::objects::add_item(ctx, &d.player, &grade.item(), u64::from(prize.stones));
        crate::letters::send(ctx, &d.player, format!("{} vencido! Você derrotou {} e ganhou {} de ouro, {} XP e {} × Aprimoramento Arcano", e.title, d.deeds, prize.gold, prize.xp, prize.stones));
    }
    tracing::info!("EVENT-WON {}", e.event_id);
    close(ctx, &e);
    set_next(ctx, ev::next_at(now));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_field_is_refilled_only_up_to_what_is_still_needed() {
        assert_eq!(missing(0, 7, 20, 0), 7);
        assert_eq!(missing(3, 7, 20, 0), 4);
        assert_eq!(missing(0, 7, 20, 18), 2);
        assert_eq!(missing(5, 7, 20, 18), 0);
        assert_eq!(missing(0, 7, 20, 25), 0);
    }
}
