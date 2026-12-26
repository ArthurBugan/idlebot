use super::*;

pub fn add_item(ctx: &ReducerContext, address: &str, item: &str, count: u64) {
    crate::crafting::mark_known(ctx, address, item);
    crate::crafting::inspire(ctx, address, item);
    put_back(ctx, address, item, count);
}

pub fn put_back(ctx: &ReducerContext, address: &str, item: &str, count: u64) {
    let key = format!("{address}|{item}");
    match ctx.db.player_item().key().find(key.clone()) {
        Some(mut row) => {
            row.count += count;
            crate::ledger::note(ctx, address, item, "", count as i64, row.count);
            ctx.db.player_item().key().update(row);
        }
        None => {
            crate::ledger::note(ctx, address, item, "", count as i64, count);
            ctx.db.player_item().insert(crate::types::PlayerItem {
                key,
                player: address.to_string(),
                item: item.to_string(),
                count,
            });
        }
    }
}

pub fn remove_item(ctx: &ReducerContext, address: &str, item: &str, count: u64) -> bool {
    let key = format!("{address}|{item}");
    let Some(mut row) = ctx.db.player_item().key().find(key) else { return false };
    if row.count < count {
        return false;
    }
    row.count -= count;
    crate::ledger::note(ctx, address, item, "", -(count as i64), row.count);
    if row.count == 0 {
        ctx.db.player_item().key().delete(row.key);
    } else {
        ctx.db.player_item().key().update(row);
    }
    true
}

#[allow(dead_code)]
pub fn count_item(ctx: &ReducerContext, address: &str, item: &str) -> u64 {
    ctx.db
        .player_item()
        .key()
        .find(format!("{address}|{item}"))
        .map(|r| r.count)
        .unwrap_or(0)
}

pub fn has_tool(ctx: &ReducerContext, address: &str, kind: &str) -> bool {
    if count_item(ctx, address, kind) > 0 || crate::loot::owns_tool(ctx, address, kind) {
        return true;
    }
    idlecore_core::player_combat::WEA_MATERIALS
        .iter()
        .any(|(mat, _)| count_item(ctx, address, &format!("{mat} {kind}")) > 0)
}
