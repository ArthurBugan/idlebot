use std::collections::HashSet;

use idlecore_core::housing::{self as hs, Layer, Piece, Placed};
use idlecore_core::land::{self as ld, Hold, Plot, Soil};
use spacetimedb_sdk::Table;

use super::{HouseMap, Slot};
use crate::net::gen::{ChestItemTableAccess, DbConnection, DefenseStructureTableAccess, HexTileTableAccess, PartyMemberTableAccess, PlayerTableAccess, SceneryStumpTableAccess, WorldObjectTableAccess};

#[derive(Default, serde::Deserialize)]
struct Tilled {
    #[serde(default)]
    tilled: bool,
}

pub struct Here<'a> {
    pub map: &'a HouseMap,
    pub conn: Option<&'a DbConnection>,
}

impl Here<'_> {
    pub fn gold(&self) -> u64 {
        self.conn.and_then(|c| c.db.player().address().find(&self.map.me)).map_or(0, |p| p.gold)
    }
}

pub fn party_of(conn: &DbConnection, me: &str) -> HashSet<String> {
    let Some(id) = conn.db.party_member().player().find(&me.to_string()).map(|m| m.party_id) else { return HashSet::new() };
    conn.db.party_member().iter().filter(|m| m.party_id == id).map(|m| m.player).collect()
}

pub fn stored_kinds(conn: &DbConnection, slot: Slot) -> usize {
    let chest = conn.db.defense_structure().iter().find(|s| s.kind == hs::CHEST && (s.slot_x, s.slot_y) == slot).map(|s| s.structure_id);
    chest.map_or(0, |id| conn.db.chest_item().iter().filter(|i| i.structure_id == id && i.count > 0).count())
}

impl hs::Ground for Here<'_> {
    fn block(&self, at: Slot, layer: Layer) -> Option<Placed> {
        let owner = self.map.owner(at, layer)?;
        Some(Placed { piece: self.map.get(at, layer)?, look: self.map.look(at, layer), hold: self.map.hold(owner) })
    }

    fn solid(&self, at: Slot) -> Option<&'static Piece> {
        self.map.get(at, Layer::Solid)
    }

    fn soil(&self, plot: Plot) -> Soil {
        let Some(conn) = self.conn else { return Soil::Dry };
        let id = idlecore_core::grid::TileCoord::new(plot.0, plot.1).to_id();
        let row = conn.db.hex_tile().hex_id().find(&id);
        row.map_or_else(|| Soil::natural(plot.0, plot.1), |t| Soil::of(&t.terrain))
    }

    fn land(&self, plot: Plot) -> Option<Hold> {
        self.map.lots.get(&plot).map(|l| self.map.hold(&l.owner))
    }

    fn tilled(&self, at: Slot) -> bool {
        let (q, r) = idlecore_core::slots::slot_tile(at.0, at.1);
        let id = idlecore_core::grid::TileCoord::new(q, r).to_id();
        let Some(json) = self.conn.and_then(|c| c.db.hex_tile().hex_id().find(&id)).and_then(|t| t.plots) else { return false };
        let plots: std::collections::HashMap<String, Tilled> = serde_json::from_str(&json).unwrap_or_default();
        plots.get(&format!("{}:{}", at.0, at.1)).is_some_and(|p| p.tilled)
    }

    fn objects(&self, plot: Plot) -> Vec<((f32, f32), bool)> {
        let Some(conn) = self.conn else { return Vec::new() };
        let all: Vec<_> = conn.db.world_object().iter().filter(|o| (o.hex_q, o.hex_r) == plot).collect();
        all.into_iter().map(|o| ((o.offset_x, o.offset_y), idlecore_core::crafting::Station::of_object(&o.kind).is_some())).collect()
    }

    fn tree(&self, at: Slot) -> bool {
        let Some(conn) = self.conn.filter(|_| idlecore_core::scenery::tree_at_slot(at.0, at.1).is_some()) else { return false };
        let stump = conn.db.scenery_stump().key().find(&idlecore_core::scenery::stump_key(at.0, at.1));
        stump.is_none_or(|s| s.regrow_at <= crate::time_ext::now_unix_secs())
    }

    fn people(&self) -> Vec<((f64, f64), bool)> {
        let Some(conn) = self.conn else { return Vec::new() };
        let online: Vec<_> = conn.db.player().iter().filter(|p| p.status == idlecore_core::combat_event::STATUS_ONLINE).collect();
        online.into_iter().map(|p| ((p.position_x, p.position_y), self.map.hold(&p.address).shared())).collect()
    }

    fn placed(&self) -> usize {
        self.map.placed
    }
}

impl ld::Map for Here<'_> {
    fn soil(&self, plot: Plot) -> Soil {
        hs::Ground::soil(self, plot)
    }

    fn hold(&self, plot: Plot) -> Option<Hold> {
        hs::Ground::land(self, plot)
    }

    fn foreign_blocks(&self, plot: Plot) -> bool {
        idlecore_core::slots::tile_slots(plot.0, plot.1).any(|s| Layer::ALL.iter().any(|l| self.map.owner(s, *l).is_some_and(|o| self.map.hold(o) != Hold::Mine)))
    }
}
