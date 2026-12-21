use std::sync::{Arc, Mutex};

use bevy::prelude::*;

use super::gen::player_table::PlayerTableAccess;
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
    "SELECT * FROM player",
    "SELECT * FROM capital",
    "SELECT * FROM territory",
    "SELECT * FROM raid_wave",
    "SELECT * FROM combat_event",
    "SELECT * FROM chest_item",
    "SELECT * FROM voice_channel",
    "SELECT * FROM party_member",
    "SELECT * FROM party_invitation",
    "SELECT * FROM world_boss",
    "SELECT * FROM boss_hit",
    "SELECT * FROM scroll_listing",
];

pub fn region_queries(address: &str, q: i32, r: i32) -> Vec<String> {
    let (q0, q1, r0, r1) = (q - REGION_RADIUS, q + REGION_RADIUS, r - REGION_RADIUS, r + REGION_RADIUS);
    let hex = |table: &str| format!("SELECT * FROM {table} WHERE hex_q >= {q0} AND hex_q <= {q1} AND hex_r >= {r0} AND hex_r <= {r1}");
    let (cx, cy) = idlecore_core::grid::tile_center_global(q, r);
    let reach = (REGION_RADIUS as f64 + 1.0) * idlecore_core::world_gen::WorldGenConfig::TILE_SIZE as f64 * 1.2;
    let addr: String = address.chars().filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-').collect();
    vec![
        hex("mob"),
        hex("world_object"),
        hex("ground_deco"),
        hex("defense_structure"),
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
        format!("SELECT * FROM gear WHERE owner = '{addr}'"),
        format!("SELECT * FROM gear_upgrade WHERE owner = '{addr}'"),
        format!("SELECT * FROM item_known WHERE player = '{addr}'"),
        format!("SELECT * FROM recipe_known WHERE player = '{addr}'"),
        format!("SELECT * FROM player_vehicle WHERE player = '{addr}'"),
        format!("SELECT * FROM player_cosmetic WHERE player = '{addr}'"),
        format!("SELECT * FROM idle_gain WHERE player = '{addr}'"),
        format!("SELECT * FROM respawn_point WHERE player = '{addr}'"),
        format!("SELECT * FROM weapon_mastery WHERE player = '{addr}'"),
        format!("SELECT * FROM profession_xp WHERE player = '{addr}'"),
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
}

pub fn region_subscriptions(net: Res<Net>, mut state: Local<RegionState>) {
    let Some(address) = net.address.clone() else { return };
    let guard = net.conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else {
        state.center = None;
        return;
    };
    if !conn.is_active() {
        return;
    }
    let Some(me) = conn.db.player().address().find(&address) else { return };
    let here = (me.hex_q, me.hex_r);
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
            "party_member", "party_invitation", "world_boss", "boss_hit", "scroll_listing", "respawn_point", "mob_blast", "weapon_mastery", "profession_xp",
        ] {
            assert!(all.iter().any(|q| q.starts_with(&format!("SELECT * FROM {table}"))), "{table} not subscribed");
        }
        assert!(!all.iter().any(|q| q.contains("market_listing")));
    }

    use super::*;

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
        assert!(qs.iter().any(|q| q == "SELECT * FROM weapon_mastery WHERE player = 'arthur'"));
        assert!(qs.iter().all(|q| !q.contains("ar'thur")));
    }
}
