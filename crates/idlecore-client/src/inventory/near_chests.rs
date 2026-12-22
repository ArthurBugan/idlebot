use super::*;
use idlecore_core::gather;

const EDGE_MARGIN: f64 = 1.0;

#[derive(Resource, Default, Debug, PartialEq)]
pub struct NearChests {
    pub totals: std::collections::HashMap<String, u64>,
}

impl NearChests {
    pub fn count(&self, item: &str) -> u64 {
        self.totals.get(item).copied().unwrap_or(0)
    }

    pub fn with_bag(&self, inv: &Inventory, item: &str) -> u64 {
        inv.counts.get(item).copied().unwrap_or(0).saturating_add(self.count(item))
    }
}

pub fn stock_line(name: &str, have: u64, need: u64, in_chests: u64) -> String {
    if in_chests > 0 {
        format!("{name} {have}/{need} ({in_chests} no baú)")
    } else {
        format!("{name} {have}/{need}")
    }
}

pub fn chest_center(hex_id: u64, offset: (f32, f32)) -> (f64, f64) {
    let c = idlecore_core::grid::TileCoord::from_id(hex_id);
    let (x, y) = idlecore_core::grid::tile_center_global(c.x, c.y);
    (x + f64::from(offset.0), y + f64::from(offset.1))
}

pub fn within_reach(me: (f64, f64), chest: (f64, f64)) -> bool {
    (me.0 - chest.0).hypot(me.1 - chest.1) <= gather::CHEST_REACH - EDGE_MARGIN
}

pub(super) fn update_near_chests(time: Res<Time>, net: Res<crate::net::plugin::Net>, mut near: ResMut<NearChests>, mut next: Local<f64>) {
    let now = time.elapsed_secs_f64();
    if now < *next {
        return;
    }
    *next = now + 0.25;
    let mut fresh = NearChests::default();
    if let Some(me) = &net.address {
        use crate::net::gen::player_table::PlayerTableAccess;
        let guard = net.conn.lock().unwrap();
        if let Some(conn) = guard.as_ref() {
            if let Some(p) = conn.db.player().address().find(me) {
                let ids: std::collections::HashSet<u64> = conn
                    .db
                    .defense_structure()
                    .iter()
                    .filter(|s| s.kind == idlecore_core::housing::CHEST && s.owner == *me)
                    .filter(|s| within_reach((p.position_x, p.position_y), chest_center(s.hex_id, (s.offset_x, s.offset_y))))
                    .map(|s| s.structure_id)
                    .collect();
                if !ids.is_empty() {
                    for i in conn.db.chest_item().iter().filter(|i| ids.contains(&i.structure_id)) {
                        let total = fresh.totals.entry(i.item).or_insert(0);
                        *total = total.saturating_add(i.count);
                    }
                }
            }
        }
    }
    near.set_if_neq(fresh);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_say_what_comes_from_the_chest() {
        assert_eq!(stock_line("Madeira", 12, 4, 8), "Madeira 12/4 (8 no baú)");
        assert_eq!(stock_line("Madeira", 4, 4, 0), "Madeira 4/4");
    }

    #[test]
    fn bag_and_chests_add_up() {
        let mut inv = Inventory::default();
        inv.counts.insert("Wood".into(), 4);
        let mut near = NearChests::default();
        near.totals.insert("Wood".into(), 8);
        assert_eq!(near.with_bag(&inv, "Wood"), 12);
        assert_eq!(near.with_bag(&inv, "Stone"), 0);
    }

    #[test]
    fn the_preview_never_promises_more_than_the_server_allows() {
        for d in 0..60 {
            let chest = (f64::from(d) * 0.7, 0.0);
            assert!(!within_reach((0.0, 0.0), chest) || gather::chest_in_reach((0.0, 0.0), chest));
        }
    }
}
