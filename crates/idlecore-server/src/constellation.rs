use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};

use idlecore_core::constellation as cs;

use crate::economy::{find_player, spend_gold};
use crate::types::{star_chart, StarChart};

pub fn chart(ctx: &ReducerContext, who: &str) -> Vec<u8> {
    ctx.db.star_chart().player().find(who.to_string()).map(|s| s.nodes).unwrap_or_default()
}

pub fn bonus(ctx: &ReducerContext, who: &str, node: usize) -> u32 {
    cs::bonus(&chart(ctx, who), node)
}

pub fn harvest_mult(ctx: &ReducerContext, who: &str) -> u64 {
    let pct = bonus(ctx, who, cs::PLENTY) + crate::powers::of(ctx, who).of(idlecore_core::powers::Power::DoubleGather);
    if pct > 0 && ctx.random::<u32>() % 100 < pct { 2 } else { 1 }
}

fn save(ctx: &ReducerContext, who: &str, nodes: Vec<u8>) {
    let row = StarChart { player: who.to_string(), nodes };
    if ctx.db.star_chart().player().find(who.to_string()).is_some() {
        ctx.db.star_chart().player().update(row);
    } else {
        ctx.db.star_chart().insert(row);
    }
    crate::loot::refresh_stats(ctx, who);
}

pub fn light(ctx: &ReducerContext, who: &str, node: u8) -> Result<(), String> {
    let p = find_player(ctx, who).ok_or(nt::NO_PLAYER)?;
    let next = cs::light(p.total_xp, &chart(ctx, who), node as usize)?;
    save(ctx, who, next);
    Ok(())
}

pub fn reset(ctx: &ReducerContext, who: &str) -> Result<(), String> {
    let mut p = find_player(ctx, who).ok_or(nt::NO_PLAYER)?;
    let now = chart(ctx, who);
    if cs::spent(&now) == 0 {
        return Err(nt::NENHUMA_ESTRELA_ACESA.wire());
    }
    let price = cs::reset_cost(&now);
    if p.gold < price {
        return Err(nt::APAGAR_ESTRELAS_CUSTA.with(&[&price]));
    }
    spend_gold(ctx, &mut p, price, "reset_stars")?;
    save(ctx, who, Vec::new());
    Ok(())
}
