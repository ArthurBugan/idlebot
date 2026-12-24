use idlecore_core::explored as ex;
use spacetimedb::{ReducerContext, Table, ViewContext};

use crate::types::{explored, explored__view, Explored, ExploredBlock};

pub fn mark(ctx: &ReducerContext, address: &str, q: i32, r: i32) {
    let Some((block, bit)) = ex::place(q, r) else { return };
    let key = ex::key(address, block);
    match ctx.db.explored().key().find(&key) {
        Some(row) if row.mask & bit != 0 => {}
        Some(mut row) => {
            row.mask |= bit;
            ctx.db.explored().key().update(row);
        }
        None => {
            ctx.db.explored().insert(Explored { key, player: address.to_string(), block_x: block.0, block_y: block.1, mask: bit });
        }
    }
}

pub fn mark_if_new_area(ctx: &ReducerContext, address: &str, from: (i32, i32), to: (i32, i32)) {
    if idlecore_core::corruption::area_of(from.0, from.1) != idlecore_core::corruption::area_of(to.0, to.1) {
        mark(ctx, address, to.0, to.1);
    }
}

#[spacetimedb::view(accessor = my_explored, public)]
pub fn my_explored(ctx: &ViewContext) -> Vec<ExploredBlock> {
    let Some(me) = crate::social::viewer_of(ctx) else { return Vec::new() };
    ctx.db.explored().explored_by_player().filter(me.as_str()).map(|e| ExploredBlock { block_x: e.block_x, block_y: e.block_y, mask: e.mask }).collect()
}
