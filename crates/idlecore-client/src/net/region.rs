use std::sync::{Arc, Mutex};

use bevy::prelude::*;

use super::gen::player_table::PlayerTableAccess;
use super::gen::party_member_table::PartyMemberTableAccess;
use super::gen::gear_table::GearTableAccess;
use super::gen::ground_deco_table::GroundDecoTableAccess;
use super::gen::mob_table::MobTableAccess;
use super::gen::player_item_table::PlayerItemTableAccess;
use super::gen::world_object_table::WorldObjectTableAccess;
use super::gen::SubscriptionHandle;
use spacetimedb_sdk::Table;
use super::plugin::{Net, NetEvent};
use spacetimedb_sdk::{DbContext, SubscriptionHandle as _};

pub const REGION_RADIUS: i32 = 14;
pub const RESUBSCRIBE_AFTER: i32 = 5;

pub const GLOBAL_QUERIES: &[&str] = &[
    "SELECT * FROM combat_event",
    "SELECT * FROM chest_item",
    "SELECT * FROM voice_channel",
    "SELECT * FROM party_member",
    "SELECT * FROM party_invitation",
    "SELECT * FROM my_chat",
    "SELECT * FROM my_friends",
    "SELECT * FROM my_explored",
    "SELECT * FROM my_muted",
    "SELECT * FROM my_name",
    "SELECT * FROM world_boss",
    "SELECT * FROM boss_hit",
    "SELECT * FROM site_state",
    "SELECT * FROM scroll_listing",
    "SELECT * FROM gear_listing",
    "SELECT * FROM region_event",
    "SELECT * FROM event_deed",
    "SELECT * FROM corruption",
    "SELECT * FROM village_work",
    "SELECT * FROM work_donor",
    "SELECT * FROM depth_run",
    "SELECT * FROM depth_diver",
    "SELECT * FROM depth_record",
];

pub const LIVE_QUERIES: &[&str] = &["SELECT * FROM live_show", "SELECT * FROM live_viewer", "SELECT * FROM live_feed", "SELECT * FROM live_aura", "SELECT * FROM live_event", "SELECT * FROM live_camera", "SELECT * FROM bot_mind", "SELECT * FROM live_score", "SELECT * FROM live_speech", "SELECT * FROM live_duel", "SELECT * FROM live_rally", "SELECT * FROM live_goal", "SELECT player.* FROM player JOIN live_viewer ON player.address = live_viewer.address"];

static FOCUS: std::sync::RwLock<Option<(i32, i32)>> = std::sync::RwLock::new(None);

pub fn set_focus(tile: Option<(i32, i32)>) {
    if let Ok(mut f) = FOCUS.write() {
        *f = tile;
    }
}

pub fn focus() -> Option<(i32, i32)> {
    FOCUS.read().ok().and_then(|f| *f)
}

pub fn center_of(own: (i32, i32), focus: Option<(i32, i32)>) -> (i32, i32) {
    focus.unwrap_or(own)
}

pub fn global_queries(live: bool) -> Vec<&'static str> {
    GLOBAL_QUERIES.iter().chain(LIVE_QUERIES.iter().filter(|_| live)).copied().collect()
}

pub fn safe_address(address: &str) -> String {
    address.chars().filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-').collect()
}

pub fn own_queries(address: &str) -> Vec<String> {
    vec![format!("SELECT * FROM player WHERE address = '{}'", safe_address(address))]
}

pub fn party_queries(party_id: u64) -> Vec<String> {
    vec![format!(
        "SELECT player.* FROM player JOIN party_member ON player.address = party_member.player WHERE party_member.party_id = {party_id}"
    )]
}

