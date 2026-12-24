use idlecore_core::notices as nt;
use spacetimedb::{ReducerContext, Table};

use crate::types::{player, test_mode, tile_center};

pub fn allowed(steam_required: bool, test_mode: bool) -> bool {
    test_mode && !steam_required
}

pub fn place(ctx: &ReducerContext, address: &str, q: i32, r: i32) -> Result<(), String> {
    if !allowed(crate::steam::required(ctx), ctx.db.test_mode().count() > 0) {
        return Err(nt::SO_FUNCIONA_SERVIDOR.wire());
    }
    if !crate::world::ensure_hex(ctx, q, r) {
        return Err(nt::NO_PLACE.wire());
    }
    let mut p = crate::economy::find_player(ctx, address).ok_or(nt::NO_PLAYER)?;
    crate::villages::put(&mut p, tile_center(q, r));
    ctx.db.player().address().update(p);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn players_are_placed_only_on_a_test_server_without_steam() {
        assert!(allowed(false, true));
        assert!(!allowed(false, false) && !allowed(true, true) && !allowed(true, false));
    }
}
