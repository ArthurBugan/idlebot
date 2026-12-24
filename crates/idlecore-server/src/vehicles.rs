use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};

use idlecore_core::mounts::{self as mt, Mount};
use idlecore_core::villages as vl;

use crate::economy::{add_gold, find_player, spend_gold};
use crate::objects::{add_item, remove_item};
use crate::types::{now_ms, now_secs, player, player_vehicle, Player, VehicleOwned};

const NEW_RULES: u32 = u32::MAX;
const ON_FOOT: &str = "None";

fn garage<'a>(ctx: &'a ReducerContext, who: &'a str) -> impl Iterator<Item = VehicleOwned> + 'a {
    ctx.db.player_vehicle().vehicle_by_player().filter(who)
}

fn owned(ctx: &ReducerContext, who: &str, m: &Mount) -> Option<VehicleOwned> {
    garage(ctx, who).find(|v| mt::get(&v.vehicle_type) == Some(m))
}

pub fn sailing(p: &Player) -> bool {
    p.vehicle == mt::BOAT
}

pub fn at_vendor(p: &Player) -> Result<(), String> {
    vl::reaches(p.position_x, p.position_y, vl::VENDOR).map(|_| ()).ok_or_else(|| nt::CHEGUE_PERTO_MERCADOR.wire())
}

pub fn buy_vehicle(ctx: &ReducerContext, address: &str, name: &str) -> Result<(), String> {
    let mut p = find_player(ctx, &address.to_lowercase()).ok_or(nt::NO_PLAYER)?;
    let m = mt::get(name).ok_or(nt::NO_VENDA)?;
    at_vendor(&p)?;
    if let Some(why) = m.buy_refusal(owned(ctx, &p.address, m).is_some(), p.level, p.gold) {
        return Err(why);
    }
    spend_gold(ctx, &mut p, m.price, "buy_vehicle")?;
    ctx.db.player_vehicle().insert(VehicleOwned {
        vehicle_id: 0,
        player: p.address.clone(),
        vehicle_type: m.name.to_string(),
        purchased_at: now_secs(ctx),
        equipped: false,
        durability: mt::FULL,
        last_maintenance_day: NEW_RULES,
        ready_at_ms: 0,
    });
    add_item(ctx, &p.address, m.name, 1);
    Ok(())
}

pub fn care(ctx: &ReducerContext, address: &str, name: &str) -> Result<(), String> {
    let mut p = find_player(ctx, &address.to_lowercase()).ok_or(nt::NO_PLAYER)?;
    let m = mt::get(name).ok_or(nt::NO_CUIDADOS)?;
    at_vendor(&p)?;
    let mut row = owned(ctx, &p.address, m).ok_or_else(|| nt::NO_TEM_B.with(&[&m.label]))?;
    let cost = m.care_cost(row.durability);
    if cost == 0 {
        return Err(nt::PERFEITO_ESTADO.with(&[&m.label]));
    }
    if p.gold < cost {
        return Err(nt::GOLD_SHORT.with(&[&cost]));
    }
    spend_gold(ctx, &mut p, cost, "vehicle_care")?;
    row.durability = mt::FULL;
    ctx.db.player_vehicle().vehicle_id().update(row);
    Ok(())
}

pub fn swimming(p: &Player) -> bool {
    mt::swims(&p.vehicle, p.position_x, p.position_y)
}

fn open_land(ctx: &ReducerContext, sx: i32, sy: i32) -> bool {
    !mt::afloat(sx, sy) && !crate::housing::solid_at(ctx, sx, sy).is_some_and(idlecore_core::housing::Piece::blocks_player)
}