pub fn region_queries(address: &str, q: i32, r: i32) -> Vec<String> {
    let (q0, q1, r0, r1) = (q - REGION_RADIUS, q + REGION_RADIUS, r - REGION_RADIUS, r + REGION_RADIUS);
    let near = |table: &str| format!("{table}.hex_q >= {q0} AND {table}.hex_q <= {q1} AND {table}.hex_r >= {r0} AND {table}.hex_r <= {r1}");
    let hex = |table: &str| format!("SELECT * FROM {table} WHERE hex_q >= {q0} AND hex_q <= {q1} AND hex_r >= {r0} AND hex_r <= {r1}");
    let (cx, cy) = idlecore_core::grid::tile_center_global(q, r);
    let reach = (REGION_RADIUS as f64 + 1.0) * idlecore_core::world_gen::WorldGenConfig::TILE_SIZE as f64 * 1.2;
    let addr = safe_address(address);
    vec![
        hex("player"),
        hex("mob"),
        hex("world_object"),
        hex("ground_deco"),
        hex("defense_structure"),
        hex("house_block"),
        hex("land_plot"),
        format!("SELECT * FROM land_plot WHERE owner = '{addr}'"),
        hex("site_boss"),
        hex("farm_animal"),
        hex("maker"),
        format!("SELECT pet.* FROM pet JOIN player ON pet.owner = player.address WHERE {}", near("player")),
        format!("SELECT * FROM pet WHERE owner = '{addr}'"),
        hex("corruption_spot"),
        hex("hex_tile"),
        format!(
            "SELECT * FROM scenery_stump WHERE slot_x >= {} AND slot_x <= {} AND slot_y >= {} AND slot_y <= {}",
            q0 * idlecore_core::slots::SLOTS_PER_TILE,
            (q1 + 1) * idlecore_core::slots::SLOTS_PER_TILE - 1,
            r0 * idlecore_core::slots::SLOTS_PER_TILE,
            (r1 + 1) * idlecore_core::slots::SLOTS_PER_TILE - 1
        ),
        format!(
            "SELECT * FROM fishing_cast WHERE x >= {} AND x <= {} AND y >= {} AND y <= {}",
            cx - reach,
            cx + reach,
            cy - reach,
            cy + reach
        ),
        format!(
            "SELECT * FROM ground_item WHERE position_x >= {} AND position_x <= {} AND position_y >= {} AND position_y <= {}",
            cx - reach,
            cx + reach,
            cy - reach,
            cy + reach
        ),
        format!("SELECT * FROM player_item WHERE player = '{addr}'"),
        format!("SELECT * FROM item_lock WHERE player = '{addr}'"),
        format!("SELECT * FROM gear WHERE owner = '{addr}'"),
        format!("SELECT * FROM gear_upgrade WHERE owner = '{addr}'"),
        format!("SELECT gear.* FROM gear JOIN player ON gear.owner = player.address WHERE {} AND gear.equipped = true", near("player")),
        format!("SELECT gear_upgrade.* FROM gear_upgrade JOIN player ON gear_upgrade.owner = player.address WHERE {}", near("player")),
        format!("SELECT * FROM item_known WHERE player = '{addr}'"),
        format!("SELECT * FROM recipe_known WHERE player = '{addr}'"),
        format!("SELECT * FROM player_vehicle WHERE player = '{addr}'"),
        format!("SELECT * FROM player_cosmetic WHERE player = '{addr}'"),
        format!("SELECT * FROM site_visit WHERE player = '{addr}'"),
        format!("SELECT * FROM village_log WHERE player = '{addr}'"),
        format!("SELECT * FROM village_log WHERE player = '{addr}'"),
        format!("SELECT * FROM travel_glow WHERE x >= {} AND x <= {} AND y >= {} AND y <= {}", cx - reach, cx + reach, cy - reach, cy + reach),
        format!("SELECT * FROM dig_log WHERE player = '{addr}'"),
        format!("SELECT * FROM quest_line WHERE player = '{addr}'"),
        format!("SELECT * FROM letter WHERE player = '{addr}'"),
        format!("SELECT * FROM tale_line WHERE player = '{addr}'"),
        format!("SELECT * FROM quest_daily WHERE player = '{addr}'"),
        format!("SELECT * FROM collection_tally WHERE player = '{addr}'"),
        format!("SELECT * FROM collection_perk WHERE player = '{addr}'"),
        format!("SELECT * FROM player_home WHERE player = '{addr}'"),
        format!("SELECT * FROM blessing WHERE player = '{addr}'"),
        format!("SELECT * FROM star_chart WHERE player = '{addr}'"),
        format!("SELECT * FROM talent_pick WHERE player = '{addr}'"),
        format!("SELECT * FROM player_meal WHERE player = '{addr}'"),
        format!("SELECT * FROM depth_best WHERE player = '{addr}'"),
        format!("SELECT * FROM idle_gain WHERE player = '{addr}'"),
        format!("SELECT * FROM respawn_point WHERE player = '{addr}'"),
        format!("SELECT * FROM weapon_mastery WHERE player = '{addr}'"),
        format!("SELECT * FROM profession_xp WHERE player = '{addr}'"),
        format!("SELECT * FROM player_stamina WHERE player = '{addr}'"),
        format!("SELECT * FROM skill_loadout WHERE player = '{addr}'"),
        format!(
            "SELECT * FROM hero_fire WHERE x >= {} AND x <= {} AND y >= {} AND y <= {}",
            cx - reach,
            cx + reach,
            cy - reach,
            cy + reach
        ),
        format!(
            "SELECT * FROM mob_hazard WHERE x >= {} AND x <= {} AND y >= {} AND y <= {}",
            cx - reach,
            cx + reach,
            cy - reach,
            cy + reach
        ),
        format!(
            "SELECT * FROM mob_blast WHERE x >= {} AND x <= {} AND y >= {} AND y <= {}",
            cx - reach,
            cx + reach,
            cy - reach,
            cy + reach
        ),
    ]
}

