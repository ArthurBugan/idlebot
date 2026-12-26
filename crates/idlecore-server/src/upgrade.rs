use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};

use idlecore_core::upgrade as up;

use crate::objects::{add_item, count_item, remove_item};
use crate::types::{gear, gear_upgrade, GearUpgrade};

pub fn level_of(ctx: &ReducerContext, gear_id: u64) -> u8 {
    ctx.db.gear_upgrade().gear_id().find(gear_id).map(|u| u.level).unwrap_or(0)
}

pub fn touched(ctx: &ReducerContext, gear_id: u64) -> bool {
    ctx.db.gear_upgrade().gear_id().find(gear_id).is_some_and(|u| u.level > 0 || u.progress > 0)
}

pub fn forget(ctx: &ReducerContext, gear_id: u64) {
    ctx.db.gear_upgrade().gear_id().delete(gear_id);
}

pub fn forget_owner(ctx: &ReducerContext, owner: &str) {
    let ids: Vec<u64> = ctx.db.gear_upgrade().upgrade_by_owner().filter(owner).map(|u| u.gear_id).collect();
    for id in ids {
        forget(ctx, id);
    }
}

pub fn upgrade(ctx: &ReducerContext, owner: &str, gear_id: u64) -> Result<(), String> {
    let g = ctx.db.gear().gear_id().find(gear_id).ok_or(nt::NO_ITEM_ENCONTRADO)?;
    if g.owner != owner {
        return Err(nt::NOT_YOURS.wire());
    }
    let row = ctx.db.gear_upgrade().gear_id().find(gear_id);
    let (level, progress) = row.as_ref().map(|u| (u.level, u.progress)).unwrap_or((0, 0));
    if level >= up::MAX_LEVEL {
        return Err(nt::MAX_UPGRADE.with(&[&up::MAX_LEVEL]));
    }
    let grade = up::grade_for_rarity(g.rarity);
    let item = grade.item();
    if count_item(ctx, owner, &item) == 0 {
        return Err(nt::NEEDS.with(&[&grade.label()]));
    }
    let mut p = crate::economy::find_player(ctx, owner).ok_or(nt::NO_PLAYER)?;
    let cost = crate::works::upgrade_cost(ctx, &p, up::gold_cost(level));
    if p.gold < cost {
        return Err(nt::GOLD_SHORT.with(&[&cost]));
    }
    if !remove_item(ctx, owner, &item, 1) {
        return Err(nt::NEEDS.with(&[&grade.label()]));
    }
    crate::economy::spend_gold(ctx, &mut p, cost, "gear_upgrade")?;
    let roll = (ctx.random::<u64>() % 100) as u32;
    let (level, progress) = match up::attempt(level, progress, roll) {
        up::Outcome::Success { level } => {
            crate::announce::upgraded(ctx, owner, &g.name, level);
            (level, 0)
        }
        up::Outcome::Fail { level, progress } => (level, progress),
        up::Outcome::Maxed => return Err(nt::MAXIMO.wire()),
    };
    let next = GearUpgrade { gear_id, owner: owner.to_string(), level, progress };
    match row {
        Some(_) => {
            ctx.db.gear_upgrade().gear_id().update(next);
        }
        None => {
            ctx.db.gear_upgrade().insert(next);
        }
    }
    spacetimedb::log::info!("UPGRADE {owner} gear {gear_id} -> +{level} progress {progress} roll {roll}");
    crate::quests::record(ctx, owner, idlecore_core::quests::Event::Upgraded { level });
    if g.equipped {
        crate::loot::refresh_stats(ctx, owner);
    }
    Ok(())
}

pub fn combine(ctx: &ReducerContext, owner: &str, from: &str) -> Result<(), String> {
    let grade = up::grade_of_item(from).ok_or(nt::APRIMORAMENTO)?;
    let target = up::combine_target(grade).ok_or(nt::GRAU_ALTO)?;
    if !remove_item(ctx, owner, &grade.item(), up::COMBINE_COST) {
        return Err(nt::NEEDS_MANY.with(&[&up::COMBINE_COST, &grade.label()]));
    }
    add_item(ctx, owner, &target.item(), 1);
    Ok(())
}