pub fn equip_vehicle(ctx: &ReducerContext, address: &str, name: &str) -> Result<(), String> {
    let mut p = find_player(ctx, &address.to_lowercase()).ok_or(nt::NO_PLAYER)?;
    if !crate::combat::is_alive(&p, now_secs(ctx)) {
        return Err(nt::DEAD.wire());
    }
    let here = (p.position_x, p.position_y);
    if name == ON_FOOT {
        if sailing(&p) {
            let at = mt::closest_slot(here.0, here.1, mt::SHORE_REACH, |x, y| open_land(ctx, x, y)).ok_or(nt::CHEGUE_PERTO_MARGEM)?;
            crate::villages::put(&mut p, at);
        }
        p.vehicle = ON_FOOT.to_string();
        ctx.db.player().address().update(p);
        return Ok(());
    }
    let m = mt::get(name).ok_or(nt::NO_SERVE_MONTARIA)?;
    let row = owned(ctx, &p.address, m).ok_or_else(|| nt::NO_TEM_B.with(&[&m.label]))?;
    if let Some(why) = m.ride_refusal(row.durability, row.ready_at_ms, now_ms(ctx)) {
        return Err(why);
    }
    if idlecore_core::depths::inside(here.0, here.1) {
        return Err(nt::NO_MONTAR_PROFUNDEZAS.wire());
    }
    if m.name == mt::BOAT {
        if sailing(&p) {
            return Ok(());
        }
        let at = mt::closest_slot(here.0, here.1, mt::SHORE_REACH, mt::afloat).ok_or(nt::CHEGUE_PERTO_AGUA)?;
        crate::villages::put(&mut p, at);
    } else if sailing(&p) {
        return Err(nt::DESEMBARQUE_PRIMEIRO.wire());
    } else if swimming(&p) {
        return Err(mt::NO_SWIM_WORK.to_string());
    }
    p.vehicle = m.name.to_string();
    ctx.db.player().address().update(p);
    Ok(())
}

pub fn rider_falls(vehicle: &str) -> bool {
    vehicle != ON_FOOT && vehicle != mt::BOAT
}

pub fn dismount(ctx: &ReducerContext, p: &mut Player) {
    if !rider_falls(&p.vehicle) {
        return;
    }
    let ready = now_ms(ctx) + mt::REMOUNT_MS;
    for mut v in garage(ctx, &p.address).filter(|v| v.vehicle_type != mt::BOAT).collect::<Vec<_>>() {
        v.ready_at_ms = ready;
        ctx.db.player_vehicle().vehicle_id().update(v);
    }
    p.vehicle = ON_FOOT.to_string();
}

pub fn fight(ctx: &ReducerContext, p: &mut Player) -> Result<(), String> {
    if sailing(p) {
        return Err(nt::NO_LUTAR_BARCO.wire());
    }
    if swimming(p) {
        return Err(mt::NO_SWIM_FIGHT.to_string());
    }
    dismount(ctx, p);
    Ok(())
}

pub fn after_move(ctx: &ReducerContext, address: &str, distance: f64) {
    let Some(mut p) = find_player(ctx, address) else { return };
    let Some(m) = mt::get(&p.vehicle) else { return };
    let roll = f64::from(ctx.random::<u32>()) / f64::from(u32::MAX);
    if m.wears(distance, roll) {
        if let Some(mut v) = owned(ctx, address, m) {
            v.durability = v.durability.saturating_sub(1);
            ctx.db.player_vehicle().vehicle_id().update(v);
        }
    }
    if sailing(&p) && idlecore_core::earth::is_land_tile(p.hex_q, p.hex_r) {
        p.vehicle = ON_FOOT.to_string();
        ctx.db.player().address().update(p);
    }
}

pub fn retire_old(ctx: &ReducerContext) {
    for mut v in ctx.db.player_vehicle().iter().collect::<Vec<_>>() {
        if let Some(price) = mt::retired_price(&v.vehicle_type) {
            ctx.db.player_vehicle().vehicle_id().delete(v.vehicle_id);
            remove_item(ctx, &v.player, &v.vehicle_type, 1);
            if let Some(mut p) = find_player(ctx, &v.player) {
                if p.vehicle == v.vehicle_type {
                    p.vehicle = ON_FOOT.to_string();
                }
                add_gold(ctx, &mut p, price, "vehicle_refund");
            }
        } else if v.last_maintenance_day != NEW_RULES {
            v.last_maintenance_day = NEW_RULES;
            v.durability = mt::FULL;
            ctx.db.player_vehicle().vehicle_id().update(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fight_throws_the_rider_but_not_the_sailor() {
        assert!(rider_falls("Horse") && rider_falls("Bicycle"));
        assert!(!rider_falls("Boat") && !rider_falls("None"));
    }

    #[test]
    fn every_village_has_a_vendor_within_reach() {
        for v in &vl::VILLAGES {
            let s = v.slot_of(vl::VENDOR);
            let (x, y) = idlecore_core::housing::slot_center_global(s.0, s.1 - 1);
            assert!(vl::reaches(x, y, vl::VENDOR).is_some(), "{}", v.name);
        }
    }
}
