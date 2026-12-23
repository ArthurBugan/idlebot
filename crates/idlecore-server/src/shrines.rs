use spacetimedb::{ReducerContext, Table};

use idlecore_core::housing as hs;
use idlecore_core::landmarks::Site;
use idlecore_core::shrines::{self as sh, Shrine};

use crate::economy::{find_player, spend_gold};
use crate::types::{mob, now_secs, player, site_visit, Player};

const CHASE_RANGE: f64 = 60.0;

fn is_open(ctx: &ReducerContext, address: &str, s: &Shrine) -> bool {
    match s {
        Shrine::Village(_) => true,
        Shrine::Site(site) => ctx.db.site_visit().key().find(crate::sites::visit_key(site, address)).is_some_and(|v| sh::unlocked(v.opened_at, v.cleared_at)),
    }
}

pub fn hunted(ctx: &ReducerContext, p: &Player, now: u64) -> bool {
    p.hostile_until > now
        || ctx.db.mob().iter().any(|m| {
            m.aggro_target == p.address && m.aggro_until_secs > now && (m.position_x - p.position_x).hypot(m.position_y - p.position_y) < CHASE_RANGE
        })
}

fn landing(ctx: &ReducerContext, s: &Shrine, me: &str) -> Option<(f64, f64)> {
    let taken: Vec<(f64, f64)> = crate::player::online_players(ctx).filter(|p| p.address != me).map(|p| (p.position_x, p.position_y)).collect();
    let free: Vec<(f64, f64)> = s
        .landings()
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
    let mut p = find_player(ctx, &address.to_lowercase()).ok_or("Player not found")?;
    let goal = Shrine::of_id(id).ok_or("Santuário desconhecido")?;
    let here = (p.position_x, p.position_y);
    let from = sh::near(here.0, here.1);
    let km = from.map_or(0.0, |f| sh::distance_km(f.position(), goal.position()));
    let price = sh::cost(km, p.level);
    let no = sh::refusal(
        !crate::combat::is_alive(&p, now),
        hunted(ctx, &p, now),
        from.is_some(),
        is_open(ctx, &p.address, &goal),
        from.is_some_and(|f| f.id() == goal.id()),
        p.gold,
        price,
    );
    if let Some(why) = no {
        return Err(why);
    }
    let at = landing(ctx, &goal, &p.address).ok_or("O santuário está bloqueado agora")?;
    spend_gold(ctx, &mut p, price, "shrine_travel")?;
    crate::villages::put(&mut p, at);
    p.grace_until = p.grace_until.max(now + sh::ARRIVAL_GRACE_SECS);
    let (q, r) = (p.hex_q, p.hex_r);
    ctx.db.player().address().update(p);
    crate::world::ensure_tiles_around(ctx, q, r);
    crate::world::ensure_deco_around(ctx, q, r);
    tracing::info!("SHRINE {address} -> {} {km:.1}km {price}G", goal.title());
    Ok(())
}