pub fn needs_resubscribe(center: Option<(i32, i32)>, now: (i32, i32)) -> bool {
    match center {
        None => true,
        Some((q, r)) => (q - now.0).abs() > RESUBSCRIBE_AFTER || (r - now.1).abs() > RESUBSCRIBE_AFTER,
    }
}

#[derive(Default)]
pub struct RegionState {
    center: Option<(i32, i32)>,
    address: Option<String>,
    generation: u64,
    handles: Arc<Mutex<Vec<(u64, SubscriptionHandle)>>>,
    own_for: Option<String>,
    own: Option<SubscriptionHandle>,
    party_for: Option<Option<u64>>,
    party_generation: u64,
    party_handles: Arc<Mutex<Vec<(u64, SubscriptionHandle)>>>,
}

fn drop_handles(handles: &Arc<Mutex<Vec<(u64, SubscriptionHandle)>>>) {
    for (_, h) in handles.lock().unwrap().drain(..) {
        let _ = h.unsubscribe();
    }
}

pub fn region_subscriptions(net: Res<Net>, mut state: Local<RegionState>) {
    let Some(address) = net.address.clone() else {
        if state.own_for.is_some() {
            *state = RegionState::default();
        }
        return;
    };
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else {
        state.center = None;
        state.own_for = None;
        state.own = None;
        state.party_for = None;
        state.handles.lock().unwrap().clear();
        state.party_handles.lock().unwrap().clear();
        return;
    };
    if !conn.is_active() {
        return;
    }
    if state.own_for.as_deref() != Some(address.as_str()) {
        if let Some(old) = state.own.take() {
            let _ = old.unsubscribe();
        }
        let tx = net.sender();
        let handle = conn
            .subscription_builder()
            .on_error(move |_ctx, err| {
                let _ = tx.send(NetEvent::ServerMessage(format!("own subscription: {err}")));
            })
            .subscribe(own_queries(&address));
        state.own = Some(handle);
        state.own_for = Some(address.clone());
        state.party_for = None;
        drop_handles(&state.party_handles);
    }
    let party = conn.db.party_member().player().find(&address).map(|m| m.party_id);
    if state.party_for != Some(party) {
        state.party_generation += 1;
        let generation = state.party_generation;
        match party {
            Some(pid) => {
                let handles = state.party_handles.clone();
                let tx = net.sender();
                let handle = conn
                    .subscription_builder()
                    .on_applied(move |_ctx| {
                        let mut all = handles.lock().unwrap();
                        let (old, keep): (Vec<_>, Vec<_>) = all.drain(..).partition(|(g, _)| *g < generation);
                        *all = keep;
                        drop(all);
                        for (_, h) in old {
                            let _ = h.unsubscribe();
                        }
                    })
                    .on_error(move |_ctx, err| {
                        let _ = tx.send(NetEvent::ServerMessage(format!("party subscription: {err}")));
                    })
                    .subscribe(party_queries(pid));
                state.party_handles.lock().unwrap().push((generation, handle));
            }
            None => drop_handles(&state.party_handles),
        }
        state.party_for = Some(party);
    }
    let Some(me) = conn.db.player().address().find(&address) else { return };
    let here = center_of((me.hex_q, me.hex_r), focus());
    if state.address.as_deref() == Some(address.as_str()) && !needs_resubscribe(state.center, here) {
        return;
    }
    state.generation += 1;
    let generation = state.generation;
    let handles = state.handles.clone();
    let tx = net.sender();
    let handle = conn
        .subscription_builder()
        .on_applied(move |ctx| {
            info!(
                "REGION gen {generation} applied: {} objects, {} deco, {} mobs, {} items, {} gear",
                ctx.db.world_object().count(),
                ctx.db.ground_deco().count(),
                ctx.db.mob().count(),
                ctx.db.player_item().count(),
                ctx.db.gear().count()
            );
            let mut all = handles.lock().unwrap();
            let (old, keep): (Vec<_>, Vec<_>) = all.drain(..).partition(|(g, _)| *g < generation);
            *all = keep;
            drop(all);
            for (_, h) in old {
                let _ = h.unsubscribe();
            }
        })
        .on_error(move |_ctx, err| {
            let _ = tx.send(NetEvent::ServerMessage(format!("region subscription: {err}")));
        })
        .subscribe(region_queries(&address, here.0, here.1));
    state.handles.lock().unwrap().push((generation, handle));
    state.center = Some(here);
    state.address = Some(address);
    info!("REGION subscribed around hex ({},{}) gen {generation}", here.0, here.1);
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_table_the_hud_reads_is_subscribed() {
        let mut all: Vec<String> = super::GLOBAL_QUERIES.iter().map(|q| q.to_string()).collect();
        all.extend(super::region_queries("someone", 0, 0));
        for table in [
            "player", "mob", "world_object", "ground_item", "player_item", "gear", "gear_upgrade", "recipe_known",
            "party_member", "party_invitation", "world_boss", "boss_hit", "scroll_listing", "respawn_point", "mob_blast", "mob_hazard", "weapon_mastery", "profession_xp", "player_stamina", "skill_loadout",
            "house_block", "land_plot", "site_boss", "site_state", "site_visit", "item_lock", "chest_item", "defense_structure",
            "quest_line", "quest_daily", "tale_line", "letter", "gear_listing", "region_event", "event_deed", "collection_tally", "collection_perk",
            "player_home", "corruption", "corruption_spot", "village_work", "work_donor", "depth_run", "depth_diver", "depth_record", "depth_best",
            "blessing", "star_chart", "talent_pick", "player_meal", "hero_fire", "dig_log", "village_log", "travel_glow", "idle_gain",
        ] {
            assert!(all.iter().any(|q| q.starts_with(&format!("SELECT * FROM {table}"))), "{table} not subscribed");
        }
        assert!(!all.iter().any(|q| q.contains("market_listing")));
    }

    use super::*;

    #[test]
    fn the_live_camera_loads_the_world_where_it_looks() {
        assert_eq!(center_of((1, 2), None), (1, 2));
        assert_eq!(center_of((1, 2), Some((90, -40))), (90, -40));
        assert!(needs_resubscribe(Some(center_of((1, 2), None)), center_of((1, 2), Some((90, -40)))));
        assert!(LIVE_QUERIES.iter().any(|q| q.contains("JOIN live_viewer")), "every live character is known wherever it roams");
    }

    #[test]
    fn resubscribes_only_after_leaving_the_core() {
        assert!(needs_resubscribe(None, (0, 0)));
        assert!(!needs_resubscribe(Some((10, 10)), (14, 6)));
        assert!(needs_resubscribe(Some((10, 10)), (16, 10)));
        assert!(needs_resubscribe(Some((10, 10)), (10, 4)));
    }

    #[test]
    fn region_queries_bound_space_and_owner() {
        let qs = region_queries("ar'thur", -5, 7);
        assert!(qs.iter().any(|q| q.contains("FROM mob WHERE hex_q >= -19 AND hex_q <= 9 AND hex_r >= -7 AND hex_r <= 21")));
        assert!(qs.iter().any(|q| q.contains("player_item WHERE player = 'arthur'")));
        assert!(qs.iter().any(|q| q == "SELECT * FROM gear_upgrade WHERE owner = 'arthur'"));
        assert!(qs.iter().any(|q| q.starts_with("SELECT gear_upgrade.* FROM gear_upgrade JOIN player ON gear_upgrade.owner = player.address WHERE player.hex_q >= ")));
        assert!(qs.iter().any(|q| q.starts_with("SELECT gear.* FROM gear JOIN player") && q.ends_with("AND gear.equipped = true")));
        assert!(qs.iter().any(|q| q == "SELECT * FROM weapon_mastery WHERE player = 'arthur'"));
        assert!(qs.iter().any(|q| q == "SELECT * FROM player_stamina WHERE player = 'arthur'"));
        assert!(qs.iter().any(|q| q == "SELECT * FROM skill_loadout WHERE player = 'arthur'"));
        assert!(qs.iter().all(|q| !q.contains("ar'thur")));
    }

    #[test]
    fn players_are_region_bounded_not_global() {
        assert!(!GLOBAL_QUERIES.iter().any(|q| q.contains("FROM player")));
        assert!(!global_queries(false).iter().any(|q| q.contains("live_")));
        assert_eq!(global_queries(true).len(), GLOBAL_QUERIES.len() + LIVE_QUERIES.len());
        let qs = region_queries("me", 3, -4);
        assert!(qs.iter().any(|q| q == "SELECT * FROM player WHERE hex_q >= -11 AND hex_q <= 17 AND hex_r >= -18 AND hex_r <= 10"));
        assert!(!qs.iter().any(|q| q == "SELECT * FROM player"));
    }

    #[test]
    fn own_row_is_subscribed_by_sanitised_address() {
        assert_eq!(own_queries("0xAb'; DROP"), vec!["SELECT * FROM player WHERE address = '0xAbDROP'".to_string()]);
    }

    #[test]
    fn party_mates_are_subscribed_through_party_member() {
        let qs = party_queries(42);
        assert_eq!(qs.len(), 1);
        assert!(qs[0].starts_with("SELECT player.* FROM player JOIN party_member"));
        assert!(qs[0].ends_with("WHERE party_member.party_id = 42"));
    }
}
