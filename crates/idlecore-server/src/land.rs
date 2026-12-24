use idlecore_core::notices as nt;
use std::collections::BTreeMap;

use spacetimedb::{ReducerContext, Table};

use idlecore_core::land::{self as ld, Hold, Plot, Refusal, Soil};

use crate::economy::{add_gold, find_player, spend_gold};
use crate::types::{house_block, land_plot, land_setup, now_secs, tile_id_of, HouseBlock, LandPlot, LandSetup, Player};

const SETUP: u8 = 1;

fn plot_at(ctx: &ReducerContext, plot: Plot) -> Option<LandPlot> {
    ctx.db.land_plot().hex_id().find(tile_id_of(plot.0, plot.1))
}

pub fn hold_of(ctx: &ReducerContext, owner: &str, me: &str) -> Hold {
    Hold::of(owner, me, owner != me && crate::party::same_party(ctx, owner, me))
}

pub fn hold(ctx: &ReducerContext, plot: Plot, me: &str) -> Option<Hold> {
    plot_at(ctx, plot).map(|l| hold_of(ctx, &l.owner, me))
}

pub fn soil(ctx: &ReducerContext, plot: Plot) -> Soil {
    crate::world::tile(ctx, tile_id_of(plot.0, plot.1)).map_or(Soil::Water, |t| Soil::of(&t.terrain))
}

pub fn guest(ctx: &ReducerContext, me: &str, plot: Plot) -> Result<(), String> {
    if hold(ctx, plot, me) == Some(Hold::Other) { Err(nt::TERRENO_OUTRO_JOGADOR.wire()) } else { Ok(()) }
}

fn blocks_on(ctx: &ReducerContext, plot: Plot) -> impl Iterator<Item = HouseBlock> + '_ {
    ctx.db.house_block().house_block_by_hex().filter(plot)
}

struct Region<'a> {
    ctx: &'a ReducerContext,
    me: &'a str,
}

impl ld::Map for Region<'_> {
    fn soil(&self, plot: Plot) -> Soil {
        soil(self.ctx, plot)
    }

    fn hold(&self, plot: Plot) -> Option<Hold> {
        hold(self.ctx, plot, self.me)
    }

    fn foreign_blocks(&self, plot: Plot) -> bool {
        blocks_on(self.ctx, plot).any(|b| hold_of(self.ctx, &b.owner, self.me) != Hold::Mine)
    }
}

pub fn plots_of(ctx: &ReducerContext, owner: &str) -> Vec<Plot> {
    ctx.db.land_plot().land_by_owner().filter(owner).map(|l| (l.hex_q, l.hex_r)).collect()
}

fn awake(ctx: &ReducerContext, address: &str) -> Result<Player, String> {
    let p = find_player(ctx, &address.to_lowercase()).ok_or(nt::NO_PLAYER)?;
    if crate::combat::is_alive(&p, now_secs(ctx)) { Ok(p) } else { Err(nt::DEAD.wire()) }
}

fn give(ctx: &ReducerContext, plot: Plot, owner: &str, paid: u64) {
    ctx.db.land_plot().insert(LandPlot { hex_id: tile_id_of(plot.0, plot.1), hex_q: plot.0, hex_r: plot.1, owner: owner.to_string(), paid, since: now_secs(ctx) });
}

pub fn buy(ctx: &ReducerContext, address: &str, want: &[Plot], most: u64) -> Result<(), String> {
    settle(ctx);
    if want.len() > ld::MAX_BUY {
        return Err(Refusal::Batch.text());
    }
    let mut p = awake(ctx, address)?;
    let me = p.address.clone();
    let owned = plots_of(ctx, &me);
    let cost = ld::purchase(&Region { ctx, me: &me }, (p.position_x, p.position_y), &owned, want, p.gold).map_err(Refusal::text)?;
    if cost > most {
        return Err(nt::PRECO_MUDOU_CONFIRA.wire());
    }
    spend_gold(ctx, &mut p, cost, "land_buy")?;
    for (i, plot) in want.iter().enumerate() {
        give(ctx, *plot, &me, ld::price(owned.len() + i));
    }
    tracing::info!("LAND-BUY {me} {} pieces for {cost}", want.len());
    Ok(())
}

pub fn sell(ctx: &ReducerContext, address: &str, plot: Plot) -> Result<(), String> {
    settle(ctx);
    let mut p = awake(ctx, address)?;
    let me = p.address.clone();
    ld::sale(&plots_of(ctx, &me), plot, blocks_on(ctx, plot).next().is_some()).map_err(Refusal::text)?;
    let row = plot_at(ctx, plot).ok_or_else(|| Refusal::Unowned.text())?;
    ctx.db.land_plot().hex_id().delete(row.hex_id);
    let back = ld::resale(row.paid);
    if back > 0 {
        add_gold(ctx, &mut p, back, "land_sale");
    }
    tracing::info!("LAND-SELL {me} at {plot:?} for {back}");
    Ok(())
}

pub fn grant(ctx: &ReducerContext, plot: Plot) -> bool {
    if plot_at(ctx, plot).is_some() {
        return false;
    }
    let blocks: Vec<HouseBlock> = blocks_on(ctx, plot).collect();
    let Some(owner) = ld::heir(blocks.iter().map(|b| (b.owner.as_str(), b.placed_at))) else { return false };
    give(ctx, plot, owner, 0);
    true
}

pub fn settle(ctx: &ReducerContext) {
    if ctx.db.land_setup().id().find(SETUP).is_some() {
        return;
    }
    let mut built: BTreeMap<Plot, Vec<(String, u64)>> = BTreeMap::new();
    for b in ctx.db.house_block().iter() {
        built.entry((b.hex_q, b.hex_r)).or_default().push((b.owner, b.placed_at));
    }
    let mut granted = 0;
    for (plot, blocks) in built {
        let Some(owner) = ld::heir(blocks.iter().map(|b| (b.0.as_str(), b.1))).filter(|_| plot_at(ctx, plot).is_none()) else { continue };
        give(ctx, plot, owner, 0);
        granted += 1;
    }
    ctx.db.land_setup().insert(LandSetup { id: SETUP, done_at: now_secs(ctx), granted });
    tracing::info!("LAND-SETUP {granted} pieces given to the houses that stand on them");
}

pub fn release_all(ctx: &ReducerContext, address: &str) {
    for plot in plots_of(ctx, address) {
        ctx.db.land_plot().hex_id().delete(tile_id_of(plot.0, plot.1));
        grant(ctx, plot);
    }
}
