use idlecore_core::dig as dg;
use idlecore_core::housing::slot_center_global;
use idlecore_core::player_combat::WeaponAnim;
use spacetimedb::{ReducerContext, Table};

use crate::objects::add_item;
use crate::types::{dig_log, now_secs, DigLog};

pub fn dig(ctx: &ReducerContext, address: &str) -> Result<(), String> {
    let now = now_secs(ctx);
    let mut p = crate::economy::find_player(ctx, address).ok_or("Player not found")?;
    if !crate::combat::is_alive(&p, now) {
        return Err("Você está caído".to_string());
    }
    let tier = crate::objects::tool_tier(ctx, &p.address, WeaponAnim::Shovel).ok_or("Precisa de uma pá para cavar aqui")?;
    let epoch = dg::epoch(now);
    let here = (p.position_x, p.position_y);
    let (sx, sy) = idlecore_core::housing::slot_at_global(here.0, here.1);
    let spot = dg::spots_around(sx, sy, epoch)
        .map(|s| (gap(here, slot_center_global(s.slot.0, s.slot.1)), s))
        .filter(|(d, s)| *d <= dg::REACH && !already_dug(ctx, &p.address, s.cell, epoch))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, s)| s)
        .ok_or("Não há nada para cavar aqui")?;
    let old: Vec<String> = ctx.db.dig_log().digs_by_player().filter(&p.address).filter(|d| d.epoch != epoch).map(|d| d.key).collect();
    for key in old {
        ctx.db.dig_log().key().delete(key);
    }
    ctx.db.dig_log().insert(DigLog { key: dg::key(&p.address, spot.cell), player: p.address.clone(), cell_x: spot.cell.0, cell_y: spot.cell.1, epoch });
    let (q, r) = idlecore_core::slots::slot_tile(spot.slot.0, spot.slot.1);
    let level = idlecore_core::zones::zone_level(q, r);
    let relic = idlecore_core::earth::biome_at_tile(q, r).and_then(idlecore_core::landmarks::region_of).map(|g| g.relic);
    let find = dg::loot(level, relic, tier, || ctx.random::<u64>() >> 8);
    for (item, n) in &find.items {
        add_item(ctx, &p.address, item, u64::from(*n));
    }
    crate::economy::add_gold(ctx, &mut p, find.gold, "dig");
    crate::economy::add_xp(ctx, &mut p, 5 + u64::from(level) / 2, "dig");
    Ok(())
}

fn gap(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn already_dug(ctx: &ReducerContext, who: &str, cell: (i32, i32), epoch: u64) -> bool {
    ctx.db.dig_log().key().find(dg::key(who, cell)).is_some_and(|d| d.epoch == epoch)
}
