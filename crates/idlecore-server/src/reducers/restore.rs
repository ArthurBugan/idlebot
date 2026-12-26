use super::*;
use spacetimedb::Table;
use crate::types::{player, *};

macro_rules! restore {
    ($($name:ident: $table:ident, $row:ident;)+) => {$(
        #[reducer]
        pub fn $name(ctx: &ReducerContext, rows: Vec<$row>) {
            for row in rows {
                let _ = ctx.db.$table().try_insert(row);
            }
        }
    )+};
}

restore! {
    restore_player: player, Player;
    restore_quest_line: quest_line, QuestLine;
    restore_quest_daily: quest_daily, QuestDaily;
    restore_talent_pick: talent_pick, TalentPick;
    restore_star_chart: star_chart, StarChart;
    restore_village_work: village_work, VillageWork;
    restore_world_object: world_object, WorldObject;
    restore_hex_tile: hex_tile, HexTile;
    restore_idle_gain: idle_gain, IdleGain;
    restore_village_log: village_log, VillageLog;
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
        corruption_spot.spot_id: CorruptionSpot,
        farm_animal.animal_id: FarmAnimal,
        letter.letter_id: Letter,
        player_vehicle.vehicle_id: VehicleOwned,
    }
}
