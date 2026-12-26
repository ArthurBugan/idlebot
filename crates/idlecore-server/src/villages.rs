use spacetimedb::ReducerContext;

use idlecore_core::crafting::Station;
use idlecore_core::villages::{self as vl, Village};

use crate::types::{tile_id_of, Player};

pub fn is_safe(p: &Player) -> bool {
    vl::safe(p.position_x, p.position_y)
}

fn neighbours(ctx: &ReducerContext, me: &str) -> Vec<Player> {
    crate::player::online_players(ctx).filter(|p| p.address != me && !p.address.starts_with("bot-")).collect()
}

pub fn put(p: &mut Player, at: (f64, f64)) {
    let (q, r) = idlecore_core::grid::global_to_tile(at.0, at.1);
    if crate::vehicles::sailing(p) {
        p.vehicle = "None".to_string();
    }
    p.position_x = at.0;
    p.position_y = at.1;
    p.hex_q = q;
    p.hex_r = r;
    p.hex_id = tile_id_of(q, r);
}

fn free_spot(ctx: &ReducerContext, v: &Village, me: &str) -> (f64, f64) {
    let taken: Vec<(f64, f64)> = neighbours(ctx, me).iter().map(|p| (p.position_x, p.position_y)).collect();
    v.arrival_spot(&taken)
}

pub fn first_spot(ctx: &ReducerContext, me: &str) -> (f64, f64) {
    let crowds = vl::crowds(neighbours(ctx, me).iter().map(|p| (p.hex_q, p.hex_r)));
    let v = &vl::VILLAGES[vl::choose_start(&crowds)];
    spacetimedb::log::info!("VILLAGE-START {me} at {} {crowds:?}", v.name);
    free_spot(ctx, v, me)
}

pub fn respawn_spot(ctx: &ReducerContext, p: &Player, safe_spot: (i32, i32)) -> Option<(f64, f64)> {
    vl::respawn_village((p.hex_q, p.hex_r), safe_spot).map(|v| free_spot(ctx, v, &p.address))
}

pub fn has_station(p: &Player, station: Station) -> bool {
    [(vl::BENCH, Station::Workbench), (vl::FIRE, Station::Campfire)]
        .iter()
        .any(|(id, st)| station.satisfied_by(*st) && vl::reaches(p.position_x, p.position_y, id).is_some())
}
