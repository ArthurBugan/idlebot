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

macro_rules! bump {
    ($ctx:ident, $($table:ident . $field:ident : $row:ident),+ $(,)?) => {$(
        if let Some(sample) = $ctx.db.$table().iter().max_by_key(|r| r.$field) {
            let top = sample.$field;
            for _ in 0..=top {
                if let Ok(row) = $ctx.db.$table().try_insert($row { $field: 0, ..sample.clone() }) {
                    $ctx.db.$table().$field().delete(row.$field);
                    if row.$field > top {
                        break;
                    }
                }
            }
        }
    )+};
}

#[reducer]
pub fn restore_counters(ctx: &ReducerContext) {
    bump! { ctx,
        gear.gear_id: Gear,
        world_object.object_id: WorldObject,
        scroll_listing.listing_id: ScrollListing,
        ground_deco.deco_id: GroundDeco,
        deco_regrow.id: DecoRegrow,
        defense_structure.structure_id: DefenseStructure,
        resting_ground.rest_id: RestingGround,
        market_listing.listing_id: MarketListing,
        transaction.tx_id: Transaction,
        eco_transaction.tx_id: EcoTransaction,
        corruption_spot.spot_id: CorruptionSpot,
        farm_animal.animal_id: FarmAnimal,
        letter.letter_id: Letter,
        player_vehicle.vehicle_id: VehicleOwned,
        player_cosmetic.cosmetic_id: CosmeticOwned,
    }
}
