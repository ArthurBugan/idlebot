use spacetimedb::{ReducerContext, Table};

use idlecore_core::corruption as co;
use idlecore_core::crafting::Station;
use idlecore_core::villages::{self as vl, Village};
use idlecore_core::works::{self as wk, Work};

use crate::economy::{add_xp, find_player, spend_gold};
use crate::objects::{count_item, remove_item};
use crate::types::{blessing, now_secs, village_work, work_donor, Player, VillageWork, WorkDonor};

fn row(ctx: &ReducerContext, village: u8, work: Work) -> Option<VillageWork> {
    ctx.db.village_work().key().find(wk::key(village, work))
}

pub fn stage(ctx: &ReducerContext, village: u8, work: Work) -> u8 {
    row(ctx, village, work).map_or(0, |r| r.stage)
}

pub fn market_fee_pct(ctx: &ReducerContext) -> u64 {
    let best = vl::VILLAGES.iter().map(|v| stage(ctx, v.id, Work::Market)).max().unwrap_or(0);
    wk::market_fee_pct(best)
}

pub fn growth_secs(ctx: &ReducerContext, q: i32, r: i32, secs: u64) -> u64 {
    let best = vl::VILLAGES.iter().filter(|v| v.tile_gap(q, r) <= wk::GREENHOUSE_TILES).map(|v| stage(ctx, v.id, Work::Greenhouse)).max().unwrap_or(0);
    idlecore_core::constellation::cut(secs, wk::growth_cut_pct(best)).max(1)
}

pub fn wall_slow(ctx: &ReducerContext, a: co::Area) -> u32 {
    let best = vl::VILLAGES.iter().filter(|v| co::village_gap(v, a) <= wk::WALL_AREAS).map(|v| stage(ctx, v.id, Work::Wall)).max().unwrap_or(0);
    wk::wall_slow_pct(best)
}

pub fn upgrade_cost(ctx: &ReducerContext, p: &Player, gold: u64) -> u64 {
    let forge = vl::here(p.position_x, p.position_y).is_some_and(|v| stage(ctx, v.id, Work::Forge) >= wk::MAX_STAGE);
    let smith = idlecore_core::folk::within(p.position_x, p.position_y, idlecore_core::folk::Folk::Smith);
    idlecore_core::folk::upgrade_price(gold, forge, smith)
}

pub fn has_station(ctx: &ReducerContext, p: &Player, station: Station) -> bool {
    let Some(v) = vl::here(p.position_x, p.position_y) else { return false };
    wk::gives_station(stage(ctx, v.id, Work::Forge), station) && vl::reaches(p.position_x, p.position_y, wk::FORGE_SPOT).is_some()
}

fn village_of(p: &Player) -> Result<&'static Village, String> {
    vl::here(p.position_x, p.position_y).ok_or_else(|| "Você precisa estar em uma vila".to_string())
}

fn thank(ctx: &ReducerContext, village: u8, who: &str, points: u64) {
    if points == 0 {
        return;
    }
    let key = format!("{village}|{who}");
    match ctx.db.work_donor().key().find(&key) {
        Some(mut d) => {
            d.points = d.points.saturating_add(points);
            ctx.db.work_donor().key().update(d);
        }
        None => {
            ctx.db.work_donor().insert(WorkDonor { key, village, player: who.to_string(), points });
        }
    }
}

pub fn donate(ctx: &ReducerContext, who: &str, work: u8, item: &str, qty: u64) -> Result<(), String> {
    let work = Work::from_u8(work).ok_or("Obra desconhecida")?;
    let mut p = find_player(ctx, who).ok_or("Player not found")?;
    if !crate::combat::is_alive(&p, now_secs(ctx)) {
        return Err("Morto".to_string());
    }
    let v = village_of(&p)?;
    if crate::corruption::taken_over_near(ctx, v) {
        return Err("Obras paradas: a corrupção tomou uma área vizinha".to_string());
    }
    let old = row(ctx, v.id, work);
    let mut r = old.clone().unwrap_or(VillageWork { key: wk::key(v.id, work), village: v.id, work: work as u8, stage: 0, given: Vec::new() });
    if r.stage >= wk::MAX_STAGE {
        return Err("Esta obra já está completa".to_string());
    }
    let have = if item == wk::GOLD { p.gold } else { count_item(ctx, who, item) };
    let (given, took) = wk::give(work, r.stage, &r.given, item, qty.min(have));
    if took == 0 {
        return Err(if wk::left(work, r.stage, &r.given, item) == 0 { "A obra não precisa mais disso" } else { "Você não tem esse material" }.to_string());
    }
    if item == wk::GOLD {
        spend_gold(ctx, &mut p, took, "village_work")?;
    } else if crate::storage::is_locked(ctx, who, item) || !remove_item(ctx, who, item, took) {
        return Err("Material travado: destrave antes de doar".to_string());
    }
    r.given = given;
    if wk::done(work, r.stage, &r.given) {
        r.stage += 1;
        r.given = Vec::new();
        tracing::info!("VILLAGE-WORK {} {} stage {}", v.name, work.name(), r.stage);
    }
    if old.is_some() {
        ctx.db.village_work().key().update(r);
    } else {
        ctx.db.village_work().insert(r);
    }
    thank(ctx, v.id, who, wk::points(item, took));
    let xp = wk::thanks_xp(item, took);
    if xp > 0 {
        add_xp(ctx, &mut p, xp, "village_work");
    }
    Ok(())
}

pub fn pray(ctx: &ReducerContext, who: &str) -> Result<(), String> {
    let now = now_secs(ctx);
    let p = find_player(ctx, who).ok_or("Player not found")?;
    let v = village_of(&p)?;
    let stage = stage(ctx, v.id, Work::Monument);
    if stage == 0 {
        return Err("O monumento ainda não foi construído".to_string());
    }
    let last = ctx.db.blessing().player().find(who.to_string()).map_or(0, |b| b.prayed_at);
    if !wk::can_pray(last, now) {
        return Err("Você já recebeu a bênção de hoje".to_string());
    }
    crate::corruption::bless(ctx, who, wk::prayer_minutes(stage) * 60, now);
    if let Some(mut b) = ctx.db.blessing().player().find(who.to_string()) {
        b.prayed_at = now;
        ctx.db.blessing().player().update(b);
    }
    Ok(())
}
