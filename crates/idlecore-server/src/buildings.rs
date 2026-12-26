use idlecore_core::notices as nt;
use spacetimedb::{reducer, ReducerContext, Table};
use idlecore_core::housing::CHEST;

use crate::interactions::Outcome;
use crate::objects::{add_item, count_item, remove_item};
use crate::types::{chest_item, defense_structure, ChestItem};

pub const CHEST_CAPACITY_ROWS: u64 = idlecore_core::bag::CHEST_KINDS as u64;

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
        return Err(nt::DEPOSIT_ONE.wire());
    }
    let chest = ctx
        .db
        .defense_structure()
        .structure_id()
        .find(chest_id)
        .ok_or_else(|| nt::CHEST_GONE.wire())?;
    if chest.owner != address {
        return Err(nt::CHEST_OWNER.wire());
    }
    if chest.kind != CHEST {
        return Err(nt::CHEST_GONE.wire());
    }
    let existing = ctx
        .db
        .chest_item()
        .chest_by_structure()
        .filter(chest_id)
        .count() as u64;
    if !deposit_ok(existing, count) {
        return Err(nt::CHEST_FULL.wire());
    }
    if count_item(ctx, address, item) < count {
        return Err(nt::MATERIALS_SHORT.wire());
    }
    if !remove_item(ctx, address, item, count) {
        return Err(nt::MATERIALS_SHORT.wire());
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
        return Err(nt::WITHDRAW_ONE.wire());
    }
    let chest = ctx
        .db
        .defense_structure()
        .structure_id()
        .find(chest_id)
        .ok_or_else(|| nt::CHEST_GONE.wire())?;
    if chest.owner != address {
        return Err(nt::CHEST_OWNER.wire());
    }
    let key = format!("{chest_id}|{item}");
    let Some(mut row) = ctx.db.chest_item().key().find(key.clone()) else {
        return Err(nt::CHEST_LACKS.wire());
    };
    if row.count < count {
        return Err(nt::CHEST_FEWER.wire());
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
        .ok_or(nt::ENTER_FIRST.wire())?;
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
        .ok_or(nt::ENTER_FIRST.wire())?;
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
        assert!(!deposit_ok(CHEST_CAPACITY_ROWS, 5), "full");
        assert!(!deposit_ok(CHEST_CAPACITY_ROWS + 3, 5));
    }
}
