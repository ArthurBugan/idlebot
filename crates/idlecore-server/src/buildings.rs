use idlecore_core::notices as nt;
use spacetimedb::{reducer, ReducerContext};

use crate::interactions::Outcome;
use crate::objects::{add_item, count_item, remove_item};
use crate::types::chest_item;

pub const CHEST_CAPACITY_ROWS: u64 = idlecore_core::bag::CHEST_KINDS as u64;

pub fn deposit_ok(existing_rows: u64, count: u64) -> bool {
    count > 0 && existing_rows < CHEST_CAPACITY_ROWS
}

pub fn refund_chest(ctx: &ReducerContext, structure_id: u64, owner: &str) {
    for row in ctx.db.chest_item().chest_by_structure().filter(structure_id).collect::<Vec<_>>() {
        add_item(ctx, owner, &row.item, row.count);
        ctx.db.chest_item().key().delete(row.key);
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
    crate::storage::reach_chest(ctx, address, chest_id)?;
    let existing = ctx.db.chest_item().chest_by_structure().filter(chest_id).count() as u64;
    if !deposit_ok(existing, count) {
        return Err(nt::CHEST_FULL.wire());
    }
    if count_item(ctx, address, item) < count || !remove_item(ctx, address, item, count) {
        return Err(nt::MATERIALS_SHORT.wire());
    }
    crate::storage::put_in_chest(ctx, chest_id, item, count)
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
    crate::storage::reach_chest(ctx, address, chest_id)?;
    let row = crate::storage::chest_row(ctx, chest_id, item).ok_or_else(|| nt::CHEST_LACKS.wire())?;
    if row.count < count || !crate::storage::take_from_chest(ctx, chest_id, item, count) {
        return Err(nt::CHEST_FEWER.wire());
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
