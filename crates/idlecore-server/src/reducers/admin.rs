use super::*;

#[reducer]
pub fn backfill_hex_coords(ctx: &ReducerContext) {
    use crate::types::{defense_structure, ground_deco, world_object};
    for mut o in ctx.db.world_object().iter().filter(|o| (o.hex_q, o.hex_r) == (0, 0) && o.hex_id != 0).collect::<Vec<_>>() {
        (o.hex_q, o.hex_r) = crate::types::hex_coords_of(o.hex_id);
        ctx.db.world_object().object_id().update(o);
    }
    for mut d in ctx.db.ground_deco().iter().filter(|d| (d.hex_q, d.hex_r) == (0, 0) && d.hex_id != 0).collect::<Vec<_>>() {
        (d.hex_q, d.hex_r) = crate::types::hex_coords_of(d.hex_id);
        ctx.db.ground_deco().deco_id().update(d);
    }
    for mut st in ctx.db.defense_structure().iter().filter(|s| (s.hex_q, s.hex_r) == (0, 0) && s.hex_id != 0).collect::<Vec<_>>() {
        (st.hex_q, st.hex_r) = crate::types::hex_coords_of(st.hex_id);
        ctx.db.defense_structure().structure_id().update(st);
    }
}

#[reducer]
pub fn spawn_bots(ctx: &ReducerContext, count: u32) -> Result<(), String> {
    let Some(address) = address_of(ctx) else {
        return Err("Not logged in — connect first".to_string());
    };
    crate::bots::spawn_near(ctx, &address, count)
}

#[reducer]
pub fn remove_bots(ctx: &ReducerContext) -> Result<(), String> {
    if address_of(ctx).is_none() {
        return Err("Not logged in — connect first".to_string());
    }
    crate::bots::remove_all(ctx);
    Ok(())
}
