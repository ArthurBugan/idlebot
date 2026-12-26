use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};

use idlecore_core::crafting::RETURN_SCROLL;
use idlecore_core::crossing as cx;
use idlecore_core::folk::{self, Folk};
use idlecore_core::housing as hs;
use idlecore_core::landmarks::{self as lm, Site};
use idlecore_core::shrines::{self as sh, Shrine};
use idlecore_core::villages::{self as vl, Village};

use crate::economy::{add_xp, find_player, spend_gold};
use crate::objects::{count_item, remove_item};
use crate::types::{mob, now_secs, player, player_home, respawn_point, site_visit, tile_center, travel_glow, village_log, Player, TravelGlow, VillageLog};

const CHASE_RANGE: f64 = 60.0;
const GLOW_SECS: u64 = 6;

fn traces(ctx: &ReducerContext, p: &Player) -> Vec<(f64, f64)> {
    let bed = ctx.db.player_home().player().find(&p.address).filter(|h| h.bound).map(|h| hs::slot_center_global(h.slot_x, h.slot_y));
    let wake = ctx.db.respawn_point().player().find(&p.address).map(|r| tile_center(r.hex_q, r.hex_r));
    let sites = ctx.db.site_visit().visits_by_player().filter(&p.address).filter(|v| v.kind != idlecore_core::falls::KIND);
    let sites = sites.filter_map(|v| lm::site_in((v.cell_x, v.cell_y))).map(|s| s.center());
    let here = (p.position_x, p.position_y);
    [Some(here), bed, wake].into_iter().flatten().chain(sites).filter(|at| !idlecore_core::depths::inside(at.0, at.1)).collect()
}

pub fn first_log(p: &Player, now: u64) -> VillageLog {
    let start = sh::next_village(&[], (p.position_x, p.position_y)).map_or(sh::FIRST_VILLAGE, |v| v.id);
    VillageLog { player: p.address.clone(), open: vec![start], last: start, sailing_to: cx::NOWHERE, updated_at: now }
}

pub fn old_log(p: &Player, traces: &[(f64, f64)], now: u64) -> VillageLog {
    let last = traces.first().and_then(|at| sh::next_village(&[], *at)).map_or(sh::FIRST_VILLAGE, |v| v.id);
    VillageLog { open: sh::villages_known_from(traces), last, ..first_log(p, now) }
}

pub fn start_log(ctx: &ReducerContext, p: &Player, now: u64) {
    if ctx.db.village_log().player().find(&p.address).is_none() {
        ctx.db.village_log().insert(first_log(p, now));
    }
}

fn log_of(ctx: &ReducerContext, p: &Player) -> VillageLog {
    ctx.db.village_log().player().find(&p.address).unwrap_or_else(|| ctx.db.village_log().insert(old_log(p, &traces(ctx, p), now_secs(ctx))))
}

pub fn ensure_log(ctx: &ReducerContext, address: &str) {
    if let Some(p) = find_player(ctx, address).filter(|p| crate::quests::takes_part(&p.address)) {
        log_of(ctx, &p);
    }
}

pub fn arrived(log: &VillageLog, v: &Village, now: u64) -> Option<VillageLog> {
    let known = sh::village_open(&log.open, v.id);
    if known && log.last == v.id {
        return None;
    }
    let mut next = VillageLog { last: v.id, updated_at: now, ..log.clone() };
    if !known {
        next.open.push(v.id);
        next.open.sort_unstable();
    }
    if next.sailing_to == v.id {
        next.sailing_to = cx::NOWHERE;
    }
    Some(next)
}

pub fn tick(ctx: &ReducerContext, now: u64) {
    let old: Vec<u64> = ctx.db.travel_glow().iter().filter(|g| g.until <= now).map(|g| g.glow_id).collect();
    for id in old {
        ctx.db.travel_glow().glow_id().delete(id);
    }
    let people: Vec<Player> = crate::player::online_players(ctx).filter(|p| crate::quests::takes_part(&p.address) && crate::combat::is_alive(p, now)).collect();
    for mut p in people {
        let Some(v) = vl::here(p.position_x, p.position_y) else { continue };
        let log = log_of(ctx, &p);
        let Some(next) = arrived(&log, v, now) else { continue };
        let first = next.open.len() > log.open.len();
        ctx.db.village_log().player().update(next);
        if first {
            let xp = lm::discovery_xp(p.level);
            add_xp(ctx, &mut p, xp, "discover");
            spacetimedb::log::info!("VILLAGE-OPEN {} {}", p.address, v.name);
        }
    }
}

