use super::*;
use spacetimedb::Table;
use crate::types::{player, *};

#[reducer]
pub fn restore_player(ctx: &ReducerContext, rows: Vec<Player>) {
    for row in rows {
        let _ = ctx.db.player().try_insert(row);
    }
}

#[reducer]
pub fn restore_quest_line(ctx: &ReducerContext, rows: Vec<QuestLine>) {
    for row in rows {
        let _ = ctx.db.quest_line().try_insert(row);
    }
}

#[reducer]
pub fn restore_quest_daily(ctx: &ReducerContext, rows: Vec<QuestDaily>) {
    for row in rows {
        let _ = ctx.db.quest_daily().try_insert(row);
    }
}

#[reducer]
pub fn restore_talent_pick(ctx: &ReducerContext, rows: Vec<TalentPick>) {
    for row in rows {
        let _ = ctx.db.talent_pick().try_insert(row);
    }
}

#[reducer]
pub fn restore_star_chart(ctx: &ReducerContext, rows: Vec<StarChart>) {
    for row in rows {
        let _ = ctx.db.star_chart().try_insert(row);
    }
}

#[reducer]
pub fn restore_village_work(ctx: &ReducerContext, rows: Vec<VillageWork>) {
    for row in rows {
        let _ = ctx.db.village_work().try_insert(row);
    }
}

#[reducer]
pub fn restore_world_object(ctx: &ReducerContext, rows: Vec<WorldObject>) {
    for row in rows {
        let _ = ctx.db.world_object().try_insert(row);
    }
}

#[reducer]
pub fn restore_hex_tile(ctx: &ReducerContext, rows: Vec<HexTile>) {
    for row in rows {
        let _ = ctx.db.hex_tile().try_insert(row);
    }
}

#[reducer]
pub fn restore_idle_gain(ctx: &ReducerContext, rows: Vec<IdleGain>) {
    for row in rows {
        let _ = ctx.db.idle_gain().try_insert(row);
    }
}

#[reducer]
pub fn restore_counters(ctx: &ReducerContext) {
    if let Some(sample) = ctx.db.gear().iter().max_by_key(|g| g.gear_id) {
        let top = sample.gear_id;
        for _ in 0..=top {
            if let Ok(row) = ctx.db.gear().try_insert(Gear { gear_id: 0, ..sample.clone() }) {
                ctx.db.gear().gear_id().delete(row.gear_id);
                if row.gear_id > top {
                    break;
                }
            }
        }
    }
    if let Some(sample) = ctx.db.world_object().iter().max_by_key(|o| o.object_id) {
        let top = sample.object_id;
        for _ in 0..=top {
            if let Ok(row) = ctx.db.world_object().try_insert(WorldObject { object_id: 0, ..sample.clone() }) {
                ctx.db.world_object().object_id().delete(row.object_id);
                if row.object_id > top {
                    break;
                }
            }
        }
    }
    if let Some(sample) = ctx.db.scroll_listing().iter().max_by_key(|l| l.listing_id) {
        let top = sample.listing_id;
        for _ in 0..=top {
            if let Ok(row) = ctx.db.scroll_listing().try_insert(ScrollListing { listing_id: 0, ..sample.clone() }) {
                ctx.db.scroll_listing().listing_id().delete(row.listing_id);
                if row.listing_id > top {
                    break;
                }
            }
        }
    }
}
