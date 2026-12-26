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
            let kept: std::collections::HashSet<_> = $ctx.db.$table().iter().map(|r| r.$field).collect();
            for _ in 0..=top {
                if let Ok(row) = $ctx.db.$table().try_insert($row { $field: 0, ..sample.clone() }) {
                    if !kept.contains(&row.$field) {
                        $ctx.db.$table().$field().delete(row.$field);
                    }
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
        travel_glow.glow_id: TravelGlow,
        ground_item.drop_id: GroundItem,
        mob.mob_id: Mob,
        combat_event.event_id: CombatEvent,
        mob_hazard.hazard_id: MobHazard,
        mob_blast.blast_id: MobBlast,
        depth_run.run_id: DepthRun,
        hero_fire.fire_id: HeroFire,
        region_event.event_id: RegionEvent,
        chat_line.id: ChatLine,
        live_speech.say_id: LiveSpeech,
        live_feed.feed_id: LiveFeed,
        live_event.event_id: LiveEvent,
        live_camera.seq: LiveCamera,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_numbered_table_gets_its_counter_back() {
        let me = include_str!("restore.rs");
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/types");
        let mut seen = 0;
        for file in std::fs::read_dir(dir).unwrap().map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap()) {
            for table in file.split("spacetimedb::table(").skip(1) {
                let body = table.split("\n}").next().unwrap_or(table);
                let name = body.split("accessor = ").nth(1).and_then(|t| t.split([',', ')']).next()).unwrap_or("").trim();
                let Some(rest) = body.split("#[auto_inc]").nth(1) else { continue };
                if name.is_empty() || name.starts_with("scheduled_") {
                    continue;
                }
                let field = rest.split("pub ").nth(1).and_then(|f| f.split(':').next()).unwrap();
                assert!(me.contains(&format!(" {name}.{field}: ")), "restore_counters forgets {name}.{field}");
                seen += 1;
            }
        }
        assert!(seen >= 25, "{seen}");
    }
}