fn glow(ctx: &ReducerContext, at: (f64, f64), now: u64) {
    ctx.db.travel_glow().insert(TravelGlow { glow_id: 0, x: at.0, y: at.1, until: now + GLOW_SECS });
}

fn jump(ctx: &ReducerContext, mut p: Player, at: (f64, f64), now: u64) {
    glow(ctx, (p.position_x, p.position_y), now);
    glow(ctx, at, now);
    crate::villages::put(&mut p, at);
    p.grace_until = p.grace_until.max(now + sh::ARRIVAL_GRACE_SECS);
    let (q, r) = (p.hex_q, p.hex_r);
    ctx.db.player().address().update(p);
    crate::world::ensure_tiles_around(ctx, q, r);
    crate::world::ensure_deco_around(ctx, q, r);
}

pub fn sail(ctx: &ReducerContext, address: &str) -> Result<(), String> {
    let now = now_secs(ctx);
    let p = find_player(ctx, address).ok_or(nt::NO_PLAYER)?;
    let mut log = log_of(ctx, &p);
    let here = (p.position_x, p.position_y);
    let goal = cx::quest(&log.open, log.sailing_to, here).map(|g| g.0);
    let paid = goal.is_some_and(|v| v.id == log.sailing_to);
    let ropes = count_item(ctx, &p.address, cx::FARE_ITEM);
    if let Some(why) = cx::refusal(!crate::combat::is_alive(&p, now), hunted(ctx, &p, now), folk::within(here.0, here.1, Folk::Fisher), goal, paid, ropes) {
        return Err(why);
    }
    let v = goal.ok_or(nt::CONHECE_TODAS_VILAS)?;
    let at = landing(ctx, cx::shore(v), &p.address).ok_or(nt::NO_BARCO_CONSEGUE_SAIR)?;
    if !paid && !remove_item(ctx, &p.address, cx::FARE_ITEM, cx::FARE) {
        return Err(nt::NO_TEM_QUANTIDADE.wire());
    }
    log.sailing_to = v.id;
    log.updated_at = now;
    ctx.db.village_log().player().update(log);
    spacetimedb::log::info!("SAIL {address} -> {}", v.name);
    jump(ctx, p, at, now);
    Ok(())
}

pub fn read_return(ctx: &ReducerContext, address: &str) -> Result<(), String> {
    let now = now_secs(ctx);
    let p = find_player(ctx, address).ok_or(nt::NO_PLAYER)?;
    let v = vl::get(log_of(ctx, &p).last).ok_or(nt::NO_VISITOU_NENHUMA)?;
    let no = sh::scroll_refusal(
        !crate::combat::is_alive(&p, now),
        crate::depths::diving(ctx, &p.address).is_some(),
        hunted(ctx, &p, now),
        v,
        vl::here(p.position_x, p.position_y) == Some(v),
        count_item(ctx, &p.address, RETURN_SCROLL),
    );
    if let Some(why) = no {
        return Err(why);
    }
    let at = landing(ctx, Shrine::Village(v).landings(), &p.address).ok_or(nt::VILA_CHEIA_AGORA)?;
    if !remove_item(ctx, &p.address, RETURN_SCROLL, 1) {
        return Err(nt::NO_TEM_PERGAMINHO_B.wire());
    }
    spacetimedb::log::info!("RETURN {address} -> {}", v.name);
    jump(ctx, p, at, now);
    Ok(())
}

fn is_open(ctx: &ReducerContext, p: &Player, s: &Shrine) -> bool {
    match s {
        Shrine::Village(v) => sh::village_open(&log_of(ctx, p).open, v.id),
        Shrine::Site(site) => ctx.db.site_visit().key().find(crate::sites::visit_key(site, &p.address)).is_some_and(|v| sh::unlocked(v.opened_at, v.cleared_at)),
    }
}

pub fn hunted(ctx: &ReducerContext, p: &Player, now: u64) -> bool {
    p.hostile_until > now
        || ctx.db.mob().iter().any(|m| {
            m.aggro_target == p.address && m.aggro_until_secs > now && (m.position_x - p.position_x).hypot(m.position_y - p.position_y) < CHASE_RANGE
        })
}

