use spacetimedb::{reducer, ReducerContext, Table};
use idlecore_core::housing::CHEST;

use crate::interactions::Outcome;
use crate::objects::{add_item, count_item, remove_item};
use crate::types::{chest_item, defense_structure, ChestItem};

pub const CHEST_CAPACITY_ROWS: u64 = 64;

pub fn deposit_ok(existing_rows: u64, count: u64) -> bool {
    count > 0 && existing_rows < CHEST_CAPACITY_ROWS
}

pub fn refund_chest(ctx: &ReducerContext, structure_id: u64, owner: &str) {
    let rows: Vec<String> = ctx
        .db
        .chest_item()
        .chest_by_structure()
        .filter(structure_id)
        .map(|r| r.key.clone())
        .collect();
    for key in rows {
        if let Some(row) = ctx.db.chest_item().key().find(key.clone()) {
            add_item(ctx, owner, &row.item, row.count);
            ctx.db.chest_item().key().delete(key);
        }
    }
}

pub fn deposit_into(
    ctx: &ReducerContext,
    address: &str,
    chest_id: u64,
    item: &str,
    count: u64,
) -> Result<(), String> {
    if count == 0 {
        return Err("Deposit at least one item".to_string());
    }
    let chest = ctx
        .db
        .defense_structure()
        .structure_id()
        .find(chest_id)
        .ok_or_else(|| "Chest not found".to_string())?;
    if chest.owner != address {
        return Err("Only the owner stores items here".to_string());
    }
    if chest.kind != CHEST {
        return Err("That structure is not a chest".to_string());
    }
    let existing = ctx
        .db
        .chest_item()
        .chest_by_structure()
        .filter(chest_id)
        .count() as u64;
    if !deposit_ok(existing, count) {
        return Err(format!("Chest is full ({} stacks)", CHEST_CAPACITY_ROWS));
    }
    if count_item(ctx, address, item) < count {
        return Err("Not enough items in your inventory".to_string());
    }
    if !remove_item(ctx, address, item, count) {
        return Err("Not enough items in your inventory".to_string());
    }
    let key = format!("{chest_id}|{item}");
    match ctx.db.chest_item().key().find(key.clone()) {
        Some(mut row) => {
            row.count += count;
            ctx.db.chest_item().key().update(row);
        }
        None => {
            ctx.db.chest_item().insert(ChestItem {
                key,
                structure_id: chest_id,
                item: item.to_string(),
                count,
            });
        }
    }
    Ok(())
}

pub fn withdraw_from(
    ctx: &ReducerContext,
    address: &str,
    chest_id: u64,
    item: &str,
    count: u64,
) -> Result<(), String> {
    if count == 0 {
        return Err("Withdraw at least one item".to_string());
    }
    let chest = ctx
        .db
        .defense_structure()
        .structure_id()
        .find(chest_id)
        .ok_or_else(|| "Chest not found".to_string())?;
    if chest.owner != address {
        return Err("Only the owner withdraws from a chest".to_string());
    }
    let key = format!("{chest_id}|{item}");
    let Some(mut row) = ctx.db.chest_item().key().find(key.clone()) else {
        return Err("The chest does not hold that item".to_string());
    };
    if row.count < count {
        return Err("Chest holds fewer items than requested".to_string());
    }
    row.count -= count;
    if row.count == 0 {
        ctx.db.chest_item().key().delete(key);
    } else {
        ctx.db.chest_item().key().update(row);
    }
    add_item(ctx, address, item, count);
    Ok(())
}

#[reducer]
pub fn chest_deposit(
    ctx: &ReducerContext,
    chest_id: u64,
    item: String,
    count: u64,
) -> Result<(), String> {
    let address = crate::player::address_of_identity(ctx, &ctx.sender().to_string())
        .ok_or("Not logged in — connect first".to_string())?;
    deposit_into(ctx, &address, chest_id, &item, count)?;
    crate::player::log_outcome(
        ctx,
        &address,
        "chest_deposit",
        Outcome::ok(format!("stored {count}×{item} in chest #{chest_id}")),
    );
    Ok(())
}

#[reducer]
pub fn chest_withdraw(
    ctx: &ReducerContext,
    chest_id: u64,
    item: String,
    count: u64,
) -> Result<(), String> {
    let address = crate::player::address_of_identity(ctx, &ctx.sender().to_string())
        .ok_or("Not logged in — connect first".to_string())?;
    withdraw_from(ctx, &address, chest_id, &item, count)?;
    crate::player::log_outcome(
        ctx,
        &address,
        "chest_withdraw",
        Outcome::ok(format!("took {count}×{item} from chest #{chest_id}")),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deposit_guard_blocks_zero_and_full_chests() {
        assert!(!deposit_ok(0, 0), "zero stacks rejected");
        assert!(deposit_ok(0, 1));
        assert!(deposit_ok(CHEST_CAPACITY_ROWS - 1, 100));
        assert!(!deposit_ok(CHEST_CAPACITY_ROWS, 5), "64 rows = full");
        assert!(!deposit_ok(CHEST_CAPACITY_ROWS + 3, 5));
    }
}