fn landing(ctx: &ReducerContext, slots: Vec<(i32, i32)>, me: &str) -> Option<(f64, f64)> {
    let taken: Vec<(f64, f64)> = crate::player::online_players(ctx).filter(|p| p.address != me).map(|p| (p.position_x, p.position_y)).collect();
    let free: Vec<(f64, f64)> = slots
        .into_iter()
        .filter(|c| crate::housing::solid_at(ctx, c.0, c.1).is_none_or(|p| !p.blocks_player()))
        .map(|c| hs::slot_center_global(c.0, c.1))
        .filter(|c| idlecore_core::earth::is_land_global(c.0, c.1))
        .collect();
    free.iter().find(|c| taken.iter().all(|t| (t.0 - c.0).hypot(t.1 - c.1) > 2.5)).or(free.first()).copied()
}

pub fn mark_cleared(ctx: &ReducerContext, site: &Site, now: u64) {
    let c = site.center();
    let near: Vec<String> = crate::player::online_players(ctx)
        .filter(|p| (p.position_x - c.0).hypot(p.position_y - c.1) <= idlecore_core::landmarks::GUARD_RANGE)
        .map(|p| p.address)
        .collect();
    for who in near {
        if let Some(mut v) = ctx.db.site_visit().key().find(crate::sites::visit_key(site, &who)).filter(|v| v.cleared_at == 0) {
            v.cleared_at = now;
            ctx.db.site_visit().key().update(v);
        }
    }
}

pub fn travel(ctx: &ReducerContext, address: &str, id: u64) -> Result<(), String> {
    let now = now_secs(ctx);
    let mut p = find_player(ctx, &address.to_lowercase()).ok_or(nt::NO_PLAYER)?;
    let goal = Shrine::of_id(id).ok_or(nt::SANTUARIO_DESCONHECIDO)?;
    let here = (p.position_x, p.position_y);
    let from = sh::near(here.0, here.1);
    let km = from.map_or(0.0, |f| sh::distance_km(f.position(), goal.position()));
    let price = sh::cost(km, p.level);
    let no = sh::refusal(
        !crate::combat::is_alive(&p, now),
        hunted(ctx, &p, now),
        from.is_some(),
        (!is_open(ctx, &p, &goal)).then(|| goal.locked_text()),
        from.is_some_and(|f| f.id() == goal.id()),
        p.gold,
        price,
    );
    if let Some(why) = no {
        return Err(why);
    }
    let at = landing(ctx, goal.landings(), &p.address).ok_or(nt::SANTUARIO_BLOQUEADO)?;
    spend_gold(ctx, &mut p, price, "shrine_travel")?;
    jump(ctx, p, at, now);
    spacetimedb::log::info!("SHRINE {address} -> {} {km:.1}km {price}G", goal.title());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(village: usize) -> Player {
        let mut p = crate::player::resolve_login(None, "ana", "id", 100).unwrap().player;
        crate::villages::put(&mut p, vl::VILLAGES[village].center());
        p
    }

    #[test]
    fn a_newcomer_knows_only_the_village_where_life_began() {
        let log = first_log(&person(3), 100);
        assert_eq!((log.open, log.last, log.sailing_to), (vec![3], 3, cx::NOWHERE));
    }

    #[test]
    fn an_old_player_keeps_the_start_the_home_and_where_they_stand() {
        let p = person(2);
        let log = old_log(&p, &[vl::VILLAGES[2].center(), vl::VILLAGES[4].center()], 100);
        assert_eq!((log.open, log.last), (vec![0, 2, 4], 2));
        assert_eq!(old_log(&p, &[], 100).open, vec![0]);
    }

    #[test]
    fn walking_in_opens_the_village_once_and_ends_the_crossing() {
        let mut log = first_log(&person(0), 100);
        log.sailing_to = 1;
        assert!(arrived(&log, &vl::VILLAGES[0], 200).is_none());
        let there = arrived(&log, &vl::VILLAGES[1], 200).unwrap();
        assert_eq!((there.open.clone(), there.last, there.sailing_to), (vec![0, 1], 1, cx::NOWHERE));
        assert!(arrived(&there, &vl::VILLAGES[1], 300).is_none());
        let back = arrived(&there, &vl::VILLAGES[0], 300).unwrap();
        assert_eq!((back.open.len(), back.last), (2, 0));
    }
}
